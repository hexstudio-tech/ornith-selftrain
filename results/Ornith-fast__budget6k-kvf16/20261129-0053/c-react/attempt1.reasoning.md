Let me analyze this task. I need to implement a basic reactive system in C.

Let me understand the requirements:

1. **Reactor** - a container for cells
2. **Input cells** - have settable values
3. **Compute cells** - values computed in terms of other cells
4. When an input value changes, values propagate to reach a new stable state
5. Compute cells allow registering change notification callbacks
6. Call callbacks when a cell's value changes from the previous stable state

Let me look at the API:

```c
struct reactor *create_reactor(void);
void destroy_reactor(struct reactor *);

struct cell *create_input_cell(struct reactor *, int initial_value);
struct cell *create_compute1_cell(struct reactor *, struct cell *, compute1);
struct cell *create_compute2_cell(struct reactor *, struct cell *, struct cell *, compute2);

int get_cell_value(struct cell *);
void set_cell_value(struct cell *, int new_value);

typedef void (*callback)(void *, int);
typedef int callback_id;

callback_id add_callback(struct cell *, void *, callback);
void remove_callback(struct cell *, callback_id);
```

Let me think about the data structures:

```c
struct reactor {
    struct cell **cells;
    int num_cells;
    int capacity;
};

struct cell {
    int value;
    struct reactor *reactor;
    int type; // INPUT or COMPUTE1 or COMPUTE2
    
    // For input cells
    // For compute cells
    compute1 func1;
    compute2 func2;
    struct cell *input1;
    struct cell *input2;
    
    // Dependencies: cells that depend on this cell
    struct cell **dependents;
    int num_dependents;
    int cap_dependents;
    
    // Callbacks
    struct callback *callbacks;
    int num_callbacks;
    int cap_callbacks;
};

struct callback {
    callback_id id;
    void *user;
    callback func;
};
```

Let me think about the propagation algorithm. When an input cell's value changes:
1. We need to recompute all compute cells that transitively depend on it.
2. We need to track the previous values to determine which cells actually changed.
3. We call callbacks for cells whose value changed.

A common approach is topological sort or iterative propagation.

Let me think about the propagation more carefully. When `set_cell_value` is called on an input cell:
1. Set the new value.
2. Recompute all compute cells. But we need to be careful about the order - recompute in topological order so that when we compute a cell, its inputs are already up to date.
3. Track which cells changed their value.
4. Call callbacks for changed cells.

One approach: Use a worklist/queue. 
- Set input value.
- Add dependents to a queue.
- Process queue: recompute cell value from its inputs. If value changed, mark it and add its dependents to queue.
- After processing, call callbacks for cells whose value changed.

Wait, but there's a subtlety. The callback should be called when the cell's value in a new stable state has changed from the previous stable state. So we need to compare the value before and after the whole propagation.

Let me think about using a "dirty" flag approach or topological approach.

Actually, let me think about a robust approach. Let me use the approach of:
1. Save the current values of all compute cells (the "previous stable state").
2. Update the input cell.
3. Propagate changes using a worklist, recomputing cells in an order that ensures dependencies are satisfied.
4. For each compute cell, if its value differs from the saved value, call its callbacks.

For propagation order, I can do a topological sort of the dependency graph, or use iterative worklist processing.

Let me use a worklist approach with a "dirty" tracking:

Actually, let me think about this more carefully. The classic way:

When we set an input:
1. Record old values of all compute cells.
2. Set the input value.
3. Build a set of affected cells (transitive dependents of the input).
4. Process affected cells in topological order: recompute each cell from its inputs.
5. For each affected compute cell, if new value != old value, call callbacks.

For topological order, I can compute it once. But cells can be added dynamically... Actually, let me just do iterative propagation with a worklist.

Let me think about the worklist approach:

```c
void propagate(struct cell *input) {
    // BFS/DFS from input through dependents
    // Use a queue
}
```

But we need to make sure that when we recompute a cell, all its inputs have been recomputed already. This requires topological order.

Hmm, one approach that handles this: repeatedly scan all affected cells until no more changes occur. But that's inefficient.

Better approach: topological sort. Let me build the topological order lazily or compute it on demand.

Actually, let me use the approach where I compute a topological order of all cells. Since cells are only added (never removed except on destroy), I can maintain a topological order incrementally, or just recompute the topological order whenever needed.

Wait, but a cell's inputs might not be created yet when the cell is created. Actually, `create_compute1_cell` takes the input cell as a parameter, so inputs are always created before. Good.

Let me maintain a topological order. Actually, let me just do a topological sort whenever propagation happens, or maintain it incrementally.

Let me think about a cleaner design. I'll maintain the reactor's list of cells in topological order. When a new compute cell is created, it's added after all its inputs (which are already in the list). Since inputs are always created first, the new cell naturally goes at the end and maintains topological order.

Wait, is that true? If input A is created, then compute B depends on A, then compute C depends on B. When B is created, A is in the list. B is added at end. When C is created, A and B are in the list. C added at end. So the list is [A, B, C] which is topological order. 

But what if we have A, then B depends on A, then a new input X is created? X is added at end: [A, B, X]. That's still topological (X doesn't depend on anything). 

So actually, if we always append new cells to the list, and all inputs are created before the cell that depends on them, then the list is always in topological order! Because a cell always comes after all its inputs.

Let me verify: the only way to create a cell is via the create functions. Input cells have no inputs. Compute cells have inputs that must already exist. So yes, appending maintains topological order.

So I can maintain the cells array in topological order, and propagation is just: iterate through all compute cells in order, recompute each from its inputs.

But wait, I need to be careful. When I recompute a compute cell, I recompute it unconditionally from its inputs. Since I go in topological order, its inputs are already up to date. This gives the correct stable state.

But is it efficient to recompute all cells? For a basic system, it's fine. But we only need to recompute affected cells. However, recomputing all cells in topological order is correct and simple. Let me do that but maybe optimize by only recomputing affected cells.

Actually, let me only recompute cells that are affected (transitively depend on the changed input). But to keep it simple and correct, I could recompute all compute cells. Hmm, but recomputing all might call compute functions that could have side effects... Actually compute functions are pure (they just compute values), so recomputing is fine. But it might be wasteful. Let me think about whether recomputing all is acceptable.

For correctness, recomputing all compute cells in topological order after changing an input gives the correct stable state. The callbacks are called only for cells whose value changed. So this is correct.

But there might be a subtle issue: what if a compute function is expensive or we want to avoid recomputation? For this task, I think recomputing affected cells is cleaner and more in the spirit of reactive systems. Let me do the affected-cell approach.

Let me use a worklist with topological ordering. Actually, let me combine: I'll compute the set of affected cells, then process them in topological order.

Let me think about the algorithm:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->type != INPUT) error; // or just set anyway
    if (c->value == new_value) return; // no change, nothing to propagate
    
    c->value = new_value;
    
    // Find affected cells
    // For each affected compute cell in topological order, recompute
    // Track which ones changed
    // Call callbacks for changed ones
}
```

Let me think about how to find affected cells and process in topological order. Since the cells array is in topological order, I can just iterate through all cells in order and check if each is affected.

Actually, the simplest correct approach: iterate through all compute cells in topological order. For each, recompute from inputs. Compare with old value. If changed, call callbacks.

But to avoid recomputing unaffected cells (which is wasteful but correct), I can track a "dirty" set. Let me do this:

1. When set_cell_value is called on input c:
   - Save old value, set new value.
   - Mark c as "changed".
   - Use a worklist to propagate: for each dependent of c, mark it dirty and add to worklist.
   
Hmm, this gets complicated with the ordering. Let me just do the simple approach: recompute all compute cells in topological order.

Wait, but there's a subtlety with callbacks and the "stable state" concept. Let me re-read:

"Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state."

So callbacks are called when, after propagation reaches a new stable state, the cell's value differs from before. This is exactly: compare old value (before set) with new value (after propagation). If different, call callbacks.

So my approach:
1. Record old values of all compute cells.
2. Change input value.
3. Recompute all compute cells in topological order.
4. For each compute cell, if new value != old value, call its callbacks.

This is correct. Let me implement it.

But actually, I realize there might be an issue with calling callbacks during propagation. Let me not call callbacks during propagation; instead, collect changed cells and call callbacks after. Actually, the order of callback calls matters? Let me think... The spec doesn't specify order. Let me call them in topological order (or the order of the cells array).

Hmm wait, actually there's a subtle point. Should callbacks be called during propagation or after? Let me think about what "stable state" means. After set_cell_value returns, the system should be in a new stable state. The callbacks should reflect changes from the previous stable state to the new one.

I think calling callbacks after propagation completes is cleanest. But let me reconsider - maybe callbacks should be called as each cell changes, in topological order. Let me think...

Actually, both give the same result for the final state. The question is just when to invoke the callback. Let me call them after propagation, iterating over cells in topological order. This ensures all changes are accounted for.

Wait, but there's a subtle issue with nested set_cell_value calls or callbacks that call set_cell_value. Let me not overthink and assume callbacks don't call set_cell_value (that would be reentrant and complex). Actually, the spec doesn't mention reentrancy, so I'll assume callbacks just read cell values.

Hmm, but actually callbacks might read other cell values. If I call callbacks after full propagation, all cells are up to date, so callbacks reading other cells will see the new values. That seems right.

Let me now also handle the "no change" case. If the input value doesn't change, we skip propagation. Also, if after propagation no compute cell changes, no callbacks are called.

Let me also consider: what if a compute cell's inputs change but the computed value is the same? Then no callback. Good, we compare values.

Now, let me think about the data structures and implementation.

```c
#include "react.h"
#include <stdlib.h>
#include <string.h>

enum cell_type { INPUT, COMPUTE1, COMPUTE2 };

struct reactor {
    struct cell **cells;
    int num_cells;
    int capacity;
};

struct callback_entry {
    callback_id id;
    void *user;
    callback func;
};

struct cell {
    int value;
    enum cell_type type;
    struct reactor *reactor;
    
    // For compute cells
    compute1 func1;
    compute2 func2;
    struct cell *in1;
    struct cell *in2;
    
    // Dependents: cells that read this cell
    struct cell **dependents;
    int num_dependents;
    int cap_dependents;
    
    // Callbacks
    struct callback_entry *callbacks;
    int num_callbacks;
    int cap_callbacks;
    
    callback_id next_callback_id;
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
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        free(c->dependents);
        free(c->callbacks);
        free(c);
    }
    free(r->cells);
    free(r);
}
```

Helper to add a cell to reactor:

```c
static void reactor_add_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->capacity) {
        r->capacity = r->capacity ? r->capacity * 2 : 8;
        r->cells = realloc(r->cells, r->capacity * sizeof(*r->cells));
    }
    r->cells[r->num_cells++] = c;
}
```

Helper to add dependent:

```c
static void add_dependent(struct cell *c, struct cell *dep) {
    if (c->num_dependents == c->cap_dependents) {
        c->cap_dependents = c->cap_dependents ? c->cap_dependents * 2 : 4;
        c->dependents = realloc(c->dependents, c->cap_dependents * sizeof(*c->dependents));
    }
    c->dependents[c->num_dependents++] = dep;
}
```

Input cell:

```c
struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(*c));
    c->type = INPUT;
    c->value = initial_value;
    c->reactor = r;
    reactor_add_cell(r, c);
    return c;
}
```

Compute cells:

```c
struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 func) {
    struct cell *c = calloc(1, sizeof(*c));
    c->type = COMPUTE1;
    c->reactor = r;
    c->func1 = func;
    c->in1 = in;
    c->value = func(in->value);
    reactor_add_cell(r, c);
    add_dependent(in, c);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2, compute2 func) {
    struct cell *c = calloc(1, sizeof(*c));
    c->type = COMPUTE2;
    c->reactor = r;
    c->func2 = func;
    c->in1 = in1;
    c->in2 = in2;
    c->value = func(in1->value, in2->value);
    reactor_add_cell(r, c);
    add_dependent(in1, c);
    add_dependent(in2, c);
    return c;
}
```

Wait, I need to make sure the topological order is maintained. When I create a compute cell, its inputs are already in the reactor's cells array (since they must exist before). And I append the new cell at the end. So the new cell comes after all its inputs. This maintains topological order. 

But wait, there's a subtle issue. What if we create input A, then compute B (depends on A), then input X. The order is [A, B, X]. Now if I set X, I iterate [A, B, X] and recompute compute cells. B depends on A, not X, so B's value doesn't change. X is input. So no changes. Correct.

But what about the propagation order when recomputing? Since I iterate in topological order and recompute each compute cell from its current inputs, and inputs are guaranteed to be recomputed first (they come earlier in the array), this works.

Let me write the propagation:

```c
void propagate(struct reactor *r) {
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        if (c->type == COMPUTE1) {
            int newval = c->func1(c->in1->value);
            if (newval != c->value) {
                c->value = newval;
                // schedule callback
            }
        } else if (c->type == COMPUTE2) {
            int newval = c->func2(c->in1->value, c->in2->value);
            if (newval != c->value) {
                c->value = newval;
                // schedule callback
            }
        }
    }
}
```

Hmm, but I want to call callbacks after propagation. Let me collect changed cells.

Actually, let me reconsider. Let me store old values, then recompute, then compare and call callbacks. But storing old values for all cells requires extra memory. Alternatively, I can just compare before and after for each cell as I iterate.

Wait, but if I recompute in topological order and call callbacks immediately when a cell changes, is that correct? Let me think. When cell C changes and I call its callback immediately, all of C's inputs have already been recomputed (they come earlier). So the callback sees the correct new values of C's inputs. And C's own value is updated. So calling callbacks in topological order as cells change should be fine.

But the spec says "when the cell's value in a new stable state has changed from the previous stable state". This suggests comparing to the previous stable state (before the whole propagation). If I call callbacks as cells change, a cell's callback is called when it changes during propagation. But its value at that point IS its final value (since inputs are done). And the "previous stable state" value is what it was before propagation. So comparing at the moment of change gives the same result as comparing after propagation, as long as I compare to the pre-propagation value.

So I can: save old value, recompute, if changed call callback. This works if I process in topological order.

But there's a subtle issue: what if a cell is recomputed multiple times? In topological order, each cell is recomputed exactly once. Its inputs are already final. So its value after one recomputation is final. Good.

Actually wait, is that guaranteed? In topological order, when I process cell C, all cells that C depends on have been processed and have their final values. So C's recomputation gives C's final value. Yes. So processing each compute cell exactly once in topological order is correct.

Let me go with saving old value and comparing. But actually, to be safe and simple, let me just do two passes: first recompute all (in topological order, updating values), then second pass to find which changed and call callbacks. But I need old values for the second pass. Let me store old values in a temporary array, or just compare during a single pass.

Single pass approach:
```c
for each compute cell c in topological order:
    old = c->value
    c->value = compute(...)
    if c->value != old:
        call callbacks
```

This works. Let me do this.

But wait, there's a concern: calling the callback might modify the system (e.g., call set_cell_value on another input). That would be reentrant. Let me assume callbacks don't do that. If they do, things get complicated. The spec doesn't mention it, so I'll assume not.

Hmm, but actually, let me reconsider whether to call callbacks during or after propagation. Let me think about the test cases that might exist.

Actually, I recall this is a known exercism problem ("react"). Let me recall the expected behavior.

In the exercism "react" problem:
- Input cells have settable values.
- Compute cells have values computed from inputs.
- Setting an input propagates changes.
- Callbacks are called when a compute cell's value changes.

The typical test: set an input, multiple compute cells update, callbacks fire for changed cells.

Let me also recall: there's a test where setting a value that doesn't change any compute cell doesn't fire callbacks. And there's a test where a compute cell that recomputes to the same value doesn't fire its callback.

Let me make sure my implementation handles these.

Also, there might be a test about ordering of callbacks. Let me call them in topological order (order of cells array).

Actually, wait. Let me reconsider the callback timing. In the exercism problem, I believe callbacks are called after the propagation completes, and the order might not matter for tests. But let me think about whether calling during propagation vs after matters.

Consider: input A, compute B = f(A), compute C = g(B). Set A. B changes, C changes. If I call callbacks in topological order (B then C) during propagation, B's callback fires (seeing new A), then C's callback fires (seeing new B). If I call after propagation, both fire with all values updated. Same result.

The difference would only matter if a callback reads a value that hasn't been updated yet. In topological order during propagation, when B's callback fires, B is updated but C is not. But B's callback shouldn't need C's value (C depends on B, not vice versa). So it's fine.

Actually, there's a subtle case: what if a callback reads its own cell's value? In topological order, the cell is updated before its callback fires. So it sees the new value. If called after propagation, also sees new value. Same.

OK let me just call callbacks after propagation to be safe. Actually, let me reconsider. Let me collect the changed cells first, then call callbacks. This decouples propagation from callback invocation.

Let me do:
```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->type != INPUT) return; // only input cells can be set
    if (c->value == new_value) return;
    c->value = new_value;
    
    struct reactor *r = c->reactor;
    // Recompute all compute cells in topological order
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->type == COMPUTE1) {
            int nv = cell->func1(cell->in1->value);
            if (nv != cell->value) {
                cell->value = nv;
                // call callbacks
                for (int j = 0; j < cell->num_callbacks; j++) {
                    cell->callbacks[j].func(cell->callbacks[j].user, nv);
                }
            }
        } else if (cell->type == COMPUTE2) {
            int nv = cell->func2(cell->in1->value, cell->in2->value);
            if (nv != cell->value) {
                cell->value = nv;
                for (int j = 0; j < cell->num_callbacks; j++) {
                    cell->callbacks[j].func(cell->callbacks[j].user, nv);
                }
            }
        }
    }
}
```

Wait, but I'm calling callbacks during propagation. Let me reconsider whether this is correct per the spec.

The spec: "Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state."

If I call callbacks during propagation, when cell B's callback fires, is B in its "new stable state"? B's inputs are all updated (topological order), so B's value is final. Yes, B is in its new stable state. And it changed from the previous stable state. So calling then is correct.

But there's a subtle issue: what if the callback for B reads C's value, and C hasn't been updated yet? In topological order, C comes after B, so C isn't updated when B's callback fires. But C depends on B, so a well-behaved callback for B shouldn't read C. But if it does... hmm. To be safe, let me call callbacks after all propagation completes.

Let me do two passes:
1. Recompute all compute cells, track which ones changed (store in a list or just compare in second pass).

But for the second pass, I need old values. Let me just recompute and compare, storing changed cells in a temporary array.

Actually, simplest: do the recomputation in pass 1 (just update values, no callbacks). Then in pass 2, recompute again? No, that's wasteful.

Let me store old values. Actually, I can just do: in pass 1, recompute and if changed, add to a "changed" list. Then in pass 2, iterate the changed list and call callbacks. But the changed list order... let me use topological order.

Hmm, let me just collect changed cells in topological order during pass 1, then call callbacks in that order after pass 1.

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->type != INPUT) return;
    if (c->value == new_value) return;
    c->value = new_value;
    
    struct reactor *r = c->reactor;
    struct cell **changed = malloc(r->num_cells * sizeof(*changed));
    int nchanged = 0

Time is up. Stop thinking and write the final answer now.