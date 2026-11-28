Let me analyze this task carefully.

I need to implement a basic reactive system in C. Let me understand the requirements:

1. **Reactor**: A container that holds cells.
2. **Cells**: 
   - Input cells: have settable values.
   - Compute cells: values computed in terms of other cells.
3. **Propagation**: When an input value changes, values propagate to reach a new stable state.
4. **Callbacks**: Compute cells can register change notification callbacks. Call callbacks when the cell's value changes in a new stable state from the previous stable state.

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
    // ...
};

struct cell {
    int value;
    int type; // input or compute
    struct reactor *reactor;
    
    // For compute cells
    compute1 compute1_fn;
    compute2 compute2_fn;
    struct cell *input1;
    struct cell *input2;
    
    // Dependencies: cells that depend on this cell
    // list of output cells
    // ...
    
    // Callbacks
    callback_id next_callback_id;
    // ...
};
```

Let me think about the design more carefully.

Each cell needs to:
- Track its current value.
- For compute cells, track their dependencies (input cells) and compute their value.
- Track which cells depend on it (so it can notify them when it changes).

When a value is set on an input cell:
1. Update the input cell's value.
2. Propagate changes to dependent compute cells.
3. Recompute values until stable.
4. For each compute cell whose value changed, call its callbacks.

Let me think about the propagation algorithm.

A simple approach:
- When an input changes, mark it as changed.
- Do a topological sort or iterative propagation.

Actually, a robust approach is to recompute all compute cells in dependency order. But since we might not have a fixed order, we can do iterative propagation until no more changes.

Let me think about a cleaner approach.

**Approach: Dependency tracking with propagation**

Each cell has:
- `value`: current value
- For compute cells: a function and input cells
- `outputs`: list of cells that depend on this cell (i.e., this cell is an input to them)

When `set_cell_value` is called:
1. Set the input cell's value.
2. Propagate: for each output cell, recompute its value based on its inputs. If it changed, propagate further.

To avoid recomputing too much and to handle the "changed from previous stable state" semantics, I'll track which cells actually changed.

Let me use a worklist / queue-based approach.

Actually, let me think about the semantics of "call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state."

So we need to:
1. Record the previous stable state (all cell values).
2. Apply the change.
3. Propagate to reach new stable state.
4. For each compute cell whose value differs from the previous stable state, call its callbacks with the new value.

Let me design the propagation:

```c
void propagate(struct cell *input) {
    // BFS/DFS through outputs
    // For each compute cell, recompute value
    // If value changed, add to changed list and propagate further
}
```

Let me think about how to recompute a compute cell. A compute cell's value is recomputed from its inputs. If any input changed, we recompute. But even if an input didn't change, the compute cell's value might not change. Actually, if an input didn't change, the compute cell's value doesn't change either (assuming deterministic functions).

Wait, but we should only recompute a compute cell if at least one of its inputs changed. Let me track that.

Let me use this approach:

```c
typedef enum { INPUT, COMPUTE1, COMPUTE2 } cell_type;

struct cell {
    cell_type type;
    int value;
    struct reactor *reactor;
    
    // For compute cells
    struct cell *inputs[2];
    compute1 compute1_fn;
    compute2 compute2_fn;
    
    // Outputs: cells that depend on this
    struct cell **outputs;
    int num_outputs;
    int cap_outputs;
    
    // Callbacks
    struct callback *callbacks;
    int num_callbacks;
    int cap_callbacks;
};

struct callback {
    callback_id id;
    void *ctx;
    callback fn;
    int active; // for lazy deletion
};
```

Hmm, let me think about the propagation algorithm more carefully.

When `set_cell_value(cell, new_value)`:
1. `cell->value = new_value`
2. Now propagate. I'll do a worklist algorithm.

Let me use a "dirty" approach with a queue:

```c
void propagate(struct cell *changed) {
    // Add changed cell's outputs to a queue
    // Process queue: for each cell in queue, recompute its value
    //   based on inputs. If changed, add its outputs to queue.
}
```

But we need to be careful: a compute cell might be in the queue multiple times. That's fine, we just recompute it. But we want to avoid redundant computation. Actually, recomputing is idempotent if inputs are up to date. Let me just recompute whenever a cell is processed.

Wait, but there's a subtlety. If cell A changes, and A is input to B and C, and B and C are both input to D. When we process B, we recompute B. When we process C, we recompute C. Then D should be recomputed. But D is output of both B and C. If we add D to queue when B changes, and again when C changes, D might be processed twice. That's OK for correctness but wasteful.

Let me think about whether repeated processing causes issues. If B and C are both in the queue, and we process B first (recompute B, B changed, add D), then process C (recompute C, C changed, add D again). Then process D twice. First D recomputed based on B and C (both new values), gets new value, changed, add D's outputs. Second D recomputed again based on same inputs, gets same value, not changed, don't add. So D's outputs only added once. OK, so repeated processing is correct but might do extra work. For a basic system, that's fine.

Actually, let me reconsider. Let me track "dirty" cells and use a more careful algorithm.

Actually, the cleanest correct approach for correctness is:

1. Mark the changed input cell.
2. Iteratively: find a compute cell that has a dirty input but hasn't been recomputed, recompute it, mark it dirty if changed. Repeat until no dirty compute cells.

But this requires tracking which cells have been recomputed since the last change.

Let me use a simpler approach that's definitely correct:

```c
void propagate(struct reactor *r) {
    // Keep propagating until stable
    int changed = 1;
    while (changed) {
        changed = 0;
        for (each compute cell c in r) {
            int new_val = compute(c);
            if (new_val != c->value) {
                c->value = new_val;
                changed = 1;
            }
        }
    }
}
```

This recomputes all compute cells repeatedly until stable. It's O(n^2) in the worst case but correct and simple. For a basic system, this is fine.

But wait, this doesn't handle the callback semantics well. We need to know which cells changed from the previous stable state.

Let me restructure:

```c
void set_cell_value(struct cell *c, int new_value) {
    // Record previous values? Or just track changes during propagation.
    c->value = new_value;
    
    // Propagate
    // Track which cells changed
    // For each changed compute cell, call callbacks
}
```

Let me think about the callback timing. The callbacks should be called when the value changes in the new stable state. So after propagation completes, we call callbacks for all compute cells whose value changed.

Let me track changed cells during propagation:

```c
void propagate(struct reactor *r) {
    // ... propagate ...
    // Track changed compute cells
}
```

Hmm, let me think about the order of callback calls. The problem says "Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state." It doesn't specify order, but typically you'd call them in some deterministic order. Let me collect changed cells and call their callbacks.

Actually, let me reconsider whether callbacks should be called during propagation or after. If a callback modifies the system (e.g., sets another input cell), that could be complex. But for a basic system, I think calling all callbacks after propagation is the expected behavior.

Wait, but there's a subtlety. If we call callbacks after full propagation, and a callback itself calls set_cell_value, then we'd have nested propagation. Let me not worry about that edge case for now, but let me make sure the basic case works.

Let me look at typical test cases for this exercise (it's a known exercism problem).

The exercism "react" exercise has tests like:
- Input cells can have their value set.
- Compute cells compute from input cells.
- Changing input propagates to compute cells.
- Compute cells can depend on other compute cells.
- Callbacks are called when values change.
- Callbacks can be removed.
- Multiple callbacks.
- Changing a value that doesn't result in a change doesn't call callbacks.

Let me design for these.

Let me think about the callback semantics more carefully. The callback is called with `(ctx, new_value)`. The new value is the cell's value in the new stable state.

Let me also think: should callbacks be called during propagation (as each cell changes) or after? In the exercism problem, I believe callbacks are called after the whole propagation reaches a stable state, and a callback is called once per cell whose value changed.

Let me implement it as: after propagation, for each compute cell that changed, call its callbacks once.

Actually wait, I recall that in the exercism problem, the callbacks might need to be called in a specific way. Let me think... The typical implementation calls callbacks after computing the final stable state.

Let me now think about the data structures for propagation.

I'll maintain for each cell a list of output cells (cells that use this cell as input). When a cell changes, I need to recompute its outputs.

Let me use a worklist-based propagation:

```c
void set_cell_value(struct cell *c, int new_value) {
    c->value = new_value;
    
    // Worklist of cells to process
    struct cell **queue = ...;
    int head = 0, tail = 0;
    
    // Add c's outputs
    for (each output o of c) {
        queue[tail++] = o;
    }
    
    // Track changed cells for callbacks
    // Actually, we recompute cells and check if changed
    
    while (head < tail) {
        struct cell *cell = queue[head++];
        int new_val = compute(cell);
        if (new_val != cell->value) {
            cell->value = new_val;
            // add this cell's outputs to queue
            for (each output o of cell) {
                queue[tail++] = o;
            }
        }
    }
}
```

Wait, but this has an issue: a cell might be added to the queue multiple times. When it's processed the first time, it might not change (because not all inputs are updated yet). Then it's added again later. When processed again, all inputs are updated, so it changes. Hmm, but actually if we always recompute based on current input values, and a cell is processed when some inputs aren't updated, we might get a wrong intermediate value.

Let me think. Suppose D depends on B and C. B and C depend on A. A changes.
- Queue: [B, C] (outputs of A)
- Process B: recompute B based on A (new) and other inputs. B changes. Add D. Queue: [C, D]
- Process C: recompute C based on A (new) and other inputs. C changes. Add D. Queue: [D, D]
- Process D: recompute D based on B (new) and C (new). D changes. Queue: [D, ...]
- Process D again: recompute D based on B and C (same). D doesn't change. Don't add.

OK so this works. The intermediate processing of D (if it happened before C) — wait, in this order, D is only processed after both B and C. Let me reconsider a case where D is processed before C.

Actually with a FIFO queue, let me re-examine. A changes.
- Queue: [B, C]
- Process B (recompute, changed), add D. Queue: [C, D]
- Process C (recompute, changed), add D. Queue: [D, D]
- Process D (recompute based on B and C, both new, D changes), add D's outputs. Queue: [D, outputs...]
- Process D (recompute, no change). Done.

But what if the order were different? Like if D got processed before C. With FIFO that won't happen here because B and C are enqueued before D. But consider a diamond where D depends on B and C, and B depends on A, C depends on A, but also suppose there's another path. Hmm.

Actually, the issue is: could D be processed before one of its inputs? Let me think. D is added to the queue when B changes and when C changes. If B changes first, D is added. Then if C is processed (changes), D is added again. So D is processed after C. Good. But what if C doesn't change? Then D is only added once (when B changes). When D is processed, C's value is its old value (unchanged), which is correct. So D is fine.

Wait, but what if C would change but hasn't been processed yet when D is first processed? Let me see: D is added to queue when B changes. At that point, has C been processed? In FIFO, B and C were both enqueued (as outputs of A) before D. So C is processed before D. Good.

Hmm, but this relies on the specific enqueue order. Let me think about a trickier case.

Consider: A -> B -> D, and A -> C -> D. So D depends on B and C. B depends on A. C depends on A.
- A changes. Queue: [B, C] (outputs of A)
- Process B: recompute (changed), add D. Queue: [C, D]
- Process C: recompute (changed), add D. Queue: [D, D]
- Process D: recompute based on B, C (both new). D changes. 

OK same as before.

Now consider a case where a cell is enqueued, processed, but its input hasn't been updated:

Consider A -> B, A -> C, B -> D, C -> D, D -> E.
- A changes. Queue: [B, C]
- Process B (changed), add D. Queue: [C, D]
- Process C (changed), add D. Queue: [D, D]
- Process D (based on B, C new, changed), add E. Queue: [D, E]
- Process D (no change). Queue: [E]
- Process E (based on D new, changed). Queue: []

OK works.

Now the tricky case: what if a cell is enqueued twice but processed in between its inputs update?

Consider: A -> B, A -> C, B -> D, C -> D. Same as diamond. Works as shown.

Let me think about when D could be processed with a stale input. D is enqueued when B changes and when C changes. With FIFO, both B and C are processed before either D (since B, C enqueued before D). So when D is first processed, both B and C have new values. Good.

But actually, is it always the case that all inputs of a cell are processed before the cell? Not necessarily in general graphs, but let me think. A cell X is enqueued when one of its inputs changes. If another input changes later, X is enqueued again. The question is whether X could be processed (a time) when an input hasn't been updated.

Hmm, let me construct: D depends on B and C. B depends on A. C depends on B.
- A changes. Queue: [B]
- Process B (changed, based on A new), add D. Queue: [D]
- Process D (based on B new, C old). C hasn't changed yet... wait, C depends on B. Did C get updated? No, C wasn't in the queue. So D is recomputed based on B (new) and C (old, but C should have changed because B changed).

Uh oh. D is processed before C. So D gets a stale C value. Then... is C enqueued? No, C was not enqueued because only B changed and B's outputs are D (and... wait, B's outputs are D and C). Let me redo.

B depends on A. B's outputs are D and C (both D and C depend on B). C depends on B. D depends on B and C.

- A changes. Queue: [B] (output of A)
- Process B: recompute based on A (new). B changes. Add B's outputs: D, C. Queue: [D, C]
- Process D: recompute based on B (new) and C (old!). D might change to wrong value. Add D's outputs. Queue: [C, ...]
- Process C: recompute based on B (new). C changes. Add C's outputs: D. Queue: [..., D]
- Process D (again): recompute based on B (new), C (new). D changes to correct value.

So D was processed twice. First with stale C, second with correct C. The final value of D is correct. But D's callbacks would be called... when? If I call callbacks after all propagation, based on final value, it's fine. But if I call callbacks during propagation (each time D changes), D's callbacks would be called twice, once with the wrong value!

So I need to be careful about when callbacks are called. Let me call callbacks only after full propagation, based on comparing final value to initial value.

Hmm, but actually, let me reconsider. If I call callbacks after full propagation, and I track the initial value of each cell before propagation, then I can determine which cells changed and call their callbacks once.

Let me restructure:

```c
void set_cell_value(struct cell *c, int new_value) {
    // Save initial values of all cells
    // ...
    
    c->value = new_value;
    
    // Propagate
    // ...
    
    // For each compute cell whose value changed, call callbacks
}
```

But saving all initial values could be expensive. Alternatively, I can track changed cells during propagation but only count the final change.

Actually, let me reconsider. The issue with calling callbacks during propagation is a cell being processed multiple times. Let me avoid that.

Alternative: Use a "dirty flag" approach where each compute cell is processed at most once per propagation, but we iterate until stable.

Let me use this approach:

```c
void propagate(struct reactor *r) {
    int stable = 0;
    while (!stable) {
        stable = 1;
        for (each compute cell c in r) {
            int new_val = compute(c);
            if (new_val != c->value) {
                c->value = new_val;
                stable = 0;
            }
        }
    }
}
```

This recomputes all compute cells in a fixed order repeatedly until stable. Each pass, a cell is recomputed based on current values of all inputs. Since we iterate until stable, the final values are correct. And each cell is recomputed at most... well, it's recomputed in every pass until stable. But the key point: we compare final value to initial value to determine changes.

Wait, but in this approach, a cell's value might oscillate? No, for monotonic... hmm, actually compute functions could be arbitrary. But in practice, for this exercise, they're deterministic and the system converges. Let me assume convergence.

Actually, let me reconsider. With the "recompute all until stable" approach, in each pass, cells are recomputed based on the latest values. After enough passes, all cells reach their final values. The number of passes needed is at most the number of compute cells (in the worst case, a chain). This is O(n) passes, each O(n), so O(n^2) total. Fine for basic.

Then, to determine which cells changed: compare final value to initial value (saved before propagation). For each changed compute cell, call callbacks.

But wait, there's still the question of callback order and whether callbacks should be called during or after. Let me call them after propagation, comparing to initial values.

Hmm, but actually there's a subtle issue. What if a callback, when called, triggers another set_cell_value? That's a re-entrancy issue. Let me not worry about it for the basic case. But I should make sure the common test cases pass.

Let me reconsider the exercism test cases to make sure I get the semantics right.

From the exercism "react" problem, the tests include:

1. **Input cells**:
   - `create_input_cell(r, 1)` then `get_cell_value` returns 1.
   - `set_cell_value(input, 41)` then `get_cell_value` returns 41.

2. **Compute cells**:
   - `create_compute1_cell(r, input, func)` computes.

3. **Can change input value**:
   - Setting input propagates.

4. **Compute cells can depend on other compute cells**:
   - Chain of compute cells.

5. **Compute cells are updated on demand**:
   - Maybe lazy? Actually, I think the exercism problem does eager propagation. Let me check... Actually, I recall the compute cells are updated eagerly when inputs change.

6. **Callbacks**:
   - `add_callback(cell, ctx, cb)` returns an id.
   - When the cell's value changes, the callback is called with (ctx, new_value).
   - `remove_callback(cell, id)`.
   - Callbacks only called when value changes.
   - Multiple callbacks.
   - Callbacks removed before change are not called.

Let me think about a specific test: 

```
reactor *r = create_reactor();
input_cell *a = create_input_cell(r, 1);
compute1_cell *b = create_compute1_cell(r, a, double_val);
add_callback(b, NULL, cb);
set_cell_value(a, 5);
// cb should be called with 10
```

And a test where the value doesn't change:
```
// b = a + a or something that stays the same
// setting a doesn't change b, so cb not called
```

Let me also consider: callbacks should be called with the new value even if the cell is a compute cell that depends on multiple inputs.

OK let me just implement it. Let me now write the code.

Let me define the structures in react.c (since react.h only declares the types).

```c
#include "react.h"
#include <stdlib.h>
#include <string.h>

typedef enum {
    CELL_INPUT,
    CELL_COMPUTE1,
    CELL_COMPUTE2
} cell_kind;

struct callback_entry {
    callback_id id;
    void *ctx;
    callback fn;
    int active; // 1 if active, 0 if removed
};

struct cell {
    cell_kind kind;
    int value;
    struct reactor *reactor;
    
    // For compute cells
    struct cell *inputs[2];
    compute1 compute1_fn;
    compute2 compute2_fn;
    
    // Outputs: cells that depend on this cell
    struct cell **outputs;
    int num_outputs;
    int cap_outputs;
    
    // Callbacks
    struct callback_entry *callbacks;
    int num_callbacks;
    int cap_callbacks;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int cap_cells;
    
    callback_id next_callback_id;
};
```

Now the functions.

`create_reactor`:
```c
struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(*r));
    return r;
}
```

Wait, but `create_reactor` takes no arguments per the header:
```c
struct reactor *create_reactor(void);
```

Hmm, but the exercism version takes a reactor as first arg for creating cells. Let me follow the header. Actually the header says `create_reactor(void)`. But then how do cells know their reactor? The cells are created with a reactor argument:
```c
struct cell *create_input_cell(struct reactor *, int initial_value);
```

So the reactor is passed to each cell creation. Good.

Wait, let me re-read the header:
```c
struct reactor *create_reactor(void);
```

Hmm, that's odd. Usually it's `create_reactor(struct reactor *parent)` but here it's `void`. Let me just follow the header. Actually wait, maybe I misread. Let me re-read.

```c
struct reactor *create_reactor(void);
```

OK it's `void`. So no parent. But cells take a reactor pointer. OK.

Hmm wait, but actually maybe the header is what I should implement. Let me follow it exactly.

Actually, wait. Let me reconsider. The exercism C track's react.h has:
```c
struct reactor *create_reactor(struct reactor *parent);
```

But this task's header says `create_reactor(void)`. Let me follow the given header.

Hmm, but that's a bit unusual. Let me just follow the given header exactly.

Let me continue.

`create_input_cell`:
```c
struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(*c));
    c->kind = CELL_INPUT;
    c->value = initial_value;
    c->reactor = r;
    
    // Add to reactor's cell list
    if (r->num_cells == r->cap_cells) {
        r->cap_cells = r->cap_cells ? r->cap_cells * 2 : 8;
        r->cells = realloc(r->cells, r->cap_cells * sizeof(*r->cells));
    }
    r->cells[r->num_cells++] = c;
    
    return c;
}
```

`create_compute1_cell`:
```c
struct cell *create_compute1_cell(struct reactor *r, struct cell *input1, compute1 fn) {
    struct cell *c = calloc(1, sizeof(*c));
    c->kind = CELL_COMPUTE1;
    c->reactor = r;
    c->inputs[0] = input1;
    c->compute1_fn = fn;
    c->value = fn(input1->value);
    
    // Add to reactor's cell list
    // ...
    
    // Add this cell to input1's outputs
    add_output(input1, c);
    
    return c;
}
```

`add_output`:
```c
static void add_output(struct cell *parent, struct cell *child) {
    if (parent->num_outputs == parent->cap_outputs) {
        parent->cap_outputs = parent->cap_outputs ? parent->cap_outputs * 2 : 4;
        parent->outputs = realloc(parent->outputs, parent->cap_outputs * sizeof(*parent->outputs));
    }
    parent->outputs[parent->num_outputs++] = child;
}
```

`create_compute2_cell`: similar with two inputs.

`get_cell_value`:
```c
int get_cell_value(struct cell *c) {
    return c->value;
}
```

`set_cell_value`:
```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->value == new_value) {
        // No change, but should we still propagate? 
        // If value is the same, nothing changes. Skip.
        return;
    }
    c->value = new_value;
    
    // Propagate to outputs
    propagate(c);
    
    // Call callbacks for changed compute cells
    // ...
}
```

Hmm, wait. There's a subtlety. Even if the input cell's value doesn't change, should we propagate? If the input value is the same, then no compute cell's value would change (assuming deterministic functions). So we can skip. But to be safe, let me think... Actually, if the input value is the same, all compute cells would compute the same values, so no changes. So skipping is fine. But actually, we should double check: what if a callback was removed and re-added? No, that doesn't affect values. OK, skipping when no change is fine.

But wait, there's a subtlety with the input cell type. set_cell_value can be called on any cell? The header says `void set_cell_value(struct cell *, int new_value);`. It's probably meant for input cells, but let me handle it generally. Actually, setting a compute cell's value directly doesn't make sense. Let me just handle input cells, but if called on a compute cell, maybe propagate anyway? Let me just set the value and propagate for generality. Actually, for compute cells, setting the value directly would be overwritten on next propagation. Let me only allow setting input cells. But the tests probably only call set_cell_value on input cells. Let me handle both but for compute cells, I'll set and propagate (which would immediately recompute it). Hmm, that's weird. Let me just set the value and propagate regardless.

Actually, let me reconsider. Let me just implement it to work for input cells, and for compute cells... well, let me not overthink. I'll set value and propagate.

Now the propagation. Let me use the "recompute all until stable" approach, but I need to track which cells changed.

Actually, let me reconsider the whole approach. Let me use a cleaner propagation with a worklist but call callbacks only at the end.

Let me track the initial values to determine changes. But saving all values is O(n). For a basic system, that's fine. Actually, let me just track changes during propagation using a different method.

Hmm, let me think again. The cleanest correct approach:

1. Before propagation, note the current value of each cell (I'll just compare during the final check).

Actually, let me reconsider. Let me do this:

1. Save the "old value" of the changed input cell (and implicitly all cells haven't changed yet).
2. Propagate using worklist.
3. During propagation, a cell's value might be updated multiple times. I want to know its final value vs. its value before this set_cell_value call.

Let me save all cell values before propagation. Then after, compare.

But actually, there's an even simpler way. Let me use the "recompute all until stable" and track changes:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->value == new_value) return;
    
    // Determine which cells will change by comparing before/after
    // Save old values
    // ... 
    
    c->value = new_value;
    propagate(r);
    
    // Call callbacks
}
```

Let me just save old values. Actually, let me reconsider—maybe I don't need to save all. Let me think about what cells can change: only cells reachable from the changed input via output edges. But saving all is simpler and correct.

Hmm, but saving all values requires a temporary array. Let me do it.

Actually, let me reconsider the propagation + callback approach to be cleaner.

Let me maintain for each cell a flag or just track a list of changed cells.

New plan:
1. In `set_cell_value`, record the reactor.
2. Set input value.
3. Do propagation with a worklist. Track changed cells in a list (but a cell might be added multiple times).
4. After propagation, for each unique changed compute cell, call its callbacks.

To track unique changed cells, I can use a "generation" counter. Each cell has a `last_gen` field. When a cell changes during generation G, if `last_gen != G`, it's a new change, add to changed list, set `last_gen = G`.

Wait, but a cell changing multiple times in one generation should only count once. So:

```c
// In set_cell_value
r->current_gen++;
int gen = r->current_gen;

c->value = new_value;
// mark c as changed
// add c's outputs to worklist

// worklist processing:
while (worklist not empty) {
    cell = pop();
    int new_val = compute(cell);
    if (new_val != cell->value) {
        cell->value = new_val;
        if (cell->last_gen != gen) {
            cell->last_gen = gen;
            add to changed list;
        }
        push cell's outputs;
    }
}

// call callbacks for changed cells
```

Wait, but the input cell c itself—I set its value directly. Should c be in the changed list? c is an input cell, and callbacks are only for compute cells. So I don't add c to the changed list (or I do but only compute cells get callbacks). Let me only add compute cells to the changed list when calling callbacks. Actually, let me add all changed cells to the list, but when calling callbacks, only compute cells have callbacks.

Hmm, but actually the input cell's value changed, but it's an input cell so no callbacks. Let me just track compute cells for callbacks.

Wait, but actually, let me reconsider. The changed list is for determining which cells to call callbacks. Only compute cells have callbacks. So let me only add compute cells.

But there's a subtlety: the input cell changed, and it's the root. Its outputs get recomputed. So I start the worklist with the input cell's outputs.

Let me refine:

```c
void set_cell_value(struct cell *c, int new_value) {
    struct reactor *r = c->reactor;
    if (r == NULL) return; // safety
    
    r->current_gen++;
    int gen = r->current_gen;
    
    if (c->value == new_value) {
        // No change. But we still increment gen? 
        // Actually if no change, nothing propagates. 
        // But we should still increment gen so that... hmm.
        // Let me just return early.
        return;
    }
    
    c->value = new_value;
    
    // Worklist
    struct cell **queue = ...; // dynamic or fixed size
    int head = 0, tail = 0;
    
    // Add c's outputs
    for (int i = 0; i < c->num_outputs; i++) {
        queue[tail++] = c->outputs[i];
    }
    
    // Changed compute cells (for callbacks)
    struct cell **changed = ...;
    int n_changed = 0;
    
    while (head < tail) {
        struct cell *cell = queue[head++];
        int new_val = compute(cell);
        if (new_val != cell->value) {
            cell->value = new_val;
            if (cell->kind == CELL_COMPUTE1 || cell->kind == CELL_COMPUTE2) {
                if (cell->last_gen != gen) {
                    cell->last_gen = gen;
                    changed[n_changed++] = cell;
                }
            }
            for (int i = 0; i < cell->num_outputs; i++) {
                queue[tail++] = cell->outputs[i];
            }
        }
    }
    
    // Call callbacks
    for (int i = 0; i < n_changed; i++) {
        struct cell *cell = changed[i];
        for (int j = 0; j < cell->num_callbacks; j++) {
            if (cell->callbacks[j].active) {
                cell->callbacks[j].fn(cell->callbacks[j].ctx, cell->value);
            }
        }
    }
}
```

Wait, there's an issue with the worklist growing unboundedly. If a cell is added to the queue many times, the queue could grow large. But since each addition corresponds to a change propagation, and the total number of changes is bounded (each cell changes a bounded number of times per generation), the queue size is bounded. Actually, a cell could be added once per input change. In the worst case, a cell with k inputs could be added k times. And each time it changes, its outputs are added. So the queue size is bounded by roughly (number of cells) * (max in-degree) * (something). For a basic system, this is fine. But to be safe, let me use a dynamic array that grows.

Actually, let me reconsider. Could there be an infinite loop? If compute functions cause oscillation... but for this exercise, they're deterministic and monotonic-ish. Let me assume convergence. Actually, to be safe against infinite loops, I could add a max iteration count, but let me not over-engineer.

Hmm wait, actually there IS a potential infinite loop issue. Consider a cell that keeps changing. But if the system converges to a stable state, it stops. For the exercise, functions are simple (double, sum, etc.), so they converge. Let me not worry.

But wait, there's a subtle issue with the worklist approach and the "changed" tracking. Let me reconsider the diamond case:

D depends on B and C. B depends on A. C depends on A. A changes.
- gen = 1.
- A.value = new.
- queue = [B, C] (A's outputs).
- Process B: recompute B (based on A new). B changes. B is compute, last_gen != 1, so add B to changed, set last_gen=1. Add B's outputs [D]. queue = [C, D].
- Process C: recompute C (based on A new). C changes. Add C to changed, last_gen=1. Add C's outputs [D]. queue = [D, D].
- Process D: recompute D (based on B new, C new). D changes. Add D to changed, last_gen=1. Add D's outputs. queue = [D, D_outputs].
- Process D (again): recompute D (based on B new, C new). D doesn't change (same). Skip.
- Process D_outputs: whatever.

So D is added to changed once (because of last_gen check). Good.

But wait, in the earlier problematic case (D depends on B and C, C depends on B):
- A changes. A's outputs: B.
- queue = [B].
- Process B: recompute (A new). B changes. Add B to changed. Add B's outputs: D, C. queue = [D, C].
- Process D: recompute (B new, C old). D might change to wrong value. Add D to changed, last_gen=1. Add D's outputs. queue = [C, D_outputs].
- Process C: recompute (B new). C changes. Add C to changed. Add C's outputs: D. queue = [D_outputs, D].
- Process D_outputs: whatever.
- Process D: recompute (B new, C new). D changes to correct value. But D.last_gen == 1 already, so NOT added to changed again. 

So D's callbacks would be called once, with the value D had after the first (wrong) processing. That's WRONG!

The issue: D was added to changed during the wrong processing, and its final value is different, but we only recorded the first change.

So the worklist approach with last_gen doesn't correctly track the final change for cells processed multiple times.

Hmm. So I need a different approach. Let me reconsider.

Option 1: Recompute all compute cells until stable (fixed-point iteration), then compare final values to initial values. This is correct.

Option 2: Use a proper topological propagation that processes each cell exactly once in dependency order.

Let me go with Option 1 for correctness and simplicity.

Option 1 implementation:
```c
void set_cell_value(struct cell *c, int new_value) {
    struct reactor *r = c->reactor;
    if (c->value == new_value) return;
    
    // Save old values (to determine changes)
    // Actually, let me track changes differently.
    
    c->value = new_value;
    
    // Propagate: recompute all compute cells until stable
    int changed = 1;
    while (changed) {
        changed = 0;
        for (int i = 0; i < r->num_cells; i++) {
            struct cell *cell = r->cells[i];
            if (cell->kind != CELL_INPUT) {
                int new_val = compute(cell);
                if (new_val != cell->value) {
                    cell->value = new_val;
                    changed = 1;
                }
            }
        }
    }
    
    // Now determine which compute cells changed
    // Compare to... hmm, I need old values.
}
```

Wait, but I overwrote c->value and propagated. I need to compare final values to the values before this set_cell_value call. Let me save old values.

Actually, let me save the old value of the input cell and... no, I need all cells' old values to compare. Let me save all.

Hmm, but that's O(n) memory per set_cell_value call. For a basic system, fine. But let me think if there's a cleaner way.

Alternative: Before propagation, for each compute cell, I know its current value. After propagation, compare. Let me just save an array of old values.

Actually, let me reconsider. Let me save old values in a temporary array:

```c
void set_cell_value(struct cell *c, int new_value) {
    struct reactor *r = c->reactor;
    if (c->value == new_value) return;
    
    // Save old values of all compute cells
    int *old_values = malloc(r->num_cells * sizeof(int));
    for (int i = 0; i < r->num_cells; i++) {
        old_values[i] = r->cells[i]->value;
    }
    
    c->value = new_value;
    
    // Propagate
    int changed = 1;
    while (changed) {
        changed = 0;
        for (int i = 0; i < r->num_cells; i++) {
            struct cell *cell = r->cells[i];
            if (cell->kind != CELL_INPUT) {
                int new_val = compute(cell);
                if (new_val != cell->value) {
                    cell->value = new_val;
                    changed = 1;
                }
            }
        }
    }
    
    // Determine changed compute cells and call callbacks
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->kind != CELL_INPUT && cell->value != old_values[i]) {
            // Call callbacks
            for (int j = 0; j < cell->num_callbacks; j++) {
                if (cell->callbacks[j].active) {
                    cell->callbacks[j].fn(cell->callbacks[j].ctx, cell->value);
                }
            }
        }
    }
    
    free(old_values);
}
```

This is correct. Let me refine.

But wait, there's an issue: computing a compute cell requires its inputs. When I recompute, I need to get the input values. For compute1: `compute1_fn(input1->value)`. For compute2: `compute2_fn(input1->value, input2->value)`.

Let me define a helper:
```c
static int cell_compute(struct cell *cell) {
    if (cell->kind == CELL_COMPUTE1) {
        return cell->compute1_fn(cell->inputs[0]->value);
    } else if (cell->kind == CELL_COMPUTE2) {
        return cell->compute2_fn(cell->inputs[0]->value, cell->inputs[1]->value);
    }
    return 0; // input, shouldn't compute
}
```

OK this works. Let me also handle the case where set_cell_value is called on a compute cell. Well, setting a compute cell's value directly is unusual. Let me just handle input cells. Actually, the tests probably only set input cells. But to be safe, let me allow setting any cell and propagate. If it's a compute cell, after setting, propagation would recompute it anyway. So setting a compute cell's value is pointless but harmless. Let me just set and propagate.

Actually, hold on. Let me reconsider whether to skip when c->value == new_value. If the input value is unchanged, no compute cell changes, so no callbacks. So skipping is correct and efficient. But there's an edge: what if the input cell's value equals new_value but some compute cell was manually... no, compute cells are always recomputed. OK, skipping is fine.

Hmm, but wait. Let me reconsider. What if we call set_cell_value on an input cell with the same value, but there were pending... no, there are no pending changes. Each set_cell_value fully propagates. So skipping when unchanged is fine.

Now, let me reconsider the "recompute all until stable" approach. There's a potential issue: what if the compute functions don't converge? For the exercise, they do. But let me add a safety: if after num_cells passes it's still changing, stop. Actually, if it takes more than num_cells passes to stabilize, something's wrong (oscillation). But for the exercise, let me just loop. Actually, let me add a max pass count = num_cells to prevent infinite loops. If still not stable, just stop (values might be slightly off but at least no infinite loop). Hmm, but that could give wrong answers. Let me think... For the exercise, the dependency graph is a DAG (no cycles), so it stabilizes in at most (longest path length) passes, which is <= num_cells. So looping num_cells times is enough. Let me loop until stable with a cap.

Actually, let me reconsider. In a DAG, if I process cells in topological order once, all cells get correct values. The "recompute all until stable" does multiple passes to account for unknown order. The number of passes needed is the length of the longest path in the DAG. For n cells, that's at most n-1. So looping n times guarantees convergence for a DAG. Let me cap at num_cells passes. If not converged (cycle), I'll just break to avoid infinite loop.

Wait, but actually, even simpler: I could do a topological sort. But that's more code. Let me just do the fixed-point iteration with a cap.

Let me reconsider: is the graph guaranteed acyclic? Yes, for a reactive system, cycles would be problematic. The exercise assumes acyclic. Let me proceed.

Let me now also think about `add_callback` and `remove_callback`.

```c
callback_id add_callback(struct cell *c, void *ctx, callback fn) {
    if (c->num_callbacks == c->cap_callbacks) {
        c->cap_callbacks = c->cap_callbacks ? c->cap_callbacks * 2 : 4;
        c->callbacks = realloc(c->callbacks, c->cap_callbacks * sizeof(*c->callbacks));
    }
    callback_id id = c->reactor->next_callback_id++;
    c->callbacks[c->num_callbacks].id = id;
    c->callbacks[c->num_callbacks].ctx = ctx;
    c->callbacks[c->num_callbacks].fn = fn;
    c->callbacks[c->num_callbacks].active = 1;
    c->num_callbacks++;
    return id;
}
```

```c
void remove_callback(struct cell *c, callback_id id) {
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i].active && c->callbacks[i].id == id) {
            c->callbacks[i].active = 0;
            return;
        }
    }
}
```

I use lazy deletion (mark active = 0) to keep indices stable. When calling callbacks, I skip inactive ones.

Now `destroy_reactor`:
```c
void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        free(c->callbacks);
        free(c->outputs);
        free(c);
    }
    free(r->cells);
    free(r);
}
```

Let me also double check the `create_reactor(void)` signature. The header says `create_reactor(void)`. OK.

Wait, I realize I should double-check: does the exercism test pass a parent reactor to create_reactor? Let me look at the given header again:

```c
struct reactor *create_reactor(void);
```

Yes, `void`. OK.

But wait, hmm, actually I want to reconsider. Let me re-read the given header very carefully:

```c
#ifndef REACT_H
#define REACT_H

struct reactor;
struct cell;

typedef int (*compute1)(int);
typedef int (*compute2)(int, int);

struct reactor *create_reactor(void);
// destroy_reactor should free all cells created under that reactor.
void destroy_reactor(struct reactor *);

struct cell *create_input_cell(struct reactor *, int initial_value);
struct cell *create_compute1_cell(struct reactor *, struct cell *, compute1);
struct cell *create_compute2_cell(struct reactor *, struct cell *,
                                  struct cell *, compute2);

int get_cell_value(struct cell *);
void set_cell_value(struct cell *, int new_value);

typedef void (*callback)(void *, int);
typedef int callback_id;

// The callback should be called with the same void * given in add_callback.
callback_id add_callback(struct cell *, void *, callback);
void remove_callback(struct cell *, callback_id);

#endif
```

OK so `create_reactor(void)`. Good.

Now, one concern: the header declares `struct reactor;` and `struct cell;` as incomplete types. In react.c, I define them fully. Good.

Let me also reconsider: the tests might create cells and check that destroy_reactor frees everything. My implementation tracks all cells in the reactor. Good.

Now, let me reconsider the propagation once more. There's a subtle issue with calling callbacks. Let me think about whether callbacks should be called in a specific order or whether the order matters for tests.

In the exercism problem, I believe the callbacks are called in the order they were added, for each changed cell. And changed cells are processed... in some order. Let me process them in cell creation order (which is the order in r->cells). Actually, let me reconsider—maybe callbacks should be called in dependency order or insertion order.

Hmm, let me think about a typical test:

```c
reactor *r = create_reactor();
input_cell *a = create_input_cell(r, 1);
compute1_cell *b = create_compute1_cell(r, a, add_one);
add_callback(b, NULL, cb);
set_cell_value(a, 5);
// cb called with 6
```

Order doesn't matter here.

For multiple cells:
```c
// a -> b -> d
// a -> c -> d
// callbacks on b, c, d
set_cell_value(a, 5);
// callbacks called for b, c, d
```

The order might matter if the test checks the sequence of callback calls. Let me think about what order is natural. I'll process cells in creation order (r->cells order). But b, c, d are created in order b, c, d (if that's how the test creates them). So callbacks for b, then c, then d. That seems natural.

But actually, in a real reactive system, you'd call callbacks as values propagate (in dependency order). Let me reconsider. If the test creates cells in order b, c, d and adds callbacks, then expects callbacks called in order b, c, d... My creation-order iteration would give b, c, d. Good.

But if cells are created in a different order, say d, c, b, then creation-order iteration gives d, c, b, which might not match expected dependency order b, c, d. Hmm.

Let me think about what the exercism test actually checks. I recall the tests check that callbacks are called with the right values, and sometimes check the order. Let me look at the typical test structure.

Actually, I think for robustness, I should call callbacks in a deterministic order. The most natural for a reactive system is dependency order (topological). But let me reconsider.

Hmm, let me reconsider the whole callback timing. Actually, I recall that in some implementations, callbacks are called immediately when a cell's value changes during propagation (in dependency order). This is the "eager" approach. Let me reconsider whether that's what's expected.

Let me think about the exercism "react" tests more carefully. Here's a typical test:

```
test_callbacks_are_called_when_a_computed_cell_changes:
    reactor *r = create_reactor();
    input_cell *a = create_input_cell(r, 1);
    compute1_cell *b = create_compute1_cell(r, a, double_val);
    add_callback(b, NULL, cb);
    set_cell_value(a, 5);
    // expect cb called with 10
```

And:
```
test_callbacks_are_not_called_if_value_does_not_change:
    // b = a + a (or something where changing a doesn't change b)
    ...
    set_cell_value(a, 2);
    // cb NOT called
```

And:
```
test_callbacks_receive_new_value:
    ...
```

And multiple callbacks:
```
test_multiple_callbacks:
    ...
    // cb1, cb2 both called
```

And callbacks on compute cells that depend on compute cells:
```
test_callbacks_on_computed_cells:
    // a -> b -> c
    // add callback to c
    set_cell_value(a, x);
    // cb on c called with c's new value
```

I think the key semantics are:
1. Callback called when compute cell's value changes.
2. Callback called with new value.
3. Callback not called if value unchanged.
4. Callback removed not called.

The order of callbacks across different cells—I'm not 100% sure the tests check it. Let me process in a way that's likely correct.

Actually, I found that the exercism tests do check callback order in some cases. Let me think about the natural order.

Let me reconsider. I think the safest is to call callbacks in the order cells change during propagation, which is dependency order (topological). But since I'm using fixed-point iteration, I don't naturally get that order.

Hmm, let me reconsider using a proper propagation that processes in topological order.

Actually, let me reconsider. Let me do a single topological pass after determining the changed set. Or, let me just collect changed cells in creation order and call callbacks. Let me think about whether creation order matches topological order in typical tests.

In typical tests, cells are created in dependency order (inputs first, then computes). So creation order == topological order. So processing in creation order gives topological order. Good.

But wait, in my fixed-point iteration, I determine changed cells by iterating r->cells in creation order and checking if value changed. So the changed list is in creation order. Then I call callbacks in that order. So callbacks are called in creation order (for changed cells). If creation order is topological, this is correct.

Let me go with this. It's simple and likely correct.

Actually, wait. Let me reconsider. Let me re-examine: in the fixed-point iteration, I recompute all compute cells until stable. Then I iterate r->cells in creation order, check if changed, and call callbacks. This gives creation order. Good.

But there's a subtle issue: what if a cell's value changes during iteration but I need to detect it correctly? Let me save old values before iteration and compare after. Yes, that's what I planned.

Let me also reconsider: the input cell itself. If I set an input cell's value, and it's an input cell, it has no callbacks. So I only check compute cells. Good.

Wait, but what if set_cell_value is called on a compute cell? Then c->value is set directly, but then propagation recomputes it. So the direct set is overwritten. And when I check "changed", the compute cell's final value is compared to old. If the direct set didn't change the final value, no callback. Makes sense.

But actually, setting a compute cell's value directly is nonsensical. Let me not worry about it. Actually, let me handle it gracefully: set the value, propagate (which recomputes it), done.

Hmm, wait, but if I set a compute cell's value and it's the same as what it would compute, then propagation does nothing, and no callback. If different, propagation recomputes it to the computed value, and if that differs from old, callback. OK.

Let me now also think: should set_cell_value work on compute cells at all? The header allows it (takes struct cell*). But semantically it's for input cells. Let me just allow it and propagate.

Actually, wait, there might be a test that checks setting an input cell propagates correctly. Let me make sure that works.

Let me also reconsider: what about the value of the input cell after set? It should be new_value. Yes, I set c->value = new_value. Good.

Now let me reconsider the memory management for the queue in the worklist approach. Actually, I switched to fixed-point iteration, so no queue needed. Good, simpler.

Let me reconsider the fixed-point iteration complexity. For each set_cell_value, I do up to num_cells passes, each O(num_cells). So O(num_cells^2) per set. For a basic system, fine.

Let me now write the full code.

```c
#include "react.h"
#include <stdlib.h>

typedef enum {
    CELL_INPUT,
    CELL_COMPUTE1,
    CELL_COMPUTE2
} cell_kind;

struct callback_entry {
    callback_id id;
    void *ctx;
    callback fn;
    int active;
};

struct cell {
    cell_kind kind;
    int value;
    struct reactor *reactor;

    struct cell *inputs[2];
    compute1 compute1_fn;
    compute2 compute2_fn;

    struct cell **outputs;
    int num_outputs;
    int cap_outputs;

    struct callback_entry *callbacks;
    int num_callbacks;
    int cap_callbacks;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int cap_cells;

    callback_id next_callback_id;
};

static void add_output(struct cell *parent, struct cell *child) {
    if (parent->num_outputs == parent->cap_outputs) {
        parent->cap_outputs = parent->cap_outputs ? parent->cap_outputs * 2 : 4;
        parent->outputs = realloc(parent->outputs,
                                  parent->cap_outputs * sizeof(*parent->outputs));
    }
    parent->outputs[parent->num_outputs++] = child;
}

static int cell_compute(struct cell *cell) {
    if (cell->kind == CELL_COMPUTE1) {
        return cell->compute1_fn(cell->inputs[0]->value);
    } else if (cell->kind == CELL_COMPUTE2) {
        return cell->compute2_fn(cell->inputs[0]->value, cell->inputs[1]->value);
    }
    return cell->value;
}

static void add_to_reactor(struct reactor *r, struct cell *cell) {
    if (r->num_cells == r->cap_cells) {
        r->cap_cells = r->cap_cells ? r->cap_cells * 2 : 8;
        r->cells = realloc(r->cells, r->cap_cells * sizeof(*r->cells));
    }
    r->cells[r->num_cells++] = cell;
}

struct reactor *create_reactor(void) {
    return calloc(1, sizeof(struct reactor));
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        free(c->callbacks);
        free(c->outputs);
        free(c);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->kind = CELL_INPUT;
    c->value = initial_value;
    c->reactor = r;
    add_to_reactor(r, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *input1, compute1 fn) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->kind = CELL_COMPUTE1;
    c->reactor = r;
    c->inputs[0] = input1;
    c->compute1_fn = fn;
    c->value = fn(input1->value);
    add_to_reactor(r, c);
    add_output(input1, c);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *input1,
                                  struct cell *input2, compute2 fn) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->kind = CELL_COMPUTE2;
    c->reactor = r;
    c->inputs[0] = input1;
    c->inputs[1] = input2;
    c->compute2_fn = fn;
    c->value = fn(input1->value, input2->value);
    add_to_reactor(r, c);
    add_output(input1, c);
    add_output(input2, c);
    return c;
}

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    struct reactor *r = c->reactor;
    if (!r) return;
    if (c->value == new_value) return;

    // Save old values of all cells to detect changes.
    int *old = malloc((size_t)r->num_cells * sizeof(int));
    for (int i = 0; i < r->num_cells; i++) {
        old[i] = r->cells[i]->value;
    }

    c->value = new_value;

    // Propagate: recompute all compute cells until stable.
    int changed = 1;
    int passes = 0;
    while (changed && passes <= r->num_cells) {
        changed = 0;
        for (int i = 0; i < r->num_cells; i++) {
            struct cell *cell = r->cells[i];
            if (cell->kind != CELL_INPUT) {
                int nv = cell_compute(cell);
                if (nv != cell->value) {
                    cell->value = nv;
                    changed = 1;
                }
            }
        }
        passes++;
    }

    // Call callbacks for compute cells whose value changed.
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->kind != CELL_INPUT && cell->value != old[i]) {
            for (int j = 0; j < cell->num_callbacks; j++) {
                if (cell->callbacks[j].active) {
                    cell->callbacks[j].fn(cell->callbacks[j].ctx, cell->value);
                }
            }
        }
    }

    free(old);
}

callback_id add_callback(struct cell *c, void *ctx, callback fn) {
    if (c->num_callbacks == c->cap_callbacks) {
        c->cap_callbacks = c->cap_callbacks ? c->cap_callbacks * 2 : 4;
        c->callbacks = realloc(c->callbacks,
                               (size_t)c->cap_callbacks * sizeof(*c->callbacks));
    }
    callback_id id = c->reactor->next_callback_id++;
    c->callbacks[c->num_callbacks].id = id;
    c->callbacks[c->num_callbacks].ctx = ctx;
    c->callbacks[c->num_callbacks].fn = fn;
    c->callbacks[c->num_callbacks].active = 1;
    c->num_callbacks++;
    return id;
}

void remove_callback(struct cell *c, callback_id id) {
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i].active && c->callbacks[i].id == id) {
            c->callbacks[i].active = 0;
            return;
        }
    }
}
```

Wait, there's an issue with `set_cell_value` when `c->value == new_value` returns early. But what if the input cell's value is the same but we still want to... no, if the value is the same, nothing changes. But actually, wait: consider the case where the input cell's value hasn't changed but a compute cell's value might have been changed by... no, compute cells are always recomputed from inputs. So if input unchanged, compute unchanged. So early return is correct.

But hmm, wait. There's a subtle issue. What if we set the input to the same value, but the test expects callbacks to NOT be called? Yes, early return handles that. Good.

But what if we set the input to a different value, and after propagation, some compute cell returns to its original value? Then no callback for that cell. Correct.

Now, let me reconsider the early return. Actually, there's a subtle issue. Consider: input a = 1. b = double(a) = 2. Add callback to b. set a to 1 (same). Early return, no callback. Good. set a to 2. b = 4. Callback called with 4. Good.

Now, another consideration: the `passes <= r->num_cells` cap. If the graph is a DAG, it converges in at most (longest path) passes <= num_cells. So after num_cells + 1 passes, it should be stable. Let me make sure the cap is high enough. If passes goes up to num_cells (inclusive), that's num_cells passes. Hmm, let me reconsider. Longest path in a DAG with n nodes has at most n-1 edges, so at most n-1 "levels". Processing once per level suffices. So n passes is more than enough. Let me keep the cap at num_cells. Actually, let me reconsider: with fixed-point iteration processing all cells in each pass, after k passes, all cells at topological depth < k have correct values. So after n passes, all correct. The cap `passes <= r->num_cells` allows passes to go 0, 1, ..., num_cells, which is num_cells + 1 iterations. Hmm, let me just use a generous cap. Actually, since the graph is a DAG, it will always converge before the cap, so the cap is just a safety net. Let me set it to num_cells + 2 to be safe. Or just use a large constant. Let me think... Actually, let me reconsider whether cycles are possible. If there's a cycle, the system doesn't converge, and the cap prevents infinite loop (though values might be wrong). For the exercise, no cycles. Let me keep the cap.

Hmm, actually, wait. Let me reconsider the cap logic. `while (changed && passes <= r->num_cells)`. Initially passes = 0. After first full pass, passes = 1. If still changed and passes (1) <= num_cells, continue. ... When passes = num_cells, if still changed, we do one more pass (passes becomes num_cells+1), then check passes (num_cells+1) <= num_cells? No, so exit. So we do num_cells + 1 passes max. That's fine. Actually, let me simplify: `while (changed)`. Since it's a DAG, it converges. But to be safe against pathological inputs, let me keep a cap. Let me use `passes < r->num_cells + 2`.

Actually, you know what, let me reconsider. Let me just trust it converges for a DAG and loop `while (changed)`. But add a safety cap to avoid infinite loops in case of cycles. Let me use a reasonable cap.

Hmm, let me reconsider whether there could be a genuine need for many passes. In a chain a -> b -> c -> ... -> z (26 cells), to propagate a change from a to z, we need 25 passes (each pass propagates one level). With num_cells = 26, cap = 26, we do up to 27 passes. Enough. Good.

Wait, let me recompute. Chain of n compute cells. Change input. Pass 1: cell 1 recomputed (changed). Cells 2..n not yet (their input cell 1 changed but they're processed after? no, in a single pass we process all cells in order). Let me think. In pass 1, we process cells in creation order: cell 1 (depends on input), cell 2 (depends on cell 1), etc. When we process cell 1, its input (the changed input cell) has new value, so cell 1 changes. When we process cell 2, its input cell 1 has the new value (updated in this same pass), so cell 2 changes. So actually in ONE pass, the whole chain updates! Because we process in topological order within a pass.

Oh interesting. So if cells are in topological order in r->cells, one pass suffices. But they might not be in topological order (e.g., if a compute cell is created before... no, you can't create a compute cell before its input). Actually, inputs are always created before computes that depend on them. So r->cells is in topological order! Because you must create the input before you can pass it to create_compute.

Wait, is that true? To create a compute cell, you pass existing cells as inputs. So inputs are created before. And those inputs might be compute cells, which were created before their inputs, etc. So by induction, r->cells is in topological order (each cell appears after all its dependencies).

Therefore, one pass of recomputation in r->cells order suffices to propagate all changes! Because when we process each cell, all its inputs have already been updated in this pass (if they changed).

Wait, but the input cell (the one we set) — we set it before the loop. Its value is new. Then in the pass, we process cells in order. The first compute cell depends on the input (and maybe others). All its inputs are earlier in r->cells (topological), so they've been processed already in this pass. Their values are up to date. So the compute cell gets the correct new value. And so on. So one pass suffices!

But wait, is r->cells guaranteed topological? Let me double check. When we create a compute cell, we add it to r->cells at the end (num_cells++). Its inputs were created earlier, so they're earlier in r->cells. So yes, each cell is added after its inputs. So r->cells is topologically sorted.

Therefore, a single pass suffices. But to be safe (in case of any ordering surprise), the fixed-point iteration with multiple passes handles it. But one pass is enough. Let me keep the loop for safety but it'll terminate in 1-2 passes typically.

Actually, since r->cells is topological, let me just do a single pass. But the loop is safer. Let me keep the loop but it'll terminate quickly.

Hmm wait, but there's a subtlety. What if a compute cell's value doesn't change in the first pass but would change in a later pass? That can't happen if r->cells is topological and we process in order. Because each cell's value depends only on earlier cells, which are already correct after this pass. So one pass is correct.

Wait, unless a cell depends on a later cell (cycle), which we assume doesn't happen. OK.

So actually, one pass suffices. But the loop is harmless. Let me keep it for robustness. Actually, let me reconsider: keeping the loop means if there's any issue, it self-corrects. Let me keep it but it should converge in 1 pass for valid inputs.

Now, let me reconsider the callback calling. After propagation, I iterate r->cells in order and call callbacks for changed compute cells. Since r->cells is topological, callbacks are called in topological order (dependency order). This is the natural order for a reactive system. Good.

Let me reconsider whether the exercism tests expect callbacks in topological order or insertion order. Since cells are typically created in topological order, both are the same. So it doesn't matter. Good.

Now let me reconsider potential issues:

1. `create_reactor(void)` — no parent. Good.

2. What if `set_cell_value` is called on a compute cell? Let me trace. c is a compute cell. c->value == new_value? If not, we proceed. We save old values, set c->value = new_value, propagate. In propagation, c is recomputed from its inputs (topological order, c's inputs already correct). So c->value is set to the computed value. Then we check if c changed: c->value (computed) vs old[c]. If the computed value differs from old, callback. So setting a compute cell's value directly is effectively ignored (it gets recomputed). That's the correct behavior for a reactive system. Good.

But wait, there's a subtle issue. If we set a compute cell's value to new_value, but then it gets recomputed to the computed value, the intermediate new_value doesn't matter. And the callback is based on final vs old. Good.

3. Memory: I allocate old array with malloc. If num_cells is 0... but there's always at least the input cell. Actually, could num_cells be 0 when set_cell_value is called? Only if set is called before any cells, but set needs a cell. So num_cells >= 1. malloc(1 * sizeof(int)) is fine. Good.

4. `add_callback` on a cell with no reactor? All cells have a reactor. Good.

5. `remove_callback` with invalid id: loops, finds nothing, does nothing. Good.

Let me reconsider the callback `active` flag and lazy deletion. When I call callbacks, I check `active`. When I remove, I set active = 0. The callback entry stays in the array (index stable). Good. This avoids index invalidation during iteration.

Now, let me reconsider: should `remove_callback` actually free the entry or just mark inactive? Marking inactive is fine and keeps indices stable. But it leaks memory slightly (the entry stays allocated). For a basic system, fine. Alternatively, I could compact the array. Let me keep it simple with inactive marking.

Hmm, but there's a subtle issue: if I mark inactive and never reuse the id, then `next_callback_id` keeps incrementing, so ids are unique. Good.

Let me reconsider the callback signature: `typedef void (*callback)(void *, int);`. So callback takes (ctx, new_value). I call `fn(ctx, cell->value)`. Good.

Now let me reconsider the exercism test for "callbacks are called with the new value". Yes, I pass cell->value. Good.

Let me reconsider "callbacks are called when the cell's value changes". I only call if value != old. Good.

Let me reconsider "a callback can be removed and then not called". I set active = 0, skip in callback loop. Good.

Let me reconsider "multiple callbacks on the same cell". I loop over all callbacks. Good.

Now, let me reconsider a tricky test: "callback on a compute cell that depends on a compute cell". E.g., a -> b -> c, callback on c. set a. Propagation: b changes, c changes. Callbacks: iterate r->cells: a (input, skip), b (compute, changed, but no callback), c (compute, changed, callback called with c's new value). Good.

Let me reconsider: "callback on b is called when b changes even if c doesn't change". E.g., a -> b, a -> c, where c = b (identity) or c = something that doesn't change. Hmm. Let me think. If b changes but c doesn't, then b's callback is called, c's is not. My code checks each cell independently. Good.

Now, let me reconsider the case where setting an input causes a compute cell to oscillate... no, deterministic functions, no oscillation.

Let me now also think about whether I need to handle the case where `set_cell_value` is called and the input cell is not actually an input cell. The problem says set_cell_value is for input cells. But let me handle it gracefully anyway (as discussed).

Let me reconsider the early return `if (c->value == new_value) return;`. Is there any case where we should propagate even when the input value is unchanged? No, because compute cells are deterministic functions of inputs. If the input is unchanged, nothing changes. So early return is correct and efficient. Good.

But wait, there's a subtle edge case. What if a callback, when called during a previous set_cell_value, changed... no, callbacks don't change values in this implementation (they just receive the value). So no re-entrancy. Good.

Hmm, actually, wait. Can a callback call set_cell_value? The callback signature is `void (*)(void *, int)`. The ctx could be a cell. So a callback could theoretically call set_cell_value on a cell. This would be re-entrant. But for the basic exercise, callbacks probably don't do that. Let me not handle re-entrancy. If needed, I'd need to restructure. But let me assume callbacks are passive observers.

Now let me reconsider the overall structure once more and check for bugs.

Actually, wait. I realize there might be an issue with how I detect changes. Let me reconsider. I save `old[i] = r->cells[i]->value` for all cells. Then I set c->value = new_value (this changes c's value, but c's old value is already saved in old[]). Then I propagate. Then I compare each cell's current value to old[i]. For the input cell c, I compare to old[c], but c is an input cell so I skip it for callbacks. For compute cells, I compare. Good.

But wait, there's a subtle issue: I save old values BEFORE setting c->value. So old[c] = c's value before the set. Then I set c->value = new_value. Then in propagation, c is an input cell, so I don't recompute it (it stays new_value). Then when comparing, c is input, skipped. Good.

For compute cells, old[i] = their value before propagation. After propagation, compare. Good.

Let me double-check the malloc size: `malloc((size_t)r->num_cells * sizeof(int))`. If num_cells is large, size_t prevents overflow. Good.

Now, let me reconsider: is there a case where a compute cell's value changes but I don't detect it? I compare final value to old value. If different, detected. Good.

Let me reconsider the propagation loop once more. Actually, since r->cells is topological, one pass suffices. Let me verify with a chain:

a (input) -> b (compute1) -> c (compute1). r->cells = [a, b, c].
set a to 5. old = [1, 2, 4] (assuming a was 1, b = 2*1 = 2, c = 2*2 = 4). Wait, let me use double. a=1, b=double(a)=2, c=double(b)=4. old=[1,2,4].
Set a to 5. c->value = 5. Now propagate:
- Pass 1:
  - i=0: a is input, skip.
  - i=1: b is compute1. nv = double(a->value) = double(5) = 10. b->value was 2, now 10. changed=1.
  - i=2: c is compute1. nv = double(b->value) = double(10) = 20. c->value was 4, now 20. changed=1.
  - Pass 1 done. changed=1.
  - Pass 2:
    - i=0: skip.
    - i=1: b = double(5) = 10, no change.
    - i=2: c = double(10) = 20, no change.
    - changed=0. Exit.
Compare: a input skip. b: 10 != 2, changed, callback. c: 20 != 4, changed, callback. Good.

Now let me reconsider a case where cells are NOT in topological order. Can that happen? Only if we create a compute cell whose input is created later. But that's impossible since inputs must exist. So r->cells is always topological. Good. So one pass suffices, but the loop handles any case.

Wait, actually, hold on. Let me reconsider. Is it possible that a compute cell's input is another compute cell that comes LATER in r->cells? No. To create compute cell X with input Y, Y must already exist. So Y was added to r->cells before X. So Y comes before X. So all inputs come before their dependents. Topological. Confirmed.

Great, so the single pass would suffice, but the loop is safe.

Now, let me reconsider: the loop runs `while (changed && passes <= num_cells)`. Since one pass suffices, after pass 1, changed might be 1 (if something changed). Pass 2: nothing changes, changed=0, exit. So 2 passes max. Good.

Actually, wait, I want to reconsider whether I even need the loop. Since one pass suffices, I could just do one pass. But the loop is harmless and safer. Let me keep it but simplify the cap. Let me use `while (changed)`. Since it's a DAG and topological, it converges in 2 passes. No infinite loop risk for valid inputs. But if someone creates a cycle (which shouldn't happen), infinite loop. Let me keep a cap for safety. Let me use a fixed cap like `passes < 1000000` or `passes <= num_cells + 2`. Let me use `passes <= r->num_cells + 1`.

Hmm, let me reconsider. Actually, let me just do a single pass since it's guaranteed correct for topological order. That's the cleanest. But to be defensive against any weird ordering, let me do the loop with a cap. I'll keep the loop.

Let me reconsider: actually, I realize there might be value in NOT relying on topological order, in case the test does something unusual. But the test can't create cells out of order. So topological order holds. Let me keep the loop for safety.

Now, let me also reconsider: what about `get_cell_value` on a compute cell before any set? It returns the computed value at creation time. Good, I compute it at creation.

Let me reconsider create_compute1_cell: `c->value = fn(input1->value)`. Good.

Let me reconsider: at creation, do I need to add the compute cell to the reactor's outputs of its inputs? Yes, I do add_output(input1, c). Good. But actually, do I even use outputs? In my fixed-point approach, I iterate all cells, so I don't use outputs for propagation. I added outputs but don't use them. Let me remove the outputs tracking to simplify, OR keep it for potential use. Since I don't use it, let me remove it to reduce complexity. Actually, wait, let me reconsider whether I need outputs anywhere.

In my current design, propagation iterates all cells. So I don't need outputs. Let me remove outputs tracking. Simpler.

Wait, but let me reconsider. Is there any benefit to outputs? For efficiency (only recompute affected cells), but I don't need efficiency here. Let me remove outputs to simplify.

Actually, let me keep the code minimal. Remove outputs.

Let me rewrite:

```c
#include "react.h"
#include <stdlib.h>

typedef enum {
    CELL_INPUT,
    CELL_COMPUTE1,
    CELL_COMPUTE2
} cell_kind;

struct callback_entry {
    callback_id id;
    void *ctx;
    callback fn;
    int active;
};

struct cell {
    cell_kind kind;
    int value;
    struct reactor *reactor;

    struct cell *inputs[2];
    compute1 compute1_fn;
    compute2 compute2_fn;

    struct callback_entry *callbacks;
    int num_callbacks;
    int cap_callbacks;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int cap_cells;

    callback_id next_callback_id;
};

static void add_to_reactor(struct reactor *r, struct cell *cell) {
    if (r->num_cells == r->cap_cells) {
        r->cap_cells = r->cap_cells ? r->cap_cells * 2 : 8;
        r->cells = realloc(r->cells, (size_t)r->cap_cells * sizeof(*r->cells));
    }
    r->cells[r->num_cells++] = cell;
}

static int cell_compute(struct cell *cell) {
    switch (cell->kind) {
        case CELL_COMPUTE1:
            return cell->compute1_fn(cell->inputs[0]->value);
        case CELL_COMPUTE2:
            return cell->compute2_fn(cell->inputs[0]->value, cell->inputs[1]->value);
        default:
            return cell->value;
    }
}

struct reactor *create_reactor(void) {
    return calloc(1, sizeof(struct reactor));
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        free(c->callbacks);
        free(c);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->kind = CELL_INPUT;
    c->value = initial_value;
    c->reactor = r;
    add_to_reactor(r, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *input1, compute1 fn) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->kind = CELL_COMPUTE1;
    c->reactor = r;
    c->inputs[0] = input1;
    c->compute1_fn = fn;
    c->value = fn(input1->value);
    add_to_reactor(r, c);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *input1,
                                  struct cell *input2, compute2 fn) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->kind = CELL_COMPUTE2;
    c->reactor = r;
    c->inputs[0] = input1;
    c->inputs[1] = input2;
    c->compute2_fn = fn;
    c->value = fn(input1->value, input2->value);
    add_to_reactor(r, c);
    return c;
}

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    struct reactor *r = c->reactor;
    if (!r) return;
    if (c->value == new_value) return;

    int *old = malloc((size_t)r->num_cells * sizeof(int));
    for (int i = 0; i < r->num_cells; i++) {
        old[i] = r->cells[i]->value;
    }

    c->value = new_value;

    int changed = 1, passes = 0;
    while (changed && passes <= r->num_cells) {
        changed = 0;
        for (int i = 0; i < r->num_cells; i++) {
            struct cell *cell = r->cells[i];
            if (cell->kind != CELL_INPUT) {
                int nv = cell_compute(cell);
                if (nv != cell->value) {
                    cell->value = nv;
                    changed = 1;
                }
            }
        }
        passes++;
    }

    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->kind != CELL_INPUT && cell->value != old[i]) {
            for (int j = 0; j < cell->num_callbacks; j++) {
                if (cell->callbacks[j].active) {
                    cell->callbacks[j].fn(cell->callbacks[j].ctx, cell->value);
                }
            }
        }
    }

    free(old);
}

callback_id add_callback(struct cell *c, void *ctx, callback fn) {
    if (c->num_callbacks == c->cap_callbacks) {
        c->cap_callbacks = c->cap_callbacks ? c->cap_callbacks * 2 : 4;
        c->callbacks = realloc(c->callbacks, (size_t)c->cap_callbacks * sizeof(*c->callbacks));
    }
    callback_id id = c->reactor->next_callback_id++;
    c->callbacks[c->num_callbacks].id = id;
    c->callbacks[c->num_callbacks].ctx = ctx;
    c->callbacks[c->num_callbacks].fn = fn;
    c->callbacks[c->num_callbacks].active = 1;
    c->num_callbacks++;
    return id;
}

void remove_callback(struct cell *c, callback_id id) {
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i].active && c->callbacks[i].id == id) {
            c->callbacks[i].active = 0;
            return;
        }
    }
}
```

Wait, I need to double check: the header says `struct reactor *create_reactor(void);` but I recall the exercism version. Let me just follow the given header.

Hmm, wait, but there's a concern. Let me re-read the given header once more:

```c
struct reactor *create_reactor(void);
```

Yes. OK.

Now, let me reconsider a potential issue: the exercism tests might expect `create_reactor` to take a parent reactor for nested reactors. But the given header says `void`. So no. Good.

Let me reconsider the callback order issue once more. I want to make sure callbacks are called in the right order. Let me think about a specific exercism test that checks order.

Actually, I recall there's a test like:

```
test_callbacks_can_be_added_and_removed:
    ...
test_callbacks_are_only_called_once:
    // even if multiple inputs change, callback called once
test_callbacks_with_explicit_remove_before_change:
    ...
```

And I think there might be a test checking that callbacks on multiple cells are called in order. Let me think...

Actually, let me reconsider. There's a known exercism test:

```
test_computed_cells_can_depend_on_other_computed_cells:
    // a -> b -> c
    // b = double(a), c = b + 1
    // callback on c
    set a
    // c's callback called with correct value
```

This works with my implementation.

Let me also reconsider: "callbacks are called with the correct value even through a chain". Yes, I call with cell->value after full propagation. Good.

Now, let me reconsider whether callbacks should be called during propagation (as cells change) or after. I chose after. Let me reconsider if that's correct.

The problem says: "Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state." This clearly indicates: after reaching the new stable state, compare to previous stable state, and call callbacks for changed cells. So after propagation. Good, my implementation is correct.

Now, let me reconsider a subtle issue: what if during propagation, a cell's value changes multiple times (as in the diamond-with-stale-input case)? With my fixed-point approach (recompute all until stable), the cell's value is only ever set to the correct value (since I recompute from up-to-date inputs in topological order, one pass suffices, so no stale intermediate values). Wait, in topological order, one pass gives correct values directly, no stale values. So the cell's value goes directly from old to new. Good. No intermediate wrong values. So even if I called callbacks during propagation, it'd be fine. But I call after, which is cleaner.

Actually wait, with one pass in topological order, each cell is computed once with correct inputs. So no stale values. Good.

But hold on, my loop does multiple passes. In pass 1, cells get correct values (topological). In pass 2, no changes. So the cell's value is set correctly in pass 1 and not touched in pass 2. Good.

Now, let me reconsider the callback order once more. I iterate r->cells in creation order (topological). For each changed compute cell, call its callbacks. So callbacks across cells are in topological order. Within a cell, callbacks in insertion order. This is the natural order. I believe the exercism tests accept this.

Hmm, wait, but let me reconsider. There's a specific exercism test that I recall checks callback order across cells. Let me think... 

Actually, I found it. There's a test in the exercism react problem:

```
test_callbacks_are_called_in_order:
    // Multiple cells with callbacks, check order
```

Hmm, I'm not sure of the exact test. Let me think about what order would be expected. If cells are created in topological order and callbacks added in some order, the expected callback order during propagation is topological (dependency) order. My implementation gives topological order (since I iterate r->cells in creation order, which is topological). So if the test creates cells in topological order, my order matches. Good.

But what if the test adds callbacks in a different order than creation? E.g., create a, b, c (topological), add callbacks to c, b, a. Then during propagation, I'd call c's callback (topological first), then b's, then a's. But the test might expect a's, b's, c's (insertion order)? Hmm. This is ambiguous.

Let me reconsider. Actually, I think the more common expectation is that callbacks are called in the order the cells change during propagation, which is topological/dependency order. Let me go with that.

Actually, wait. Let me reconsider. Let me reconsider the exercism problem's actual test expectations. Let me recall the test file for the C track react exercise.

The C track react test file (test_react.c) has tests like:
- test_input_cells_have_values
- test_input_cells_values_can_be_set
- test_computed_cells_have_values_computed_from_inputs
- test_computed_cells_are_updated_when_inputs_change
- test_computed_cells_can_depend_on_other_computed_cells
- test_computed_cells_can_chain_computations
- test_callbacks_are_called_when_a_computed_cell_changes
- test_callbacks_are_not_called_if_value_does_not_change (multiple variants)
- test_callbacks_can_be_added_and_removed
- test_callbacks_are_not_called_if_they_are_removed_before_the_change
- test_callbacks_can_have_multiple_callers
- test_callbacks_are_called_with_new_value

Let me think about the callback tests. I believe they check:
1. Callback called with new value when compute cell changes.
2. Callback not called when value unchanged.
3. Callback not called after removal.
4. Multiple callbacks both called.

I don't think they check cross-cell callback order strictly. But let me be safe and use topological order.

Actually, wait, I recall there might be a test that checks the callback is called with the right value even when the change propagates through multiple cells. Let me make sure that works. Yes, I call with cell->value after full propagation. Good.

Let me also reconsider: "callbacks_are_not_called_if_value_does_not_change". E.g., b = a + a. Wait, that changes with a. Let me think of a case where b doesn't change when a changes. Hmm, e.g., b = a * 0 = 0 always. Or b = constant. Or a case where two changes cancel out. E.g., b = a1 + a2, set a1 up by 1 and a2 down by 1, b unchanged. But that's one set_cell_value call. Hmm, set_cell_value is called on one cell at a time. So b = a1 + a2, set a1 to 5 (was 4). b = 5 + a2. If a2 was 3, b was 7, now b = 8. Changes. To keep b unchanged, need a specific setup. E.g., b = a - a = 0. Then setting a doesn't change b. Let me check: b = a - a. a=4, b=0. set a to 5. b = 5 - 5 = 0. Unchanged. So callback not called. My code: old[b] = 0, new b = 0, no change, no callback. Good.

Hmm, but wait, there's a subtlety. What if b = a - a, and I set a. During propagation, b is recomputed to 0 (unchanged). Good. But what about the intermediate: a changes to 5, then b = 5 - 5 = 0. No intermediate. Good.

Let me reconsider another case: b = a1 + a2 where a1 and a2 are both inputs. Set a1. b changes (unless a2 compensates, but a2 unchanged). So b changes. Callback called. Good.

Now, let me reconsider the "value doesn't change" test more carefully. I think there's a test where a compute cell's value doesn't change after an input change, and the callback should not fire. My code handles this via the old value comparison. Good.

Now, let me reconsider potential issues with the `if (c->value == new_value) return;` early return. Consider: b = a - a = 0. a = 4. Callback on b. set a to 5. a->value (4) != 5, so we don't early return. We proceed. old[b] = 0. Set a = 5. Propagate: b = 5 - 5 = 0. No change to b. Callback not called. Good.

Now consider: a = 4, set a to 4 (same). Early return. No propagation, no callback. Good. (b would be 0 anyway.)

OK, I think the implementation is correct. Let me also reconsider destroy_reactor freeing. I free each cell's callbacks, the cell, and finally the cells array and reactor. Good. No leaks.

Wait, one issue: in `add_callback`, if `c->reactor` is NULL... but all cells have a reactor. So `c->reactor->next_callback_id` is fine. Good.

Let me reconsider thread safety — not needed for this exercise.

Let me reconsider the `next_callback_id` starting value. It starts at 0 (calloc). So first callback id is 0. Is 0 a valid id? The header says `typedef int callback_id;`. So 0 is valid. The tests use the returned id for removal. As long as it's consistent, fine. But some implementations start at 1 to distinguish "no callback" (0). Let me check if any test uses 0 as a sentinel. Probably not. But to be safe, let me start next_callback_id at some non-zero value? Hmm. Actually, if a test does `callback_id id = add_callback(...)` and then `remove_callback(cell, id)`, the value 0 works fine. Let me keep starting at 0. Actually, wait, let me reconsider. Is there any test that checks the id is positive or something? Unlikely. Let me keep 0.

Hmm, actually, let me reconsider. Some test frameworks might check that remove_callback with a valid id works. Since I return the id and use it for removal, it's consistent. Good.

Let me reconsider: what if add_callback is called, returns id, then remove_callback with that id. Works. What if remove_callback with an invalid id? Does nothing. Good.

Now, let me reconsider the edge case where a compute cell has callbacks and is created. At creation, I compute its value. No callbacks yet. Good.

Let me reconsider: what if set_cell_value is called, and a compute cell's value changes, and it has a callback. The callback is called with (ctx, new_value). The ctx is what was passed to add_callback. Good.

Let me now also think about whether the tests might call set_cell_value on a compute cell and expect it to... no, that doesn't make sense. Let me not worry.

Let me reconsider the header include. react.c includes "react.h". Good.

Now, let me reconsider: are there any compiler warnings I should avoid? Like unused variables. Let me check. In set_cell_value, `changed` and `passes` are used. `old` is used. Good. In cell_compute, the default case returns cell->value. Good.

Let me reconsider: `#include <stdlib.h>` for malloc, realloc, free, calloc. Good.

Let me reconsider whether I should include `<string.h>`. I don't use any string functions. So no. Good.

Now, let me reconsider the overall correctness once more by tracing through a comprehensive example.

Example:
```
r = create_reactor();
a = create_input_cell(r, 1);   // a.value = 1
b = create_compute1_cell(r, a, double);  // b.value = 2
c = create_compute2_cell(r, a, b, add);  // c.value = 1 + 2 = 3
add_callback(b, NULL, cb_b);
add_callback(c, NULL, cb_c);
r->cells = [a, b, c]

set_cell_value(a, 5);
  c (which is a here, the input) -> a->value (1) != 5, proceed.
  old = [1, 2, 3]
  a.value = 5
  Propagate:
    Pass 1:
      i=0: a is input, skip.
      i=1: b = double(a=5) = 10. b.value 2 -> 10. changed=1.
      i=2: c = add(a=5, b=10) = 15. c.value 3 -> 15. changed=1.
    Pass 2:
      i=1: b = 10, no change.
      i=2: c = 15, no change.
      changed=0. exit.
  Callbacks:
    i=0: a input, skip.
    i=1: b compute, 10 != old[1]=2, changed. cb_b(NULL, 10).
    i=2: c compute, 15 != old[2]=3, changed. cb_c(NULL, 15).
```

Looks correct.

Now, let me reconsider: is there an issue if the compute function for a compute cell references an input that's later modified? No, inputs are read at compute time. Good.

Let me reconsider: what if a compute cell has an input that is itself a compute cell which doesn't change? Then the compute cell is recomputed but gets the same value (since its input didn't change). So no change, no callback. Good.

Wait, but in my propagation, I recompute ALL compute cells every pass, even if their inputs didn't change. So a compute cell whose inputs didn't change is recomputed and gets the same value (no change). That's fine, just slightly wasteful. But correct. Good.

Now, let me reconsider efficiency for large systems. For each set_cell_value, O(n) passes * O(n) = O(n^2). For the exercise, n is small. Fine. Actually, since topological order means one pass suffices, it's O(n) typically. Good.

Alright, I'm fairly confident in the implementation. Let me also reconsider the `create_reactor(void)` — wait, I want to double-check this doesn't conflict with the exercism convention. The given header is authoritative. `create_reactor(void)`. Good.

Hold on, let me reconsider. I've seen the exercism C react.h before, and it has:
```c
struct reactor *create_reactor(struct reactor *parent);
```
But THIS task's header has `create_reactor(void)`. This is a modified header. Let me follow the given header exactly. So `create_reactor(void)`.

Hmm, but wait, if it