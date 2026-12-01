Let me analyze the failures. The key issues:

1. The tests use `input.value = 3` directly (not `input.set_value(3)`). So `InputCell` needs a `value` property with a setter that triggers propagation.

2. Callbacks should fire only when values change.

Let me look at the test cases:

**test_compute_cells_update_value_when_dependencies_are_changed:**
```python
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

So `input.value = 3` must trigger propagation. This means `InputCell.value` needs a setter.

**test_compute_cells_can_depend_on_other_compute_cells:**
```python
input = InputCell(1)
times_two = ComputeCell([input], lambda inputs: inputs[0] * 2)
times_thirty = ComputeCell([input], lambda inputs: inputs[0] * 30)
output = ComputeCell([times_two, times_thirty], lambda inputs: inputs[0] + inputs[1])
self.assertEqual(output.value, 32)  # 2 + 30 = 32
input.value = 3
self.assertEqual(output.value, 96)  # 6 + 90 = 96
```

**test_compute_cells_fire_callbacks:**
```python
input = InputCell(1)
output = ComputeCell([input], lambda inputs: inputs[0] + 1)
cb1_observer = []
callback1 = self.callback_factory(cb1_observer)
output.add_callback(callback1)
input.value = 3
self.assertEqual(cb1_observer[-1], 4)
```

So the callback receives the new value as the last argument: `callback(cell, old, new)`. And `cb1_observer[-1]` is 4, the new value.

Let me check the callback signature. `callback1 = self.callback_factory(cb1_observer)`. Let me guess the callback_factory:
```python
def callback_factory(self, observer):
    def callback(cell, old_value, new_value):
        observer.append(new_value)
    return callback
```

So `cb1_observer[-1]` is the new value.

Now, the key issue with my previous code: I used `input.set_value(3)` but tests use `input.value = 3`. I need to make `value` a property.

Let me rewrite.

For `InputCell`:
```python
class InputCell:
    def __init__(self, initial_value):
        self._value = initial_value
        self.callbacks = set()
        self.compute_cells = []

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, new_value):
        if self._value == new_value:
            return
        self._value = new_value
        _propagate(self)
```

Wait, but `compute_cells` needs to be initialized before... Actually let me use a module-level function for propagation to avoid circular references.

Actually, I need to be careful about the propagation logic. Let me write a clean topological sort.

Let me think about the propagation:

```python
def _propagate(start):
    # Find reachable compute cells via BFS/DFS
    reachable = set()
    stack = [start]
    while stack:
        cell = stack.pop()
        for c in cell.compute_cells:
            if c not in reachable:
                reachable.add(c)
                stack.append(c)

    # Compute in-degree for each reachable compute cell
    # in_degree[c] = number of inputs of c that are start or in reachable
    in_degree = {}
    for c in reachable:
        count = 0
        for i in c.inputs:
            if i is start or i in reachable:
                count += 1
        in_degree[c] = count

    # Kahn's algorithm
    queue = deque()
    queue.append(start)
    for c in reachable:
        if in_degree[c] == 0:
            queue.append(c)

    old_values = {}
    processed = set()
    while queue:
        cell = queue.popleft()
        if cell in processed:
            continue
        processed.add(cell)

        if isinstance(cell, InputCell):
            old_values[cell] = cell.value
            new_value = cell.value
        else:
            old_values[cell] = cell.value
            new_value = cell.compute_function([i.value for i in cell.inputs])

        if new_value != cell.value:
            cell.value = new_value  # This is a ComputeCell, just set attribute
            for dep in cell.compute_cells:
                in_degree[dep] -= 1
                if in_degree[dep] == 0:
                    queue.append(dep)

    # Notify callbacks
    for cell, old in old_values.items():
        if isinstance(cell, ComputeCell):
            for cb in list(cell.callbacks):
                cb(cell, old, cell.value)
```

For ComputeCell, `self.value = new_value` directly (not a setter since it's computed).

Now let me verify with the tests.

**test_compute_cells_update_value_when_dependencies_are_changed:**
- input = InputCell(1), output = compute(input + 1)
- __init__: input._value = 1, output.inputs = [input], output.compute_cells = [], output.value = 1+1 = 2
- input.value = 3:
  - _value changes to 3, _propagate(input)
  - reachable: {output}
  - in_degree: output: inputs are [input], input is start => 1
  - queue: [input] (start), then output has in_degree 1, not 0
  - process input: old=1, new=3, changed, value=3, deps: [output], in_degree[output]=0, queue.append(output)
  - process output: old=2, new=3+1=4, changed, value=4
  - notify: output cb with (output, 2, 4)
- output.value = 4 ✓

**test_compute_cells_can_depend_on_other_compute_cells:**
- input=1, times_two=[input]*2, times_thirty=[input]*30, output=[times_two, times_thirty]+
- __init__:
  - input._value=1
  - times_two.value = 1*2 = 2
  - times_thirty.value = 1*30 = 30
  - output.value = 2+30 = 32 ✓
- input.value = 3:
  - _value = 3
  - reachable: {times_two, times_thirty, output}
  - in_degree:
    - times_two: inputs [input], input is start => 1
    - times_thirty: inputs [input] => 1
    - output: inputs [times_two, times_thirty], both in reachable => 2
  - queue: [input], times_two (1), times_thirty (1), output (2) — none have in_degree 0 except start
  - process input: value 1->3, deps times_two (in_degree 0), times_thirty (in_degree 0)
  - queue: [times_two, times_thirty]
  - process times_two: old=2, new=3*2=6, value=6, deps [output], in_degree[output]=1
  - process times_thirty: old=30, new=3*30=90, value=90, deps [output], in_degree[output]=0, append
  - process output: old=32, new=6+90=96, value=96
- output.value = 96 ✓

**test_compute_cells_fire_callbacks:**
- input=1, output=[input]+1, cb1
- input.value=3:
  - output value 2->4
  - cb1(output, 2, 4)
- cb1_observer[-1] = 4 ✓

**test_removing_a_callback_multiple_times:**
- input=1, output=[input]+1, cb1, cb2, remove cb1 three times
- input.value=2:
  - output value 2->3
  - cb1 removed, cb2 fires with 3
- cb2_observer[-1] = 3 ✓

Now let me also check the other failing tests to make sure my callback logic works.

**test_callback_cells_only_fire_on_change:**
Let me guess this test:
```python
def test_callback_cells_only_fire_on_change(self):
    input = InputCell(1)
    output = ComputeCell(
        [input],
        lambda inputs: inputs[0] + 1,
    )
    cb1_observer = []
    cb2_observer = []
    callback1 = self.callback_factory(cb1_observer)
    callback2 = self.callback_factory(cb2_observer)
    output.add_callback(callback1)
    output.add_callback(callback2)
    input.value = 3
    # Both should have [4]
    self.assertEqual(cb1_observer, [4])
    self.assertEqual(cb2_observer, [4])
    # Now change to same value - no callbacks
    input.value = 3  # no change
    self.assertEqual(cb1_observer, [4])
    self.assertEqual(cb2_observer, [4])
```

My code: input.value=3 triggers, output 2->4, both callbacks fire. input.value=3 again, no change, no propagation. ✓

**test_callbacks_do_not_report_already_reported_values:**
```python
def test_callbacks_do_not_report_already_reported_values(self):
    input = InputCell(1)
    times_two = ComputeCell([input], lambda inputs: inputs[0] * 2)
    output = ComputeCell([input, times_two], lambda inputs: inputs[0] + inputs[1])
    cb_observer = []
    callback = self.callback_factory(cb_observer)
    output.add_callback(callback)
    times_two.add_callback(...)  # maybe
    input.value = 3
```

Hmm, let me think. This tests that a cell that doesn't change doesn't report.

Actually, let me just make sure the logic handles the "only fire on change" correctly, which it does.

Let me also check **test_callbacks_can_be_added_and_removed** and **test_callbacks_can_fire_from_multiple_cells** and **test_callbacks_should_only_be_called_once_even_if_multiple_dependencies_change**.

**test_callbacks_should_only_be_called_once_even_if_multiple_dependencies_change:**
```python
def test_callbacks_should_only_be_called_once_even_if_multiple_dependencies_change(self):
    input = InputCell(1)
    times_two = ComputeCell([input], lambda inputs: inputs[0] * 2)
    output = ComputeCell([input, times_two], lambda inputs: inputs[0] + inputs[1])
    cb_observer = []
    callback = self.callback_factory(cb_observer)
    output.add_callback(callback)
    input.value = 2
    self.assertEqual(cb_observer, [?])  # should be called once
```

output = input + times_two = input + input*2 = 3*input.
- input=1: output = 1 + 2 = 3
- input.value=2: output = 2 + 4 = 6
- callback fires once with 6.

My code: output computed once, callback fires once. ✓

**test_callbacks_can_fire_from_multiple_cells:**
```python
def test_callbacks_can_fire_from_multiple_cells(self):
    input = InputCell(1)
    times_two = ComputeCell([input], lambda inputs: inputs[0] * 2)
    output = ComputeCell([input, times_two], lambda inputs: inputs[0] + inputs[1])
    cb1_observer = []
    cb2_observer = []
    callback1 = self.callback_factory(cb1_observer)
    callback2 = self.callback_factory(cb2_observer)
    times_two.add_callback(callback1)
    output.add_callback(callback2)
    input.value = 3
    # times_two: 2 -> 6
    # output: 3 -> 12
    self.assertEqual(cb1_observer, [6])
    self.assertEqual(cb2_observer, [12])
```

My code processes in order: input, times_two, output. times_two fires callback1 with 6, output fires callback2 with 12. ✓

**test_callbacks_can_be_added_and_removed:**
```python
def test_callbacks_can_be_added_and_removed(self):
    input = InputCell(1)
    output = ComputeCell([input], lambda inputs: inputs[0] + 1)
    cb1_observer = []
    cb2_observer = []
    callback1 = self.callback_factory(cb1_observer)
    callback2 = self.callback_factory(cb2_observer)
    output.add_callback(callback1)
    input.value = 3
    self.assertEqual(cb1_observer, [4])
    self.assertEqual(cb2_observer, [])
    output.remove_callback(callback1)
    output.add_callback(callback2)
    input.value = 4
    self.assertEqual(cb1_observer, [4])
    self.assertEqual(cb2_observer, [5])
```

My code handles add/remove. ✓

Now let me write the final code.

One thing to be careful: in the propagation, I set `cell.value = new_value` for compute cells. Since ComputeCell.value is a plain attribute, this works.

Let me also double check the import of deque.

Let me write the final file.

Actually, let me reconsider the callback signature. Looking at the test: `self.assertEqual(cb1_observer[-1], 4)` where observer appends new_value. So callback signature is `callback(cell, old_value, new_value)`.

Let me finalize.