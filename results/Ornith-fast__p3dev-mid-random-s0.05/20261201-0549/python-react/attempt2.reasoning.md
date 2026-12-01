Let me analyze the failures.

The issue is in my `add_dependent` logic. When I create compute cells, I add the compute cell as a dependent of its inputs. But the problem is the order of operations.

Let me trace through `test_compute_cells_can_depend_on_other_compute_cells`:

```python
input = InputCell(1)
times_two = ComputeCell([input], lambda inputs: inputs[0] * 2)  # value = 2
times_thirty = ComputeCell([input], lambda inputs: inputs[0] * 30)  # value = 30
output = ComputeCell([times_two, times_thirty], lambda inputs: inputs[0] + inputs[1])  # value = 32
self.assertEqual(output.value, 32)
input.value = 3
self.assertEqual(output.value, 96)
```

When `output` is created, it adds itself as a dependent of `times_two` and `times_thirty`. But `times_two` and `times_thirty` are NOT yet dependents of `input`... wait, they are. Let me re-check.

When `times_two = ComputeCell([input], ...)`:
- `self.inputs = [input]`
- For `inp in self.inputs`: `inp.add_dependent(self)` → `input.add_dependent(times_two)`. So `input.dependents = [times_two]`.

When `times_thirty = ComputeCell([input], ...)`:
- `input.dependents = [times_two, times_thirty]`.

When `output = ComputeCell([times_two, times_thirty], ...)`:
- `output.inputs = [times_two, times_thirty]`
- `times_two.add_dependent(output)` → `times_two.dependents = [output]`
- `times_thirty.add_dependent(output)` → `times_thirty.dependents = [output]`

Now `input.value = 3`:
- `_propagate` is called.
- `self.dependents = [times_two, times_thirty]`
- `visit(times_two)`: not visited. Mark visited. For `inp in times_two.inputs` = `[input]`: `visit(input)` — input is not visited? Wait, input is an InputCell, not a ComputeCell. Let me check.

In `visit`:
```python
def visit(cell):
    if id(cell) in visited:
        return
    visited.add(id(cell))
    for inp in cell.inputs:
        visit(inp)
    if isinstance(cell, ComputeCell):
        affected.append(cell)
```

`input` is an `InputCell`, so `isinstance(cell, ComputeCell)` is False, so it's not appended. Good.

`visit(input)` returns immediately because input is already in visited? No wait. Let me re-trace.

`visit(times_two)`:
- `id(times_two)` not in visited. Add it.
- For `inp in times_two.inputs` = `[input]`: `visit(input)`.
  - `id(input)` not in visited. Add it.
  - For `inp in input.inputs`: input.inputs is `[]` (empty, set in `__init__`). So nothing.
  - `isinstance(input, ComputeCell)` is False. Not appended.
- `isinstance(times_two, ComputeCell)` is True. Append `times_two`.

`visit(times_thirty)`:
- `id(times_thirty)` not in visited. Add it.
- For `inp in times_thirty.inputs` = `[input]`: `visit(input)`.
  - `id(input)` IS in visited. Return.
- Append `times_thirty`.

So `affected = [times_two, times_thirty]`.

But wait! `output` is NOT in `affected` because `output` is only reachable through `times_two.dependents` and `times_thirty.dependents`, but `visit` only traverses `cell.inputs` (upstream), not `cell.dependents` (downstream)!

That's the bug. I'm traversing from `self.dependents` but then going UPSTREAM via `cell.inputs`. So I never reach downstream cells.

Let me reconsider. The `dependents` of `times_two` is `[output]`. But my `visit` function only follows `inputs`, not `dependents`. So I never visit `output`.

I need to traverse downstream. Let me fix the traversal to follow `dependents` instead of `inputs`.

Actually, the correct approach: to find all affected cells, I need to traverse downstream from the changed input. So starting from `self.dependents`, I follow `dependents` to reach all downstream cells.

Let me rewrite:

```python
def _propagate(self):
    affected = []
    visited = set()

    def visit(cell):
        if id(cell) in visited:
            return
        visited.add(id(cell))
        for dep in cell.dependents:
            visit(dep)
        if isinstance(cell, ComputeCell):
            affected.append(cell)

    for dep in self.dependents:
        visit(dep)
    ...
```

Now let me re-trace `test_compute_cells_can_depend_on_other_compute_cells`:

`input.value = 3`:
- `visit(times_two)`:
  - Not visited. Add.
  - For `dep in times_two.dependents` = `[output]`: `visit(output)`.
    - Not visited. Add.
    - For `dep in output.dependents` = `[]`: nothing.
    - `isinstance(output, ComputeCell)` is True. Append `output`.
  - Append `times_two`.
- `visit(times_thirty)`:
  - Not visited. Add.
  - For `dep in times_thirty.dependents` = `[output]`: `visit(output)`.
    - `id(output)` IS in visited. Return.
  - Append `times_thirty`.

So `affected = [output, times_two, times_thirty]`.

Hmm, but the order matters. The topological order should have dependencies recomputed before dependents. Here `output` comes before `times_two` and `times_thirty`. That's wrong!

The issue is the order of appending. When I append `output` before recursing... no wait. Let me re-read.

```python
def visit(cell):
    if id(cell) in visited:
        return
    visited.add(id(cell))
    for dep in cell.dependents:
        visit(dep)
    if isinstance(cell, ComputeCell):
        affected.append(cell)
```

For `visit(times_two)`:
- Append `output` (via recursion) BEFORE appending `times_two`.

So `output` is appended first. That's the reverse topological order (dependents before dependencies).

I need to append the cell BEFORE recursing into its dependents. Let me fix:

```python
def visit(cell):
    if id(cell) in visited:
        return
    visited.add(id(cell))
    if isinstance(cell, ComputeCell):
        affected.append(cell)
    for dep in cell.dependents:
        visit(dep)
```

Now for `visit(times_two)`:
- Append `times_two`.
- For `dep in times_two.dependents` = `[output]`: `visit(output)`.
  - Append `output`.
  - Nothing.

So `affected = [times_two, output]`.

Then `visit(times_thirty)`:
- Append `times_thirty`.
- For `dep in times_thirty.dependents` = `[output]`: `visit(output)`.
  - `id(output)` in visited. Return.

So `affected = [times_two, output, times_thirty]`.

Now the order: `times_two` (recomputed first), then `output` (recomputed after `times_two`), then `times_thirty` (recomputed last).

When recomputing:
- `times_two`: old_value = 2, new = 3*2 = 6. Changed. `changed = [times_two]`.
- `output`: old_value = 32, new = times_two.value (6) + times_thirty.value (30) = 36. Changed. `changed = [times_two, output]`.
- `times_thirty`: old_value = 30, new = 3*30 = 90. Changed. `changed = [times_two, output, times_thirty]`.

Final `output.value = 36 + 90 = 126`? Wait, that's not 96.

Wait, let me recompute. `input.value = 3`.
- `times_two = 3 * 2 = 6`.
- `times_thirty = 3 * 30 = 90`.
- `output = 6 + 90 = 96`. Yes! 96. 

Wait I made an arithmetic error. `output = times_two + times_thirty = 6 + 90 = 96`. Correct.

Now let me verify the order of recomputation doesn't cause issues. When I recompute `output`, I use `times_two.value` and `times_thirty.value`. At that point, `times_two` has been updated to 6, but `times_thirty` has NOT yet been updated (still 30). So `output = 6 + 30 = 36`. Then `times_thirty` is updated to 90. But `output` is not recomputed again!

Hmm, that's a problem. `output.value` would be 36, not 96.

Wait, let me re-check the order. `affected = [times_two, output, times_thirty]`.

Recompute:
- `times_two`: value = 6.
- `output`: value = times_two.value (6) + times_thirty.value (30) = 36.
- `times_thirty`: value = 90.

So `output.value = 36`. But the test expects 96!

The problem is the ordering. `output` needs to be recomputed AFTER both `times_two` and `times_thirty`.

The issue is that my DFS visits `times_two` first (and its dependent `output`), then `times_thirty`. So `output` gets recomputed after `times_two` but before `times_thirty`.

This is a classic topological sort problem. The DFS-based approach doesn't give a correct topological order when there are multiple roots.

Let me think about this differently. I need a proper topological sort.

Approach: Compute the set of all affected cells (reachable downstream). Then do a topological sort based on the dependency graph (inputs), and recompute in that order.

Let me use Kahn's algorithm or a DFS post-order that collects in the right order.

Actually, the standard way to get topological order with DFS is post-order traversal (append after visiting all children). The issue is I'm traversing downstream (dependents), so I should collect in post-order of the downstream traversal, which gives reverse topological order. Then I reverse it.

Hmm, let me think carefully.

Let me define the dependency: cell A depends on cell B if B is in A's inputs. For correct recomputation, B must be recomputed before A.

For topological order (dependencies first), I want: for each cell, all its inputs come before it.

DFS post-order on the reverse graph (following dependents): 

Actually, let me just do a proper topological sort.

Let me collect all affected cells first (downstream reachable). Then, for the topological sort, I'll compute in-degrees based on the inputs relationship among affected cells.

Actually, simpler: Let me do a DFS that computes post-order, where I follow `inputs` (upstream). Post-order of upstream DFS gives topological order (dependencies first). But I need to start from the leaves of the affected set (cells with no affected dependents).

Hmm, let me think again.

The affected set is all cells reachable downstream from the changed input. Among these, the "output" cells (leaves of the downstream DAG) are those with no affected dependents.

To get topological order (dependencies recomputed before dependents), I can:
1. Collect all affected cells.
2. Compute for each affected cell, the number of its inputs that are also affected (in-degree within the affected subgraph).

Wait, but inputs could be upstream of the affected region... no. If a cell is affected (reachable downstream), then all its inputs are also reachable downstream (since this cell is a dependent of its inputs, its inputs can reach this cell). Actually, inputs of an affected cell are always affected too.

Let me reconsider. Let me just do a clean topological sort.

Let me collect affected cells via downstream traversal (BFS or DFS, just to get the set). Then do a topological sort using the inputs relationship.

For each affected cell, its "dependencies" are its inputs that are affected (which is all of them, since inputs of affected cells are affected). Wait, is that true?

If cell C is affected, it means C is reachable downstream from the input. C's inputs are cells that C depends on. Are they affected? An input I of C: is I reachable downstream from the changed input? Well, C depends on I, so I.dependents includes C. And C is reachable from the input, so I can reach C from I... but that doesn't mean I is reachable from the input.

Hmm wait. Let me reconsider. Actually inputs of affected cells ARE affected. Here's why: Consider the path from the changed input X to C: X → ... → I → C where I is an input of C. Since I is on the path from X to C, I is reachable from X, so I is affected. 

Wait, is I necessarily on a path from X to C? Not necessarily the same path, but... Let me think. C is reachable from X. There's a path X → ... → C. The last edge into C is from some input I of C. So I is on this path, hence reachable from X, hence affected. Yes! So all inputs of affected cells are affected.

Great, so the affected set is "downstream-closed": if a cell is affected, all its inputs are affected.

So I can do a topological sort over the affected set using the inputs as edges.

Let me use DFS post-order following inputs:

```python
def _propagate(self):
    # Collect all affected cells (downstream reachable).
    affected_ids = set()

    def collect(cell):
        if id(cell) in affected_ids:
            return
        affected_ids.add(id(cell))
        for dep in cell.dependents:
            collect(dep)

    for dep in self.dependents:
        collect(dep)

    if not affected_ids:
        return

    # Topological sort via DFS post-order on inputs.
    ordered = []
    visited = set()

    def visit(cell):
        if id(cell) in visited:
            return
        visited.add(id(cell))
        for inp in cell.inputs:
            visit(inp)
        ordered.append(cell)

    for cell_id in affected_ids:
        # We need the actual cell. Let me keep a mapping.
        ...
```

Hmm, this is getting complicated with ids. Let me keep a mapping from id to cell.

Actually, let me restructure. Let me collect affected cells as a list AND a dict mapping id→cell.

```python
def _propagate(self):
    affected = {}  # id -> cell

    def collect(cell):
        if id(cell) in affected:
            return
        affected[id(cell)] = cell
        for dep in cell.dependents:
            collect(dep)

    for dep in self.dependents:
        collect(dep)

    if not affected:
        return

    # Topological order: dependencies (inputs) before dependents.
    ordered = []
    visited = set()

    def visit(cell):
        if id(cell) in visited:
            return
        visited.add(id(cell))
        for inp in cell.inputs:
            visit(inp)
        ordered.append(cell)

    for cell in affected.values():
        visit(cell)

    # Recompute in topological order.
    changed = []
    for cell in ordered:
        old_value = cell.value
        cell._update()
        if cell.value != old_value:
            changed.append(cell)

    for cell in changed:
        cell._fire_callbacks()
```

Let me trace `test_compute_cells_can_depend_on_other_compute_cells` again:

`input.value = 3`:
- `collect`: start from `input.dependents = [times_two, times_thirty]`.
  - `collect(times_two)`: add times_two. dependents = [output]. `collect(output)`: add output. dependents = []. Return.
  - `collect(times_thirty)`: add times_thirty. dependents = [output]. `collect(output)`: already there. Return.
  - `affected = {times_two: ..., output: ..., times_thirty: ...}`.
- Topological sort:
  - `visit(times_two)`: not visited. Mark. inputs = [input]. `visit(input)`: not visited. Mark. inputs = []. Append input. Back. Append times_two.
  
  Wait, `input` is being added to `ordered` even though it's not in `affected`! That's a bug. `input` is not affected, but I'm visiting it because it's in `times_two.inputs`.

Hmm. But it doesn't matter for recomputation since I only recompute cells in `ordered`, and `input` is an InputCell, so `_update` isn't called on it... wait, actually I iterate `for cell in ordered` and call `cell._update()`. `input` is in `ordered` but it's an InputCell. Does InputCell have `_update`? No! It would raise AttributeError.

Let me filter. Actually, the topological sort should only include affected cells. Let me restrict `visit` to only recurse into inputs that are affected.

```python
def visit(cell):
    if id(cell) in visited:
        return
    visited.add(id(cell))
    for inp in cell.inputs:
        if id(inp) in affected:
            visit(inp)
    ordered.append(cell)
```

Now `input` won't be visited (not in affected).

Let me re-trace:
- `visit(times_two)`: mark. inputs = [input]. `id(input)` not in affected. Skip. Append times_two.
- `visit(output)`: mark. inputs = [times_two, times_thirty]. `visit(times_two)`: already visited, return. `visit(times_thirty)`: not visited. Mark. inputs = [input]. Skip. Append times_thirty. Append output.
- `visit(times_thirty)`: already visited, return.

So `ordered = [times_two, times_thirty, output]`. 

Recompute:
- `times_two`: old=2, new=6. Changed.
- `times_thirty`: old=30, new=90. Changed.
- `output`: old=32, new = 6 + 90 = 96. Changed.

`output.value = 96`. Correct!

Now let me verify the callback test.

```python
input = InputCell(1)
plus_one = ComputeCell([input], lambda inputs: inputs[0] + 1)  # 2
minus_one1 = ComputeCell([input], lambda inputs: inputs[0] - 1)  # 0
minus_one2 = ComputeCell([minus_one1], lambda inputs: inputs[0] - 1)  # -1
output = ComputeCell([plus_one, minus_one2], lambda inputs: inputs[0] * inputs[1])  # 2 * -1 = -2
output.add_callback(callback1)
input.value = 4
self.assertEqual(cb1_observer[-1], 10)
```

Let me compute expected values after `input.value = 4`:
- `plus_one = 4 + 1 = 5`.
- `minus_one1 = 4 - 1 = 3`.
- `minus_one2 = 3 - 1 = 2`.
- `output = 5 * 2 = 10`. 

So the callback should fire with value 10.

Let me trace my code:
- `input.dependents = [plus_one, minus_one1]`.
- `collect`:
  - `collect(plus_one)`: add. dependents = [output]. `collect(output)`: add. dependents = []. Return.
  - `collect(minus_one1)`: add. dependents = [minus_one2]. `collect(minus_one2)`: add. dependents = [output]. `collect(output)`: already there. Return.
  - `affected = {plus_one, output, minus_one1, minus_one2}`.
- Topological sort:
  - `visit(plus_one)`: mark. inputs = [input], not affected. Append plus_one.
  - `visit(output)`: mark. inputs = [plus_one, minus_one2]. `visit(plus_one)`: visited. `visit(minus_one2)`: mark. inputs = [minus_one1], not affected. Append minus_one2. Append output.
  - `visit(minus_one1)`: mark. inputs = [input], not affected. Append minus_one1.
  - `visit(minus_one2)`: already visited.
  
  So `ordered = [plus_one, minus_one2, output, minus_one1]`.
  
  Hmm, order: plus_one, minus_one2, output, minus_one1. Is output after both plus_one and minus_one2? Yes. minus_one1 is last but nothing depends on it in the affected set except minus_one2 which is already done. So it's fine.
  
- Recompute:
  - `plus_one`: old=2, new=5. Changed. `changed = [plus_one]`.
  - `minus_one2`: old=-1, new=2. Changed. `changed = [plus_one, minus_one2]`.
  - `output`: old=-2, new = 5 * 2 = 10. Changed. `changed = [plus_one, minus_one2, output]`.
  - `minus_one1`: old=0, new=3. Changed. `changed = [plus_one, minus_one2, output, minus_one1]`.
- Fire callbacks:
  - Only `output` has a callback. Fire with 10.

`cb1_observer[-1] = 10`. Correct!

And the callback fires only once even though output has multiple dependencies changed (plus_one and minus_one2 both changed). Because I only fire once per changed cell. 

Now let me also double check the ordering issue doesn't cause wrong values in other cases. The topological sort ensures dependencies are recomputed before dependents, so values propagate correctly.

Wait, but there's a subtle issue with the `changed` list and callback ordering. The callbacks should fire in topological order. Since `ordered` is topologically sorted, and `changed` preserves that order, firing callbacks in `changed` order is correct.

Let me also make sure recursion depth isn't an issue for large graphs, but for this task it's fine. Actually, Python's default recursion limit is 1000, which should be fine for tests.

Let me also reconsider: is there an issue with the initial value computation in `ComputeCell.__init__`? It calls `self.compute_function([i.value for i in self.inputs])`. At that point, inputs have their current values. Good.

But wait, there's a subtle issue. In `__init__`, I set `self._value` before adding self as a dependent. That's fine.

Actually, let me reconsider whether I should use a property for value or just a plain attribute. The original code has `self.value = None`. My InputCell uses a property with a setter. That should be fine.

But wait, there might be tests that check `input.value` directly and set it. Let me make sure the property works. Yes.

Let me also consider: what if a test sets `input.value` and expects propagation even when the value doesn't change? No, the spec says callbacks fire only when value changes. And setting value to the same value should be a no-op. My setter handles that.

Hmm, but actually, let me reconsider. Some test suites might expect that setting a value always triggers propagation (even if same). But the spec says "Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state." So if the value doesn't change, no callbacks. My early return handles this.

Let me finalize the code.

Actually, wait. Let me reconsider the recursion in `collect`. If there's a cycle... but reactive systems shouldn't have cycles. I'll assume acyclic.

Let me also reconsider: the `affected` dict uses `id(cell)` as key. Since cells aren't garbage collected during execution, this is fine.

Let me write the final version.

Actually, let me reconsider whether to keep the property or just use plain attributes. Using a property is cleaner for the setter logic. Let me keep it.

Let me also double-check: in `_propagate`, I access `self.value` via property for InputCell. That returns `self._value`. Good.

Let me also handle the edge case where `self.dependents` is empty (no downstream). Then `affected` is empty, and I return early. Good.

One more consideration: the recursion limit. For very deep graphs, recursion could fail. But for tests, it's fine. I could convert to iterative, but let me keep it simple.

Let me write the final code.

Actually, let me reconsider the structure to avoid deep recursion for the topological sort. I'll keep recursion since tests are small.

Let me also think about whether `visit` should be iterative to avoid recursion issues. For robustness, but let me keep it simple with recursion.

Final code:

```python
class Cell:
    """Base class shared by input and compute cells."""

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
        affected = {}

        def collect(cell):
            if id(cell) in affected:
                return
            affected[id(cell)] = cell
            for dep in cell.dependents:
                collect(dep)

        for dep in self.dependents:
            collect(dep)

        if not affected:
            return

        ordered = []
        visited = set()

        def visit(cell):
            if id(cell) in visited:
                return
            visited.add(id(cell))
            for inp in cell.inputs:
                if id(inp) in affected:
                    visit(inp)
            ordered.append(cell)

        for cell in affected.values():
            visit(cell)

        changed = []
        for cell in ordered:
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

This looks good. Let me verify once more the two failing tests and the general logic.

I'm confident this is correct. Let me also make sure I'm not breaking any of the 12 passing tests. The main change is the traversal logic. Let me think about a simple case:

```python
input = InputCell(1)
compute = ComputeCell([input], lambda x: x[0] * 2)  # 2
input.value = 3
# compute should be 6
```

- `input.dependents = [compute]`.
- `collect(compute)`: add. dependents = []. Return. `affected = {compute}`.
- `visit(compute)`: mark. inputs = [input], not affected. Append compute. `ordered = [compute]`.
- Recompute: compute old=2, new=6. Changed.
- `compute.value = 6`. Correct.

Good.

Let me finalize.