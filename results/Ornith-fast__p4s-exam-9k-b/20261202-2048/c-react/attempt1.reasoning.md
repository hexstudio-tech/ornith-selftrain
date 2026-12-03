Let me implement a basic reactive system in C. Let me analyze the requirements:

1. **Reactor**: A container that holds cells.
2. **Input cells**: Have settable values.
3. **Compute cells**: Values computed in terms of other cells.
4. **Propagation**: When an input value changes, values propagate to reach a new stable state.
5. **Callbacks**: Compute cells can register change notification callbacks. Callbacks are called when the cell's value changes in a new stable state from the previous stable state.

Let me design the data structures:

```c
struct reactor {
    // list of all cells
    ...
};

struct cell {
    int value;
    struct reactor *reactor;
    // for input cells: nothing special
    // for compute cells: 
    //   - which cells it depends on (inputs)
    //   - the compute function
    //   - list of callbacks
    //   - dependencies (cells that depend on this cell) for propagation
    ...
};
```

Let me think about the architecture more carefully.

A **reactor** holds all cells. When an input cell's value changes, we need to:
1. Update the input cell's value.
2. Find all compute cells that depend (transitively) on this input cell.
3. Recompute them in topological order.
4. For each compute cell, if its new value differs from old value, trigger callbacks.

Let me design the data structures:

```c
struct cell;

struct dep {
    struct cell *owner;   // the cell that owns this dep (the dependent)
    struct cell *source;  // the cell that this dep points to (the dependency)
    struct dep *next;     // next dep owned by owner
};

struct cb {
    callback_id id;
    void *func;  // wait, callback is void*
    ...
};

struct cell {
    int value;
    struct reactor *reactor;
    int type;  // INPUT or COMPUTE
    
    // For compute cells:
    compute1 compute1;
    compute2 compute2;
    struct cell *in1;  // first input
    struct cell *in2;  // second input
    
    // Dependencies: list of deps where this cell depends on others
    struct dep *deps;  // cells this cell reads from
    
    // Reverse deps: cells that depend on this cell
    struct dep *rdeps;  // reverse dependencies
    
    // Callbacks
    callback_id next_id;
    struct cb *callbacks;
};
```

Hmm, let me think about how to track dependencies. Each compute cell has a set of "source" cells it reads from. We also need reverse dependencies so we know which cells to update when a source changes.

Let me use a cleaner design.

For each cell:
- `deps`: linked list of `struct dep` where each `dep` points to a source cell that this cell reads from. We add a reverse pointer back.
- `rdeps`: linked list of `struct dep` where each `dep` points to a dependent cell.

Actually, let me keep it simpler. Let me have each cell maintain:
- A list of cells it depends on (sources).
- A list of cells that depend on it (reverse deps).

Let me define:

```c
struct dep {
    struct cell *cell;   // the other cell
    struct dep *next;    // next in list
};
```

For a compute cell, we store its sources in `sources` list. When we add a dep, we also add a reverse dep to the source's `rdeps` list.

Let me write the implementation.

```c
#include "react.h"
#include <stdlib.h>
#include <string.h>

enum cell_type { INPUT, COMPUTE1, COMPUTE2 };

struct dep {
    struct cell *cell;
    struct dep *next;
};

struct cb {
    callback_id id;
    void *u;
    callback func;
    struct cb *next;
};

struct cell {
    int value;
    struct reactor *reactor;
    enum cell_type type;
    
    // compute info
    compute1 c1;
    compute2 c2;
    struct cell *in1;
    struct cell *in2;
    
    // dependencies
    struct dep *sources;   // cells this cell reads from
    struct dep *rdeps;     // cells that read from this cell
    
    // callbacks
    callback_id next_cb_id;
    struct cb *callbacks;
};

struct reactor {
    struct cell **cells;
    size_t num_cells;
    size_t cap_cells;
};
```

Wait, but the `struct reactor` and `struct cell` are forward declared in the header. I define them in the .c file. Good.

Now let me think about the operations.

**create_reactor**: allocate a reactor.

**create_input_cell**: 
- allocate a cell
- set value = initial_value
- add to reactor's cell list
- return

**create_compute1_cell**:
- allocate a cell
- set type = COMPUTE1, c1 function, in1
- add in1 as a source dependency
- recompute value based on in1
- add to reactor
- return

**create_compute2_cell**: similar with two inputs.

**get_cell_value**: return cell->value.

**set_cell_value**:
- if new value == current value, do nothing? Actually let's think. The spec says callbacks fire when value changes in a new stable state. If the input value doesn't change, nothing propagates. Let me still handle it: set the value, then propagate.
- Actually, we should set the input value, then propagate to compute cells.

**Propagation algorithm**:
When an input changes, we need to update all affected compute cells in topological order.

One approach: BFS/DFS from the changed cell, collect all reachable compute cells, sort them in topological order, then recompute each.

But topological sorting could be complex. Alternative: repeatedly recompute until stable (no changes). But that could be inefficient and might not terminate correctly for all DAGs... Actually for a DAG, if we recompute in the right order it's fine. Let me think.

Actually, a simpler robust approach: 
1. Collect all cells reachable from the changed input (via rdeps).
2. Topologically sort them.
3. Recompute each in order.

For topological sort, since it's a DAG (assuming no cycles), we can do a DFS-based topological sort or Kahn's algorithm.

But wait, cycles? The problem says "compute in terms of each other". I'll assume no cycles (a reactive system with cycles would be problematic). Let me assume DAG.

Actually, let me think about a simpler approach that handles the propagation correctly without explicit topological sort.

**Approach: iterative recompute until stable**

```
set input value
changed = true
while changed:
    changed = false
    for each compute cell (in some order):
        new_value = compute(cell)
        if new_value != cell.value:
            cell.value = new_value
            changed = true
```

This works for DAGs but the order matters for how many iterations. In the worst case (a long chain), it takes O(n) iterations. For a basic system, this might be acceptable. But it could be inefficient.

Actually, let me think about correctness. For a DAG, if we keep recomputing until no changes, we'll reach a fixed point. The number of iterations is bounded by the longest path in the DAG. This is correct but potentially slow.

Let me do topological sort for efficiency and correctness.

**Topological sort approach**:

When set_cell_value is called:
1. Save the old values of all affected cells (or track which changed).
2. Do a traversal from the changed cell to find all affected cells.
3. Topologically sort affected cells.
4. Recompute each in order.
5. For each compute cell whose value changed, fire callbacks.

Let me use a DFS-based approach to get topological order.

Actually, let me combine: do a post-order DFS from the changed cell, which gives a topological order (reversed). Then recompute in that order.

Hmm, let me think again. Let me collect affected cells via BFS/DFS, then do topological sort.

Let me write a helper that, given a starting cell, produces a topologically ordered list of all compute cells reachable from it.

Actually, the cleanest: 
- Mark all affected cells (reachable from changed input via rdeps).
- Topologically sort affected cells.
- Recompute in topological order.

For topological sort of the affected subgraph, I can use the global reverse-dependency structure.

Let me use DFS post-order. In a DAG, post-order DFS gives reverse topological order. So if I want to recompute in topological order (sources before dependents), I process in reverse post-order.

Wait, let me be careful. Topological order: for edge u -> v (u is source, v is dependent), u comes before v. In DFS post-order, v (which is visited later, deeper) gets appended first. So post-order gives reverse topological order. Reverse of post-order = topological order.

So: DFS from the changed cell following rdeps, record post-order, then reverse to get topological order, then recompute.

Hmm wait, but the changed cell (input) already has its value set. We just need to recompute the compute cells. Let me include only compute cells in the recompute list, but traverse through all.

Let me refine:

```c
void propagate(struct cell *start) {
    // Collect affected compute cells in topological order
    // Use a stack/queue for DFS with post-order
    
    // First, gather all affected cells
    // Then topological sort
}
```

Actually, let me implement it more directly. Let me collect all affected cells first (BFS), then do a topological sort using Kahn's algorithm on the affected subgraph.

Let me think about the number of cells. It's small for a test. Let me use a simple approach.

Let me collect all affected cells into an array. Then topologically sort.

For topological sort via Kahn's algorithm:
- Compute in-degree of each affected cell (within affected subgraph).
- Actually, in-degree = number of sources that are affected.
- Queue cells with in-degree 0.
- Process, decrementing out-degrees.

Hmm, this requires building the subgraph. Let me think.

Actually simpler: since the whole reactor is a DAG, I can compute topological order of all cells once (memoize) or compute on the fly.

Let me just do a full topological sort of all cells, but that changes when cells are added... Let me recompute when needed.

Hmm, let me keep it simple and robust. Let me do the "recompute until stable" approach but smartly, OR do a proper topological sort.

Let me do the proper approach with a visited set and post-order DFS.

```c
// Collect affected cells in topological order (sources before dependents)
static void collect_topo(struct cell *cell, struct cell **list, int *count, int *cap, 
                         int *visited) {
    // DFS
}
```

Let me use a different approach. I'll do iterative DFS to get post-order.

Actually, let me just do recursive DFS for post-order. Reactor depth shouldn't be too deep for tests.

```c
static void dfs(struct cell *cell, struct cell **order, int *order_count) {
    // mark visited
    // for each rdep (dependent d of cell):
    //    if not visited: dfs(d)
    // add cell to order (post-order)
}
```

Wait, I need to be careful. Let me define:
- `rdeps` of a cell = list of cells that depend on this cell (i.e., this cell is a source for them).

So from the changed input, I follow rdeps to find direct dependents, then their rdeps, etc. This reaches all affected cells.

Post-order DFS: visit a node's children first, then add the node. This gives reverse topological order (dependents before sources). So reversing gives topological order (sources before dependents). 

Wait let me double check with example. Input I, compute C1 depends on I, compute C2 depends on C1.
- I -> C1 (I is source of C1, so C1 is rdep of I)
- C1 -> C2 (C1 is source of C2, so C2 is rdep of C1)

DFS from I:
- Visit I. Children of I (rdeps): C1.
  - Visit C1. Children of C1 (rdeps): C2.
    - Visit C2. Children: none. Add C2.
  - Add C1.
- Add I.
Post-order: [C2, C1, I].
Reverse: [I, C1, C2]. This is topological order (I before C1 before C2). 

So after reversing post-order, I recompute in that order. I is already set (input). Recompute C1, then C2.

But I should only recompute compute cells. Let me just recompute all in reversed post-order except the input (or include it, it doesn't matter since its value is already set and compute of input... well input has no compute function). Let me just recompute cells that are compute cells.

Actually, let me handle it uniformly: the reversed post-order includes the input first. I'll skip recomputing non-compute cells (or just recompute compute cells). Let me filter.

Let me now think about callbacks. When a compute cell's value changes from previous stable state to new stable state, fire its callbacks. 

So during propagation, I track for each affected compute cell whether its value changed. If it changed, fire callbacks with the new value.

Important: callbacks should be fired once per propagation, with the final value. And only if the value actually changed from the previous stable state.

Let me also consider: what if a compute cell's value oscillates? In a DAG with monotonic... no, compute functions could be non-monotonic but for a single input change, recomputing in topological order once gives the correct stable state. Since each compute cell is recomputed exactly once in topological order, and its sources are already at their final values, the result is correct. No oscillation.

Now, about firing callbacks during propagation: I need to be careful about reentrancy. If a callback modifies the system... The spec doesn't mention that. Let me fire callbacks after computing all values, or during. Let me fire them after the propagation completes, iterating over affected cells whose value changed. Actually, it's cleaner to fire after all recomputation is done. But the order of firing? Probably doesn't matter for tests. Let me fire in topological order or in callback registration order. Let me fire in registration order per cell, and process cells... hmm.

Actually, let me reconsider. Let me fire callbacks as part of the propagation, right after recomputing each cell. But to avoid issues, let me first compute all values, then fire callbacks. Let me compute all values first, then fire callbacks in a second pass.

Wait, but there's subtlety: should callbacks be fired even if the change is due to an intermediate change that later reverts? No. We compare previous stable state to new stable state. So we compare the value before propagation to the value after propagation (final). Only fire if different.

Let me structure:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->type != INPUT) return; // can only set input cells? 
    // Actually, the API set_cell_value takes a cell. Probably only input cells can be set.
    if (c->value == new_value) return; // no change
    c->value = new_value;
    
    // Collect affected compute cells in topological order
    // Recompute each, track changes
    // Fire callbacks for changed cells
}
```

Hmm wait, should set_cell_value work on compute cells? The problem says input cells have settable values. Let me assume set_cell_value is only called on input cells. But to be safe, maybe just allow it. Actually, setting a compute cell's value directly doesn't make sense. Let me just handle input cells. But I won't add a guard that breaks anything; I'll just set the value and propagate. If it's a compute cell... let me not worry. Actually, let me only propagate if it's an input cell. Hmm, but what if the test sets a compute cell? Unlikely. Let me just do the general thing: set value, propagate to rdeps.

Actually, let me reconsider. Let me make set_cell_value work generally: set the value, then propagate. For an input cell, this makes sense. Let me not special-case.

But there's a subtlety with "no change" optimization. If new_value == c->value, we return early. But what if the system was in a state where the input had been changed and we're setting it back to the same value? Edge case, ignore.

Let me now think about the "no change" for the whole propagation. Even if the input changes, some compute cells might not change. We only fire callbacks for those that change.

Let me also consider: what if a compute cell's value doesn't change but its inputs did? Then no callback. Correct.

Now, an important detail: callbacks fire based on change from previous stable state. When we call set_cell_value, we compute the new stable state. For each affected compute cell, compare final value to value before this set_cell_value call. If different, fire callbacks.

Let me store the "old value" before propagation for each affected cell, or just capture the input's old value and compare each cell's value before/after.

Let me implement:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (new_value == c->value) return;
    
    // capture old value of input
    int old = c->value;
    c->value = new_value;
    
    // collect affected compute cells in topo order
    struct cell **order = ...;
    int n = collect_affected(c, order);
    
    // recompute
    for (int i = 0; i < n; i++) {
        struct cell *cc = order[i];
        int old_val = cc->value;
        int new_val = compute(cc);
        cc->value = new_val;
        if (new_val != old_val) {
            // fire callbacks
            fire_callbacks(cc, new_val);
        }
    }
}
```

Wait, but I need to make sure the input cell is not in the order (or if it is, skip it since it's not a compute cell). Let me collect only compute cells in the order. Actually, let me collect all affected cells including input, then in the recompute loop, skip non-compute cells.

Hmm, but actually the input is processed first in topo order and it's not a compute cell so we skip it. Fine.

Let me refine the collection. I'll do DFS to get post-order of all affected cells, reverse it.

Let me write a helper that does DFS and fills an array.

```c
static int dfs_collect(struct cell *cell, struct cell **order, int *count, 
                       int *cap, struct dep **visited_marker) {
    // mark visited
    // for each rdep dependent:
    //    if not visited: dfs_collect(dependent)
    // add cell to order
}
```

I need a visited set. Let me add a `visited` flag to cells, but cells are reused across propagations. Let me use a separate mechanism. Since cells persist, I can use a flag that I reset. Or I can pass a list of affected cells and check membership.

Let me use a "generation" counter or a visited array indexed by cell. Actually, simpler: I'll allocate a visited array per propagation. But I don't have easy indexing. Let me add a visited flag to the cell struct and reset it after.

Hmm, but reentrancy... Let me use a different approach. Let me use the order array itself as the visited set (linear search) — for small systems, fine. Or use a "visited" field.

Let me add a `int visited` field to cell, and use a "clear list" to reset it after propagation. Actually, let me just track visited via a flag and reset all affected cells' flags after.

Let me restructure. I'll do:

```c
static void mark_and_collect(struct cell *cell, struct cell **order, int *count) {
    cell->visited = 1;
    for (struct dep *d = cell->rdeps; d; d = d->next) {
        if (!d->cell->visited) {
            mark_and_collect(d->cell, order, count);
        }
    }
    // post-order: add cell
    if (*count == ...) grow;
    order[(*count)++] = cell;
}
```

Then reverse the order. But wait, post-order adds cell after its dependents. So order = [C2, C1, I]. Reverse = [I, C1, C2]. Good.

But there's an issue: I add the cell in post-order, but I mark visited before recursing. Let me make sure I only add each cell once. Since I check visited before recursing and mark on entry, each cell is added exactly once. Good.

After propagation, reset visited flags for all cells in order.

Let me now also handle the recompute. After reversing order, iterate and recompute compute cells.

Wait, actually I realize I should double-check the post-order vs pre-order for topological sort.

Topological sort: we want sources before dependents. 

DFS post-order: a node is added after all its descendants (in the DFS tree) are added. Following rdeps means children are dependents. So a dependent is added before its source. Post-order = dependents-first = reverse topological. Reverse = topological (sources first). 

Let me verify again: I -> C1 -> C2.
- dfs(I): mark I. rdeps of I = {C1}. dfs(C1): mark C1. rdeps of C1 = {C2}. dfs(C2): mark C2. rdeps of C2 = {}. add C2. back to C1: add C1. back to I: add I.
- order = [C2, C1, I]. reverse = [I, C1, C2]. ✓

Now recompute: I is input, skip. C1: recompute from I. C2: recompute from C1. ✓

Great.

Now, let me also think: what if there are multiple inputs and only one changes? We only propagate from the changed input. Other inputs unchanged. Their dependent compute cells: if they only depend on the unchanged input, they won't be reached (not in rdeps of changed input). Good. If a compute cell depends on both changed and unchanged inputs, it's reached via the changed input's rdeps, and recomputed using current values of both inputs (unchanged input still has its value). Good.

Now let me also consider compute cells that depend on other compute cells transitively. Handled by DFS reaching all.

Let me also handle the case where a compute cell's value doesn't change. We skip its callbacks but still need to propagate further (its dependents might change). Wait — if this cell's value doesn't change, then its dependents' inputs don't change (from this cell), so they don't need recomputation. But we still traverse to them (DFS reaches them). When we recompute them, they'll compute the same value (since their inputs didn't change), so no change, no callback. That's fine, just slightly wasteful. But actually, we might recompute a cell whose source didn't change and get the same result — that's correct, just redundant. It's fine.

Hmm, but wait: there's a subtle issue. If a compute cell C1's value doesn't change after recomputation, but we still recompute its dependents, they'll recompute and get the same value. Fine. No correctness issue.

But actually, there's a potential issue with the DFS traversal: it always traverses all rdeps regardless of whether values change. That's fine for correctness.

Now let me think about the compute function. For COMPUTE1, value = c1(in1->value). For COMPUTE2, value = c2(in1->value, in2->value).

Let me write the compute helper:

```c
static int compute_cell(struct cell *c) {
    if (c->type == COMPUTE1) return c->c1(c->in1->value);
    if (c->type == COMPUTE2) return c->c2(c->in1->value, c->in2->value);
    return c->value; // input
}
```

Now callbacks:

```c
typedef void (*callback)(void *, int);

struct cb {
    callback_id id;
    void *u;
    callback func;
    struct cb *next;
};

callback_id add_callback(struct cell *c, void *u, callback func) {
    struct cb *cb = malloc(sizeof(*cb));
    cb->id = c->next_cb_id++;
    cb->u = u;
    cb->func = func;
    cb->next = c->callbacks;
    c->callbacks = cb;
    return cb->id;
}

void remove_callback(struct cell *c, callback_id id) {
    struct cb **pp = &c->callbacks;
    while (*pp) {
        if ((*pp)->id == id) {
            struct cb *tmp = *pp;
            *pp = tmp->next;
            free(tmp);
            return;
        }
        pp = &(*pp)->next;
    }
}
```

Fire callbacks:

```c
static void fire_callbacks(struct cell *c, int new_value) {
    for (struct cb *cb = c->callbacks; cb; cb = cb->next) {
        cb->func(cb->u, new_value);
    }
}
```

Now, when should callbacks fire? During propagation, when a cell's value changes. Let me fire after recomputing that cell (in topo order). But reentrancy: if a callback calls set_cell_value again... that would be weird. Let me not worry, but to be safe, maybe fire after all recomputation. Actually, let me fire during propagation in topo order, right after recomputing the cell. This is the natural "reactive" behavior. But there's a risk: if a callback triggers another set, the visited flags and order might be inconsistent. Let me keep it simple and fire after recomputation of each cell.

Hmm, actually, let me reconsider. The typical behavior in these exercises (this looks like the Exercism "react" exercise): callbacks fire once per set operation, for each cell whose value changed, in the order... Let me think about what order. Probably the order of the cells in the dependency graph, or registration order. Let me fire in topo order (which processes sources before dependents). Actually, wait — but the callback is about the cell's own value change. Let me fire per cell.

Let me reconsider whether to fire during or after. If I fire during propagation (right after recomputing a cell), then when I recompute a dependent cell later, its value might change, and I fire its callback. That's fine.

But there's a subtle issue with firing during: consider a cell whose value changes, we fire its callback, but then... no, each cell is recomputed once. So firing during is fine.

Actually, let me fire after the full propagation to keep it clean and avoid reentrancy issues. Let me do two passes: first recompute all, then fire callbacks for changed cells. But the order of firing across cells — let me fire in topo order (the order I recomputed them). That seems natural.

Wait, but if I fire after all recomputation, I need to remember which cells changed and their new values. Let me just store changes in the order array or recompute the comparison.

Let me do: during recompute, if changed, fire immediately. This is simplest and each cell fires once. Let me go with firing during recompute in topo order.

Hmm, but actually there's a concern: what if firing a callback modifies a cell that hasn't been recomputed yet? Then we'd have inconsistency. But the spec doesn't require callbacks to modify the system. Let me assume callbacks only read/observe. I'll fire during recompute.

Actually, you know what, let me reconsider. Let me look at the typical Exercism react test expectations. The callbacks are typically registered and then checked that they're called with the right value when the input changes. The order of callbacks across different cells is usually not strictly tested, but within a cell, registration order might matter (or reverse). Let me fire in registration order (the order they were added). Since I prepend to the list, iterating from head gives reverse registration order. Let me think about what's expected.

Hmm, for the "exercises" I recall, callbacks for a single cell are called in the order they were added. Let me maintain the list in registration order (append) so iteration is in registration order. Or reverse when adding. Let me append to keep registration order.

Actually, let me reconsider. Let me look at common implementations. In the C track for Exercism react, I believe callbacks are called in insertion order. Let me append to the list to preserve insertion order.

Wait, but I need to be careful. Let me just append.

Actually, let me reconsider the whole design. Let me look at what functions I need and make sure I handle memory.

Let me also handle destroy_reactor: free all cells (and their deps, callbacks, and the reactor's cell list).

Let me now also think: the `struct reactor` and `struct cell` are opaque. I define them in the .c file. Good.

Let me also think about whether create_compute cells should recompute immediately. Yes, when creating a compute cell, its value should be computed from its inputs. If inputs are 0 initially (default), compute with 0. Let me initialize value via compute_cell.

Let me also make sure that when a compute cell is created, its sources are added to the source list and reverse deps added to the source's rdeps.

Let me write helper:

```c
static void add_dep(struct cell *depender, struct cell *source) {
    struct dep *d = malloc(sizeof(*d));
    d->cell = source;
    d->next = depender->sources;
    depender->sources = d;
    
    struct dep *rd = malloc(sizeof(*rd));
    rd->cell = depender;
    rd->next = source->rdeps;
    source->rdeps = rd;
}
```

Now, when creating a compute cell, add_dep(cell, in1) and add_dep(cell, in2).

Let me now write the full implementation.

```c
#include "react.h"
#include <stdlib.h>

enum cell_type { INPUT, COMPUTE1, COMPUTE2 };

struct dep {
    struct cell *cell;
    struct dep *next;
};

struct cb {
    callback_id id;
    void *u;
    callback func;
    struct cb *next;
};

struct cell {
    int value;
    struct reactor *reactor;
    enum cell_type type;
    
    compute1 c1;
    compute2 c2;
    struct cell *in1;
    struct cell *in2;
    
    struct dep *sources;
    struct dep *rdeps;
    
    callback_id next_cb_id;
    struct cb *callbacks;
    
    int visited;
};

struct reactor {
    struct cell **cells;
    size_t num_cells;
    size_t cap_cells;
};
```

Wait, `struct cell` is used in `struct dep` before it's defined. Let me forward declare `struct cell;` at the top. The header already forward declares it, but my .c file includes react.h which forward declares. Good. But `struct dep` has `struct cell *cell;` — that's fine with forward declaration.

Let me write the functions.

```c
static void add_cell_to_reactor(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->cap_cells) {
        r->cap_cells = r->cap_cells ? r->cap_cells * 2 : 8;
        r->cells = realloc(r->cells, r->cap_cells * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
}
```

```c
struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(*r));
    return r;
}
```

```c
static int compute_cell(struct cell *c) {
    if (c->type == COMPUTE1) return c->c1(c->in1->value);
    if (c->type == COMPUTE2) return c->c2(c->in1->value, c->in2->value);
    return c->value;
}
```

```c
struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(*c));
    c->reactor = r;
    c->type = INPUT;
    c->value = initial_value;
    c->next_cb_id = 1;
    add_cell_to_reactor(r, c);
    return c;
}
```

```c
struct cell *create_compute1_cell(struct reactor *r, struct cell *in1, compute1 f) {
    struct cell *c = calloc(1, sizeof(*c));
    c->reactor = r;
    c->type = COMPUTE1;
    c->c1 = f;
    c->in1 = in1;
    c->next_cb_id = 1;
    add_dep(in1, c);  // hmm, order
    c->value = compute_cell(c);
    add_cell_to_reactor(r, c);
    return c;
}
```

Wait, add_dep(depender, source). Let me define add_dep(struct cell *depender, struct cell *source) and call add_dep(c, in1). Let me make it consistent.

```c
static void add_dep(struct cell *depender, struct cell *source) {
    struct dep *d = malloc(sizeof(*d));
    d->cell = source;
    d->next = depender->sources;
    depender->sources = d;
    
    struct dep *rd = malloc(sizeof(*rd));
    rd->cell = depender;
    rd->next = source->rdeps;
    source->rdeps = rd;
}
```

Call add_dep(c, in1) and add_dep(c, in2).

```c
struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2, compute2 f) {
    struct cell *c = calloc(1, sizeof(*c));
    c->reactor = r;
    c->type = COMPUTE2;
    c->c2 = f;
    c->in1 = in1;
    c->in2 = in2;
    c->next_cb_id = 1;
    add_dep(c, in1);
    add_dep(c, in2);
    c->value = compute_cell(c);
    add_cell_to_reactor(r, c);
    return c;
}
```

```c
int get_cell_value(struct cell *c) {
    return c->value;
}
```

Now set_cell_value and propagation:

```c
static int collect_count;
static struct cell **collect_order;

static void dfs(struct cell *cell) {
    cell->visited = 1;
    for (struct dep *d = cell->rdeps; d; d = d->next) {
        if (!d->cell->visited) {
            dfs(d->cell);
        }
    }
    if (collect_count == ...) grow;
    collect_order[collect_count++] = cell;
}
```

Hmm, using globals for DFS is a bit ugly but works for single-threaded. Let me use a stack-based iterative approach or pass context. Actually, recursion with globals is fine for this exercise. But let me make it cleaner by allocating an order array inside set_cell_value.

Let me allocate the order array dynamically. Since I don't know the size upfront, let me grow it. Or, I can first count affected cells, but that's two traversals. Let me just grow dynamically.

Actually, let me use a simpler approach: allocate an array sized to reactor->num_cells (max possible). That's clean.

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->value == new_value) return;
    c->value = new_value;
    
    int n = c->reactor->num_cells;
    struct cell **order = malloc(n * sizeof(struct cell *));
    int count = 0;
    
    // DFS post-order from c
    // need visited; use a local approach
    ...
    
    // reverse order
    // recompute
    ...
    
    free(order);
}
```

For DFS, I need visited tracking. Let me use the cell->visited flag and reset after. But recursion needs to fill order. Let me write a recursive helper that uses globals for order array and count.

Actually, let me just implement DFS iteratively or with a static helper. Let me use recursion with a context struct.

```c
typedef struct {
    struct cell **order;
    int count;
} dfs_ctx;

static void dfs(struct cell *cell, dfs_ctx *ctx) {
    cell->visited = 1;
    for (struct dep *d = cell->rdeps; d; d = d->next) {
        if (!d->cell->visited) {
            dfs(d->cell, ctx);
        }
    }
    ctx->order[ctx->count++] = cell;
}
```

Then in set_cell_value:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->value == new_value) return;
    c->value = new_value;
    
    int n = c->reactor->num_cells;
    struct cell **order = malloc(n * sizeof(struct cell *));
    dfs_ctx ctx = { order, 0 };
    dfs(c, &ctx);
    
    // order is post-order (dependents first). Reverse to topological.
    // recompute in topological order.
    for (int i = ctx.count - 1; i >= 0; i--) {
        struct cell *cc = order[i];
        if (cc->type == INPUT) continue;
        int old = cc->value;
        int nv = compute_cell(cc);
        if (nv != old) {
            cc->value = nv;
            fire_callbacks(cc, nv);
        }
    }
    
    // reset visited flags
    for (int i = 0; i < ctx.count; i++) {
        order[i]->visited = 0;
    }
    
    free(order);
}
```

Wait, but I fire callbacks during recompute. Let me reconsider: I recompute in topological order, and for each changed cell, fire callbacks immediately. This means a source's callback fires before its dependent's callback. That seems reasonable.

But there's a subtlety: I want to make sure I recompute even cells whose value doesn't change, so that their dependents get correct values. In the loop, I always call compute_cell(cc) which recomputes. If nv == old, I don't update or fire, but I did compute. Actually, if nv == old, cc->value stays the same (it's already old). So dependents will see the correct value. Good.

Wait, but if nv != old, I set cc->value = nv. If nv == old, I leave cc->value = old (unchanged). Good.

Actually, let me simplify: always set cc->value = nv (compute always). Then compare old vs nv to decide callback.

```c
for (int i = ctx.count - 1; i >= 0; i--) {

Time is up. Stop thinking and write the final answer now.