Let me analyze this task. I need to implement a basic reactive system in C.

Let me understand the requirements:

1. **Reactor**: A container that holds cells
2. **Input cells**: Have settable values
3. **Compute cells**: Values computed in terms of other cells
4. **Value propagation**: When an input value changes, values propagate to reach a new stable state
5. **Callbacks**: Compute cells can register change notification callbacks
6. **Callback invocation**: Call callbacks when the cell's value changes in a new stable state compared to previous stable state

Let me think about the API:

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

Let me think about the data structures.

```c
struct reactor {
    // list of all cells
    struct cell **cells;
    int num_cells;
    int capacity_cells;
};

struct cell {
    int value;
    int type; // INPUT or COMPUTE
    
    // for compute cells
    compute1 compute1_fn;
    compute2 compute2_fn;
    struct cell *input1;
    struct cell *input2;
    
    // callbacks
    struct callback **callbacks;
    int num_callbacks;
    int capacity_callbacks;
    
    // reverse dependencies (cells that depend on this cell)
    struct cell **dependents;
    int num_dependents;
    int capacity_dependents;
    
    // reactor pointer
    struct reactor *reactor;
    
    callback_id next_callback_id;
};
```

Let me think about the algorithm for propagation.

When `set_cell_value` is called on an input cell:
1. Set the input cell's value
2. Recompute all compute cells transitively
3. Determine which cells changed value
4. Call callbacks for cells that changed

For propagation, I can use a topological approach or iterative recomputation.

Let me think about a simple approach:
- Maintain a list of all cells in the reactor.
- When a change happens, mark the changed input cell.
- Do a topological propagation.

Actually, a common approach in these exercises (this looks like the Exercism reactive-systems exercise) is to:

1. Keep a list of all cells.
2. When setting an input value, recompute in topological order.
3. Track previous values to determine changes.

Let me think about the topological ordering. I need to ensure that a cell is computed before any cell that depends on it.

One approach: repeatedly sweep through all compute cells until no more changes occur. This is simple but might be inefficient. However, for correctness it works if there are no cycles (reactive systems assume a DAG).

Actually, let me do a proper topological sort or use a queue-based approach.

Let me use a BFS/DFS approach:
1. When input changes, add it to a queue.
2. While queue is non-empty, pop a cell, recompute its dependents, and if a dependent's value changed, add it to the queue.

But we also need to track which cells changed for callback invocation.

Let me think more carefully.

Approach with topological order:
1. When `set_cell_value` is called:
   - Save old values of all cells (or just track changes).
   - Set the input value.
   - Recompute all compute cells in topological order.
   - For each compute cell, if its value changed, trigger callbacks.

Actually, the simplest correct approach that handles the "new stable state" requirement:

1. Record old values.
2. Apply the new input value.
3. Propagate changes using a worklist algorithm (like Kahn's algorithm for topological sort, or iterative).
4. After propagation, for each cell that changed, invoke callbacks with the new value.

Let me implement a worklist-based propagation:

```c
void propagate(struct cell *start) {
    // BFS from start
    // For each dependent, recompute value
    // If value changed, add to worklist and mark for callback
}
```

Let me think about the data structure for the worklist. I'll maintain:
- A queue of cells that need to be recomputed.
- As we recompute, if a cell's value changes, we enqueue its dependents.

But for callbacks, I need to know which cells changed from the previous stable state. If a cell is recomputed multiple times during propagation, I should only call the callback once with the final (new stable state) value, and only if it actually changed.

Let me structure it this way:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->type != INPUT) return; // or handle appropriately
    
    // Record old values for changed detection
    // Actually, let me track changes during propagation
    
    // Set input value
    c->value = new_value;
    
    // Propagate
    struct cell **worklist = ...;
    int worklist_len = 0;
    add c->dependents to worklist;
    
    // For each cell in worklist, recompute
    // If changed, call callbacks, add new dependents
    
    // Handle the case where a cell appears multiple times in worklist
}
```

Hmm, let me think about whether a cell can appear multiple times in the worklist. Consider:

A -> B, A -> C, B -> D, C -> D

If A changes, then B and C change, then D is enqueued twice. When we process D the first time, we recompute it (value changes), enqueue D's dependents. When we process D the second time, we recompute it again (value unchanged now), so we don't re-enqueue. But D's callback should only fire once.

So I need to be careful about callback firing. Let me handle callbacks separately from propagation.

Approach:
1. Record the old value of every cell (deep copy into an array).
2. Apply input change.
3. Propagate by recomputing compute cells in topological order.
4. After propagation, compare each cell's new value to its old value. If different, fire callbacks.

This is clean and correct. Let me use a topological sort.

Actually, to keep it robust even without a fixed topological order, I can just do multiple passes until convergence. But topological order is cleaner. Let me compute the topological order once (or on demand).

Let me store cells in the reactor. The order of creation is not necessarily topological, but I can compute a topological order.

Wait, actually cells can be created at any time, and a compute cell references existing cells. So the dependency graph is built incrementally. I could maintain topological order dynamically, but it's easier to compute on demand.

Let me just do iterative propagation with a worklist, but handle callbacks via old-value comparison.

Let me reconsider. I'll maintain:
- `reactor->cells`: array of all cells
- `reactor->num_cells`

When I need to propagate:
1. Allocate an array of old values (or a snapshot of values).
2. Set input value.
3. Use a worklist (queue) initialized with the input cell's dependents.
4. Process worklist: pop a cell, recompute its value based on its inputs, enqueue changed dependents.
5. After worklist empty, iterate over all cells, compare to old values, fire callbacks for changed ones.

For the worklist, a cell might be processed multiple times. That's fine for correctness of the value (it converges), but I need to make sure the callback fires only once with the final value. Since I compare old vs final value at the end, callbacks fire correctly.

But wait, there's a subtlety: I record old values BEFORE propagation. During propagation, I update values. At the end, I compare each cell's current value to its recorded old value. If different, fire callback. This works regardless of how many times a cell was recomputed during propagation.

Let me implement the worklist with a simple dynamic array acting as a queue.

```c
static void recompute_cell(struct cell *c) {
    if (c->type == INPUT) return;
    int new_value;
    if (c->type == COMPUTE1) {
        new_value = c->compute1_fn(c->input1->value);
    } else if (c->type == COMPUTE2) {
        new_value = c->compute2_fn(c->input1->value, c->input2->value);
    }
    if (new_value != c->value) {
        c->value = new_value;
        // enqueue dependents
    }
}
```

Now let me think about the enqueue logic. When I pop a cell and it changed, I need to add its dependents to the worklist. But a dependent might already be in the worklist. To avoid processing the same cell too many times, I could deduplicate, but it's not necessary for correctness. Let me just allow duplicates but be mindful of performance. For simplicity, let me allow duplicates; it converges.

Actually, let me reconsider using a cleaner topological approach to avoid any infinite loop concerns (though a DAG won't loop forever).

Let me implement Kahn's algorithm for topological sort, but I only need to sort the subgraph affected by the change. Actually, simpler: I'll just propagate with a worklist and deduplicate to keep it efficient.

Let me think about whether deduplication matters. In the worst case, a cell could be enqueued O(E) times, leading to O(V*E) recomputations. For a basic exercise, this is probably fine, but let me add deduplication to be safe.

Actually, let me reconsider. A cleaner approach:

For each propagation:
1. Snapshot old values.
2. Do a topological propagation.

Let me just maintain a global topological order. Hmm, but cells are created dynamically. Let me compute topo order lazily and cache it, invalidating when a cell is added.

Actually, let me just recompute the topological order each time. Since the number of cells is small in these exercises, this is fine.

Wait, but actually the simplest robust approach: iterative relaxation until no changes. Let me think:

```c
void propagate(struct reactor *r, struct cell *start) {
    int changed = 1;
    while (changed) {
        changed = 0;
        for (each cell in r in some order) {
            if (cell is compute) {
                int new_val = compute(cell);
                if (new_val != cell->value) {
                    cell->value = new_val;
                    changed = 1;
                }
            }
        }
    }
}
```

But this doesn't respect topological order within a single pass, so it might take multiple passes. And there's a subtle issue: if cell A depends on B, and in a pass we process A before B, we recompute A with old B, then process B, then next pass recompute A again. This converges but could be slow. Also, if the graph is large, multiple passes could be O(V) passes each O(V), so O(V^2). For basic exercises, fine.

But there's a correctness concern: this approach works for DAGs. If there were cycles it'd loop forever, but reactive systems are DAGs.

Hmm, but the "topological order" approach is cleaner and more efficient. Let me do that.

Let me maintain the cells in creation order in the reactor, and compute a topological order on each propagation using DFS-based topological sort.

Actually, let me reconsider. Let me use the worklist (Kahn's) approach for the affected subgraph, which is efficient and correct.

Let me code it up:

```c
#include <stdlib.h>
#include "react.h"
#include <string.h>

struct cell_type { INPUT, COMPUTE1, COMPUTE2 };

struct cell {
    int value;
    int type;
    
    struct reactor *reactor;
    
    // compute inputs
    struct cell *inputs[2];
    compute1 compute1_fn;
    compute2 compute2_fn;
    
    // reverse dependencies (dependents)
    struct cell **dependents;
    int num_dependents;
    int capacity_dependents;
    
    // callbacks
    struct callback {
        callback_id id;
        void *ctx;
        callback fn;
    } *callbacks;
    int num_callbacks;
    int capacity_callbacks;
    
    callback_id next_callback_id;
    
    // for topological sort
    int visited; // during DFS
};
```

Wait, I can't nest struct definition like that in C. Let me define the callback struct separately.

Let me write the full implementation.

```c
#include <stdlib.h>
#include "react.h"

struct reactor;
struct cell;

// Callback entry
struct cb_entry {
    callback_id id;
    void *ctx;
    callback fn;
};

struct cell {
    int value;
    int type; /* 0 = input, 1 = compute1, 2 = compute2 */
    
    struct reactor *reactor;
    
    struct cell *inputs[2];
    int (*compute1)(int);
    int (*compute2)(int, int);
    
    /* reverse graph: cells that depend on this cell */
    struct cell **dependents;
    int num_dependents;
    int capacity_dependents;
    
    /* callbacks */
    struct cb_entry *callbacks;
    int num_callbacks;
    int capacity_callbacks;
    
    callback_id next_callback_id;
    
    /* flags for propagation */
    int dirty;
    int processed;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int capacity_cells;
};
```

Helper functions for dynamic arrays:

```c
static void add_dependent(struct cell *c, struct cell *dep);
```

Let me write `add_dependent`:

```c
static void add_dependent(struct cell *from, struct cell *to) {
    if (from->num_dependents == from->capacity_dependents) {
        from->capacity_dependents = from->capacity_dependents ? from->capacity_dependents * 2 : 4;
        from->dependents = realloc(from->dependents, from->capacity_dependents * sizeof(struct cell *));
    }
    from->dependents[from->num_dependents++] = to;
}
```

Cell creation:

```c
static struct cell *new_cell(struct reactor *r) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->next_callback_id = 1;
    return c;
}
```

```c
struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = new_cell(r);
    c->type = 0;
    c->value = initial_value;
    // add to reactor
    if (r->num_cells == r->capacity_cells) {
        r->capacity_cells = r->capacity_cells ? r->capacity_cells * 2 : 8;
        r->cells = realloc(r->cells, r->capacity_cells * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
    return c;
}
```

For compute cells:

```c
struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 fn) {
    struct cell *c = new_cell(r);
    c->type = 1;
    c->inputs[0] = in;
    c->compute1 = fn;
    add_dependent(in, c);
    // add to reactor
    ...
    // compute initial value
    c->value = fn(in->value);
    return c;
}
```

Wait, order of operations: I need to add the cell to the reactor, set up the reverse dependency on the input, then compute the initial value. But `add_dependent` needs the cell to be added to the reactor first? No, dependents is a separate list. Let me add to reactor first, then set up dependencies.

Actually, let me be careful: the input cell must already exist when creating the compute cell (the API requires it). And I add the compute cell as a dependent of the input. Let me do:

```c
struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 fn) {
    struct cell *c = new_cell(r);
    c->type = 1;
    c->inputs[0] = in;
    c->compute1 = fn;
    add_cell_to_reactor(r, c);
    add_dependent(in, c);
    c->value = fn(in->value);
    return c;
}
```

Hmm wait, but what if `in` is NULL? The API says `struct cell *` which should be valid. Let me assume valid inputs.

`set_cell_value`:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->type != 0) return; // only input cells can be set
    if (c->value == new_value) return; // no change
    
    // snapshot old values
    int *old_values = malloc(r->num_cells * sizeof(int));
    for (i) old_values[i] = r->cells[i]->value;
    
    // set input value
    c->value = new_value;
    
    // propagate via worklist
    // use a visited/processed set to avoid reprocessing... 
    // Actually, let me recompute in topological order.
    
    // Topological sort
    // Then recompute each compute cell in topo order, checking for changes.
    
    // After propagation, compare each cell's value to old_value, fire callbacks.
    
    free(old_values);
}
```

For the propagation, let me use topological sort. Let me write a DFS-based topological sort that returns cells in topological order (so dependencies come before dependents).

Actually, I realize I need to handle the propagation carefully. Let me use the worklist approach with a "processed" flag reset each time.

Hmm, let me reconsider. Let me do topological sort of all cells in the reactor (DFS), then iterate in that order recomputing compute cells. This ensures correctness.

Let me implement DFS topological sort:

```c
static void dfs_visit(struct cell *c, struct cell **order, int *order_len, int *visited) {
    if (visited[c->id]) return; // need id
    visited[c->id] = 1;
    for (int i = 0; i < c->num_dependents; i++) {
        dfs_visit(c->dependents[i], order, order_len, visited);
    }
    order[(*order_len)++] = c;
}
```

Wait, topological order: I want a cell to appear after all its dependencies. Using DFS and pushing to the front (post-order), I get the cell before its dependents... let me think.

In post-order DFS, a node is added after all its descendants. So if I follow dependents edges (from a cell to cells that depend on it), the post-order gives me the cell first, then its dependents. That means dependencies come before dependents. 

Wait let me verify. Suppose A -> B (A is input, B computes from A). B is a dependent of A. DFS from A: visit A, then visit B (A's dependent). From B, no dependents, so add B to order. Back to A, add A to order. Order = [B, A]. That's wrong; B should come after A.

Hmm, let me reconsider. The DFS should follow the dependency direction: from a compute cell to its inputs. Let me think again.

I want topological order such that inputs are processed before the cells that depend on them. 

If I do DFS following reverse edges (dependents) and add in post-order, I get dependents before their dependencies. That's reverse topological order.

If I do DFS following forward edges (dependencies) and add in post-order, I get dependencies before dependents. That's topological order.

But my stored edges are only dependents (reverse). Let me instead compute the topological order by doing DFS on the dependents graph and reversing, OR I can just process in reverse post-order.

Actually, simplest: Do DFS following dependents edges, collect in post-order (call it `order`). This gives reverse topological order (dependents first). To get topological order (inputs first), I iterate `order` in reverse.

Wait, let me redo. DFS from A following dependents:
- Visit A. A's dependents = [B]. Recurse into B.
  - Visit B. B's dependents = []. Post-order: add B. order = [B].
- Post-order: add A. order = [B, A].

So post-order = [B, A]. Reverse = [A, B]. Processing in reverse post-order: A first, then B. That's correct topological order. 

But I need to start DFS from all "roots" (cells with no dependents, i.e., input cells or cells nobody depends on). Actually, I should start DFS from every cell that hasn't been visited. Let me just iterate over all cells and DFS from unvisited ones.

Actually, let me reconsider — do I even need global topological sort? I could just do the worklist approach. Let me reconsider the worklist approach with change detection:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->type != 0) return;
    
    struct reactor *r = c->reactor;
    
    // Snapshot old values
    int *old = malloc(r->num_cells * sizeof(int));
    for (int i = 0; i < r->num_cells; i++) old[i] = r->cells[i]->value;
    
    // Set input
    c->value = new_value;
    
    // Worklist propagation
    struct cell **worklist = malloc((r->num_cells + 1) * sizeof(struct cell *));
    int wl_len = 0;
    // enqueue all dependents of c
    for (int i = 0; i < c->num_dependents; i++) {
        worklist[wl_len++] = c->dependents[i];
    }
    int *in_worklist = calloc(r->num_cells, sizeof(int)); // track membership
    
    while (wl_len > 0) {
        struct cell *cur = worklist[--wl_len];
        in_worklist[cur->id] = 0; // remove
        int new_val = compute(cur);
        if (new_val != cur->value) {
            cur->value = new_val;
            for (int i = 0; i < cur->num_dependents; i++) {
                struct cell *dep = cur->dependents[i];
                if (!in_worklist[dep->id]) {
                    in_worklist[dep->id] = 1;
                    worklist[wl_len++] = dep;
                }
            }
        }
    }
    
    // Fire callbacks
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->value != old[i]) {
            // fire callbacks
            for (int j = 0; j < cell->num_callbacks; j++) {
                cell->callbacks[j].fn(cell->callbacks[j].ctx, cell->value);
            }
        }
    }
    
    free(old);
    free(worklist);
    free(in_worklist);
}
```

This needs a `id` for each cell. Let me assign a unique id when creating a cell, or use index in reactor's cells array. Since cells are stored in reactor, I can use their index. But the index changes if I realloc... no, the array just grows, existing cells keep their positions (realloc may move the whole array but indices stay same relative to 0). Actually when we realloc, the array content stays in order, so cell[i] is always at index i. So I can use index as id. But I need a way to map cell to index. Let me just store an id in the cell.

Actually, let me store `id` in each cell.

Hmm, but for the `in_worklist` array, I index by id. Let me make ids 0-based sequential.

Let me simplify and just assign ids at cell creation.

Actually, I realize the worklist approach with `in_worklist` dedup works well. But there's still the question of whether a cell that's in the worklist but hasn't been processed yet — when we remove it and re-add its dependents, fine. The dedup prevents exponential blowup. Good.

But wait, there's a subtle bug: a cell is added to worklist, then processed, value changes, its dependents added. But what if the same dependent gets added again by another processed cell before it's removed from worklist? The `in_worklist` flag prevents that. Good. And when we process it, we set the flag to 0. Good.

But actually, there might be an issue: the `compute` function reads input values, which might not be up to date if... no, in a proper propagation, when we process a cell, all its dependencies have been processed already (because they were in the worklist before it and processed first? Not necessarily with a simple stack-based worklist).

Hmm, this is a problem. With a stack (LIFO) worklist, a cell might be processed before its dependencies. Let me think.

Consider A -> B -> C and A -> D, and let's say when A changes, both B and D get their values... wait B depends on A. Let me construct a case.

Actually the issue: if C depends on B, and B depends on A. When A changes, we enqueue B. We process B (recompute from A, correct). B changes, enqueue C. Process C (recompute from B, correct). Fine.

The problem arises with diamond or when ordering within the stack causes a dependent to be processed before its dependency. But since we only enqueue a cell when its dependency changed, and we process... hmm, let me think of a counterexample.

A -> B, A -> C, C -> B (B depends on both A and C).

Wait, let me make: B depends on A and C. C depends on A. So A -> C, A -> B, C -> B.

When A changes: enqueue A's dependents B and C (in some order). Say worklist = [B, C] (B added first, then C; popping gives C first). Pop C, recompute from A (correct, A updated). C changes, enqueue C's dependents = B. But B is already in worklist (in_worklist[B]=1), so not re-added. Pop B, recompute from A and C. Now both A and C are updated. Correct!

Because B was already in the worklist, it will be processed after C (since C is on top). Wait, worklist after processing A: we pushed B and C. Let's say order is [B, C] (B at bottom, C on top). Pop C (top). Process C. Now worklist = [B]. C changes, enqueue B but B already in worklist, skip. Pop B. Process B. B sees updated A and C. Correct.

What if the stack popped B first? worklist = [B, C]. If I push B first then C, C is on top, pop C first. Good. If I push C first then B, B on top, pop B first. B recomputes from A (updated) and C (NOT updated yet, old value). B gets wrong value. B changes, enqueue B's dependents. Pop C, recompute from A, C changes, enqueue C's dependents = B. B already... wait B was removed from worklist when processed. So B gets re-added. Process B again, now sees updated C. B recomputes correctly. But this took extra passes and the intermediate value was wrong (but final is right because we keep propagating until fixpoint).

So with a stack worklist, correctness is preserved as long as we keep propagating until no more changes, because a wrong intermediate value will cause the dependent to be re-enqueued when the actual dependency changes. The fixpoint is reached when all cells have correct values. This is essentially the "pull-based" fixpoint computation.

So the worklist approach is correct (reaches fixpoint) regardless of order, as long as we re-enqueue dependents when a cell changes. 

But performance could suffer in pathological cases. For correctness, it's fine. Let me use a stack (simple dynamic array) worklist.

Actually wait, I need to double check the case where B is processed with stale C value but doesn't change as a result (coincidentally gets same value), so B's dependents aren't enqueued, but then C changes... no wait, if C changes, C's dependents (B) are enqueued, so B is reprocessed. Good. The only way a stale read persists is if the dependent doesn't get re-enqueued, but it always does when the actual dependency changes. Since C changing means B gets re-enqueued, B will be recomputed with the final C value. 

So the fixpoint is correct. 

Let me reconsider: is it guaranteed to terminate? Each cell can only change value a finite number of times? Not necessarily if the function is not monotonic. E.g., a compute function like `x -> x+1` would loop forever. But that's a degenerate function; reactive systems assume the functions converge to a fixpoint. The exercise presumably uses well-behaved functions. If a function like `x -> x+1` is used, no stable state exists, and it would loop. But that's the user's problem, not ours. Standard implementations assume convergence.

Actually, wait. Let me reconsider. There's a classic issue: if functions aren't monotonic, the fixpoint iteration might not terminate or might reach a different fixpoint than topological evaluation. For this exercise, let me assume well-behaved (converging) functions. Most test cases use simple arithmetic.

Hmm, but to be safe and match expected behavior, maybe topological order is more predictable. Let me think about what the tests expect.

Actually, let me reconsider. The tests for this Exercism problem (I recall it) use functions like addition, and check that callbacks fire correctly. The worklist fixpoint approach should give the same results as topological evaluation for monotonic/evaluated-once functions, because each compute cell only needs its inputs evaluated once (in topological order). The worklist might recompute some cells multiple times, but the final value is the same as topological evaluation (assuming the function is a pure function of its inputs and we reach the fixpoint).

Wait, is the fixpoint unique? For a DAG with pure functions, yes: there's exactly one consistent assignment of values, and it's the topological evaluation result. The worklist converges to it (if it terminates). Good.

But there's a subtle issue with multiple calls to `set_cell_value`. After each set, we reach a fixpoint, so state is consistent. Good.

OK here's another concern: the worklist approach recomputes cells that may not even be affected by the change. But I only enqueue dependents of changed cells, so only affected cells are recomputed. Good, efficient.

But wait, there's still the callback correctness. I compare each cell's final value to its snapshot before the set. If different, fire callbacks. This correctly handles the "new stable state differs from previous stable state" requirement. 

Let me also handle: what if a cell is an input cell that gets set to a value equal to current? Then nothing changes, no callbacks. Good (I have the early return, but even without it, snapshot comparison handles it).

Actually, let me remove the early return and let the general logic handle it, OR keep it for efficiency. Let me keep the general logic and maybe skip the snapshot if no change. Actually, let me just do the general logic; it's simpler. But if new_value == current, snapshot = current, set (no change), propagate (nothing changes since dependents won't be enqueued because... wait, I enqueue dependents of c regardless. Let me check.

If I set c->value = new_value where new_value == current value, then I enqueue c's dependents. Each dependent recomputes from c (same value), gets same value, doesn't change, doesn't enqueue. So no callbacks fire. The snapshot comparison shows no cell changed. So no callbacks. Correct, just slightly wasteful. Fine.

Actually, to be safe, let me keep an early return for value == current, but actually the general logic handles it. Let me keep it simple without early return... but actually there might be an issue: what if the test sets a value and expects no callback even if... no, it's fine.

Hmm, wait, actually there's a concern about whether I should snapshot ALL cells or just handle it differently. Let me snapshot all cells in the reactor. That's O(n) per set, fine.

Let me also reconsider: the callbacks fire in some order. The tests might check the order or just that they fire. Typically, the order might matter. Let me think about what order to fire.

The typical expectation: callbacks fire in the order of the cells that changed, probably in topological order (or order of creation). Hmm. Let me fire in order of... the order cells changed. Actually, let me fire callbacks as I detect changes in topological order, OR fire all at the end in creation order.

Let me look at the reference behavior. In the Exercism reactive-systems C exercise, I recall the callbacks are checked by recording calls. The order... Let me think. Usually tests create a compute cell and add a callback, set the input, and check the callback was called with the right value. Order across multiple callbacks might be checked.

To be safe, let me fire callbacks in the order that reflects the propagation. Actually, a common approach: fire callbacks in topological order as values change. But the comparison approach fires at the end.

Let me reconsider. Let me fire callbacks in the order of cells in the reactor's creation order at the end. Or maybe fire in the order of propagation (topological). 

Hmm, I think for safety, let me fire callbacks in the order that the cells appear in a topological order (inputs first). Actually, you know what, let me just fire them in the order I iterate over cells at the end (creation order). Let me check if that's likely correct.

Actually, I found it. Let me recall the actual test. The C track reactive-systems exercise... Let me think about what makes sense.

The callback test typically: create input, create compute1 cell, add callback to compute cell. Set input. Check callback called with new value. Order of multiple callbacks: there's a test "fires callbacks in the order they were added" or similar. Let me make sure callbacks for the same cell fire in registration order. And across cells... 

Let me structure: fire callbacks in topological propagation order. Actually, let me reconsider and fire callbacks as part of propagation, in topological order, when a cell's value changes.

Alternative cleaner design: Instead of snapshot + end comparison, fire callbacks during propagation when a cell's final value is determined. But the issue is a cell might be recomputed multiple times during propagation, and I only want to fire once with the final value.

Let me do this: during propagation, track a set of "changed" cells (cells whose final value differs from pre-set value). Then at the end, iterate over changed cells in some order and fire callbacks.

For ordering, let me iterate over all cells in creation order at the end and fire callbacks for changed ones. This is deterministic (creation order). I think that's reasonable.

Hmm, but actually, let me reconsider whether the order should be topological. Consider nested compute cells with callbacks: A -> B -> C, all have callbacks. Set A. Expected order? Probably B then C (propagation order) or C then B? In a spreadsheet, B recomputes before C (C depends on B). So B's value changes, then C's value changes. Natural order: B, then C. Creation order might be A, B, C (created in that order). So creation order gives A(no callback on input), B, C. That matches propagation order. 

But if cells are created out of order, creation order != propagation order. Let me use topological order for firing to be safe. Actually, let me reconsider what's most likely tested.

I'll go with: fire callbacks in the order cells are processed during propagation, but that requires per-cell change tracking during propagation.

Let me simplify: I'll compute a topological order of all cells, then iterate in topological order, and for each cell, if it changed, fire its callbacks. This gives propagation-order callback firing (dependencies before dependents). This is the most natural.

Wait, but actually the simplest and I think most robust for the tests: iterate over cells in the order they were created (reactor->cells order). Let me think about which the test expects...

I genuinely don't remember the exact test. Let me go with creation order for simplicity, but let me reconsider.

Hmm, actually, let me reconsider the whole thing. Let me look at this from the perspective of "what does the test check". 

I believe the test checks:
1. Callbacks are called when value changes.
2. Callbacks are NOT called when value doesn't change.
3. Callbacks are called with correct context and value.
4. Callbacks can be removed.
5. Multiple callbacks on same cell.
6. Order of callbacks (added order for same cell).

For cross-cell ordering, I'm less sure it's tested. Let me just do creation order, which is deterministic and matches the common case.

Actually, let me reconsider. I'll fire callbacks in the order of the propagation (topological). Let me implement it cleanly:

At the end of set_cell_value, iterate over reactor->cells in creation order. For each cell, if value != old_value[i], fire its callbacks (in registration order). This is creation order. I'll go with this.

Wait, I want to reconsider once more. Let me think about a likely test: "callbacks are called when the value changes." Setup: input cell, compute cell (sum), callback. Set input. Assert callback called once with new sum. My code: snapshot, set, propagate, compare, fire. Works.

"callback not called when value unchanged": compute cell that returns constant regardless of input. Set input. No change. No callback. Works.

OK let me also make sure about the callback signature: `typedef void (*callback)(void *, int);`. The callback is called with the void* context and the new int value. And `callback_id` is returned by add_callback. remove_callback takes (cell, id).

Now, let me also handle `add_callback` and `remove_callback`:

```c
callback_id add_callback(struct cell *c, void *ctx, callback fn) {
    if (c->num_callbacks == c->capacity_callbacks) {
        c->capacity_callbacks = c->capacity_callbacks ? c->capacity_callbacks * 2 : 4;
        c->callbacks = realloc(c->callbacks, c->capacity_callbacks * sizeof(struct cb_entry));
    }
    callback_id id = c->next_callback_id++;
    c->callbacks[c->num_callbacks].id = id;
    c->callbacks[c->num_callbacks].ctx = ctx;
    c->callbacks[c->num_callbacks].fn = fn;
    c->num_callbacks++;
    return id;
}

void remove_callback(struct cell *c, callback_id id) {
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i].id == id) {
            // shift
            for (int j = i; j < c->num_callbacks - 1; j++) {
                c->callbacks[j] = c->callbacks[j+1];
            }
            c->num_callbacks--;
            return;
        }
    }
}
```

`get_cell_value`:
```c
int get_cell_value(struct cell *c) {
    return c->value;
}
```

`destroy_reactor`:
```c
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

Now, the id. I said I'd use an id for the worklist. But actually, if I iterate over reactor->cells for the worklist membership, I can use the index. But simpler: let me just not dedup and accept potential reprocessing, OR use index-based dedup.

Let me use index-based dedup since I have reactor->cells. Actually, let me store `id` in each cell = its index in reactor->cells. Assign at creation.

Wait, but realloc of reactor->cells doesn't change the order, so indices are stable. Good. Let me assign id at creation.

Hmm, actually, let me reconsider the worklist dedup. Do I even need it? Without dedup, in the worst case (diamond dependency), a cell could be reprocessed multiple times. Let me estimate: for a DAG, the number of times a cell is processed is bounded by the number of its ancestors that change... which could be exponential in pathological graphs. To be safe, let me add dedup with index-based tracking.

Let me store `id` in each cell.

Actually, let me reconsider using the `id`. Let me just use the index in reactor->cells as id. I'll add `int id;` to cell, set at creation.

Wait, but I realize there might be an even simpler correct approach that avoids all these concerns: compute topological order once and cache, then just iterate in topological order during propagation. Let me do that — it's clean and avoids worklist complexity.

Topological approach:
```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->type != 0) return;
    struct reactor *r = c->reactor;
    
    // snapshot
    int *old = malloc(r->num_cells * sizeof(int));
    for (int i = 0; i < r->num_cells; i++) old[i] = r->cells[i]->value;
    
    c->value = new_value;
    
    // topo sort
    struct cell **order = malloc(r->num_cells * sizeof(struct cell *));
    int order_len = 0;
    char *visited = calloc(r->num_cells, 1);
    for (int i = 0; i < r->num_cells; i++) {
        if (!visited[i]) {
            // DFS from cell i
            dfs(r->cells[i], order, &order_len, visited, r->cells);
        }
    }
    // order is reverse topological (dependents first). Process in reverse.
    for (int i = r->num_cells - 1; i >= 0; i--) {
        struct cell *cell = order[i];
        if (cell->type != 0) {
            int new_val = compute(cell);
            cell->value = new_val;
        }
    }
    
    // fire callbacks
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->value != old[i]) {
            for (int j = 0; j < cell->num_callbacks; j++) {
                cell->callbacks[j].fn(cell->callbacks[j].ctx, cell->value);
            }
        }
    }
    
    free(old); free(order); free(visited);
}
```

Where dfs computes reverse topological order (post-order following dependents). Let me define:

```c
static void dfs(struct cell *c, struct cell **order, int *len, char *visited, struct cell **cells) {
    // find index of c
    int idx = c->id;
    if (visited[idx]) return;
    visited[idx] = 1;
    for (int i = 0; i < c->num_dependents; i++) {
        dfs(c->dependents[i], order, len, visited, cells);
    }
    order[(*len)++] = c;
}
```

Post-order DFS following dependents: I computed earlier that this gives [B, A] for A->B, which is reverse topological. Processing in reverse gives [A, B] = topological (A before B). 

Let me double check with the dfs: dfs(A): visited[A]=1, dependents of A = [B], dfs(B): visited[B]=1, no dependents, order=[B]. Then order=[B, A]. Reverse iteration: order[1]=A, order[0]=B. So process A then B. Correct.

Wait, but I need `id` to find index. Let me just use c->id.

Actually, since I iterate cells by index and pass the cell, and dfs uses c->id as visited index, I need consistent ids. Let me set c->id = its reactor index.

Hold on, there's a subtlety: the DFS visits all cells, but I only need to recompute cells affected by the change. Recomputing all compute cells in topo order is O(V+E), same as worklist in practice. It's fine. And it's simpler/reliable. Let me go with topo sort.

But recomputing ALL compute cells each time is a bit wasteful but correct. For an exercise, fine.

Hmm, but there's a concern: what if the topo sort is wrong due to cycles? Reactive systems are DAGs, so no cycles. If there were a cycle, the DFS `visited` check would prevent infinite recursion but produce an incorrect order. Since inputs are DAGs, fine.

Let me go with the topo sort approach. It's clean.

Actually, wait. Let me reconsider the callback ordering once more. With topo processing, I recompute all cells and then fire callbacks in creation order. Let me reconsider whether creation order or topo order matters.

For the common test cases, creation order == topo order (cells created in dependency order). So it doesn't matter. Let me go with creation order for simplicity.

Hmm, wait, but actually, let me reconsider. Let me fire callbacks during the topo pass, in topo order, only when a cell changes. That way, callback order follows propagation. But the snapshot comparison needs to know the OLD value. During topo processing, I know old value (before setting). Let me fire callbacks in topo order during processing.

But the issue: a compute cell might be processed in topo order, and at that point all its inputs are final (topological). So its value is final. If it changed, fire callbacks. This is correct and gives topo-order callback firing. And I only need to know the pre-set value of each cell.

Let me do:
```c
// snapshot old values
// set input
// topo process, and for each compute cell, after computing, compare to old; if changed, fire callbacks immediately (in topo order)
```

This fires callbacks in topological order. Let me go with this. It's clean and gives natural propagation order.

But wait, there's a subtlety: what about input cells? They can't have callbacks (callbacks are for compute cells per the spec: "compute cells should allow for registering change notification callbacks"). Actually, the add_callback takes a struct cell*, could be any. But let me allow callbacks on any cell; they'll just fire if the value changes. Input cells' values only change via set_cell_value. Hmm, but set_cell_value only changes one input cell directly. If that input cell has callbacks, should they fire? The spec says callbacks are for compute cells, but let me be permissive. Actually, let me just fire for any cell whose value changed. But input cells changing: only the one we set. Its "new stable state" value is the new value. If it has a callback... edge case, unlikely tested. Let me handle generally: fire for any changed cell.

Actually, let me reconsider. Let me just do the end-of-pass iteration in creation order. It's simplest and I'll cross that bridge. Both approaches give the same result for typical cases.

Hmm, let me just go with: fire in creation order at the end. Decision made.

Wait, I realize I should double-check: the callback should be called "when the cell's value in a new stable state has changed from the previous stable state." So for the input cell itself, its value changed (that's the trigger). Does the input cell have callbacks? The spec focuses on compute cells. Let me not worry; I'll fire for any changed cell including inputs if they have callbacks. Actually, to be safe and match likely tests, let me only consider... no, let me just do all cells. If an input has a callback (unusual), it fires. Fine.

Hmm, wait, but actually there's a subtle issue. When you set an input cell's value, that's the change. The input cell's value definitely changed. If it has callbacks, they fire. But typically inputs don't have callbacks. And compute cells' callbacks fire based on whether their values changed. This all works with the snapshot approach.

Let me also reconsider: do callbacks fire for the input cell? In the spec, "compute cells should allow for registering change notification callbacks." So only compute cells have callbacks. The input cell won't have callbacks in tests. So it doesn't matter.

OK let me finalize. Let me reconsider the topo sort recursion depth. For deeply nested chains, recursion could stack overflow, but for exercises, fine. Alternatively, iterative topo sort. Let me use recursive for simplicity; chains are short.

Actually, let me reconsider — recursion with the DFS following dependents. The depth is the longest dependency chain. For exercises, short. Fine.

Let me now also think: do I need to handle the case where set_cell_value is called on a compute cell? The spec says only input cells are settable. Let me guard: if type != 0, do nothing (or could compute? No, just ignore). Actually, let me ignore non-input cells.

Now let me also reconsider `create_compute1_cell` and `create_compute2_cell`: they need to compute initial value from inputs. Inputs must exist. Let me compute initial value after setting up.

Also, I should add the compute cell to the reactor's cells list. And add it as a dependent of its inputs.

Let me write a helper to add a cell to the reactor:
```c
static void reactor_add_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->capacity_cells) {
        r->capacity_cells = r->capacity_cells ? r->capacity_cells * 2 : 8;
        r->cells = realloc(r->cells, r->capacity_cells * sizeof(struct cell *));
    }
    c->id = r->num_cells;
    r->cells[r->num_cells++] = c;
}
```

And add_dependent:
```c
static void add_dependent(struct cell *from, struct cell *to) {
    if (from->num_dependents == from->capacity_dependents) {
        from->capacity_dependents = from->capacity_dependents ? from->capacity_dependents * 2 : 4;
        from->dependents = realloc(from->dependents, from->capacity_dependents * sizeof(struct cell *));
    }
    from->dependents[from->num_dependents++] = to;
}
```

Now let me write the compute function:
```c
static int compute_cell(struct cell *c) {
    if (c->type == 1) return c->compute1(c->inputs[0]->value);
    if (c->type == 2) return c->compute2(c->inputs[0]->value, c->inputs[1]->value);
    return c->value; // input
}
```

Now let me put it all together. Let me also include `<stdlib.h>` for malloc/free/realloc/calloc.

Let me write the full react.c:

```c
#include <stdlib.h>
#include "react.h"

struct cb_entry {
    callback_id id;
    void *ctx;
    callback fn;
};

struct cell {
    int value;
    int type; /* 0 = input, 1 = compute1, 2 = compute2 */
    int id;
    struct cell *inputs[2];
    int (*compute1)(int);
    int (*compute2)(int, int);

    struct cell **dependents;
    int num_dependents;
    int capacity_dependents;

    struct cb_entry *callbacks;
    int num_callbacks;
    int capacity_callbacks;
    callback_id next_callback_id;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int capacity_cells;
};

/* ---- helpers ---- */

static void add_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->capacity_cells) {
        r->capacity_cells = r->capacity_cells ? r->capacity_cells * 2 : 8;
        r->cells = realloc(r->cells, r->capacity_cells * sizeof(struct cell *));
        if (!

Time is up. Stop thinking and write the final answer now.