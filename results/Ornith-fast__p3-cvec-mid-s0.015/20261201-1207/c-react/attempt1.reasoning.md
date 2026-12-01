Let me analyze this task. I need to implement a basic reactive system in C.

Let me understand the requirements:

1. **Reactor**: A container for cells.
2. **Input cells**: Cells with settable values.
3. **Compute cells**: Cells with values computed in terms of other cells.
4. **Propagation**: When an input value changes, values propagate to reach a new stable state.
5. **Callbacks**: Compute cells can register change notification callbacks. Callbacks are called when the cell's value in a new stable state has changed from the previous stable state.

Let me look at the API:

```c
struct reactor;
struct cell;

typedef int (*compute1)(int);
typedef int (*compute2)(int, int);

struct reactor *create_reactor(void);
void destroy_reactor(struct reactor *);

struct cell *create_input_cell(struct reactor *, int initial_value);
struct cell *create_compute1_cell(struct reactor *, struct cell *, compute1);
struct cell *create_compute2_cell(struct reactor *, struct cell *,
                                  struct cell *, compute2);

int get_cell_value(struct cell *);
void set_cell_value(struct cell *, int new_value);

typedef void (*callback)(void *, int);
typedef int callback_id;

callback_id add_callback(struct cell *, void *, callback);
void remove_callback(struct cell *, callback_id);
```

Let me design the data structures.

```c
struct reactor {
    // list of all cells
    struct cell **cells;
    int num_cells;
    int capacity;
};

struct cell {
    struct reactor *reactor;
    int type;  // INPUT or COMPUTE1 or COMPUTE2
    int value;
    
    // For input cells: nothing special
    // For compute cells:
    struct cell *inputs[2];  // up to 2 inputs
    compute1 compute1_fn;
    compute2 compute2_fn;
    
    // Dependencies: cells that depend on this cell (reverse edges)
    struct cell **dependents;
    int num_dependents;
    int capacity_dependents;
    
    // Callbacks
    struct callback *callbacks;
    int num_callbacks;
    int capacity_callbacks;
    
    // For propagation
    int dirty;  // needs recomputation
    int visited;  // for propagation tracking
};

struct callback {
    callback_id id;
    void *data;
    callback fn;
    int active;
};
```

Let me think about the propagation algorithm.

When `set_cell_value` is called on an input cell:
1. Set the new value.
2. Mark the cell as dirty.
3. Propagate changes to all dependent compute cells.

The propagation needs to:
- Recompute compute cells whose inputs have changed.
- Only call callbacks for cells whose value actually changed.
- Handle the case where a cell is computed multiple times (need to avoid redundant recomputation).

A common approach:
- Use a topological order or a worklist.
- Mark cells that need recomputation.
- Process them in topological order.

Let me think about the standard approach used in the exercism "react" exercise.

The typical approach:
1. When an input changes, collect all affected compute cells in topological order.
2. Recompute each affected cell once.
3. Compare new value with old value; if changed, update and mark for callback invocation.

Let me implement this carefully.

For propagation, I'll use a worklist-based approach with a "version" or "visited" counter to ensure each cell is recomputed only once per change.

Actually, let me think about a robust approach.

When `set_cell_value` is called:
1. Store old values of all cells (or track which cells changed).
2. Set the input cell's value.
3. Do a topological propagation.

Let me use a topological sort approach. Actually, let me use a simpler approach that handles cycles gracefully (though the problem likely doesn't have cycles).

Approach:
- Maintain a list of all cells in the reactor.
- When an input changes, do a BFS/DFS from the changed cell through dependents.
- Use a "dirty" flag and a "computed" flag to ensure each cell is recomputed once.

Let me think about the algorithm more carefully.

```c
void propagate(struct cell *start) {
    // Worklist of cells to recompute
    // Use a queue
}
```

Actually, the cleanest approach for correctness:

1. Mark the start cell as needing recomputation (dirty).
2. Use a worklist (stack or queue).
3. For each cell in the worklist, if not already processed in this propagation, recompute it and add its dependents to the worklist.
4. Track which cells actually changed value to invoke callbacks.

But there's a subtlety: a cell might be added to the worklist multiple times before being processed. We need to ensure it's recomputed only once, using the latest input values.

Let me use a "version" approach:
- Each propagation run has a unique ID.
- Each cell stores the last propagation ID in which it was recomputed.
- If a cell's stored version != current propagation ID, recompute it and update the version.

Let me write this:

```c
static int next_propagation_id = 1;

void set_cell_value(struct cell *c, int new_value) {
    if (c->value == new_value) {
        return;  // No change
    }
    c->value = new_value;
    c->dirty = 1;
    
    int prop_id = next_propagation_id++;
    
    // Worklist
    struct cell **worklist = malloc(...);
    // Add c
    ...
    
    // Process worklist
    while (worklist not empty) {
        struct cell *cell = pop(worklist);
        if (cell->version == prop_id) continue;  // Already processed
        cell->version = prop_id;
        
        // Recompute
        int old_value = cell->value;
        int new_val = recompute(cell);
        cell->value = new_val;
        
        if (new_val != old_value) {
            // Invoke callbacks
            for each callback in cell:
                callback.fn(callback.data, new_val);
            // Add dependents
            for each dependent in cell->dependents:
                push(worklist, dependent);
        }
    }
}
```

Wait, there's a subtle issue. If a cell's value doesn't change, we still need to propagate to its dependents IF any of its inputs changed. But actually, if the cell's value doesn't change, then its dependents won't change either (assuming deterministic functions). So we can skip propagating from unchanged cells.

But wait, this isn't quite right. Consider: cell A changes, cell B depends on A. B recomputes and its value doesn't change. Then C depends on B. Since B didn't change, C shouldn't change. So skipping propagation from B is correct.

But there's a subtle issue with the worklist. If B is in the worklist (because A changed), and we recompute B and it doesn't change, we don't propagate C. But what if C also depends on some other cell that changed? Then C would be in the worklist through that other path. So it's fine.

Actually, let me reconsider. The issue is: should we always recompute a cell if any of its inputs changed, or only if the cell itself is "dirty"?

Let me use a cleaner approach:

1. Mark the input cell dirty.
2. Propagate: 
   - For the input cell, recompute (it's already set).
   - Actually, input cells don't get recomputed; they're set directly.

Let me restructure:

```c
void set_cell_value(struct cell *input, int new_value) {
    if (input->value == new_value) return;
    
    // Set input value
    input->value = new_value;
    
    int prop_id = next_propagation_id++;
    
    // BFS/DFS worklist
    struct cell *worklist[MAX];
    int head = 0, tail = 0;
    worklist[tail++] = input;
    
    while (head < tail) {
        struct cell *cell = worklist[head++];
        if (cell->version == prop_id) continue;
        cell->version = prop_id;
        
        int old_value = cell->value;
        int new_val;
        if (cell->type == INPUT) {
            new_val = cell->value;  // Already set
        } else {
            new_val = recompute(cell);
            cell->value = new_val;
        }
        
        if (new_val != old_value) {
            // Invoke callbacks
            for each callback:
                fn(data, new_val);
            // Add dependents
            for each dependent:
                worklist[tail++] = dependent;
        }
    }
}
```

Hmm, but there's still an issue. The worklist could have duplicates. If B is added multiple times, we skip processing it multiple times (via version check). Good.

But there's a subtle issue: what if a cell is added to the worklist, then before it's processed, another path adds it again? The version check handles this - it's only processed once.

But wait, there's a subtle issue with the order. If we process in BFS order, we might process a cell before all its inputs have been updated. Let me think...

Example: A -> B -> D, A -> C -> D. D depends on B and C.

If A changes:
- Process A. A's value changes. Add B and C.
- Process B. B recomputes using A's new value. B's value changes. Add D.
- Process C. C recomputes using A's new value. C's value changes. Add D (but D already in worklist).
- Process D. D recomputes using B's and C's new values. 

Since we process in BFS order and each cell is recomputed once with all inputs updated (because all its ancestors are processed before it in topological order)...

Wait, is BFS guaranteed to process in topological order? Not necessarily for all cases, but for DAGs, if we only add a cell to the worklist after its dependency has changed, then... hmm.

Actually, the issue is: when we recompute a cell, all its inputs must have their final values. In BFS, a cell is added to the worklist when one of its inputs changes. If another input changes later, the cell is added again but skipped (version check). So when the cell is finally processed, all its changed inputs have been processed (since they were added before or are being processed).

Wait, no. Consider D depends on B and C. B is processed first (adds D). Then C is processed (adds D again, but D is already in worklist). When D is processed, both B and C have been processed. Good.

But what if C is processed BEFORE B? C is added to worklist when A changes (A -> C). B is also added when A changes. Order in worklist: [A, B, C]. Process A, then B, then C, then D. 

Actually the order depends on how we add dependents. A's dependents are B and C. We add both. Then process B (adds D), process C (adds D again but skipped), process D.

Hmm wait, but what about a case where D's computation depends on the order? Let me think of a concrete example.

A = 1 initially. B = A + 1 = 2. C = A * 2 = 2. D = B - C = 0.

Set A = 5.
- Process A. A = 5. Changed. Add B, C.
- Process B. B = 5 + 1 = 6. Changed from 2. Add D.
- Process C. C = 5 * 2 = 10. Changed from 2. Add D (skipped).
- Process D. D = 6 - 10 = -4. Changed from 0. Callback.

D correctly recomputed with B=6 and C=10. 

Now, is there a case where BFS processes a cell before all inputs are ready? 

Consider D depends on B and C. B depends on A. C depends on A. A changes.
Worklist after processing A: [B, C].
Process B. B recomputes. Add D. Worklist: [C, D].
Process C. C recomputes. Add D (skip). Worklist: [D].
Process D. D recomputes with B and C. 

Since B was processed before C and both before D, D has correct inputs. 

But what if the graph is: D depends on B and C. B depends on A. C depends on B.
So A -> B -> C -> D, and also A -> ... no wait, D depends on B and C.
A -> B, B -> C, B -> D, C -> D.

Set A.
- Process A. Add B.
- Process B. Recompute. Add C, D.
- Process C. Recompute (uses B). Add D (skip).
- Process D. Recompute (uses B and C). 

C was processed before D, so D has correct C. 

I think BFS works correctly for DAGs because we only add a cell when a dependency changes, ensuring all dependencies are processed first. But actually, there's a subtle case.

Consider: A -> B, A -> C, B -> D, C -> D, and D -> E. Also B -> E? No.

Hmm, let me think about when a cell's input might not be finalized.

The key insight: A cell X is added to the worklist only when one of its direct inputs changes. When X is processed, we recompute using current values of all inputs. For X's value to be correct, all its inputs must have their final values.

Claim: When X is processed, all inputs that will change have already been processed.

Proof sketch: An input Y of X changes only if Y is processed (recomputed). Y is added to the worklist when one of Y's inputs changes. Since Y is an ancestor of X (through X's input edge), and we process in the order additions are made...

Actually, this requires that additions respect topological order. In BFS from the input, we process nodes level by level. A node is added when its parent is processed. So a node is added after all its parents that are being processed. Since we process in FIFO order, and a node is added after its parent, the node is processed after its parent. Therefore, when X is processed, all its parents (that changed) have been processed. 

Wait, but there's a subtlety. A node could be added to the worklist by multiple parents. It's added when the first parent is processed. But it's only PROCESSED once (version check). And it's processed after ALL its parents? No! It's added when the FIRST parent is processed, but processed later. The question is whether it's processed after ALL its parents.

Let me think. X is added when parent P1 is processed. X is at position tail. Other nodes might be added between P1's processing and X's processing. X is processed when head reaches it. All nodes added before X (in worklist) are processed before X. 

Are all of X's parents processed before X? A parent P of X: P is added when one of P's inputs changes. P is an ancestor of X. Hmm, is P necessarily added before X?

Not necessarily directly, but... Let me think about topological order. In a DAG, topological order exists. BFS from sources processes in an order consistent with topological order (for the reachable subgraph). Actually, BFS processes nodes in non-decreasing order of distance from source. This is consistent with topological order only if the graph is a "layered" DAG. For general DAGs, BFS distance order might not be a topological order.

Hmm, let me construct a counterexample.

Consider: A -> B, A -> C, B -> D, C -> D, but with different "distances".
A (dist 0) -> B (dist 1), A (dist 0) -> C (dist 1), B (dist 1) -> D (dist 2), C (dist 1) -> D (dist 2).

BFS: process A (dist 0), then B, C (dist 1), then D (dist 2). This is topological. Fine.

Counterexample for BFS not being topological:
A -> B (dist 1), B -> C (dist 2), A -> C (dist 1). 
Wait, A -> C directly (dist 1), and A -> B -> C (dist 2). 
BFS from A: process A. Add B (dist 1), C (dist 1). Process B (dist 1). Add C (dist 2, but C already added at dist 1, skip). Process C. 
Order: A, B, C. Topological? A before B, A before C, B before C. Yes, topological. Fine.

Let me think harder. When can BFS order violate topological order?

BFS processes nodes in order of non-decreasing distance. A topological violation happens if there's an edge from a node u to a node v where u is processed after v. This happens if dist(u) > dist(v) but there's an edge u -> v. But if there's an edge u -> v, then dist(v) <= dist(u) + 1. For a violation, we need u processed after v, i.e., dist(u) > dist(v). Combined with dist(v) <= dist(u) + 1, this is possible if dist(v) < dist(u), i.e., dist(v) <= dist(u) - 1. And dist(v) <= dist(u) + 1 is automatically satisfied. So we need dist(v) <= dist(u) - 1 with an edge u -> v.

But if there's an edge u -> v, then dist(v) <= dist(u) + 1. For dist(v) < dist(u), we need dist(v) <= dist(u) - 1. Is this possible? dist(v) is the shortest path from source to v. If there's an edge u -> v, then one path to v is (source -> ... -> u -> v) with length dist(u) + 1. So dist(v) <= dist(u) + 1. But dist(v) could be smaller via another path. 

Example: source S. S -> u (dist(u) = 1). S -> v (dist(v) = 1). u -> v. Then dist(v) = 1 (via S -> v directly), and there's an edge u -> v. BFS: process S (dist 0), then u, v (dist 1). Order among dist-1 nodes: depends on insertion order. If u is processed before v, then when we process u, we try to add v but v already visited. Topological order: S, u, v. Edge u -> v: u before v. Fine.

But if v is processed before u (both dist 1)? Then v is processed before u, but there's an edge u -> v. This is a topological violation! When we process v, u hasn't been processed yet.

So the scenario: S -> u, S -> v, u -> v. If in BFS, after processing S, we add u and v. If v is added before u (or processed before u)... 

Hmm, in my BFS, when processing S, I add S's dependents. If S's dependents are u and v, I add them in some order. If I add v first then u, then worklist is [u, v] (FIFO), process u first. Wait, FIFO: add u then v -> process u then v. Add v then u -> process v then u.

So if S's dependents are added as [v, u], then v is processed first. When v is processed, we recompute v using its inputs. v's inputs include u. But u hasn't been processed yet (still has old value)! So v is recomputed with stale u. Then u is processed, u changes. u adds v again, but v already processed (version check), so v is NOT recomputed. Bug!

So BFS is NOT safe in general. I need a topological sort approach, or a worklist that guarantees correct order.

Solution: Use a topological sort of the entire graph once (or maintain it), then process cells in topological order during propagation.

Alternatively, use a recursive approach with memoization, but that has the same ordering issues unless done carefully.

Best approach: Compute a topological order of all cells. During propagation, iterate through cells in topological order, recomputing those that are affected.

But how do I know which cells are affected? A cell is affected if any of its inputs changed. Let me track a "dirty" set.

Algorithm:
1. Set input value.
2. Mark input as changed.
3. In topological order, for each cell:
   - If the cell is dirty (any input changed since last computation), recompute it.
   - After recomputation, if value changed, mark all dependents as dirty (and invoke callbacks).
   - Clear dirty flag after processing.

Wait, but I need to be careful about the dirty propagation. Let me think.

Actually, let me reconsider. Let me maintain for each cell a "dirty" flag. When input changes:
- Mark input dirty.
- Iterate in topological order:
  - For each cell, if dirty:
    - Recompute value.
    - If value changed from before this propagation, invoke callbacks.
    - For each dependent, mark dirty.
    - Clear this cell's dirty flag.

Hmm, but the "changed from before this propagation" tracking. Let me store old_value before recompute, compare after.

Wait, but there's a subtlety. A cell might be marked dirty but its inputs didn't actually change (e.g., an input was marked dirty but didn't change value). In that case, recomputing gives the same value, and we don't propagate. That's fine—just a bit of extra work.

But actually, we should only propagate to dependents if the value actually changed. Let me refine:

```
set_cell_value(input, new_value):
    if input.value == new_value: return
    input.value = new_value
    input.dirty = true
    
    # Save old values for callback comparison
    # Actually, we compare during propagation
    
    for cell in topological_order:
        if cell.dirty:
            old_value = cell.value
            cell.value = recompute(cell)
            cell.dirty = false
            if cell.value != old_value:
                for cb in cell.callbacks:
                    cb.fn(cb.data, cell.value)
                for dep in cell.dependents:
                    dep.dirty = true
```

Wait, but there's an issue. The input cell itself: we set its value directly. It's not recomputed. But we mark it dirty. When we process it in topological order, we recompute it? No, input cells aren't recomputed. Let me handle input cells specially: they don't recompute, but their "value" is set directly.

Hmm, let me reconsider. For an input cell, "recompute" just returns the current value. So old_value = new_value, no change, no propagation. But we already set the value and want to propagate to dependents.

Let me adjust: for input cells, we don't recompute, but we still need to propagate to dependents if the value changed. Since we set the value and it changed (checked at the start), we propagate.

Let me restructure:

```
set_cell_value(input, new_value):
    if input.value == new_value: return
    input.value = new_value
    input.dirty = true
    
    for cell in topological_order:
        if cell.dirty:
            cell.dirty = false
            if cell.type == INPUT:
                new_val = cell.value  # already set
            else:
                new_val = recompute(cell)
                cell.value = new_val
            if new_val != cell.value:  # wait, this is wrong
```

Hmm, let me use old_value properly.

```
set_cell_value(input, new_value):
    if input.value == new_value: return
    input.value = new_value
    input.dirty = true
    
    for cell in topological_order:
        if cell.dirty:
            cell.dirty = false
            old_value = cell.value
            if cell.type == INPUT:
                new_val = cell.value  # already set
            else:
                new_val = recompute(cell)
                cell.value = new_val
            if new_val != old_value:
                for cb in cell.callbacks:
                    cb.fn(cb.data, new_val)
                for dep in cell.dependents:
                    dep.dirty = true
```

Wait, for input cell: old_value is the value before this call, new_val is the new value. They differ (we checked). So callbacks... but input cells typically don't have callbacks. Actually, the problem says "compute cells should allow for registering change notification callbacks". So only compute cells have callbacks. But it doesn't hurt to check.

Actually, wait. Let me reconsider whether input cells should even be in the dirty propagation. The input cell's value is set directly. Its "dependents" should be marked dirty. Let me make sure the input cell is processed: it's dirty, we set dirty=false, old_value = old, new_val = new (already set), they differ, so we invoke callbacks (none for input) and mark dependents dirty. Good.

This approach is clean and correct because topological order guarantees all inputs are computed before dependents.

Now, how to compute topological order? I'll do a DFS-based topological sort when needed, or maintain it. Since cells can be added dynamically, let me compute it on demand (lazily) or recompute when a new cell is added.

Actually, let me compute the topological order lazily and cache it. When a new cell is added, invalidate the cache.

Let me think about the data structures again.

Actually, for simplicity and correctness, let me compute topological order each time propagation happens. But that could be O(V+E) per set. That's fine for correctness. But let me cache it for efficiency.

Hmm, but caching complicates things when cells are added. Let me just recompute on demand with caching.

Actually, let me reconsider. The number of cells is probably small in tests. Let me just do a topological sort each time set_cell_value is called. It's O(V+E) which is fine.

Wait, but I need to handle the reverse dependency edges (dependents). Let me maintain those.

Let me also think about cycle detection. If there's a cycle, topological sort fails. The problem probably doesn't have cycles, but I should handle it gracefully (maybe just do the propagation without strict topo order, or detect cycle). Let me assume no cycles but handle it by falling back to a worklist if topo sort fails. Actually, let me keep it simple and assume no cycles, but I'll implement a robust topological sort.

Let me now write the code.

```c
#include "react.h"
#include <stdlib.h>

#define MAX_INPUTS 2

enum cell_type { INPUT, COMPUTE1, COMPUTE2 };

struct callback {
    callback_id id;
    void *data;
    callback fn;
    int active;
};

struct cell {
    struct reactor *reactor;
    int type;
    int value;
    
    struct cell *inputs[2];
    compute1 fn1;
    compute2 fn2;
    
    struct cell **dependents;
    int num_dependents;
    int cap_dependents;
    
    struct callback **callbacks;
    int num_callbacks;
    int cap_callbacks;
    
    int dirty;
    
    // For topological sort
    int visited;  // 0 = unvisited, 1 = in progress, 2 = done
    int topo_index;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int cap_cells;
    
    int next_callback_id;
    int topo_valid;
};
```

Let me write helper functions.

```c
static void add_dependent(struct cell *parent, struct cell *child) {
    if (parent->num_dependents == parent->cap_dependents) {
        parent->cap_dependents = parent->cap_dependents ? parent->cap_dependents * 2 : 4;
        parent->dependents = realloc(parent->dependents, parent->cap_dependents * sizeof(struct cell *));
    }
    parent->dependents[parent->num_dependents++] = child;
}

static void add_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->cap_cells) {
        r->cap_cells = r->cap_cells ? r->cap_cells * 2 : 4;
        r->cells = realloc(r->cells, r->cap_cells * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
    c->reactor = r;
    r->topo_valid = 0;
}
```

Topological sort using DFS:

```c
static int topo_sort(struct reactor *r) {
    // Reset visited
    for (int i = 0; i < r->num_cells; i++) {
        r->cells[i]->visited = 0;
    }
    
    int idx = 0;
    // DFS from each unvisited node
    for (int i = 0; i < r->num_cells; i++) {
        if (r->cells[i]->visited == 0) {
            if (!dfs(r->cells[i], r, &idx)) {
                return 0;  // Cycle detected
            }
        }
    }
    r->topo_valid = 1;
    return 1;
}

static int dfs(struct cell *c, struct reactor *r, int *idx) {
    c->visited = 1;  // in progress
    for (int i = 0; i < c->num_dependents; i++) {
        struct cell *d = c->dependents[i];
        if (d->visited == 1) {
            return 0;  // Cycle
        }
        if (d->visited == 0) {
            if (!dfs(d, r, idx)) return 0;
        }
    }
    c->visited = 2;
    c->topo_index = (*idx)++;
    return 1;
}
```

Wait, DFS post-order gives reverse topological order. Let me think. In DFS, we finish a node after all its descendants. Post-order: children before parent. For topological order (parent before child), we reverse post-order, or assign increasing indices in post-order and then sort by index.

In my dfs, I assign topo_index in post-order (after processing children). So children get lower indices, parents get higher indices. To get topological order (parents first), I sort by topo_index descending. Or I can just iterate in reverse index order.

Hmm, let me reconsider. Let me assign topo_index in post-order. Then topological order is descending topo_index. Let me store cells sorted or just iterate by finding max.

Actually, simpler: let me build the topological order array.

```c
static struct cell **topo_order;  // in reactor or global
```

Let me store topo order in the reactor.

Actually, let me just recompute topo order and store it in the reactor as an array of cells in topological order.

Let me redo:

```c
static int dfs_visit(struct cell *c, struct reactor *r, struct cell **order, int *pos) {
    c->visited = 1;
    for (int i = 0; i < c->num_dependents; i++) {
        struct cell *d = c->dependents[i];
        if (d->visited == 1) return 0;  // cycle
        if (d->visited == 0) {
            if (!dfs_visit(d, r, order, pos)) return 0;
        }
    }
    c->visited = 2;
    order[(*pos)++] = c;  // post-order
    return 1;
}
```

Post-order gives children before parents. So `order` array has parents at the end. For propagation, I want parents first, so I iterate `order` in reverse.

Let me store the topo order in the reactor and reverse it, or just iterate in reverse.

Let me store `struct cell **topo;` in reactor, populated in post-order, and iterate in reverse during propagation.

Actually, let me just store it in topological order directly by prepending... no, let me just reverse iterate.

Let me store topo in reactor:

```c
struct reactor {
    ...
    struct cell **topo;
    int topo_count;
    int topo_valid;
};
```

In topo_sort:
```c
static int topo_sort(struct reactor *r) {
    for (int i = 0; i < r->num_cells; i++) {
        r->cells[i]->visited = 0;
    }
    int pos = 0;
    for (int i = 0; i < r->num_cells; i++) {
        if (r->cells[i]->visited == 0) {
            if (!dfs_visit(r->cells[i], r, r->topo, &pos)) {
                return 0;  // cycle
            }
        }
    }
    r->topo_count = pos;
    r->topo_valid = 1;
    return 1;
}
```

Then during propagation, iterate from topo_count-1 down to 0.

Wait, post-order: children first, parents last. So topo[pos-1] is a parent (source-like), topo[0] is a leaf. For propagation (source to leaf), iterate from high index to low index. Yes.

Let me now write the full propagation:

```c
void set_cell_value(struct cell *input, int new_value) {
    if (input->type != INPUT) return;  // Only input cells can be set
    if (input->value == new_value) return;
    input->value = new_value;
    input->dirty = true;
    
    // Ensure topo order
    if (!input->reactor->topo_valid) {
        if (!topo_sort(input->reactor)) {
            return;  // Cycle, can't propagate
        }
    }
    struct reactor *r = input->reactor;
    
    for (int i = r->topo_count - 1; i >= 0; i--) {
        struct cell *cell = r->topo[i];
        if (!cell->dirty) continue;
        cell->dirty = false;
        
        int old_value = cell->value;
        int new_val;
        if (cell->type == INPUT) {
            new_val = cell->value;
        } else if (cell->type == COMPUTE1) {
            new_val = cell->fn1(cell->inputs[0]->value);
        } else {
            new_val = cell->fn2(cell->inputs[0]->value, cell->inputs[1]->value);
        }
        cell->value = new_val;
        
        if (new_val != old_value) {
            // Invoke callbacks
            for (int j = 0; j < cell->num_callbacks; j++) {
                if (cell->callbacks[j]->active) {
                    cell->callbacks[j]->fn(cell->callbacks[j]->data, new_val);
                }
            }
            // Mark dependents dirty
            for (int j = 0; j < cell->num_dependents; j++) {
                cell->dependents[j]->dirty = true;
            }
        }
    }
}
```

Wait, there's a subtle issue. The dirty flag propagation: I mark dependents dirty only if the cell's value changed. But what about the input cell? When input changes, I set input.dirty = true. Then in the loop, input is processed (dirty), value changed, so I mark its dependents dirty. Good.

But there's an issue: a cell might be marked dirty but its value doesn't change (because its inputs didn't change net). Then we don't propagate to its dependents. That's correct.

But wait, there's a subtle issue with the dirty flag and the loop. Consider a cell X that is dirty. We process it, recompute, value unchanged. We set dirty=false. But what if later in the same propagation, X should have been recomputed with different inputs? No—if X's value didn't change, its dependents won't change either. And we only recompute dirty cells. If X is dirty, we recompute it once (topological order ensures inputs are ready). Good.

Hmm wait, but there's still a subtle issue. Let me reconsider. When I mark dependents dirty, I do it during the loop. But the loop processes cells in topological order. When I process cell X and mark its dependents dirty, those dependents are later in the topo order (higher index... wait, lower index since I iterate high to low). Let me recheck.

Post-order: children (leaves) at low index, parents (sources) at high index. Propagation goes from sources to leaves, i.e., high index to low index. So when I process cell X at index i, its dependents (children) are at indices < i. So they'll be processed later in the loop (as i decreases). Good. And I mark them dirty before they're processed. 

Now, one concern: the input cell. Its dependents are compute cells. When I process the input (high topo index, since it's a source), I mark its dependents dirty. They're processed later. Good.

But wait, is the input always at a high topo index? The input has no dependents pointing to it (it's a source), so in DFS, it's finished last among its connected component... Actually, DFS starts from unvisited nodes in cell order. The input might not be the first node visited. But regardless, topological order ensures input is processed before its dependents. 

Let me double check the topo order direction. In DFS post-order, a node is added to `order` after all its descendants (dependents) are added. So a node appears in `order` AFTER its dependents. So dependents have LOWER indices, node has HIGHER index. Propagation from node to dependents = from high index to low index = iterating i from high to low. Correct.

Wait, I need to double-check: "descendants" here means cells that depend on this cell (dependents in my naming). Let me clarify terminology.

- `dependents` of cell X = cells that have X as an input = cells that depend on X.
- In the graph, edge X -> Y means Y depends on X (Y's value is computed from X).
- Y is a "dependent" of X, or Y is "downstream" of X.
- Topological order: X before Y (compute X's value before Y's).

In DFS post-order starting from X: we visit X, then recurse into X's dependents (Y, etc.), then finish X. So order = [Y, ..., X] (Y before X). So X has higher index than Y. Propagation X -> Y means high index to low index. Correct.

Great.

Now let me handle the callbacks.

```c
callback_id add_callback(struct cell *c, void *data, callback fn) {
    if (c->num_callbacks == c->cap_callbacks) {
        c->cap_callbacks = c->cap_callbacks ? c->cap_callbacks * 2 : 4;
        c->callbacks = realloc(c->callbacks, c->cap_callbacks * sizeof(struct callback *));
    }
    struct callback *cb = malloc(sizeof(struct callback));
    cb->id = c->reactor->next_callback_id++;
    cb->data = data;
    cb->fn = fn;
    cb->active = 1;
    c->callbacks[c->num_callbacks++] = cb;
    return cb->id;
}

void remove_callback(struct cell *c, callback_id id) {
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i]->id == id) {
            c->callbacks[i]->active = 0;
            // Optionally free and remove, but let's keep it simple
            return;
        }
    }
}
```

Hmm, but if I keep removed callbacks with active=0, they'll be skipped during propagation. That's fine. But I should free them on destroy. Let me just mark inactive and free all on destroy.

Actually, let me remove them properly to avoid confusion. But keeping them with active flag is simpler and safe. Let me keep them but skip inactive ones.

Wait, but there's a subtlety: the problem says "Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state." So callbacks are called during propagation when a cell's value changes. The callback receives the new value. Good.

Now, one important consideration: callbacks should be called with the new value. And only once per propagation (per stable state change). My approach calls them once when the cell is processed. Good.

But there's a subtle issue: what if a callback modifies the reactor (e.g., sets another cell's value)? That could cause nested propagation. This is an edge case; I'll assume callbacks don't modify the reactor. Actually, the tests might check that callbacks are called with correct values. Let me not worry about nested modifications.

Now, let me handle create functions.

```c
struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(struct reactor));
    return r;
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->type = INPUT;
    c->value = initial_value;
    add_cell(r, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in0, compute1 fn) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->type = COMPUTE1;
    c->inputs[0] = in0;
    c->fn1 = fn;
    add_cell(r, c);
    add_dependent(in0, c);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in0, struct cell *in1, compute2 fn) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->type = COMPUTE2;
    c->inputs[0] = in0;
    c->inputs[1] = in1;
    c->fn2 = fn;
    add_cell(r, c);
    add_dependent(in0, c);
    add_dependent(in1, c);
    return c;
}
```

Wait, there's a subtlety with add_dependent: if a cell is an input to the same compute cell twice (e.g., create_compute1_cell with in0 == in1 for compute2), we'd add the dependent twice. That's fine for propagation (just redundant), but let me handle it. Actually, for compute2 with the same input twice, adding dependent twice means the dependent is marked dirty twice, which is fine. And in topo sort, visiting twice is fine (visited check). Let me not worry.

Now get_cell_value:

```c
int get_cell_value(struct cell *c) {
    return c->value;
}
```

destroy_reactor:

```c
void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        for (int j = 0; j < c->num_callbacks; j++) {
            free(c->callbacks[j]);
        }
        free(c->callbacks);
        free(c->dependents);
        free(c);
    }
    free(r->topo);
    free(r->cells);
    free(r);
}
```

I need to allocate r->topo. Let me do it in create_reactor.

Let me also reconsider the topo_sort allocation. r->topo needs to hold up to num_cells cells. Let me allocate it when creating the reactor (or lazily).

Let me allocate r->topo in create_reactor with some initial capacity.

Actually, let me allocate it to num_cells capacity. But num_cells grows. Let me just allocate a reasonable size and realloc if needed, or allocate max possible. Since I don't know max, let me allocate with the reactor and grow.

Let me allocate r->topo in create_reactor with capacity 4, and realloc in topo_sort if needed.

Hmm, let me simplify. Let me allocate r->topo with capacity equal to num_cells at topo time, or just realloc to num_cells.

Let me write topo_sort to allocate r->topo:

```c
static int topo_sort(struct reactor *r) {
    for (int i = 0; i < r->num_cells; i++) {
        r->cells[i]->visited = 0;
    }
    if (r->topo_count < r->num_cells) {
        r->topo = realloc(r->topo, r->num_cells * sizeof(struct cell *));
        r->topo_count = r->num_cells;  // reserve
    }
    int pos = 0;
    for (int i = 0; i < r->num_cells; i++) {
        if (r->cells[i]->visited == 0) {
            if (!dfs_visit(r->cells[i], r, r->topo, &pos)) {
                return 0;
            }
        }
    }
    r->topo_count = pos;
    r->topo_valid = 1;
    return 1;
}
```

Wait, I set r->topo_count = r->num_cells as reserve but then overwrite with pos. Let me just use a local for capacity. Actually, let me allocate with num_cells and use pos directly.

Let me simplify:
```c
static int topo_sort(struct reactor *r) {
    for (int i = 0; i < r->num_cells; i++) {
        r->cells[i]->visited = 0;
    }
    r->topo = realloc(r->topo, r->num_cells * sizeof(struct cell *));
    int pos = 0;
    for (int i = 0; i < r->num_cells; i++) {
        if (r->cells[i]->visited == 0) {
            if (!dfs_visit(r->cells[i], r, r->topo, &pos)) {
                return 0;
            }
        }
    }
    r->topo_count = pos;
    r->topo_valid = 1;
    return 1;
}
```

And in create_reactor, allocate r->topo with at least capacity 1 to avoid NULL realloc issues (realloc(NULL, ...) works, but let me allocate).

Actually realloc(NULL, size) is fine. But let me allocate in create_reactor.

Now let me also think about the case where set_cell_value is called but topo_sort fails (cycle). I return early. But then the input value is already set. That's a degenerate case; I'll leave it.

Let me also reconsider: the problem says "compute cells should allow for registering change notification callbacks." So callbacks are on compute cells. But my code allows callbacks on any cell. That's fine; input cells just won't have callbacks in practice.

Now, let me reconsider the callback invocation timing. The problem says callbacks are called when the cell's value changes in a new stable state. My code invokes callbacks during propagation when a cell's value changes. Good.

But there's a subtle issue: what if a cell's value changes and then changes back within the same propagation? That can't happen because each cell is computed once per propagation (topological order). So the value is final after one computation. Good.

Wait, actually, can a cell's value change and then a dependent changes it back? No, because each cell is computed once. The final value is deterministic based on inputs. So no oscillation within a propagation.

Let me also think about whether callbacks should be called in a specific order. The problem doesn't specify order, but tests might check. Typically, callbacks are called in the order they were registered, or in topological order of cells. Let me call them as we process cells in topological order, and within a cell, in registration order. This is a reasonable order.

Hmm, but actually, some test suites expect callbacks to be called in a specific order. Let me think about the exercism react test suite. The tests typically check that callbacks are called with the right values, and sometimes check the order. Let me call them in topological order (which is deterministic) and registration order within a cell.

Actually, wait. Let me reconsider. There might be an issue with the order of callback invocation vs. the order of cell updates. Let me think about what's most natural.

In a reactive system, when an input changes, cells update in topological order. Callbacks fire as each cell updates. So callback order follows topological order. That's what I do. Good.

But some implementations fire callbacks in the order cells are computed. Let me stick with topological order.

Now, let me also consider: should callbacks be called even if the cell is a compute cell whose value doesn't change? No—only when the value changes. My code checks `new_val != old_value`. Good.

Let me also handle the edge case where set_cell_value is called with the same value (no change). My code returns early. But should callbacks be called? No, because nothing changed. Good.

Wait, but there's a subtle issue. What if the input value is set to the same value, but due to some other change... no, set_cell_value is called once. If the value is the same, nothing changes. Good.

Hmm, but consider: input A = 5. Compute B = A + 1 = 6. Set A = 5 again. No change. No callbacks. Good.

Now let me also think about the "previous stable state" for callbacks. The callback fires when the value changes from the previous stable state. My code compares new value with the value before this propagation (old_value). Since each cell is computed once, old_value is the previous stable value. Good.

Let me now also reconsider the topological sort and whether I need to handle the case where a compute cell references an input that's created later. In create_compute1_cell, the input cell must already exist. So all references are to existing cells. Good.

But the topo sort should handle cells in any creation order. My DFS starts from unvisited cells in cell order, so it handles any order. Good.

Let me also make sure the DFS doesn't infinite loop on cycles. The visited flags (0, 1, 2) detect cycles: if we visit a node that's "in progress" (visited=1), it's a cycle. Good.

Let me now write the complete code.

Actually, wait. Let me reconsider the propagation loop and the dirty flag once more. There's a subtle bug potential.

When I process cells in topological order and mark dependents dirty, I rely on the fact that dependents have lower topo indices (processed later). Let me verify with the DFS post-order.

DFS post-order: a node is appended after all its dependents are appended. So in `topo` array, dependents come before the node. When I iterate from high index to low index, I process the node before its dependents. Correct.

But wait, I need to double-check the DFS. Let me re-examine dfs_visit:

```c
static int dfs_visit(struct cell *c, struct reactor *r, struct cell **order, int *pos) {
    c->visited = 1;
    for (int i = 0; i < c->num_dependents; i++) {
        struct cell *d = c->dependents[i];
        if (d->visited == 1) return 0;  // back edge, cycle
        if (d->visited == 0) {
            if (!dfs_visit(d, r, order, pos)) return 0;
        }
    }
    c->visited = 2;
    order[(*pos)++] = c;
    return 1;
}
```

Starting from a source (input), we recurse into its dependents first, then append the source. So source is appended last (high index). Dependents appended first (low index). Correct.

Now, the main loop iterates from topo_count-1 down to 0, processing high index (sources) first. Correct.

Let me trace through the earlier problematic example to make sure topo sort handles it.

Example: S -> u, S -> v, u -> v.
dependents: S = [u, v], u = [v], v = [].
DFS from S (cell order: S, u, v, say):
- dfs_visit(S): visited=1. Dependents: u, v.
  - dfs_visit(u): visited=1. Dependents: v.
    - dfs_visit(v): visited=1. No dependents. visited=2. order=[v]. pos=1.
    - u: visited=2. order=[v, u]. pos=2.
 

Time is up. Stop thinking and write the final answer now.