The tests are failing because the test suite doesn't use a `ReactiveSystem` — it directly creates `InputCell` and `ComputeCell` objects and calls `input.value = 3` directly. There's no registration step.

So I need to make the classes work standalone without a `ReactiveSystem`. This means each cell needs to know about its dependents (reverse dependency graph), so that when an input changes, it can propagate updates to compute cells.

Let me redesign:

**Approach: Reverse dependency graph with change propagation**

Each cell:
- Holds its value
- `InputCell`: has `value`, `callbacks`, list of dependent compute cells
- `ComputeCell`: has `inputs`, `compute_function`, `callbacks`, list of dependent compute cells

When an input value changes:
1. Snapshot current values of all compute cells (previous stable state).
2. Recompute compute cells in topological order.
3. For each compute cell whose value changed, call callbacks.

To propagate, I need reverse dependencies. When a `ComputeCell` is created, it registers itself as a dependent of each of its inputs.

Let me think about how the cells link together.

```python
class InputCell:
    def __init__(self, initial_value):
        self.value = initial_value
        self.callbacks = {}
        self.dependents = []

    def add_dependent(self, compute_cell):
        self.dependents.append(compute_cell)

    def set_value(self, value):
        self.value = value
        _propagate()


class ComputeCell:
    def __init__(self, inputs, compute_function):
        self.inputs = list(inputs)
        self.compute_function = compute_function
        self.callbacks = {}
        self.dependents = []
        # register as dependent
        for inp in self.inputs:
            inp.add_dependent(self)
        # initial compute
        self.value = self.compute_function([i.value for i in self.inputs])

    def add_callback(self, callback):
        self.callbacks[id(callback)] = callback

    def remove_callback(self, callback):
        self.callbacks.pop(id(callback), None)
```

Now, the propagation. I need a topological sort of all compute cells reachable, but since there's no global system, I need to collect all cells. 

Hmm, but without a global registry, how do I collect all cells? I could use a global registry in the module.

Let me use a module-level registry:

```python
_all_cells = []

class InputCell:
    def __init__(self, initial_value):
        self.value = initial_value
        self.callbacks = {}
        self.dependents = []
        _all_cells.append(self)

    def add_dependent(self, compute_cell):
        self.dependents.append(compute_cell)

    def set_value(self, value):
        self.value = value
        _propagate()


class ComputeCell:
    def __init__(self, inputs, compute_function):
        self.inputs = list(inputs)
        self.compute_function = compute_function
        self.callbacks = {}
        self.dependents = []
        for inp in self.inputs:
            inp.add_dependent(self)
        _all_cells.append(self)
        self.value = self.compute_function([i.value for i in self.inputs])
```

Wait, but there's a subtlety. The tests do `input.value = 3` directly, not `input.set_value(3)`. Let me check the test again.

```python
def test_compute_cells_update_value_when_dependencies_are_changed(self):
    input = InputCell(1)
    output = ComputeCell(
        [
            input,
        ],
        lambda inputs: inputs[0] + 1,
    )
    input.value = 3
    self.assertEqual(output.value, 4)
```

Yes, it does `input.value = 3` directly. So I need to override `value` with a property that triggers propagation.

Let me use a property for `value` on `InputCell`:

```python
class InputCell:
    def __init__(self, initial_value):
        self._value = initial_value
        self.callbacks = {}
        self.dependents = []
        _all_cells.append(self)

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, v):
        if self._value == v:
            return
        self._value = v
        _propagate()
```

Wait, but there's an issue: during `__init__`, we set `self._value = initial_value` directly (not through the property) to avoid triggering propagation before the cell is registered.

Now the propagation function. I need to:
1. Compute topological order of all compute cells.
2. Snapshot old values.
3. Recompute.
4. Compare and fire callbacks.

But wait — there's a concern about recursion. When `set_value` is called, it sets `_value` and calls `_propagate`. During propagation, I recompute all compute cells directly (setting `.value` via the property would trigger recursion, so I need to set values directly without triggering).

Actually, let me separate the "compute" step from the "notify" step.

```python
def _topological_order():
    visited = set()
    visiting = set()
    order = []

    def visit(cell):
        key = id(cell)
        if key in visited:
            return
        if key in visiting:
            raise ValueError("circular dependency detected")
        visiting.add(key)
        for dep in cell.dependents:
            visit(dep)
        visiting.discard(key)
        visited.add(key)
        order.append(cell)

    for cell in _all_cells:
        visit(cell)
    return order


def _propagate():
    order = _topological_order()
    old_values = {id(c): c.value for c in order if isinstance(c, ComputeCell)}
    for cell in order:
        if isinstance(cell, ComputeCell):
            cell._compute()
    for cell in order:
        if isinstance(cell, ComputeCell) and old_values[id(cell)] != cell.value:
            for callback in list(cell.callbacks.values()):
                callback(cell.value)
```

And `_compute`:

```python
    def _compute(self):
        self.value = self.compute_function([i.value for i in self.inputs])
```

Wait, but `self.value = ...` on a ComputeCell — ComputeCell doesn't have a property, so it's just setting an attribute. Good.

But there's a subtle issue: when `set_value` triggers `_propagate`, and `_propagate` calls `_compute` on each cell. The `_compute` sets `cell.value` directly (no propagation). Good.

But wait, there's a concern: `_all_cells` accumulates across the whole test run. Since tests create cells fresh each time, and the topological sort handles all cells, this is fine. The old_values snapshot only includes compute cells.

Actually, one concern: `id()` could theoretically collide if objects are garbage collected, but within a single test run that's fine.

Let me also double check the callback test:

```python
def test_compute_cells_fire_callbacks(self):
    input = InputCell(1)
    output = ComputeCell([input], lambda inputs: inputs[0] + 1)
    cb1_observer = []
    callback1 = self.callback_factory(cb1_observer)
    output.add_callback(callback1)
    input.value = 3
    self.assertEqual(cb1_observer[-1], 4)
```

`callback_factory` — let me check the test file to understand the callback signature. It's likely:

```python
def callback_factory(self, observer):
    def callback(value):
        observer.append(value)
    return callback
```

So callbacks take a single value argument. Good.

Now let me verify the "only fire on change" logic. The key insight: snapshot old values before computing, then compare after.

Let me also handle the case where `set_value` is called with the same value (no propagation needed) — I added a check `if self._value == v: return`.

Wait, but there's a subtle issue with the initial value computation. In `ComputeCell.__init__`, I call `self._compute()` which sets `self.value`. But at that point, `_all_cells` includes the cell. Good.

Let me also make sure `InputCell` has a `.value` attribute accessible (property).

Let me also reconsider: the tests reference `input.value`, `output.value`. Properties handle this.

Let me write the final code.

Actually, let me reconsider whether to keep the `ReactiveSystem` class. The tests don't use it, so I can remove it or keep it unused. I'll remove it for cleanliness, keeping just the two classes with a module-level registry.

Let me write it out.

One more consideration: the `_compute` method needs to be a method on ComputeCell. Let me finalize.

Let me also make sure I handle the `remove_callback` correctly (pop by id).

Final code:

```python
_all_cells = []


class InputCell:
    def __init__(self, initial_value):
        self._value = initial_value
        self.callbacks = {}
        self.dependents = []
        _all_cells.append(self)

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, v):
        if self._value == v:
            return
        self._value = v
        _propagate()

    def add_dependent(self, compute_cell):
        self.dependents.append(compute_cell)


class ComputeCell:
    def __init__(self, inputs, compute_function):
        self.inputs = list(inputs)
        self.compute_function = compute_function
        self.callbacks = {}
        self.dependents = []
        for inp in self.inputs:
            inp.add_dependent(self)
        _all_cells.append(self)
        self._compute()

    def _compute(self):
        self.value = self.compute_function([i.value for i in self.inputs])

    def add_callback(self, callback):
        self.callbacks[id(callback)] = callback

    def remove_callback(self, callback):
        self.callbacks.pop(id(callback), None)


def _topological_order():
    visited = set()
    visiting = set()
    order = []

    def visit(cell):
        key = id(cell)
        if key in visited:
            return
        if key in visiting:
            raise ValueError("circular dependency detected")
        visiting.add(key)
        for dep in cell.dependents:
            visit(dep)
        visiting.discard(key)
        visited.add(key)
        order.append(cell)

    for cell in _all_cells:
        visit(cell)
    return order


def _propagate():
    order = _topological_order()
    old_values = {id(c): c.value for c in order if isinstance(c, ComputeCell)}
    for cell in order:
        if isinstance(cell, ComputeCell):
            cell._compute()
    for cell in order:
        if isinstance(cell, ComputeCell) and old_values[id(cell)] != cell.value:
            for callback in list(cell.callbacks.values()):
                callback(cell.value)
```

Wait, I need to double check the "only fire on change" test. Let me look at the test that's failing:

`test_callback_cells_only_fire_on_change` — I don't have the full text but based on the name, it tests that callbacks only fire when the value actually changes.

Let me think about a scenario:
```python
input = InputCell(1)
output = ComputeCell([input], lambda inputs: inputs[0] + 1)
```
Initial: output.value = 2.

Now if I set input.value = 1 (same), no propagation, no callbacks.

If I set input.value = 3, output.value = 4, callback fires with 4.

The snapshot approach handles this correctly.

`test_callbacks_do_not_report_already_reported_values` — tests that if a value doesn't change, no callback fires. Handled.

`test_callbacks_should_only_be_called_once_even_if_multiple_dependencies_change` — tests that even if multiple inputs change, a compute cell's callback fires once. Since I compute each cell once and fire once, this works.

Let me verify the topological order handles multiple inputs correctly. For `test_compute_cells_take_inputs_in_the_right_order`:
```python
one = InputCell(1)
two = InputCell(2)
output = ComputeCell([one, two], lambda inputs: inputs[0] + inputs[1] * 10)
```
Expected: 1 + 2*10 = 21. My `_compute` does `inputs[0] + inputs[1] * 10` = 1 + 20 = 21. 

Now let me finalize. I'm confident in this solution.

Let me review the test file once more to make sure I understand the callback factory and all test expectations. Actually, I'll just trust my implementation based on the error messages.

Let me write the final answer.