Let me analyze this task. I need to implement a basic reactive system in C. Let me understand the requirements:

1. **Reactor** - a container that holds cells
2. **Input cells** - cells with settable values
3. **Compute cells** - cells with values computed from other cells
4. **Value propagation** - when an input value changes, it propagates to compute cells
5. **Callbacks** - compute cells can register change notification callbacks

Let me think about the data structures:

```c
struct reactor {
    // list of all cells
    // ...
};

struct cell {
    int value;
    struct reactor *reactor;
    
    // For input cells
    // For compute cells
    // dependencies (cells that this cell depends on)
    // dependents (cells that depend on this cell)
    
    // callback info
};
```

Let me think about the design more carefully.

A reactor contains cells. Each cell has a value. Input cells can have their values set. Compute cells have values computed from their input cells.

When an input cell's value changes:
1. We need to find all compute cells that depend (transitively) on this input cell
2. Recompute their values
3. If a compute cell's value changes from its previous stable state, call its callbacks

Let me think about the data structures:

```c
struct cell {
    struct reactor *r;
    int value;
    
    // For compute cells: the function to compute and the input cells
    // We'll store inputs and a function pointer
    
    // dependencies: list of input cells this cell reads from
    // dependents: list of cells that read from this cell
    
    // callbacks
};
```

Let me design a clean implementation.

```c
#include "react.h"
#include <stdlib.h>
#include <string.h>

struct cell;

// A cell can be an input cell or a compute cell
struct cell {
    struct reactor *r;
    int value;
    int is_input;
    
    // For compute cells
    compute1 fun1;
    compute2 fun2;
    struct cell *in1;
    struct cell *in2;
    
    // dependencies: cells that this cell's value depends on
    struct cell **deps;
    int n_deps;
    
    // dependents: cells that depend on this cell
    struct cell **deps_rev;
    int n_deps_rev;
    
    // For change propagation
    int dirty;
    int evaluated;
    
    // callbacks
    struct callback *callbacks;
    int n_callbacks;
};

struct callback {
    callback_id id;
    void *context;
    callback func;
    int active;
};

struct reactor {
    struct cell **cells;
    int n_cells;
    int cap_cells;
    
    callback_id next_callback_id;
};
```

Hmm, let me think about the propagation algorithm.

When `set_cell_value` is called on an input cell:
1. Save the old value
2. Set the new value
3. Propagate changes to compute cells

For propagation, I need to do a topological sort or use a worklist algorithm.

Let me use a worklist approach:
1. Mark the input cell as changed
2. Add all dependents to a worklist
3. Process the worklist: for each cell, recompute its value from its dependencies
4. If the value changed, mark it and add its dependents to the worklist
5. After the worklist is empty, call callbacks for cells whose value changed

Actually, let me think about this more carefully. The key requirement is:

"Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state."

So I need to:
1. Update all values to reach a new stable state
2. For each compute cell, compare its new value with its old value
3. If changed, call its callbacks

Let me think about the algorithm:

```
set_cell_value(cell, new_value):
    if cell is not input: error (or just return)
    old_value = cell.value
    if new_value == old_value:
        return  // no change, no propagation needed
    cell.value = new_value
    
    // Now propagate
    // Use a worklist
    worklist = []
    add all dependents of cell to worklist
    mark them as "need evaluation"
    
    while worklist not empty:
        current = worklist.pop()
        if current is already evaluated in this round:
            continue
        new_val = recompute(current)
        if new_val != current.value:
            current.value = new_val
            mark current as changed
            add all dependents of current to worklist
        mark current as evaluated
    
    // Now call callbacks for changed cells
    for each changed cell:
        for each callback in cell.callbacks:
            callback.func(callback.context, cell.value)
```

Wait, there's a subtlety. A cell might be added to the worklist multiple times. I need to make sure I only evaluate it once per round, but I need to evaluate it with the latest values of its dependencies.

Let me use a topological approach. Actually, let me think about whether a simple worklist with "evaluate once" works.

The issue is: if cell A depends on B and C, and both B and C are in the worklist. If I process B first, then process A (using the updated B), then process C, then... A is already processed with the old C value. That's a problem.

So I need to ensure that all of a cell's dependencies are evaluated before the cell itself. This is where topological ordering matters.

One approach: use a "dirty" flag. A cell is only evaluated when all its dependencies are up to date.

Let me think about a cleaner approach using topological sort.

Actually, since the dependency graph is a DAG (Directed Acyclic Graph), I can do a topological sort. But the graph changes over time... Actually no, the structure of the graph (which cells depend on which) doesn't change. Only values change. So I can compute a topological order once when the reactor is created (or lazily).

Wait, but cells are created over time. Let me think.

Actually, let me use a simpler approach that handles the ordering correctly:

**Approach: iterative evaluation with dirty tracking**

```
set_cell_value(cell, new_value):
    if not cell.is_input: return
    if new_value == cell.value: return  // hmm, should we still propagate? No, if value doesn't change, no need.
    
    // Record old values for all cells we'll touch
    cell.value = new_value
    
    // Worklist-based propagation
    // We need to recompute compute cells in topological order
    
    // Mark the input as needing re-evaluation of dependents
    queue = [cell]
    while queue not empty:
        c = queue.pop_front()
        for each dependent d of c:
            recompute d
            if d.value changed:
                add d to queue (after all its deps are done)
```

Hmm, the ordering issue remains. Let me think about the "evaluate once when all deps ready" approach.

**Approach: evaluate when all dependencies are clean**

Each compute cell has a flag `dirty` indicating it might need recomputation.

Actually, let me use this well-known approach:

```
// For each compute cell, track whether its value is "current" (matches its dependencies)
// A cell is current if all its dependencies are current and its value matches the computed value

set_cell_value(input, new_value):
    input.value = new_value
    // Propagate
    // Use a queue but re-add cells when their dependencies change
    queue = [input]
    while queue not empty:
        c = queue.pop()
        for d in c.dependents:
            new_val = d.compute()
            if new_val != d.value:
                d.value = new_val
                queue.push(d)
```

Wait, this still has the ordering problem. Let me reconsider.

Consider: A -> B, A -> C, B -> D, C -> D. (D depends on B and C)

If I set A:
- queue = [A]
- pop A, dependents = [B, C]
  - recompute B: B changes, queue = [B]
  - recompute C: C changes, queue = [B, C]
- pop B, dependents = [D]
  - recompute D: uses B (new) and C (old), D changes, queue = [C, D]
- pop C, dependents = [D]
  - recompute D: uses B (new) and C (new), D changes again, queue = [D, D]
- pop D, dependents = []
- pop D, dependents = []

So D gets recomputed twice, but the final value is correct because the last recomputation uses the latest values. The issue is just efficiency and the fact that D's callback might be called multiple times if I'm not careful.

But wait, D's value ends up correct. The problem is only if I call callbacks during propagation. Let me separate: first propagate to get final values, then call callbacks.

Actually, the double-computation of D is wasteful but not incorrect. However, there's a subtle issue: what if recomputing D the first time gives value X, and the second time gives value Y. If I only track "did D change from its old value", I might get confused.

Let me just do it correctly with topological ordering.

**Approach: topological sort**

Since the graph structure is fixed (cells don't get added/removed from the dependency graph after creation), I can compute a topological order.

Actually, let me reconsider. When is a cell added to the graph? When a compute cell is created, it references input cells. So the graph edges are fixed at creation time.

Let me maintain a topological order of all cells in the reactor. When a new cell is created, insert it into the order. Actually, since a compute cell only depends on already-created cells, I can just append it to the topological order (assuming cells are created in a valid order). But the tests might create cells in any order... Actually, a compute cell needs its input cells to exist first (they're passed as arguments), so by the time a compute cell is created, its dependencies already exist. So appending in creation order gives a valid topological order! 

Wait, is that guaranteed? `create_compute1_cell(reactor, cell1, fun)` - cell1 must already exist. `create_compute2_cell(reactor, cell1, cell2, fun)` - both must exist. So yes, dependencies are always created before dependents. Creation order is a valid topological order.

So I can maintain cells in creation order, which is a valid topological order. Then propagation is simple:

```
set_cell_value(input, new_value):
    input.value = new_value
    // Recompute all compute cells in topological order
    for each cell c in reactor in topological order:
        if c is compute cell:
            new_val = c.compute()
            if new_val != c.value:
                // record that c changed
                c.value = new_val
    // Call callbacks for changed cells
```

Wait, but this recomputes ALL compute cells every time, even those not affected. That's inefficient but correct. For a "basic" reactive system, this might be acceptable. But let me think if there's a cleaner way.

Actually, recomputing all cells is O(n) per set, which might be fine for tests. But let me do it more efficiently with the worklist approach but correctly.

Hmm, let me reconsider the worklist approach with proper ordering.

Actually, the cleanest correct approach: maintain topological order, and on set, only recompute cells that are "downstream" of the changed cell.

Let me combine: use topological order but skip cells whose dependencies didn't change.

```
set_cell_value(input, new_value):
    if input.value == new_value: return
    input.value = new_value
    
    changed = [input]  // cells whose value changed this round
    // Actually track which cells need re-evaluation
    
    // Process in topological order
    for each cell c in reactor (topological order):
        if c is input cell: continue
        // recompute c
        new_val = c.compute()
        if new_val != c.value:
            c.value = new_val
            // c changed
    
    // callbacks
```

This recomputes all compute cells. To optimize, I can check if any dependency changed. But for correctness, recomputing all is fine.

Actually, let me think about whether recomputing all cells in topo order is truly correct. Yes:
- We process cells in topological order.
- When we process cell c, all its dependencies have already been processed (they're earlier in topo order).
- So c's dependencies have their final values.
- c is recomputed correctly.
- c's value is final when we move on.

Great, this is correct.

For the callback part: "Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state."

So I need to know each compute cell's value before the set, and after. If different, call callbacks.

Let me track old values. Since I'm recomputing in topo order, I can capture the "before" state.

Actually, let me capture before values for all cells at the start:

```
set_cell_value(input, new_value):
    if input.value == new_value: return  // Hmm, but should callbacks fire? No, value didn't change.
    
    // Save old values of all compute cells? Or just track changes.
    
    input.value = new_value
    
    // Collect old values
    // Actually, let me just track which cells change.
    
    for each cell c in reactor (topological order):
        if c is compute cell:
            old_val = c.value
            new_val = c.compute()
            if new_val != old_val:
                c.value = new_val
                // schedule callbacks for c
                schedule_callback(c)
    
    // fire callbacks
```

Wait, but there's a subtlety. A cell's value might change multiple times during propagation but we only care about the final change from the previous stable state. Since I recompute in topo order and each cell is computed once (using final dependency values), each cell's value is computed once per set operation. So old_val (before this set) vs new_val (after this set) correctly captures the change from previous stable state to new stable state.

Hmm wait, but is that true? Let me reconsider. In topo order, each compute cell is computed exactly once. Its dependencies are computed before it and have their final values (from this set operation). So yes, each cell is computed exactly once per set, and old vs new correctly captures the change.

But wait, what about the input cell itself? Input cells don't have callbacks (only compute cells do, per the spec: "compute cells should allow for registering change notification callbacks"). Let me re-read.

"In addition, compute cells should allow for registering change notification callbacks. Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state."

So callbacks are on compute cells. Good.

Let me now think about the "if input.value == new_value: return" optimization. If the value doesn't change, there's no propagation needed, and no cell's value changes, so no callbacks. So returning early is correct. But wait, what if the input's value is the same but... no, if input value is unchanged, nothing changes. So early return is fine. Actually, let me be careful: the spec says "when an input value is changed". If it's not changed, we can skip. Let me keep the early return for efficiency but it's an optimization.

Hmm, actually, let me reconsider. What if set is called with the same value? The tests might expect no callbacks. Early return handles that. Good.

Now, let me think about the compute function. For a compute1 cell:
```
new_val = fun1(in1.value)
```
For a compute2 cell:
```
new_val = fun2(in1.value, in2.value)
```

Now let me think about the data structures and memory management.

Let me define:

```c
struct cb {
    callback_id id;
    void *context;
    callback func;
    int removed;  // flag for lazy deletion
};

struct cell {
    struct reactor *r;
    int value;
    int is_input;
    
    // compute cell info
    compute1 fun1;
    compute2 fun2;
    struct cell *in1;
    struct cell *in2;
    
    // dependents: cells that depend on this cell
    struct cell **deps_rev;
    int n_deps_rev;
    int cap_deps_rev;
    
    // callbacks
    struct cb *cbs;
    int n_cbs;
    int cap_cbs;
    
    // For propagation
    int dirty;  // maybe not needed with topo approach
};

struct reactor {
    struct cell **cells;
    int n_cells;
    int cap_cells;
    callback_id next_cb_id;
};
```

Wait, do I even need the `deps_rev` (dependents) list if I use the topo-order recompute-all approach? No! With topo-order recompute-all, I just iterate over all cells. I don't need dependents lists. That simplifies things.

But recompute-all is O(n) per set. For a "basic" system, that's probably fine. Let me think if there are performance concerns in tests... Probably not for basic tests. But let me consider doing it more efficiently with dependents lists and a worklist, to be safe.

Actually, let me reconsider. The topo-order approach with recompute-all is simplest and correct. Let me go with that but maybe optimize later if needed.

Hmm, but actually there might be a subtle issue with recompute-all: what if a compute cell depends on another compute cell that depends on an input, and there are cycles? The spec implies a DAG (reactive systems are DAGs). If there's a cycle, topo order doesn't exist. But we're told it's a basic reactive system, so no cycles. And creation order guarantees no cycles (dependencies created before dependents).

Wait, actually, can there be a cycle? If cell A is a compute cell depending on cell B, and cell B is a compute cell depending on cell A... but B can't depend on A if A doesn't exist yet when B is created. And A is created after B (since A depends on B). So B is created first, then A. But A depends on B, and B depends on A - contradiction since B was created before A and can't depend on A (A didn't exist). So no cycles possible. 

So creation order = topological order. Let me just store cells in creation order and iterate.

Let me now also think: do I need to handle the case where `set_cell_value` is called on a compute cell? The spec says input cells have settable values. Calling set on a compute cell is undefined. Let me just handle input cells and ignore (or error on) compute cells. I'll just check is_input.

Now, let me write the code.

```c
#include "react.h"
#include <stdlib.h>

struct cb {
    callback_id id;
    void *context;
    callback func;
    int active;
};

struct cell {
    struct reactor *r;
    int value;
    int is_input;
    
    compute1 fun1;
    compute2 fun2;
    struct cell *in1;
    struct cell *in2;
    
    struct cb *cbs;
    int n_cbs;
    int cap_cbs;
};

struct reactor {
    struct cell **cells;
    int n_cells;
    int cap_cells;
    callback_id next_cb_id;
};
```

Now the functions:

```c
struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(*r));
    return r;
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (int i = 0; i < r->n_cells; i++) {
        struct cell *c = r->cells[i];
        free(c->cbs);
        free(c);
    }
    free(r->cells);
    free(r);
}
```

Wait, I need to be careful about freeing order. Let me free cells then the cells array then the reactor.

```c
struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(*c));
    c->r = r;
    c->value = initial_value;
    c->is_input = 1;
    r->cells = realloc(r->cells, (r->n_cells + 1) * sizeof(*r->cells));
    r->cells[r->n_cells++] = c;
    return c;
}
```

Hmm, I should check for NULL from calloc/realloc. Let me add error handling but keep it simple. Actually, for robustness, let me handle allocation failures minimally.

```c
struct cell *create_compute1_cell(struct reactor *r, struct cell *in1, compute1 fun) {
    struct cell *c = calloc(1, sizeof(*c));
    c->r = r;
    c->is_input = 0;
    c->fun1 = fun;
    c->in1 = in1;
    c->value = fun(in1->value);
    r->cells = realloc(r->cells, (r->n_cells + 1) * sizeof(*r->cells));
    r->cells[r->n_cells++] = c;
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2, compute2 fun) {
    struct cell *c = calloc(1, sizeof(*c));
    c->r = r;
    c->is_input = 0;
    c->fun2 = fun;
    c->in1 = in1;
    c->in2 = in2;
    c->value = fun(in1->value, in2->value);
    r->cells = realloc(r->cells, (r->n_cells + 1) * sizeof(*r->cells));
    r->cells[r->n_cells++] = c;
    return c;
}
```

```c
int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (!c->is_input) return;
    if (c->value == new_value) return;
    c->value = new_value;
    
    // Propagate: recompute all compute cells in topo order
    for (int i = 0; i < c->r->n_cells; i++) {
        struct cell *cell = c->r->cells[i];
        if (cell->is_input) continue;
        int new_val;
        if (cell->fun1) {
            new_val = cell->fun1(cell->in1->value);
        } else {
            new_val = cell->fun2(cell->in1->value, cell->in2->value);
        }
        if (new_val != cell->value) {
            cell->value = new_val;
            // fire callbacks
            for (int j = 0; j < cell->n_cbs; j++) {
                if (cell->cbs[j].active) {
                    cell->cbs[j].func(cell->cbs[j].context, new_val);
                }
            }
        }
    }
}
```

Wait, there's an issue with firing callbacks during the loop. If I fire callbacks while iterating, and a callback modifies the reactor... but that's an edge case. Let me think.

Actually, the order of callback firing might matter for tests. Let me think about what order callbacks should be fired. Probably in the order the cells are computed (topological order). And within a cell, in the order callbacks were added.

But there's a subtle issue: if I fire callbacks during the propagation loop, and a callback triggers something... Let me just fire them after computing all values to be safe. Actually, let me reconsider.

Hmm, let me reconsider the whole approach. Let me separate propagation from callback firing:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (!c->is_input) return;
    if (c->value == new_value) return;
    c->value = new_value;
    
    // Propagate: recompute all compute cells in topo order
    for (int i = 0; i < c->r->n_cells; i++) {
        struct cell *cell = c->r->cells[i];
        if (cell->is_input) continue;
        int new_val;
        if (cell->fun1) {
            new_val = cell->fun1(cell->in1->value);
        } else {
            new_val = cell->fun2(cell->in1->value, cell->in2->value);
        }
        if (new_val != cell->value) {
            cell->value = new_val;
        }
    }
    
    // Now fire callbacks for cells that changed
    for (int i = 0; i < c->r->n_cells; i++) {
        struct cell *cell = c->r->cells[i];
        // Hmm, but I don't track which cells changed here
    }
}
```

The problem is I need to track which cells changed. Let me use a flag.

Actually, let me reconsider. Let me track changes during propagation with a flag, then fire callbacks after.

But wait, there's still the issue of firing callbacks potentially modifying things. Let me think about whether firing after is better.

If I fire after propagation:
- All cells have their final values.
- I iterate and for each cell that changed, fire callbacks.

This is cleaner. Let me use a `changed` flag or just recompute old values.

Hmm, but I need old values to determine change. Let me use a flag set during propagation.

```c
void set_cell_value(struct cell *c, int new_value) {
    if (!c->is_input) return;
    if (c->value == new_value) return;
    c->value = new_value;
    
    // Propagate: recompute all compute cells in topo order
    for (int i = 0; i < c->r->n_cells; i++) {
        struct cell *cell = c->r->cells[i];
        if (cell->is_input) continue;
        int new_val;
        if (cell->fun1) {
            new_val = cell->fun1(cell->in1->value);
        } else {
            new_val = cell->fun2(cell->in1->value, cell->in2->value);
        }
        if (new_val != cell->value) {
            cell->value = new_val;
            cell->changed = 1;
        }
    }
    
    // Now fire callbacks for cells that changed
    for (int i = 0; i < c->r->n_cells; i++) {
        struct cell *cell = c->r->cells[i];
        if (cell->changed) {
            cell->changed = 0;
            for (int j = 0; j < cell->n_cbs; j++) {
                if (cell->cbs[j].active) {
                    cell->cbs[j].func(cell->cbs[j].context, cell->value);
                }
            }
        }
    }
}
```

I need to add a `changed` flag to the cell struct. Let me add it.

Actually, I realize I should double check: should callbacks be fired with the new value? Yes: "Call a cell's callbacks when the cell's value in a new stable state has changed". The callback signature is `void (*callback)(void *, int)` - the int is the new value. So fire with cell->value (the new value). Good.

Now, add_callback:

```c
callback_id add_callback(struct cell *c, void *context, callback cb) {
    if (c->is_input) return -1;  // input cells can't have callbacks? 
    // Actually, the spec says compute cells. But let me allow it anyway? 
    // The header doesn't restrict. But logically only compute cells change.
    // Let me allow it but it'll never fire for input cells since we don't fire for inputs.
    
    struct cb *newcbs = realloc(c->cbs, (c->n_cbs + 1) * sizeof(*newcbs));
    if (!newcbs) return -1;
    c->cbs = newcbs;
    c->cbs[c->n_cbs].id = c->r->next_cb_id++;
    c->cbs[c->n_cbs].context = context;
    c->cbs[c->n_cbs].func = cb;
    c->cbs[c->n_cbs].active = 1;
    return c->cbs[c->n_cbs++].id;
}
```

Wait, callback_id is `typedef int callback_id;`. So it's an int. Let me use -1 for error, and start ids at 0 or 1. Let me start at 0. Actually, let me use a counter starting at 0. Hmm, but if I return the id, and it could be -1 for error... Let me just use incrementing ids starting from 0.

Actually, let me reconsider. Let me start next_cb_id at 0 and increment. So first callback gets id 0.

remove_callback:

```c
void remove_callback(struct cell *c, callback_id id) {
    for (int j = 0; j < c->n_cbs; j++) {
        if (c->cbs[j].id == id) {
            c->cbs[j].active = 0;
            return;
        }
    }
}
```

I use lazy deletion (mark as inactive). This is safe because during callback firing I check `active`. But wait, if I mark as inactive during firing and the callback removes itself... Let me think.

Actually, there's a subtlety with removing callbacks during firing. If a callback removes another callback that's about to be fired in the same batch, should it be fired? Let me not worry about that edge case for now. The `active` flag handles it: if removed before firing, it won't fire. If removed during firing (by a previously-fired callback), it depends on order.

Hmm, let me reconsider lazy deletion vs active removal. During the callback firing loop, I iterate over cbs. If a callback removes itself or another callback, the active flag handles it. But if I iterate by index and a callback removes an earlier one, that's fine. If it removes a later one, the active flag prevents it from firing. Good.

But there's a memory concern: I never actually free the removed callback entries. They stay as inactive. That's a minor memory leak over time but acceptable for a basic system. Actually, let me reconsider - the reactor is destroyed at the end, so it's fine.

Wait, actually there might be an issue. Let me reconsider whether to do active removal or actual removal. Active removal is simpler and avoids index issues during iteration. Let me keep active removal.

Now let me reconsider the propagation. I'm recomputing all compute cells. But there's a subtle correctness issue: what if a compute cell's value depends on an input that hasn't been set yet? No, all cells are created with initial values, so they're all valid.

Let me also reconsider: the `changed` flag approach. When I recompute all cells, I set `changed=1` for cells whose value changed. Then I fire callbacks. This correctly captures "changed from previous stable state" because each cell is computed once with final dependency values.

Wait, but here's a subtle issue. Consider a cell X that depends on input A. When I set A, X is recomputed. If X's value changes, X.changed = 1. Good. Now consider cell Y that depends on X. Y is recomputed after X (topo order). Y uses X's new value. If Y changes, Y.changed = 1. Good.

But what about a cell Z that depends on X but is BEFORE X in topo order? That can't happen because Z depends on X means Z is created after X (X must exist first). So X comes before Z in creation order = topo order. Good.

So the topo-order recompute is correct.

Let me reconsider the early return `if (c->value == new_value) return;`. Is this correct? If the input value doesn't change, no compute cell's value changes, so no callbacks fire. Correct. But wait, what if some compute cells already have values that would change? No - if the input value is the same as before, then all compute cells compute the same values as before (deterministic functions). So no changes. Correct.

Hmm wait, but actually there's a subtle issue. What if a compute cell's value was manually... no, compute cells don't have setters. Their values are always derived. So if input doesn't change, nothing changes. Early return is correct.

Now, let me reconsider memory management for the cells array. Using realloc in a loop is O(n^2) total but fine for small n. Let me keep it simple.

Let me also handle the case where `fun1` or `fun2` could be null for input cells. Input cells have both null. I check `is_input` first, so I skip input cells in propagation. Good.

Wait, in the propagation loop, I check `if (cell->is_input) continue;`. Then for compute cells, I check `if (cell->fun1)`. Since compute cells have either fun1 or fun2 set (not both, not neither), this works. Let me make sure create functions set exactly one.

Let me also double-check: in create_compute1_cell, I set c->fun1 = fun. In create_compute2_cell, I set c->fun2 = fun. Good.

Now, let me reconsider the ordering of callback firing. The spec doesn't specify order explicitly, but tests might check. Let me fire in topological order (creation order), and within a cell, in insertion order. This seems natural.

Hmm, but actually, let me reconsider. Some reactive systems fire callbacks in a specific order. Let me think about what the test expects. Without seeing tests, I'll go with creation order (which is topo order). This is the most natural.

Actually wait, I want to reconsider the whole approach once more. Let me think about whether recompute-all is what the tests expect, or if they expect some other behavior.

The key behaviors:
1. Input cells store values.
2. Compute cells derive values from inputs.
3. Setting an input propagates to compute cells.
4. Callbacks fire when a compute cell's value changes.

My approach handles all these. Let me also make sure get_cell_value returns current value, and compute cells update correctly.

Let me reconsider one thing: the spec says "call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state." This means if I set A, and through propagation B changes and C changes, both B and C callbacks fire. My approach does this. Good.

Also, "in a new stable state" - this handles the case where a cell changes multiple times during propagation but settles at a final value. My approach computes each cell once (in topo order), so the value is already the final stable value. And I compare with the previous value. So if it changed at all, callback fires. Good.

Wait, but there's a subtle case: what if a cell's value changes during propagation but then changes back to the original by the end? With topo-order single-computation, this can't happen - each cell is computed once with final values. So the value is definitively the final value, compared to the previous. If they differ, callback fires. This is the correct interpretation.

But hold on, is single-computation-in-topo-order always giving the "stable state"? Let me think. In a DAG, processing in topological order and computing each cell once from its (already-final) dependencies gives each cell its correct final value. Yes, this is the stable state. Good.

Let me now also think: what if there are multiple input cells and I set one? Only cells downstream of that input change. My recompute-all recomputes everything, but only downstream cells actually change (since upstream inputs unchanged means their compute cells compute same values). So no spurious callbacks. Good. Actually, this is a nice property of recompute-all: it's self-correcting.

Alright, let me also reconsider: should I fire callbacks even for the case where the value is recomputed to the same value? No, only if changed. My `changed` flag handles this.

Now let me also think about whether I should fire callbacks during or after propagation. Let me think about a potential issue with firing during propagation: if a callback for cell B modifies input A (via set_cell_value), that would cause nested propagation. This is a complex edge case. Firing after propagation avoids this (mostly). But actually, even firing after, a callback could modify A. But that's the callback's responsibility. Let me fire after propagation to keep it clean.

Actually, wait. Let me reconsider. There's a classic issue: if callbacks fire during propagation, and a callback changes a value, the propagation might need to continue. But if I fire after, and a callback changes a value, that change isn't propagated within the same set call. 

Hmm, this is a design decision. Let me think about what's expected. The spec says "Implement updates so that when an input value is changed, values propagate to reach a new stable system state." and "Call a cell's callbacks when the cell's value in a new stable state has changed."

So the sequence is: (1) propagate to stable state, (2) then callbacks fire. This suggests firing after propagation. Let me go with firing after.

But actually, there's a subtlety. If callbacks fire after and a callback itself changes values, that's a separate update. The test probably doesn't do this. Let me keep it simple: propagate, then fire callbacks.

Hmm, but actually, I realize there might be an issue with firing after propagation in terms of the value passed to callbacks. If a callback changes a value during the firing phase, subsequent callbacks in the same batch see... hmm, this gets complicated. Let me just fire in order and not worry about nested changes.

Let me reconsider: maybe firing during propagation (immediately when a cell's value is set to its new value) is more standard for reactive systems. But the issue is the ordering and the "stable state" concept.

Let me go with: propagate to stable state (recompute all in topo order), then fire callbacks for changed cells. This matches the spec's phrasing about "new stable state."

Actually, you know what, let me reconsider this more carefully by thinking about potential test scenarios.

Test scenario: 
- Create input A (value 1)
- Create compute cell B = A + 1 (value 2)
- Add callback to B
- Set A = 5
- Expect: B's value becomes 6, callback fires with value 6

My approach: set A=5, recompute B = 5+1 = 6, changed, fire callback with 6. 

Test scenario with callbacks firing order:
- Create input A, B
- Create compute C = A + B
- Add callbacks to C
- Set A
- Callback fires

Fine.

Let me think about a more complex scenario:
- Input A (1), B (1)
- C = A + B (2)
- D = C * 2 (4)
- Callbacks on C and D
- Set A = 3
- C = 3 + 1 = 4 (changed from 2), D = 4*2 = 8 (changed from 4)
- Both callbacks fire.

My approach: recompute C = 4 (changed), recompute D = 8 (changed). Then fire callbacks: C's callback with 4, D's callback with 8. 

Now let me write the complete code.

Actually, let me reconsider the data structure for callbacks and whether `active` flag is the best. Let me use a simpler approach where I actually remove from the array... no, active flag is fine and avoids index issues.

Let me also reconsider: the callback_id type is int. Let me make next_cb_id start at 0.

Let me also handle the edge case in add_callback where the cell might be an input cell. The spec says compute cells have callbacks. But let me allow add_callback on any cell (it just won't fire for input cells since we skip them in propagation). Actually, to be safe, let me just allow it. If a test adds a callback to an input cell and sets it, my code skips input cells in propagation, so no callback fires. That might be wrong if the test expects it. But the spec clearly says compute cells. Let me follow the spec.

Hmm, wait. Let me re-read: "In addition, compute cells should allow for registering change notification callbacks." This says compute cells should allow it. It doesn't say input cells shouldn't. But logically, input cells don't have "change notifications" in the same way. Let me just allow add_callback on any cell but only fire for compute cells. Actually, let me fire for any cell that changes. But input cells only change via set_cell_value, and I skip them in the propagation loop. So their callbacks never fire. 

Actually, let me reconsider. Should I fire callbacks for input cells when their value is set? The spec says compute cells. Let me not fire for input cells. But let me still allow add_callback on input cells (returning a valid id) in case a test does it. It just won't fire.

Wait, but if I skip input cells in the propagation loop entirely, their callbacks won't fire. That's consistent with "compute cells should allow callbacks."

OK here's my final design. Let me also think about thread safety - not required.

Let me write the code now.

```c
#include "react.h"
#include <stdlib.h>

struct cb {
    callback_id id;
    void *context;
    callback func;
    int active;
};

struct cell {
    struct reactor *r;
    int value;
    int is_input;
    int changed;

    compute1 fun1;
    compute2 fun2;
    struct cell *in1;
    struct cell *in2;

    struct cb *cbs;
    int n_cbs;
    int cap_cbs;
};

struct reactor {
    struct cell **cells;
    int n_cells;
    int cap_cells;
    callback_id next_cb_id;
};

struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(*r));
    return r;
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (int i = 0; i < r->n_cells; i++) {
        struct cell *c = r->cells[i];
        free(c->cbs);
        free(c);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    if (!r) return NULL;
    struct cell *c = calloc(1, sizeof(*c));
    if (!c) return NULL;
    c->r = r;
    c->value = initial_value;
    c->is_input = 1;
    r->cells = realloc(r->cells, (r->n_cells + 1) * sizeof(*r->cells));
    if (!r->cells) { free(c); return NULL; }
    r->cells[r->n_cells++] = c;
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in1, compute1 fun) {
    if (!r) return NULL;
    struct cell *c = calloc(1, sizeof(*c));
    if (!c) return NULL;
    c->r = r;
    c->is_input = 0;
    c->fun1 = fun;
    c->in1 = in1;
    c->value = fun ? fun(in1->value) : 0;
    r->cells = realloc(r->cells, (r->n_cells + 1) * sizeof(*r->cells));
    if (!r->cells) { free(c); return NULL; }
    r->cells[r->n_cells++] = c;
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2, compute2 fun) {
    if (!r) return NULL;
    struct cell *c = calloc(1, sizeof(*c));
    if (!c) return NULL;
    c->r = r;
    c->is_input = 0;
    c->fun2 = fun;
    c->in1 = in1;
    c->in2 = in2;
    c->value = fun ? fun(in1->value, in2->value) : 0;
    r->cells = realloc(r->cells, (r->n_cells + 1) * sizeof(*r->cells));
    if (!r->cells) { free(c); return NULL; }
    r->cells[r->n_cells++] = c;
    return c;
}

int get_cell_value(struct cell *c) {
    return c ? c->value : 0;
}

void set_cell_value(struct cell *c, int new_value) {
    if (!c || !c->is_input) return;
    if (c->value == new_value) return;
    c->value = new_value;

    struct reactor *r = c->r;
    // Propagate: recompute all compute cells in topological (creation) order.
    for (int i = 0; i < r->n_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->is_input) continue;
        int new_val;
        if (cell->fun1) {
            new_val = cell->fun1(cell->in1->value);
        } else {
            new_val = cell->fun2(cell->in1->value, cell->in2->value);
        }
        if (new_val != cell->value) {
            cell->value = new_val;
            cell->changed = 1;
        }
    }

    // Fire callbacks for cells that changed.
    for (int i = 0; i < r->n_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->changed) {
            cell->changed = 0;
            for (int j = 0; j < cell->n_cbs; j++) {
                if (cell->cbs[j].active) {
                    cell->cbs[j].func(cell->cbs[j].context, cell->value);
                }
            }
        }
    }
}

callback_id add_callback(struct cell *c, void *context, callback cb) {
    if (!c) return -1;
    struct cb *nb = realloc(c->cbs, (c->n_cbs + 1) * sizeof(*nb));
    if (!nb) return -1;
    c->cbs = nb;
    c->cap_cbs = c->n_cbs + 1;
    c->cbs[c->n_cbs].id = c->r ? c->r->next_cb_id++ : 0;
    c->cbs[c->n_cbs].context = context;
    c->cbs[c->n_cbs].func = cb;
    c->cbs[c->n_cbs].active = 1;
    return c->cbs[c->n_cbs++].id;
}

void remove_callback(struct cell *c, callback_id id) {
    if (!c) return;
    for (int j = 0; j < c->n_cbs; j++) {
        if (c->cbs[j].id == id) {
            c->cbs[j].active = 0;
            return;
        }
    }
}
```

Wait, I have `cap_cbs` declared but not really used meaningfully. Let me keep it for cleanliness or remove it. Let me remove it to keep things simple. Actually, let me keep the struct minimal.

Let me reconsider the `changed` field. I set it during propagation and reset it after firing. But what if a cell is computed, changed, and then... no, each cell is computed once per set. So `changed` is set at most once per set. Good.

But wait, there's an issue. I reset `changed = 0` in the second loop. But between sets, `changed` should be 0. Let me make sure it's initialized to 0 (calloc does this). And after each set, it's reset. Good.

Hmm, actually, let me reconsider. Is there any case where a cell's value changes but I don't set changed? No, I set changed whenever new_val != cell->value. Good.

Is there a case where I set changed but the value didn't actually change? No, I only set changed when new_val != cell->value. Good.

Let me reconsider the callback firing order once more. I fire in creation order (topo order). Within a cell, in insertion order. This should be fine.

But wait, I want to double-check the scenario where a callback should fire with the correct value. When I fire, I pass `cell->value` which is the new (final) value. Good.

Now, let me reconsider: what if a callback, when fired, calls set_cell_value on an input? This would cause nested propagation. The outer propagation has already finished (we're in the firing loop). The nested set would do its own propagation and firing. This should work but might cause re-entrancy issues. Let me not worry about it; tests probably don't do this.

Actually, wait, there's a potential issue. During the firing loop, if a callback modifies a cell's value (via set_cell_value), it would recompute and potentially change `changed` flags. But we're iterating over cells. Hmm, this could get messy. But again, edge case. Let me not worry.

Let me reconsider whether to fire callbacks during propagation instead. Actually, let me reconsider the standard approach for this exercism problem.

This is the "react" exercism problem. Let me recall the standard solution approach.

The standard approach:
- Each cell has a list of dependents (cells that depend on it).
- Each cell has a "version" or "dirty" tracking.
- On set, propagate changes using a worklist, recomputing cells when all their inputs are up to date.
- Fire callbacks when a cell's value changes.

Actually, many solutions use the approach of recomputing all downstream cells. Let me think about the cleanest correct approach.

Let me reconsider using dependents and a worklist to avoid recomputing unaffected cells. But recompute-all is simpler and correct. For a "basic" system, recompute-all is fine.

Actually, wait. Let me reconsider whether recompute-all correctly handles the callback semantics. The concern is: does recompute-all fire callbacks exactly when a cell's value changes from previous stable state to new stable state? Yes, because:
1. Before set, all cells have their previous stable values.
2. I set the input.
3. I recompute all compute cells in topo order. Each compute cell's value becomes its new stable value (since dependencies are already finalized).
4. I track which cells changed.
5. I fire callbacks for changed cells.

This is correct.

But let me reconsider the case where a cell is recomputed but its value doesn't change (e.g., a cell downstream of a changed input but the change doesn't affect it). Then changed stays 0, no callback. Correct.

OK, I'm confident in the recompute-all approach. Let me finalize.

Actually, let me reconsider one more time about efficiency and whether tests might have large systems. For a basic exercism problem, the systems are small. Recompute-all is O(n) per set, O(n^2) total for n sets. Fine.

Let me also reconsider: should I optimize by only recomputing downstream cells? It would require maintaining dependents lists. Let me add that for a more "proper" implementation, but it complicates the code. Let me weigh: correctness is paramount, and recompute-all is correct. Let me go with recompute-all for simplicity and correctness. If I have time, I could optimize, but let me keep it clean.

Hmm, actually, let me reconsider. There might be a subtle issue with recompute-all and the `changed` flag if the same cell appears... no, each cell appears once in the cells array. Fine.

Let me also reconsider: the `changed` flag is per-cell. When I fire callbacks, I reset it. But what if a cell is both recomputed in the propagation AND... no, it's just one flag per cell. Fine.

Let me also double check the destroy function frees everything. It frees each cell's cbs array and the cell itself, then the cells array, then the reactor. Good.

Wait, one issue:

Time is up. Stop thinking and write the final answer now.