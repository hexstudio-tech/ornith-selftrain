Let me implement a basic reactive system.

The task requires:
1. `InputCell` - cells with settable values
2. `ComputeCell` - cells with values computed in terms of other cells
3. When an input value changes, values propagate to reach a new stable state
4. Compute cells support change notification callbacks
5. Call callbacks when a cell's value changes from previous stable state

Let me design this.

I'll use a DAG-based approach with topological propagation.

Let me think about the design:

```python
class InputCell:
    def __init__(self, initial_value):
        self.value = initial_value
        self.callbacks = set()
        self.compute_cells = []  # cells that depend on this

    def set_value(self, new_value):
        if self.value == new_value:
            return
        self.value = new_value
        # propagate
        ...
```

Actually, let me think about a clean propagation approach.

I'll use Kahn's algorithm style with a queue and dirty tracking.

Let me think about the structure:

- Each cell has `value`, `callbacks`.
- Input cell: `set_value` triggers propagation.
- Compute cell: has `inputs`, `compute_function`, `compute_cells` (dependents).

Propagation algorithm:
1. Start with changed input cells in a queue.
2. Track which compute cells are "dirty" (need recalculation).
3. Use topological order via BFS (Kahn's algorithm) based on in-degree.
4. For each cell, recompute value. If changed, update and enqueue dependents.
5. After stable state, compare with previous values and fire callbacks.

Let me implement:

```python
class Cell:
    def __init__(self):
        self.value = None
        self.callbacks = set()
        self.compute_cells = []  # dependent compute cells


class InputCell(Cell):
    def __init__(self, initial_value):
        super().__init__()
        self.value = initial_value

    def set_value(self, new_value):
        if self.value == new_value:
            return
        self.value = new_value
        self._propagate()

    def _propagate(self):
        # Kahn's algorithm
        # Compute in-degree for all compute cells reachable
        dirty = {}  # cell -> new value
        queue = deque()
        
        # Seed with input cell
        dirty[self] = self.value
        for c in self.compute_cells:
            queue.append(c)
        
        # We need to process in topological order
        ...
```

Actually, let me use a cleaner approach with Kahn's algorithm.

```python
from collections import deque

class InputCell:
    def __init__(self, initial_value):
        self.value = initial_value
        self.callbacks = set()
        self.compute_cells = []

    def set_value(self, new_value):
        if self.value == new_value:
            return
        self.value = new_value
        self._propagate()

    def _propagate(self):
        # Kahn's algorithm for topological propagation
        queue = deque()
        queue.append(self)
        in_degree = {}
        for c in self.compute_cells:
            in_degree[c] = len(c.inputs)
            queue.append(c)
        
        old_values = {}
        while queue:
            cell = queue.popleft()
            if isinstance(cell, InputCell):
                old_values[cell] = cell.value
                new_value = cell.value
            else:
                old_values[cell] = cell.value
                new_value = cell.compute_function([i.value for i in cell.inputs])
            if new_value != cell.value:
                cell.value = new_value
                for dep in cell.compute_cells:
                    in_degree[dep] -= 1
                    if in_degree[dep] == 0:
                        queue.append(dep)
        
        # Fire callbacks
        for cell, old in old_values.items():
            if isinstance(cell, ComputeCell):
                for cb in list(cell.callbacks):
                    cb(cell, old, cell.value)
```

Wait, there's a subtlety. The in_degree approach requires each compute cell to be processed exactly once. But we need to make sure all reachable compute cells are included.

Let me reconsider. The in_degree for a compute cell is the number of its input cells (that are part of the propagation). But we only start from the changed input. We need to only include compute cells reachable from the changed input.

Let me trace through:
- `in_degree[c] = len(c.inputs)` for direct dependents of the changed input.
- But wait, a compute cell's inputs might include other compute cells that aren't reachable yet.

Actually, the standard Kahn's:
- Compute in-degree for all nodes in the subgraph reachable from the start.
- But since compute cells depend on inputs, and we process in topological order, when we process a compute cell, all its inputs have been processed.

The issue: `in_degree[c]` should be the number of inputs of c. When we process each input (or compute cell), we decrement in_degree of its dependents.

Let me re-examine:

```python
def _propagate(self):
    queue = deque()
    queue.append(self)
    in_degree = {}
    
    # Initialize in-degrees for direct dependents
    for c in self.compute_cells:
        in_degree[c] = len(c.inputs)
        queue.append(c)
    
    old_values = {}
    while queue:
        cell = queue.popleft()
        if isinstance(cell, InputCell):
            old_values[cell] = cell.value
            new_value = cell.value
        else:
            old_values[cell] = cell.value
            new_value = cell.compute_function([i.value for i in cell.inputs])
        if new_value != cell.value:
            cell.value = new_value
            for dep in cell.compute_cells:
                in_degree[dep] -= 1
                if in_degree[dep] == 0:
                    queue.append(dep)
    
    # Fire callbacks
    for cell, old in old_values.items():
        if isinstance(cell, ComputeCell):
            for cb in list(cell.callbacks):
                cb(cell, old, cell.value)
```

Wait, there's a problem. When I initialize `in_degree[c] = len(c.inputs)`, but some of c's inputs might be input cells that aren't in the queue (because they didn't change). Those won't be processed, so their decrement won't happen, and c's in_degree will never reach 0.

Hmm. So I need to only count inputs that are actually part of the propagation.

Let me think again. The in-degree of a compute cell c = number of inputs that will be processed (i.e., reachable from the changed input).

Approach:
1. BFS/DFS to find all reachable compute cells from the changed input.
2. For each reachable compute cell, in_degree = number of inputs that are also reachable (or are the changed input).

Let me do a two-pass approach:

Pass 1: Find all reachable compute cells.
Pass 2: Compute in-degrees.

Actually, let me do it more carefully.

```python
def _propagate(self):
    # Find all reachable compute cells
    reachable = set()
    stack = [self]
    while stack:
        cell = stack.pop()
        for c in cell.compute_cells:
            if c not in reachable:
                reachable.add(c)
                stack.append(c)
    
    # Compute in-degrees
    in_degree = {}
    for c in reachable:
        in_degree[c] = sum(1 for i in c.inputs if i in reachable or i is self)
    
    queue = deque()
    for c in reachable:
        if in_degree[c] == 0:
            queue.append(c)
    # Prepend self
    queue = deque([self]) + queue  # careful
```

Hmm, let me just write it cleanly:

```python
from collections import deque

class InputCell:
    def __init__(self, initial_value):
        self.value = initial_value
        self.callbacks = set()
        self.compute_cells = []

    def set_value(self, new_value):
        if self.value == new_value:
            return
        self.value = new_value
        self._propagate()

    def _propagate(self):
        # Step 1: find all reachable compute cells
        reachable = set()
        stack = [self]
        while stack:
            cell = stack.pop()
            for c in cell.compute_cells:
                if c not in reachable:
                    reachable.add(c)
                    stack.append(c)

        # Step 2: compute in-degrees
        in_degree = {}
        for c in reachable:
            in_degree[c] = sum(1 for i in c.inputs if i in reachable or i is self)

        # Step 3: topological order via Kahn's
        queue = deque()
        queue.append(self)
        for c in reachable:
            if in_degree[c] == 0:
                queue.append(c)

        old_values = {}
        while queue:
            cell = queue.popleft()
            if isinstance(cell, InputCell):
                old_values[cell] = cell.value
                new_value = cell.value
            else:
                old_values[cell] = cell.value
                new_value = cell.compute_function([i.value for i in cell.inputs])
            if new_value != cell.value:
                cell.value = new_value
                for dep in cell.compute_cells:
                    in_degree[dep] -= 1
                    if in_degree[dep] == 0:
                        queue.append(dep)

        # Step 4: fire callbacks
        for cell, old in old_values.items():
            if isinstance(cell, ComputeCell):
                for cb in list(cell.callbacks):
                    cb(cell, old, cell.value)
```

Wait, there's still an issue. When I process the input cell `self`, I decrement in_degree of its direct dependents. But the in_degree was initialized to count all inputs that are reachable or are `self`. So when `self` is processed, it decrements in_degree for each of its `compute_cells` (direct dependents). Good.

But wait, in the queue processing, when I process `self`, I iterate over `self.compute_cells` and decrement. That's correct.

Now, the `in_degree[c]` counts inputs reachable-or-self. When processing, each reachable compute cell (and the input) decrements its direct dependents' in_degree. Since each compute cell's inputs are all reachable or self, and each is processed exactly once, the in_degree will reach 0 correctly.

Let me verify with a simple example.

Example:
- A (input) = 5
- B = A + 1 → 6
- C = A * 2 → 10

A.compute_cells = [B, C]
B.inputs = [A], B.compute_cells = []
C.inputs = [A], C.compute_cells = []

Set A = 10.
- self = A, value = 10.
- reachable: BFS from A. A.compute_cells = [B, C]. reachable = {B, C}.
- in_degree:
  - B: inputs [A]. A is self → count 1. in_degree[B] = 1.
  - C: inputs [A]. A is self → count 1. in_degree[C] = 1.
- queue: start [A]. Then add cells with in_degree 0. B has 1, C has 1. So queue = [A].
- Process A: old_values[A] = 5 (before). new_value = 10. Changed. A.value = 10. Decrement B (0), C (0). queue = [B, C].
- Process B: old_values[B] = 6. new_value = 10 + 1 = 11. Changed. B.value = 11. No dependents.
- Process C: old_values[C] = 10. new_value = 10 * 2 = 20. Changed. C.value = 20. No dependents.
- Fire callbacks for B and C.

Good.

Now let me think about callbacks. The callback signature. Looking at typical exercism reactive-tests, the callback is called as `callback(cell, old_value, new_value)`.

Let me check the exercism test expectations. The typical signature:

```python
def callback(cell, old_value, new_value):
    ...
```

Yes.

Now, `add_callback` and `remove_callback`:

```python
class ComputeCell:
    def __init__(self, inputs, compute_function):
        self.inputs = inputs
        self.compute_function = compute_function
        self.value = None
        self.callbacks = set()
        self.compute_cells = []
        # Register as dependent of each input
        for i in inputs:
            i.compute_cells.append(self)
        # Compute initial value
        self.value = self.compute_function([i.value for i in inputs])

    def add_callback(self, callback):
        self.callbacks.add(callback)

    def remove_callback(self, callback):
        self.callbacks.discard(callback)
```

Wait, but there's a subtle issue. When we create a ComputeCell, we compute its initial value. But if the inputs haven't been computed yet... Actually, inputs are either InputCells (have values) or ComputeCells. If a ComputeCell depends on another ComputeCell, we need to ensure the dependency is created first.

The typical usage:
```python
a = InputCell(5)
b = ComputeCell([a], lambda x: x[0] + 1)
c = ComputeCell([b], lambda x: x[0] * 2)
```

When creating b, a.value = 5, so b.value = 6. When creating c, b.value = 6, so c.value = 12. Good.

But what if someone creates c before b? That would be a problem, but typically the tests create in order.

Let me also handle the edge case where a compute cell's value doesn't change (no callbacks fired).

Let me also double check: the callback should only fire when value changes from previous stable state.

One more consideration: callbacks should be called in topological order (dependencies before dependents). My queue processes in topological order, and old_values is populated in that order. When firing callbacks, I iterate old_values in insertion order (topological order). Good.

But wait, there's a subtle issue with callbacks being called during propagation. If a callback adds or removes callbacks, or if a callback triggers something... Actually callbacks don't trigger changes directly (they just observe). But to be safe, I use `list(cell.callbacks)` to snapshot.

Actually, there's another subtlety. During callback execution, a callback might read other cells' values. Since all values are already computed (stable state), this is fine.

Let me also consider: what if a compute cell is part of a cycle? The task says "basic reactive system" — cycles would cause issues with topological sort. I'll assume no cycles (DAG). But let me add a safety check to avoid infinite loops.

Actually, let me add a visited check in the queue processing to prevent reprocessing.

Let me refine:

```python
from collections import deque


class InputCell:
    def __init__(self, initial_value):
        self.value = initial_value
        self.callbacks = set()
        self.compute_cells = []

    def set_value(self, new_value):
        if self.value == new_value:
            return
        self.value = new_value
        self._propagate()

    def _propagate(self):
        # Step 1: find all reachable compute cells
        reachable = set()
        stack = [self]
        while stack:
            cell = stack.pop()
            for c in cell.compute_cells:
                if c not in reachable:
                    reachable.add(c)
                    stack.append(c)

        # Step 2: compute in-degrees
        in_degree = {}
        for c in reachable:
            in_degree[c] = sum(1 for i in c.inputs if i in reachable or i is self)

        # Step 3: topological order via Kahn's algorithm
        queue = deque()
        queue.append(self)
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
                cell.value = new_value
                for dep in cell.compute_cells:
                    in_degree[dep] -= 1
                    if in_degree[dep] == 0:
                        queue.append(dep)

        # Step 4: fire callbacks
        for cell, old in old_values.items():
            if isinstance(cell, ComputeCell):
                for cb in list(cell.callbacks):
                    cb(cell, old, cell.value)
```

Hmm wait, but there's a subtle issue with `in_degree` initialization. I initialize in_degree for all reachable cells. But when processing, I only decrement for cells that are in `compute_cells`. Since all inputs are reachable or self, and the input `self` is processed first, this should work.

But there's a potential issue: what if a compute cell's input is another compute cell that's reachable. When the input compute cell is processed, it decrements the dependent's in_degree. Good.

Let me trace a more complex example with dependencies.

- A (input) = 1
- B = A + 1
- C = B + 1
- D = A * 2

A.compute_cells = [B, D]
B.inputs = [A], B.compute_cells = [C]
C.inputs = [B], C.compute_cells = []
D.inputs = [A], D.compute_cells = []

Initial: A=1, B=2, C=3, D=2.

Set A = 10.
- self = A = 10.
- reachable: from A → B, D. From B → C. reachable = {B, C, D}.
- in_degree:
  - B: inputs [A]. A is self → 1.
  - C: inputs [B]. B in reachable → 1.
  - D: inputs [A]. A is self → 1.
- queue: [A]. Add cells with in_degree 0: none (all 1). queue = [A].
- Process A: old[A]=1. new=10. Changed. A.value=10. Decrement B (0), D (0). queue = [B, D].
- Process B: old[B]=2. new=10+1=11. Changed. B.value=11. Decrement C (0). queue = [D, C].
- Process D: old[D]=2. new=10*2=20. Changed. D.value=20. queue = [C].
- Process C: old[C]=3. new=11+1=12. Changed. C.value=12. queue = [].
- Fire callbacks: B (2→11), C (3→12), D (2→20).

Great.

Now let me finalize the code. Let me also make sure the callback signature matches. The exercism reactive tests use:

```python
def cb(cell, old_value, new_value):
```

Let me write the final version.

Actually, I realize I should double-check the callback invocation. In the exercism test:

```python
def test_callbacks_fire_when_value_changes(self):
    a = InputCell(10)
    b = ComputeCell([a], lambda values: values[0] + 1)
    changes = []
    b.add_callback(lambda cell, old, new: changes.append((old, new)))
    a.set_value(15)
    self.assertEqual(changes, [(11, 16)])
```

So callback signature is `cell, old, new`. 

Let me finalize.

Actually, I want to reconsider whether I should keep the `Cell` base class or just use the two classes. I'll keep them separate for clarity.

Let me also think about whether `set_value` should handle the case where the value is unchanged (return early). Yes, I have that.

Let me also consider: what if a callback raises an error? I'll let it propagate. But I snapshot callbacks with `list()`.

Let me write the final file.

One thing: I need to make sure `compute_cells` is a list that I append to. And `callbacks` is a set.

Let me also reconsider the `_propagate` for robustness. I'll add the `processed` set to avoid infinite loops in case of cycles (though we assume DAG).

Final code:

```python
from collections import deque


class InputCell:
    def __init__(self, initial_value):
        self.value = initial_value
        self.callbacks = set()
        self.compute_cells = []

    def set_value(self, new_value):
        if self.value == new_value:
            return
        self.value = new_value
        self._propagate()

    def _propagate(self):
        # Step 1: find all compute cells reachable from this input.
        reachable = set()
        stack = [self]
        while stack:
            cell = stack.pop()
            for c in cell.compute_cells:
                if c not in reachable:
                    reachable.add(c)
                    stack.append(c)

        # Step 2: compute in-degrees for reachable compute cells.
        in_degree = {}
        for c in reachable:
            in_degree[c] = sum(1 for i in c.inputs if i in reachable or i is self)

        # Step 3: process in topological order (Kahn's algorithm).
        queue = deque()
        queue.append(self)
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
                cell.value = new_value
                for dep in cell.compute_cells:
                    in_degree[dep] -= 1
                    if in_degree[dep] == 0:
                        queue.append(dep)

        # Step 4: notify callbacks for cells whose values changed.
        for cell, old in old_values.items():
            if isinstance(cell, ComputeCell):
                for cb in list(cell.callbacks):
                    cb(cell, old, cell.value)


class ComputeCell:
    def __init__(self, inputs, compute_function):
        self.inputs = inputs
        self.compute_function = compute_function
        self.callbacks = set()
        self.compute_cells = []
        self.value = None

        for i in inputs:
            i.compute_cells.append(self)

        self.value = self.compute_function([i.value for i in inputs])

    def add_callback(self, callback):
        self.callbacks.add(callback)

    def remove_callback(self, callback):
        self.callbacks.discard(callback)
```

This looks good. Let me review once more.

Actually, I realize there might be an issue with the order of class definitions. `InputCell` references `ComputeCell` in `_propagate` (via isinstance). Since `_propagate` is called at runtime (after both classes are defined), this is fine. But to be safe, I'll put InputCell first, then ComputeCell.

Wait, actually there's a subtle issue. In `set_value`, I call `self._propagate()`. The `isinstance(cell, ComputeCell)` check requires ComputeCell to be defined. Since it's defined later in the module and `_propagate` is called at runtime, it's fine.

Let me also double check: the `old_values` dictionary preserves insertion order (Python 3.7+), so callbacks fire in topological order.

I think this is complete. Let me also add a brief comment.

Let me reconsider one thing: the task says "Compute cells should allow for registering change notification callbacks. Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state."

My implementation does this correctly.

Let me finalize.