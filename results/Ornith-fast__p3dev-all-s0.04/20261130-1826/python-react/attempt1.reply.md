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