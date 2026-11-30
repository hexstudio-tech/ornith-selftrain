The tests use `InputCell(1)` — so `InputCell.__init__` takes just `initial_value`. And `ComputeCell` takes `inputs, compute_function`. Let me look at the test signatures.

From the errors:
- `InputCell(1)` → `InputCell.__init__(self, initial_value)`
- `InputCell(10)`
- `ComputeCell(inputs, compute_function)`
- `add_callback`, `remove_callback`
- `set_value` on input cell

I need to adapt my code to match this simpler API. Let me rewrite.

InputCell:
```python
class InputCell:
    def __init__(self, initial_value):
        self.value = initial_value
```

ComputeCell:
```python
class ComputeCell:
    def __init__(self, inputs, compute_function):
        self.inputs = inputs
        self.compute_function = compute_function
        self.value = self._compute()
        self.callbacks = []

    def _compute(self):
        return self.compute_function([i.value for i in self.inputs])

    def add_callback(self, callback):
        self.callbacks.append(callback)

    def remove_callback(self, callback):
        if callback in self.callbacks:
            self.callbacks.remove(callback)
```

ReactiveSystem similar to before.

Let me finalize.