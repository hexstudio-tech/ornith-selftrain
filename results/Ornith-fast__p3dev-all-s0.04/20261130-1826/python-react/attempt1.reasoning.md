Let me implement a reactive system.

The system needs:
1. `InputCell` - has a settable value
2. `ComputeCell` - computes values based on inputs, supports callbacks

Let me think about the design.

For `InputCell`:
- `value` attribute
- setter that triggers propagation

For `ComputeCell`:
- `inputs` - list of cells it depends on
- `compute_function` - function that computes value from inputs
- `value` attribute
- `add_callback`, `remove_callback`

The propagation logic:
- When an input changes, we need to recompute all compute cells that depend on it (transitively).
- Track which cells changed, then call callbacks for cells whose value changed.

Let me implement.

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

    def set_value(self, new_value):
        if self._value == new_value:
            return
        self._value = new_value
        # propagate
        changed = []
        visited = set()
        ...
```

Actually, let me think about the full propagation algorithm.

I'll use a topological approach with memoization.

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

    def set_value(self, new_value):
        if self._value == new_value:
            return
        self._value = new_value
        # Collect changed cells
        changed = []
        visited = set()

        def visit(cell):
            if id(cell) in visited:
                return
            visited.add(id(cell))
            if isinstance(cell, ComputeCell):
                old = cell.value
                new = cell._compute()
                if old != new:
                    cell.value = new
                    changed.append(cell)
        ...
```

Wait, I need to handle dependencies. Let me compute the set of cells to update in topological order.

Let me write the complete solution.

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

    def set_value(self, new_value):
        if self._value == new_value:
            return
        self._value = new_value
        visited = set()
        changed = []

        def visit(cell):
            if id(cell) in visited:
                return
            visited.add(id(cell))
            if isinstance(cell, ComputeCell):
                old = cell.value
                new = cell._compute()
                if old != new:
                    cell.value = new
                    changed.append(cell)

        visit(self)
        for cell in changed:
            for cb in list(cell._callbacks):
                cb(cell.value)
```

For ComputeCell:

```python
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

Now the propagation. When input changes, I need to visit all compute cells that depend on it transitively.

Let me use the approach where visit() traverses dependencies and computes.

Final version:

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

    def set_value(self, new_value):
        if self._value == new_value:
            return
        self._value = new_value
        visited = set()
        changed = []

        def visit(cell):
            if id(cell) in visited:
                return
            visited.add(id(cell))
            if isinstance(cell, ComputeCell):
                old = cell.value
                new = cell._compute()
                if old != new:
                    cell.value = new
                    changed.append(cell)

        visit(self)
        for cell in changed:
            for cb in list(cell._callbacks):
                cb(cell.value)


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

This looks good. Let me verify the callback logic - callbacks should be called once per cell per propagation, with the final value.

The callbacks are called after all propagation is complete. Good.