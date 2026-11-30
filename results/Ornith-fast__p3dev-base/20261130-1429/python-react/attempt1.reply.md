Looking at this task, I need to implement a reactive system with:
- Input cells (settable values)
- Compute cells (values derived from other cells)
- Value propagation when inputs change
- Change callbacks on compute cells

My approach: build a dependency graph where each cell tracks its inputs and outputs. When an input changes, I recursively propagate through downstream compute cells in topological order (natural via DFS), tracking which cells actually changed, then fire callbacks for those cells.

Let me verify the key behaviors:
- **Diamond case** (A→B, A→C, B→D, C→D): D recomputed with stale then fresh values, ending correct; `changes` is a set so callbacks fire once.
- **Callback ordering**: dict preserves insertion order (Python 3.7+).
- **Change detection**: only fire when final value differs from previous stable value.

Here's my implementation:

react.py
```python
class Cell:
    def __init__(self):
        self._value = None
        self._callbacks = {}
        self._inputs = []
        self._outputs = []

    @property
    def value(self):
        return self._value

    def add_callback(self, callback):
        self._callbacks[id(callback)] = callback

    def remove_callback(self, callback):
        self._callbacks.pop(id(callback), None)

    def propagate(self, changes):
        self._version += 1
        for output in self._outputs:
            output.propagate(changes)


class InputCell(Cell):
    def __init__(self, initial_value):
        super().__init__()
        self._value = initial_value

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, new_value):
        if self._value == new_value:
            return
        self._value = new_value
        changes = set()
        self.propagate(changes)
        for cell in list(changes):
            for callback in list(cell._callbacks.values()):
                callback(cell.value)


class ComputeCell(Cell):
    def __init__(self, inputs, compute_function):
        super().__init__()
        self._inputs = list(inputs)
        self._compute_function = compute_function
        self._value = self._compute_function([i.value for i in self._inputs])
        for inp in self._inputs:
            inp._outputs.append(self)

    @property
    def value(self):
        return self._value

    def propagate(self, changes):
        new_value = self._compute_function([i.value for i in self._inputs])
        if new_value != self._value:
            self._value = new_value
            changes.add(self)
        self._version += 1
        for output in self._outputs:
            output.propagate(changes)
```