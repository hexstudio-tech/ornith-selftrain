Looking at this task, I need to implement a reactive system with:
1. **Input cells** with settable values
2. **Compute cells** whose values are derived from other cells
3. **Propagation** when inputs change (reaching a new stable state)
4. **Callbacks** that fire when a compute cell's value changes between stable states

My design uses a dependency graph where each cell tracks its `outputs` (cells depending on it) and `inputs`. When an input changes, I collect all affected cells in topological order (via DFS following outputs, reversed post-order), snapshot old values, recompute, and fire callbacks only for cells whose value actually changed.

react.py
```python
class InputCell:
    def __init__(self, initial_value):
        self.outputs = []
        self._value = initial_value

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, new_value):
        if self._value == new_value:
            return
        self._value = new_value
        self._propagate()

    def _propagate(self):
        order = []
        visited = set()

        def dfs(cell):
            if cell in visited:
                return
            visited.add(cell)
            for output in cell.outputs:
                dfs(output)
            order.append(cell)

        # DFS from this input following outputs; reverse post-order gives
        # a topological order where dependencies are processed before dependents.
        dfs(self)
        order.reverse()

        # Snapshot the previous stable value of every affected compute cell
        # before recomputing anything.
        old_values = {}
        for cell in order:
            if isinstance(cell, ComputeCell):
                old_values[cell] = cell._value

        # Recompute in topological order and fire callbacks for cells whose
        # value changed from its previous stable value.
        for cell in order:
            if isinstance(cell, ComputeCell):
                new_value = cell._compute()
                if new_value != old_values[cell]:
                    cell._value = new_value
                    old_value = old_values[cell]
                    for callback in list(cell.callbacks.keys()):
                        callback(old_value)


class ComputeCell:
    def __init__(self, inputs, compute_function):
        self.inputs = list(inputs)
        self.compute_function = compute_function
        self.callbacks = {}
        self.outputs = []
        self._value = self._compute()
        for input_cell in self.inputs:
            input_cell.outputs.append(self)

    def _compute(self):
        return self.compute_function(*[input.value for input in self.inputs])

    @property
    def value(self):
        return self._value

    def add_callback(self, callback):
        self.callbacks[callback] = True

    def remove_callback(self, callback):
        self.callbacks.pop(callback, None)
```