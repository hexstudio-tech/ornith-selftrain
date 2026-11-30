react.py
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
        _propagate(self)

    def set_value(self, new_value):
        if self._value == new_value:
            return
        self._value = new_value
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


def _propagate(input_cell):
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