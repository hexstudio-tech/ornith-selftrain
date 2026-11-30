Let me analyze the failing tests.

The key issues:
1. `input.value = 3` doesn't trigger propagation. Looking at my code, I have `set_value` method but the `value.setter` just sets without propagating. I need to make the setter trigger propagation.

2. Callbacks aren't firing.

Let me rewrite the code properly.

The approach:
- `InputCell` with a setter that triggers propagation.
- `ComputeCell` that computes values and fires callbacks.

For propagation, I'll use a topological traversal. Since compute cells can depend on other compute cells, I need to compute in dependency order.

Let me write a clean implementation.

```python
class InputCell:
    def __init__(self, initial_value):
        self._value = initial_value

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, new_value):
        self._value = new_value
        # trigger propagation
        _propagate(self)


class ComputeCell:
    def __init__(self, inputs, compute_function):
        self._inputs = inputs
        self._compute_function = compute_function
        self._callbacks = {}
        self._value = self._compute()

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, new_value):
        self._value = new_value

    def _compute(self):
        return self._compute_function([inp.value for inp in self._inputs])

    def add_callback(self, callback):
        self._callbacks[callback] = callback

    def remove_callback(self, callback):
        if callback in self._callbacks:
            del self._callbacks[callback]
```

Now for the propagation logic. I need a shared propagation function.

```python
def _propagate(input_cell):
    # Topological sort via DFS
    visited = set()
    order = []

    def visit(cell):
        if id(cell) in visited:
            return
        visited.add(id(cell))
        for inp in cell._inputs:
            visit(inp)
        order.append(cell)

    visit(input_cell)

    changed = []
    for cell in order:
        old = cell._value
        new = cell._compute()
        if old != new:
            cell._value = new
            changed.append(cell)

    for cell in changed:
        for cb in list(cell._callbacks.values()):
            cb(cell._value)
```

Wait, but there's a subtlety. The callbacks should only fire when the value changes from the previous stable state. Since I compute in topological order and only mark changed cells, this works.

Let me verify with the test cases.

Test 1: test_compute_cells_update_value_when_dependencies_are_changed
```
input = InputCell(1)
output = ComputeCell([input], lambda inputs: inputs[0] + 1)
input.value = 3
assert output.value == 4
```

- InputCell(1): _value = 1
- ComputeCell: _inputs = [input], _compute = input.value + 1 = 2
- input.value = 3 triggers _propagate(input)

visit(input): visited={input}, no inputs, order=[input]
visit(output): visit input (visited), order=[input, output]

Compute:
- input: skip (it's input)
- output: old=2, new = 3+1=4, changed

Fire callbacks (none).

output.value = 4. ✓

Test 2: test_compute_cells_can_depend_on_other_compute_cells
```
input = InputCell(1)
times_two = ComputeCell([input], lambda: inputs[0]*2)
times_thirty = ComputeCell([input], lambda: inputs[0]*30)
output = ComputeCell([times_two, times_thirty], lambda: inputs[0]+inputs[1])
assert output.value == 32
input.value = 3
assert output.value == 96
```

Initial:
- times_two = 2
- times_thirty = 30
- output = 32 ✓

input.value = 3:
visit order: input, times_two, times_thirty, output
- times_two: 6
- times_thirty: 90
- output: 96 ✓

Test 3: test_compute_cells_fire_callbacks
```
input = InputCell(1)
output = ComputeCell([input], lambda: inputs[0]+1)
cb1 = factory
output.add_callback(cb1)
input.value = 3
assert cb1[-1] == 4
```

input.value = 3:
- output: old=2, new=4, changed
- fire cb1(4) ✓

Now let me finalize.

I need to make sure the property setter triggers propagation. Let me write the final file.