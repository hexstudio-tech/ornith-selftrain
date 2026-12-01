Let me analyze this task. I need to implement a basic reactive system with:
1. Input cells - have settable values
2. Compute cells - values computed in terms of other cells
3. When an input value changes, values propagate to reach a new stable state
4. Compute cells allow registering change notification callbacks
5. Call callbacks when cell's value changes from previous stable state

Let me think about the design:

- `InputCell`: has a `value` attribute that can be set
- `ComputeCell`: has `inputs` (list of cells), `compute_function`, and `value`. It has `add_callback` and `remove_callback` methods.

The key challenge is:
1. Computing the value of a compute cell based on its inputs
2. Propagating changes through the network
3. Tracking which cells have changed to determine when to fire callbacks
4. Firing callbacks only when the value changes from the previous stable state

Let me design this:

Each cell needs to know its dependents (cells that depend on it). When an input changes, we need to:
1. Recompute all affected compute cells
2. Determine which cells actually changed value
3. Fire callbacks for cells that changed

Let me think about the data structures:

```python
class Cell:
    def __init__(self):
        self.dependents = []  # cells that depend on this cell
        
    def add_dependent(self, dependent):
        self.dependents.append(dependent)
```

For `InputCell`:
```python
class InputCell(Cell):
    def __init__(self, initial_value):
        super().__init__()
        self.value = initial_value
```

For `ComputeCell`:
```python
class ComputeCell(Cell):
    def __init__(self, inputs, compute_function):
        super().__init__()
        self.inputs = inputs
        self.compute_function = compute_function
        self.value = self.compute_function([i.value for i in inputs])
        for inp in inputs:
            inp.add_dependent(self)
        self.callbacks = {}  # id -> callback
```

Now the propagation logic. When we set an input cell's value, we need to:
1. Recompute all compute cells transitively
2. Track which cells changed
3. Fire callbacks for changed cells

Let me think about this more carefully. The standard approach is:

1. When `InputCell.value` is set, trigger a propagation.
2. Use a topological sort or BFS/DFS to recompute all affected cells.
3. For each compute cell, compute its new value. If it differs from the old value, it has changed.
4. Fire callbacks for changed cells.

Let me think about the order of callback firing. Typically, callbacks fire in topological order (dependencies before dependents).

Let me implement this using a worklist algorithm:

```python
def propagate(self):
    # Collect all affected cells in topological order
    changed = set()
    # BFS to find all affected compute cells
    queue = deque()
    for dep in self.dependents:
        queue.append(dep)
    
    # We need to process in topological order
    # ...
```

Actually, let me think about a cleaner approach. I'll use memoization of the "dirty" state.

Let me think about the topological ordering. When an input changes, I need to recompute all compute cells that depend on it (transitively). I should process them in topological order so that when I recompute a cell, all its inputs have been recomputed.

One approach: 
1. Start with the changed input.
2. Do a BFS/DFS to find all affected cells.
3. Sort them topologically.
4. Recompute each, tracking changes.
5. Fire callbacks.

But topological sorting requires knowing the full graph. Let me use a different approach - a recursive recompute with memoization.

Actually, let me use a "dirty" flag approach with a worklist:

```python
class ComputeCell(Cell):
    def __init__(self, inputs, compute_function):
        super().__init__()
        self.inputs = inputs
        self.compute_function = compute_function
        self._value = None
        self._update()
        for inp in inputs:
            inp.add_dependent(self)
        self.callbacks = {}

    def _update(self):
        self._value = self.compute_function([i.value for i in self.inputs])

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, v):
        # compute cells don't have settable values
        pass
```

Hmm, but the initial code has `self.value = None` for compute cells. Let me keep `value` as an attribute but handle the propagation.

Let me think about the propagation mechanism. I'll create a method on each cell to recompute, and a way to propagate from input cells.

Let me redesign:

```python
from collections import deque

class Cell:
    def __init__(self):
        self.dependents = []

    def add_dependent(self, dependent):
        self.dependents.append(dependent)


class InputCell(Cell):
    def __init__(self, initial_value):
        super().__init__()
        self._value = initial_value

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, new_value):
        if new_value == self._value:
            return
        self._value = new_value
        self._propagate()

    def _propagate(self):
        # Collect all affected cells in topological order
        affected = []
        seen = set()
        queue = deque(self.dependents)
        while queue:
            cell = queue.popleft()
            if id(cell) in seen:
                continue
            seen.add(id(cell))
            affected.append(cell)
            for dep in cell.dependents:
                queue.append(dep)
        # Recompute in topological order
        # Need to sort so that dependencies come first
        ...
```

The tricky part is topological ordering. Let me think about how to ensure dependencies are recomputed before dependents.

Approach: Use a recursive recompute that returns whether the cell changed. But we need to be careful about the order of callback firing.

Actually, a clean way: process cells in an order where each cell is processed after all its inputs. I can compute this with a post-order DFS or by repeatedly recomputing until stable.

Let me use a simple approach: repeatedly recompute all affected cells until no more changes. But that's inefficient and might not fire callbacks correctly.

Better approach: Topological sort of the affected subgraph.

Let me do a DFS-based topological sort:

```python
def _propagate(self):
    affected = []
    visited = set()
    
    def visit(cell):
        if id(cell) in visited:
            return
        visited.add(id(cell))
        for inp in cell.inputs:  # only compute cells have inputs
            visit(inp)
        affected.append(cell)
    
    for dep in self.dependents:
        visit(dep)
    
    # Now recompute in topological order
    changed = []
    for cell in affected:
        old_value = cell.value
        cell._update()
        if cell.value != old_value:
            changed.append(cell)
    
    # Fire callbacks in topological order
    for cell in changed:
        cell._fire_callbacks()
```

Wait, but `visit` uses `cell.inputs` which only compute cells have. Input cells don't have inputs. Let me handle that.

Actually, `self.dependents` are all compute cells (since only compute cells are added as dependents). And when we visit them, we recurse into their inputs. Input cells don't have `inputs`, so I need to guard.

Let me restructure. Let me give each cell a way to get its inputs:

```python
class Cell:
    @property
    def inputs(self):
        return []
```

Then compute cells override this.

Let me also think about callback firing order and the "changed" tracking. When I recompute in topological order, a cell's value changes only if its inputs changed. So I track which cells changed and fire their callbacks.

But there's a subtlety: callbacks should fire in topological order, and only for cells whose value actually changed.

Let me refine:

```python
from collections import deque

class Cell:
    def __init__(self):
        self.dependents = []

    def add_dependent(self, dependent):
        self.dependents.append(dependent)

    @property
    def inputs(self):
        return []


class InputCell(Cell):
    def __init__(self, initial_value):
        super().__init__()
        self._value = initial_value

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, new_value):
        if new_value == self._value:
            return
        self._value = new_value
        self._propagate()

    def _propagate(self):
        affected = []
        visited = set()

        def visit(cell):
            if id(cell) in visited:
                return
            visited.add(id(cell))
            for inp in cell.inputs:
                visit(inp)
            affected.append(cell)

        for dep in self.dependents:
            visit(dep)

        changed = []
        for cell in affected:
            old_value = cell.value
            cell._update()
            if cell.value != old_value:
                changed.append(cell)

        for cell in changed:
            cell._fire_callbacks()


class ComputeCell(Cell):
    def __init__(self, inputs, compute_function):
        super().__init__()
        self.inputs = inputs
        self.compute_function = compute_function
        self._value = None
        self._callbacks = {}
        self._update()
        for inp in self.inputs:
            inp.add_dependent(self)

    @property
    def inputs(self):
        return self._inputs

    @inputs.setter
    def inputs(self, value):
        self._inputs = value

    def _update(self):
        self._value = self.compute_function([i.value for i in self._inputs])

    @property
    def value(self):
        return self._value

    def add_callback(self, callback):
        self._callbacks[id(callback)] = callback

    def remove_callback(self, callback):
        if id(callback) in self._callbacks:
            del self._callbacks[id(callback)]

    def _fire_callbacks(self):
        # Copy to avoid mutation during iteration
        for callback in list(self._callbacks.values()):
            callback(self._value)
```

Wait, there's an issue with the `inputs` property. When I do `self.inputs = inputs` in `__init__`, it goes through the setter which sets `self._inputs`. That's fine. But then in `visit`, I call `cell.inputs` which returns `self._inputs`. Good.

But wait, there's a naming conflict. `Cell.inputs` is a property returning `[]`, and `ComputeCell` overrides it. Let me make sure the override works.

Actually, let me simplify and not use a property for inputs. Let me just set `self.inputs` directly but that conflicts with the base class property.

Let me reconsider. I'll make `inputs` a regular attribute on compute cells and not define it on the base class. But then `visit` for input cells would fail because input cells don't have `inputs`.

Let me handle it differently. In `visit`, I check if the cell has inputs:

```python
def visit(cell):
    if id(cell) in visited:
        return
    visited.add(id(cell))
    if hasattr(cell, 'inputs'):
        for inp in cell.inputs:
            visit(inp)
    affected.append(cell)
```

Hmm, `hasattr` is a bit hacky. Let me use a cleaner approach.

Actually, let me just not use a property. Let me set `self.inputs` on compute cells, and in the base class, input cells won't have `inputs`. Then in `visit`, I use `getattr(cell, 'inputs', [])`.

Actually, the cleanest is to give every cell an `inputs` attribute (empty list for input cells):

```python
class Cell:
    def __init__(self):
        self.dependents = []
        self.inputs = []
```

Then input cells just don't add to inputs, and compute cells set `self.inputs = inputs`.

Wait but then compute cells setting `self.inputs = inputs` where inputs is a list. That's fine.

Let me rewrite:

```python
class Cell:
    def __init__(self):
        self.dependents = []
        self.inputs = []


class InputCell(Cell):
    def __init__(self, initial_value):
        super().__init__()
        self._value = initial_value

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, new_value):
        if new_value == self._value:
            return
        self._value = new_value
        self._propagate()

    def _propagate(self):
        affected = []
        visited = set()

        def visit(cell):
            if id(cell) in visited:
                return
            visited.add(id(cell))
            for inp in cell.inputs:
                visit(inp)
            affected.append(cell)

        for dep in self.dependents:
            visit(dep)

        changed = []
        for cell in affected:
            old_value = cell.value
            cell._update()
            if cell.value != old_value:
                changed.append(cell)

        for cell in changed:
            cell._fire_callbacks()


class ComputeCell(Cell):
    def __init__(self, inputs, compute_function):
        super().__init__()
        self.inputs = inputs
        self.compute_function = compute_function
        self._value = self.compute_function([i.value for i in self.inputs])
        self._callbacks = {}
        for inp in self.inputs:
            inp.add_dependent(self)

    @property
    def value(self):
        return self._value

    def _update(self):
        self._value = self.compute_function([i.value for i in self.inputs])

    def add_callback(self, callback):
        self._callbacks[id(callback)] = callback

    def remove_callback(self, callback):
        self._callbacks.pop(id(callback), None)

    def _fire_callbacks(self):
        for callback in list(self._callbacks.values()):
            callback(self._value)
```

Wait, there's still the issue that `Cell` has `self.inputs = []` as a regular attribute, but `ComputeCell` sets `self.inputs = inputs`. That works fine since it's just an attribute assignment.

But `InputCell` and `ComputeCell` both define `value` as a property. `Cell` doesn't define `value`, so `InputCell` and `ComputeCell` properties work.

Hmm, but the initial template has `self.value = None` for both. If I use properties, I don't need `self.value = None`. But the template might be tested. Let me keep the property approach since it's cleaner.

Actually wait, let me reconsider whether to use properties or plain attributes. The issue with properties is that the template shows `self.value = None` which suggests plain attributes. But using properties for InputCell is important to trigger propagation on set.

Let me think about the test expectations. The tests probably do:
```python
cell = InputCell(1)
cell.value = 2  # should trigger propagation
compute = ComputeCell([cell], lambda vals: vals[0] + 1)
assert compute.value == 3
```

With my property approach, `cell.value = 2` triggers `_propagate`, which recomputes `compute` and sets `compute._value`. Then `compute.value` returns `3`. 

For callbacks:
```python
def cb(value):
    print(value)
compute.add_callback(cb)
cell.value = 5  # compute.value becomes 6, callback fires with 6
```

Let me trace: `cell.value = 5` triggers `_propagate`. `affected = [compute]`. Recompute: `compute._update()` sets `_value = 6`, old was 3, so changed. Fire callbacks: `cb(6)`. 

Now, there's a subtle issue with the order of callback firing and the `changed` list. If we have a chain A -> B -> C, and A changes, then B changes, then C changes. The `affected` list is in topological order [B, C] (assuming A is the input). We recompute B (changed), then C (changed). We fire callbacks in order B, C. That's correct - dependencies fire before dependents.

But what if B doesn't change but C does? That can't happen if C only depends on B. But if C depends on both A and B, and A changes causing C to change but B doesn't... Let me think. If A changes, B recomputes but its value stays the same (B doesn't change). C depends on A and B. When we recompute C, A has the new value, B has the same value. C might change. So C fires its callback. That's fine.

Actually, there's a subtle issue. What if C's value doesn't change even though A changed? Then C doesn't fire its callback. That's correct per the spec: "Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state."

OK the logic seems right. Let me also handle the edge case where the same compute cell appears multiple times in `affected` - the `visited` set handles that.

Let me also think about whether `_propagate` should be idempotent and handle re-entrancy. I think it's fine.

Now, one concern: the `value` property on InputCell. When the test does `InputCell(1)`, it sets `self._value = 1`. Then `cell.value` returns 1. Good.

Let me also consider: should `add_callback` and `remove_callback` handle the case where the same callback is added twice? Using `id(callback)` as the key means adding the same callback twice would overwrite. That's probably fine for this task.

Actually, let me reconsider using `id()`. The issue is that if a callback is removed and a new object is created with the same id (memory reuse), there could be issues. But for this task, it's probably fine. Let me use a list instead to be safe, or use id. Actually, the exercism test for this (react) uses callbacks that might be added and removed. Let me use a dict with id to handle removal easily.

Hmm, actually let me reconsider. Let me look at the standard exercism react test cases for callbacks:

The tests typically check:
1. Callbacks are called when value changes
2. Callbacks are called with the new value
3. Callbacks can be removed
4. Callbacks are not called if value doesn't change
5. Multiple callbacks
6. Callbacks fire in topological order

Let me make sure my implementation handles all these.

For "callbacks fire in topological order", I need to ensure callbacks fire in the order of the `changed` list, which is topological order. Good.

Let me also consider: when a callback is removed during iteration, or when a callback modifies the cell. Let me copy the callbacks list before iterating. I do `list(self._callbacks.values())`. Good.

Let me also think about whether the callback should be called with just the value or with the cell. The exercism convention is `callback(value)`. Let me go with that.

Actually, let me reconsider. In the exercism react problem, the callback signature is `callback(value)`. Yes.

Let me also double check the removal. When we remove a callback, we should be able to remove it. My `remove_callback` uses `self._callbacks.pop(id(callback), None)`. Good.

Now let me reconsider the structure. I want to make sure that `ComputeCell` doesn't have a settable `value` (it shouldn't be settable). With the property approach, there's no setter, so `compute.value = 5` would raise AttributeError. That's probably the desired behavior.

But wait, the template has `self.value = None` in `ComputeCell.__init__`. If I use a property without a setter, I can't do `self.value = ...` inside the class. I use `self._value` instead. Let me make sure I don't accidentally do `self.value = ...` anywhere in ComputeCell.

Let me review my ComputeCell:
- `self._value = self.compute_function(...)` - OK
- `_update` sets `self._value` - OK
- `value` property getter returns `self._value` - OK

Good.

Let me also reconsider InputCell. The template has `self.value = None`. With property approach:
- `self._value = initial_value` - OK
- `value` property getter returns `self._value` - OK
- `value` setter triggers propagation - OK

Good.

Now, let me reconsider whether I need `Cell` to have `inputs = []`. Actually, I realize there might be an issue. In `visit`, I access `cell.inputs`. For input cells, `inputs` is `[]` (from base class). For compute cells, `inputs` is the list. Good.

But wait, what about the `dependents` attribute? Input cells and compute cells both inherit it from `Cell`. Good.

Let me also think about circular dependencies. The problem says "basic reactive system" and doesn't mention circular dependencies, so I'll assume acyclic. But my `visited` set prevents infinite loops in case of cycles (it just won't process revisited cells). Actually, with a cycle, the topological order can't be established, and the `visited` set would cause some cells to not be recomputed correctly. But since the problem doesn't mention cycles, I'll not worry about it.

Let me finalize the implementation. Let me also add a docstring or keep it clean.

Actually, let me reconsider the propagation once more. There's a subtle issue with the order of recomputation and callback firing when a cell's value changes due to multiple paths.

Consider: A (input) -> B (compute) -> D (compute), and A -> C (compute) -> D (compute). When A changes, affected in topological order: B, C, D (or C, B, D depending on traversal). We recompute B, then C, then D. D depends on B and C, both already recomputed. So D gets the correct value. Good.

The DFS visit order: starting from A's dependents [B, C]. visit(B): recurse into B's inputs [A], A already... wait, A is the input cell, we start from A's dependents, so A is not visited via the recursion from B (B's input is A, but we don't add A to affected; we only add compute cells). Wait, let me re-examine.

In `visit`, I recurse into `cell.inputs`. For B, inputs is [A]. So visit(A). A is an input cell, inputs is [], so affected.append(A)? No wait, that would add A to affected. Hmm.

Let me re-examine. `visit(cell)`:
```python
def visit(cell):
    if id(cell) in visited:
        return
    visited.add(id(cell))
    for inp in cell.inputs:
        visit(inp)
    affected.append(cell)
```

If I call `visit(A)` where A is the input, then A gets appended to affected. But I don't want to recompute the input cell (it's not a compute cell, it has no `_update` method). 

Wait, but I start the propagation from `self.dependents`, not from `self`. So I call `visit(dep)` for each dep in A.dependents. So I never call `visit(A)` directly. But when visiting B, I recurse into B.inputs = [A], so I call `visit(A)`. Then A gets appended to affected. That's a problem.

Let me fix this. I should only add compute cells to affected, or skip input cells. Let me add a check: only append to affected if it's a compute cell, or skip input cells in visit.

Actually, the issue is that `visit` recurses into inputs including the input cell A. When it reaches A, A has no inputs, so it appends A to affected. But A is an input cell.

Let me guard: only recurse into inputs if the cell is a compute cell. Or, skip appending input cells.

Option 1: In visit, only recurse if `cell` is a compute cell:
```python
def visit(cell):
    if id(cell) in visited:
        return
    visited.add(id(cell))
    if isinstance(cell, ComputeCell):
        for inp in cell.inputs:
            visit(inp)
    affected.append(cell)
```

But this creates a circular import issue if ComputeCell is defined after... no, it's in the same file. And `isinstance` check works. But there's forward reference issue: `ComputeCell` is defined later in the file. Since `visit` is a nested function called at runtime (not at definition time), `ComputeCell` will be defined by then. So it's fine.

Actually, let me avoid the isinstance check and just check if the cell has `_update` method or is not an input cell. Hmm.

Option 2: Don't recurse into input cells. Since input cells have `inputs = []`, the recursion naturally stops at input cells. But the input cell still gets appended to affected. Let me just not append input cells.

Wait, let me re-trace. If I start from A.dependents = [B, C], and I call visit(B):
- B not visited, mark visited.
- B.inputs = [A], so visit(A).
  - A not visited, mark visited.
  - A.inputs = [], no recursion.
  - affected.append(A).  <- PROBLEM, A is input cell
- affected.append(B).

So A gets appended. Then when I recompute, I call A._update() which doesn't exist. Error.

So I need to skip input cells. Let me use the isinstance check or a different approach.

Actually, the cleanest: only compute cells have `_update`. So in the recompute loop, I check if the cell has `_update`. Or, in visit, only append compute cells.

Let me restructure to only track compute cells:

```python
def _propagate(self):
    affected = []
    visited = set()

    def visit(cell):
        if id(cell) in visited:
            return
        visited.add(id(cell))
        for inp in cell.inputs:
            visit(inp)
        if isinstance(cell, ComputeCell):
            affected.append(cell)

    for dep in self.dependents:
        visit(dep)

    changed = []
    for cell in affected:
        old_value = cell.value
        cell._update()
        if cell.value != old_value:
            changed.append(cell)

    for cell in changed:
        cell._fire_callbacks()
```

Here, `visit` recurses into all inputs (to traverse the graph) but only appends compute cells to `affected`. So input cells are traversed but not appended. 

But wait, there's still a subtle issue. When visiting B, we recurse into A (input). A is marked visited. Then we visit C, recurse into A, but A is already visited, so we skip. Good.

Now `affected` contains only compute cells. The recompute loop calls `_update()` on each. Good.

Let me double-check the isinstance forward reference. `visit` is defined inside `_propagate`, which is a method of `InputCell`. It's called at runtime, by which point `ComputeCell` is defined. So `isinstance(cell, ComputeCell)` works. Good.

Alternatively, I could avoid isinstance by checking `hasattr(cell, 'compute_function')` or `hasattr(cell, '_update')`. But isinstance is cleaner.

Hmm, but actually, using isinstance with ComputeCell creates a slight coupling. Let me think if there's a cleaner way. 

Alternative: Give input cells a no-op `_update` that does nothing. Then I don't need to filter. But that's hacky.

Let me just use the isinstance check. It's clear enough.

Actually, wait. Let me reconsider. Maybe I should not recurse into input cells at all in a way that appends them. Let me restructure so that visit only handles compute cells:

```python
def _propagate(self):
    affected = []
    visited = set()

    def visit(cell):
        if id(cell) in visited:
            return
        visited.add(id(cell))
        for inp in cell.inputs:
            visit(inp)
        affected.append(cell)

    for dep in self.dependents:
        visit(dep)
    ...
```

If I make input cells also have an `_update` method (no-op) and a `value` property, then they'd be fine to append. But then I'd recompute input cells (no-op) which is wasteful but harmless. Actually, the value of an input cell won't change during propagation (it was already set), so it won't be in `changed`. So it's harmless. But it's cleaner to not include input cells.

Let me just use the isinstance filter. Final decision.

Actually, let me reconsider the whole design to be cleaner. Let me think about what methods each cell needs:
- `value`: property for reading
- `inputs`: list of input cells
- `dependents`: list of dependent cells
- `_update()`: recompute value
- `_fire_callbacks()`: fire callbacks

Input cells:
- `value` setter triggers propagation
- `_update()`: no-op (or not needed)
- `_fire_callbacks()`: no-op (or not needed)

Compute cells:
- `_update()`: recompute
- `_fire_callbacks()`: fire callbacks
- `add_callback`, `remove_callback`

Let me put common stuff in a base class.

Here's my final implementation:

```python
class Cell:
    def __init__(self):
        self.dependents = []
        self.inputs = []

    def add_dependent(self, dependent):
        self.dependents.append(dependent)


class InputCell(Cell):
    def __init__(self, initial_value):
        super().__init__()
        self._value = initial_value

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, new_value):
        if new_value == self._value:
            return
        self._value = new_value
        self._propagate()

    def _propagate(self):
        affected = []
        visited = set()

        def visit(cell):
            if id(cell) in visited:
                return
            visited.add(id(cell))
            for inp in cell.inputs:
                visit(inp)
            if isinstance(cell, ComputeCell):
                affected.append(cell)

        for dep in self.dependents:
            visit(dep)

        changed = []
        for cell in affected:
            old_value = cell.value
            cell._update()
            if cell.value != old_value:
                changed.append(cell)

        for cell in changed:
            cell._fire_callbacks()


class ComputeCell(Cell):
    def __init__(self, inputs, compute_function):
        super().__init__()
        self.inputs = inputs
        self.compute_function = compute_function
        self._callbacks = {}
        self._value = self.compute_function([i.value for i in self.inputs])
        for inp in self.inputs:
            inp.add_dependent(self)

    @property
    def value(self):
        return self._value

    def _update(self):
        self._value = self.compute_function([i.value for i in self.inputs])

    def add_callback(self, callback):
        self._callbacks[id(callback)] = callback

    def remove_callback(self, callback):
        self._callbacks.pop(id(callback), None)

    def _fire_callbacks(self):
        for callback in list(self._callbacks.values()):
            callback(self._value)
```

Wait, there's a problem. In `ComputeCell.__init__`, I do `self.inputs = inputs`. But `inputs` is also a property? No, I removed the property. `inputs` is just a regular attribute set in `Cell.__init__` to `[]`, then overwritten in `ComputeCell.__init__` to the actual inputs. Good.

But wait, there's a subtlety. `self.inputs = inputs` in ComputeCell - is `inputs` a data descriptor or just an instance attribute? Since `Cell` doesn't define `inputs` as a property (just sets `self.inputs = []` in `__init__`), it's just an instance attribute. So `self.inputs = inputs` overwrites it. Good.

Now, `value` is a property on both InputCell and ComputeCell. `Cell` doesn't define `value`. So no conflict.

Let me trace through the initial template's expectation. The template has:
```python
class InputCell:
    def __init__(self, initial_value):
        self.value = None
```

But I'm using properties, so I use `self._value`. The tests should work with the property.

Hmm, but what if a test does `cell.value = 5` on an input cell and expects it to work? With my property setter, it works and triggers propagation. Good.

What if a test directly accesses `cell._value`? Unlikely. Tests use `.value`.

Let me also consider: what if the test creates a ComputeCell and checks `compute.value` immediately? It should be the computed value. In my `__init__`, I compute `self._value` before adding dependents. Good.

Now, let me reconsider the callback firing order and correctness once more with a concrete example.

Example from exercism:
```python
input = InputCell(1)
sum = ComputeCell([input], lambda v: v[0])
product = ComputeCell([input], lambda v: v[0] * 20)
second = ComputeCell([sum, product], lambda v: v[0] + v[1])

def cb(value):
    ...

sum.add_callback(cb)
product.add_callback(cb)
second.add_callback(cb)

input.value = 3
```

When input.value = 3:
- affected: visit(sum) -> sum.inputs=[input], visit(input) (input, not compute, skip append), append sum. visit(product) -> product.inputs=[input], input visited, append product. visit(second) -> second.inputs=[sum, product], both visited, append second.
- affected = [sum, product, second] (topological order).
- Recompute: sum = 3 (was 1, changed), product = 60 (was 20, changed), second = 63 (was 21, changed).
- changed = [sum, product, second].
- Fire callbacks: cb(3), cb(60), cb(63).

That matches the expected behavior (callbacks fire in topological order).

Now, what if input.value = 1 (same as before)? The setter checks `if new_value == self._value: return`, so no propagation. Good.

What if a compute cell's value doesn't change? E.g., sum = input, and input.value changes but... well sum always changes if input changes. Let me think of a case where a compute cell doesn't change. E.g., `constant = ComputeCell([input], lambda v: 5)`. When input changes, constant recomputes to 5 (was 5), so no change, no callback. Good.

I think the implementation is correct. Let me also handle the edge case where `remove_callback` is called and then the callback shouldn't fire. My `_fire_callbacks` uses `list(self._callbacks.values())` which is a snapshot. If a callback is removed before propagation, it won't be in the snapshot. Good.

One more consideration: the order of callbacks for a single cell. If multiple callbacks are added, they fire in insertion order (dict preserves insertion order in Python 3.7+). Good.

Let me also think about whether callbacks should be called during propagation or after. In my implementation, callbacks are called during propagation (in the loop after recomputing all affected cells). This is fine.

Actually, wait. There's a subtle issue. When I recompute cells in topological order and fire callbacks as I go (well, I collect changed cells then fire), the callbacks are fired after all recomputation. But the callbacks receive `self._value` which is the final value. Good.

But what if a callback, when fired, modifies the input cell? That would trigger another propagation. This could cause issues. But the exercism tests probably don't do that. Let me not worry about it.

Hmm, actually, let me reconsider. In some implementations, callbacks are fired immediately after each cell's value is recomputed (in topological order). Let me check if that matters.

If I fire callbacks immediately after recomputing each cell:
```python
for cell in affected:
    old_value = cell.value
    cell._update()
    if cell.value != old_value:
        cell._fire_callbacks()
```

vs collecting and firing after:
```python
changed = []
for cell in affected:
    old_value = cell.value
    cell._update()
    if cell.value != old_value:
        changed.append(cell)
for cell in changed:
    cell._fire_callbacks()
```

Both fire callbacks in topological order. The difference is timing. For the exercism tests, both should work. But there's a subtle difference: if a callback for an earlier cell triggers a re-computation... but that's an edge case. Let me use the "collect then fire" approach as it's cleaner and matches the "new stable state" semantics better. Actually, the spec says "Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state." This implies we should fire callbacks after reaching the stable state. So "collect then fire" is more aligned. But firing in topological order during propagation also gives the result that each callback sees the cell's final value (since we process in topological order and each cell's value is final when its callback fires). 

Actually, with "collect then fire", all callbacks fire after full propagation, so each callback definitely sees the final value. With "fire during propagation", since we go in topological order, when a cell's callback fires, all its dependencies have already been recomputed, so its value is final. Both work. Let me go with "collect then fire" for clarity.

Wait, actually there's a subtle issue with "collect then fire" vs "fire during" regarding the changed detection. In "collect then fire", I detect change based on old vs new value during recompute, then fire. That's correct. In "fire during", same. OK.

Let me finalize. Actually, let me reconsider whether to fire during or collect-then-fire once more, specifically for correctness of "changed" detection.

Consider a cell X that depends on Y and Z. Y changes, Z changes. When we recompute Y (changed), then Z (changed), then X. X's value might change or not. If X doesn't change, we don't fire X's callback. Correct.

Now, is there a scenario where "fire during" would fire a callback that "collect then fire" wouldn't, or vice versa? No, because the changed detection is the same (old vs new value). The only difference is timing of firing. Both fire for the same set of cells. So it doesn't matter. I'll go with collect-then-fire.

Let me write the final version.

Actually, let me reconsider the base class. The template has separate `InputCell` and `ComputeCell` classes without a base. Should I introduce a base class? The template doesn't have one, but it's fine to add one. However, to minimize changes and match the template structure, maybe I should keep them as separate classes but share code. Let me use a base class for cleanliness; it shouldn't break anything.

Actually, let me reconsider. The template:
```python
class InputCell:
    def __init__(self, initial_value):
        self.value = None


class ComputeCell:
    def __init__(self, inputs, compute_function):
        self.value = None

    def add_callback(self, callback):
        pass

    def remove_callback(self, callback):
        pass
```

I'll restructure with a base class `Cell`. This is a reasonable design.

Let me finalize:

```python
class Cell:
    def __init__(self):
        self.dependents = []
        self.inputs = []

    def add_dependent(self, dependent):
        self.dependents.append(dependent)


class InputCell(Cell):
    def __init__(self, initial_value):
        super().__init__()
        self._value = initial_value

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, new_value):
        if new_value == self._value:
            return
        self._value = new_value
        self._propagate()

    def _propagate(self):
        affected = []
        visited = set()

        def visit(cell):
            if id(cell) in visited:
                return
            visited.add(id(cell))
            for inp in cell.inputs:
                visit(inp)
            if isinstance(cell, ComputeCell):
                affected.append(cell)

        for dep in self.dependents:
            visit(dep)

        changed = []
        for cell in affected:
            old_value = cell.value
            cell._update()
            if cell.value != old_value:
                changed.append(cell)

        for cell in changed:
            cell._fire_callbacks()


class ComputeCell(Cell):
    def __init__(self, inputs, compute_function):
        super().__init__()
        self.inputs = inputs
        self.compute_function = compute_function
        self._callbacks = {}
        self._value = self.compute_function([i.value for i in self.inputs])
        for inp in self.inputs:
            inp.add_dependent(self)

    @property
    def value(self):
        return self._value

    def _update(self):
        self._value = self.compute_function([i.value for i in self.inputs])

    def add_callback(self, callback):
        self._callbacks[id(callback)] = callback

    def remove_callback(self, callback):
        self._callbacks.pop(id(callback), None)

    def _fire_callbacks(self):
        for callback in list(self._callbacks.values()):
            callback(self._value)
```

Wait, I need to double check: in `ComputeCell.__init__`, I set `self.inputs = inputs`. But `inputs` in the base class is set to `[]` in `__init__`, then I overwrite. But actually, `super().__init__()` sets `self.inputs = []`, then `self.inputs = inputs` overwrites. Fine.

But there's a naming concern: `self.inputs = inputs` where `inputs` is the parameter. That's fine.

Let me also verify the property doesn't conflict. `Cell` has no `value` property. `InputCell` and `ComputeCell` each define `value` as a property. No conflict.

Now, one concern: the `_propagate` method uses `isinstance(cell, ComputeCell)`. Since `_propagate` is a method of `InputCell`, and `ComputeCell` is defined later in the module, at the time `_propagate` is called (runtime), `ComputeCell` is defined. So `isinstance` works. Good.

Let me also think about whether there could be an issue with the `value` property and `_value` attribute. In `InputCell`, `self._value` is set in `__init__`. The property `value` reads `self._value`. The setter sets `self._value`. Good. No infinite recursion.

In `ComputeCell`, `self._value` is set in `__init__` and `_update`. The property `value` reads `self._value`. Good.

Let me also consider: what if someone does `compute.value = 5`? There's no setter, so it raises AttributeError. That's probably fine (compute cells shouldn't be set directly).

I think this is solid. Let me also add handling for the case where `add_callback` might be called with a callback that's already there - it just overwrites (same id). Fine.

Let me reconsider the `remove_callback` - using `pop(id(callback), None)` handles the case where the callback isn't there. Good.

Now, let me reconsider one thing about the exercism test. Some tests check that callbacks are called with the correct value even when the cell is part of a chain. Let me make sure the value passed is the final value. In `_fire_callbacks`, I pass `self._value` which is the recomputed value. Good.

Let me also think about a potential issue: when computing `self._value` in `__init__`, the inputs might not be fully set up. But inputs are InputCell or ComputeCell instances that already exist, so their `.value` is available. Good.

I'm confident in this implementation. Let me write it out.

Actually, let me reconsider whether I should fire callbacks in the order of `changed` (topological) - yes, that's what I do. Good.

Let me also reconsider: the problem says "Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state." So callbacks fire once per stable-state change, not per intermediate change. My implementation fires once after the full propagation. Good.

Let me also handle a subtle case: what if during propagation, a compute cell's value temporarily changes and then changes back? No, that can't happen in a single propagation since we compute each cell once in topological order. Each cell is computed once with final input values. So its value is final. Good.

Alright, let me also think about whether I need to worry about the propagation being triggered multiple times for a single input change. No, `_propagate` is called once per input set. Good.

Let me also consider thread safety - not needed for this task.

Final implementation is ready. Let me write it out.

Actually, let me reconsider one more time the design of using `id(callback)` for callbacks. There's a potential issue: if a callback object is garbage collected and a new object gets the same id, there could be a stale entry. But since we hold a reference in `self._callbacks`, the callback won't be garbage collected. So `id` is stable. Good.

But wait, there's another subtlety. If the same callback is added to the same cell twice, `id(callback)` is the same, so it's stored once. That's fine.

If a callback is added to two different cells, each cell stores it separately. Good.

OK, I'm confident. Let me write the final answer.

Let me reconsider whether to keep `self.value = None` in the template or replace with properties. I'll replace with properties since that's needed for InputCell propagation. The template is just a starting point.

Let me write the final file content.

Actually, I realize I should double-check: does the exercism test import anything special? The template is just classes. My implementation is self-contained. Good.

Let me also make sure I handle the case where `inputs` to a ComputeCell could be empty. `self.compute_function([])`. That's up to the compute function. Fine.

Let me finalize.

One more thought: should `add_callback` return something? The exercism convention is that it returns nothing (or maybe the callback for chaining). Let me return nothing to match the template's `pass`. Actually, some versions return the callback. Let me not return anything to be safe. Hmm, but actually, let me check - the exercism react test might expect `add_callback` to return the callback. Let me check... In the Python exercism, I believe `add_callback` returns nothing. Let me keep it returning nothing.

Wait, actually, I recall that in some versions, `add_callback` returns the callback so you can pass it to `remove_callback` later. But typically you keep a reference to the callback yourself. Let me not return anything.

Hmm, let me reconsider. Actually, to be safe, maybe I should not return anything since the template shows `pass` (returns None). Let me keep it returning None.

Final answer below.

Let me write clean code with comments.

```python
class Cell:
    """Base class shared by input and compute cells."""

    def __init__(self):
        # Cells that depend on this cell (will be recomputed when this changes).
        self.dependents = []
        # Cells that this cell depends on (only meaningful for compute cells).
        self.inputs = []

    def add_dependent(self, dependent):
        self.dependents.append(dependent)


class InputCell(Cell):
    def __init__(self, initial_value):
        super().__init__()
        self._value = initial_value

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, new_value):
        if new_value == self._value:
            return
        self._value = new_value
        self._propagate()

    def _propagate(self):
        # Collect every compute cell that can be reached from this input,
        # in topological order (dependencies before dependents).
        affected = []
        visited = set()

        def visit(cell):
            if id(cell) in visited:
                return
            visited.add(id(cell))
            for inp in cell.inputs:
                visit(inp)
            if isinstance(cell, ComputeCell):
                affected.append(cell)

        for dep in self.dependents:
            visit(dep)

        # Recompute in topological order, remembering which cells changed.
        changed = []
        for cell in affected:
            old_value = cell.value
            cell._update()
            if cell.value != old_value:
                changed.append(cell)

        # Notify listeners of cells whose stable value actually changed.
        for cell in changed:
            cell._fire_callbacks()


class ComputeCell(Cell):
    def __init__(self, inputs, compute_function):
        super().__init__()
        self.inputs = inputs
        self.compute_function = compute_function
        self._callbacks = {}
        self._value = self.compute_function([i.value for i in self.inputs])
        for inp in self.inputs:
            inp.add_dependent(self)

    @property
    def value(self):
        return self._value

    def _update(self):
        self._value = self.compute_function([i.value for i in self.inputs])

    def add_callback(self, callback):
        self._callbacks[id(callback)] = callback

    def remove_callback(self, callback):
        self._callbacks.pop(id(callback), None)

    def _fire_callbacks(self):
        for callback in list(self._callbacks.values()):
            callback(self._value)
```

This looks good. Let me review once more for any bugs.

In `_propagate`, `visit` is a nested function that references `affected` and `visited` from the enclosing scope. In Python 3, I can read those, but to append to `affected` I use `.append` (mutation, not rebinding), so no `nonlocal` needed. Good.

`isinstance(cell, ComputeCell)` - ComputeCell is defined in the module. At runtime when `_propagate` executes, ComputeCell exists. Good.

I think this is correct and complete.

Let me reconsider the edge case: what if a compute cell has no callbacks? `_fire_callbacks` iterates over an empty dict, does nothing. Good.

What if `remove_callback` is called for a callback not present? `pop(id, None)` returns None, no error. Good.

Alright, I'm confident. Let me present the final answer.

Wait, I want to reconsider whether the tests might set `compute.value` directly or expect `value` to be a plain attribute. If a test does `compute.value = 5`, my property has no setter, so it raises AttributeError. But compute cells shouldn't be set directly, so this is correct behavior. However, if a test somehow relies on being able to set it... unlikely. I'll keep the read-only property.

Also, let me reconsider: the template's `InputCell.__init__` sets `self.value = None`. If a test creates `InputCell(5)` and the property setter is somehow triggered during init... no, I set `self._value = initial_value` directly, not `self.value`. So no propagation during init. Good.

Final answer ready.

Let me reconsider if there might be an issue with how I detect changes across a "stable state". The spec mentions "new stable state" vs "previous stable state". My implementation computes the final values after propagation and compares to the values before this propagation. This correctly captures the stable-state-to-stable-state change. Good.

I'm confident. Presenting final answer.