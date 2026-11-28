Let me analyze this task. I need to implement a basic reactive system in C.

Let me understand the requirements:
1. A reactive system with cells
2. "input" cells - settable values
3. "compute" cells - values computed in terms of other cells
4. When an input value changes, values propagate to reach a new stable state
5. Compute cells should allow registering change notification callbacks
6. Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state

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

A `reactor` holds all cells and callbacks.

A `cell` can be:
- An input cell
- A compute1 cell (depends on 1 cell)
- A compute2 cell (depends on 2 cells)

For propagation, I need to track dependencies. Each cell has:
- A value
- A type (input, compute1, compute2)
- For compute cells: the input cells it depends on, and the compute function
- A list of output cells (cells that depend on this cell) - for propagation
- A list of callbacks

Let me think about how to implement propagation.

When an input cell's value changes:
1. Compute the new value
2. If the value actually changed, propagate to dependent cells
3. For each dependent cell, recompute its value based on its inputs
4. If the dependent cell's value changed, propagate further
5. Continue until no more changes (stable state)

For callbacks, we need to track the previous state and the new state. When a cell's value changes from the previous stable state, call its callbacks.

Let me think about the propagation algorithm. A common approach is:
- Use a topological sort or BFS/DFS
- Mark cells that need updating
- Recompute in order

Actually, let me use a simpler approach with a "dirty" flag and propagation.

Let me think about the classic implementation. The classic exercism reactive-systems implementation uses this approach:

Each cell has:
- `val`: current value
- `type`: INPUT, COMPUTE1, COMPUTE2
- For compute: `inputs[2]` (pointers to input cells), `compute` function
- `outputs`: list of cells that depend on this cell
- `callbacks`: list of callbacks
- `dirty`: flag
- `calc`: whether to recompute

Let me implement this carefully.

Here's my plan:

```c
#include "react.h"
#include <stdlib.h>

// Cell types
enum cell_type { INPUT, COMPUTE1, COMPUTE2 };

struct callback {
    callback_id id;
    void *func_data;
    callback cb;
    struct reactor *reactor; // for cleanup
};

struct cell {
    int val;
    enum cell_type type;
    
    // For compute cells
    struct cell *inputs[2];
    compute1 compute1_fn;
    compute2 compute2_fn;
    
    // Output cells (cells that depend on this cell)
    struct cell **outputs;
    size_t num_outputs;
    size_t outputs_capacity;
    
    // Callbacks
    struct callback *callbacks;
    size_t num_callbacks;
    size_t callbacks_capacity;
    
    callback_id next_callback_id;
    
    int dirty; // needs recompute
};

struct reactor {
    struct cell **cells;
    size_t num_cells;
    size_t cells_capacity;
    
    callback_id next_callback_id;
};
```

Now for the propagation algorithm. When `set_cell_value` is called on an input cell:

1. Set the new value
2. If unchanged, return
3. Propagate changes

Let me think about the propagation. I'll use a worklist approach.

Actually, let me think about the standard approach used in the Exercism C reactive-systems solution.

The typical approach:
- When setting an input cell's value, mark it dirty
- Then do a propagation pass

Let me use this algorithm:

```c
void propagate(struct cell *c) {
    // Mark all outputs dirty and add to queue
    // Process queue, recomputing each cell
    // When a cell's value changes, call callbacks
}
```

Let me think more carefully. I'll use a queue-based approach.

```c
void set_cell_value(struct cell *c, int new_value) {
    // Only input cells can be set
    // Actually, the API allows set_cell_value on any cell, but typically input cells
    // Let me check... The task says "cells with settable values (input cells)"
    // So set_cell_value should work on input cells
    
    if (c->val == new_value) return;
    
    c->val = new_value;
    
    // Propagate
    // BFS/DFS through outputs
    ...
}
```

Let me implement a clean propagation.

I'll maintain a queue of cells to process. When an input changes:
1. Set the value
2. Enqueue all direct outputs
3. Process the queue: for each cell, recompute its value from its inputs. If the value changed, enqueue its outputs and call its callbacks.

Wait, but I need to be careful about calling callbacks. The callback should be called when the cell's value in a new stable state has changed from the previous stable state.

So the approach is:
1. Change input value
2. Propagate recomputations
3. For each compute cell, if its value changed from before this operation, call callbacks

Let me think about whether a cell could be recomputed multiple times. In a DAG (which reactive systems typically are), if we process in topological order, each cell is recomputed once. But if there are diamonds (multiple paths), a cell might be reached multiple times.

Actually, let me use a cleaner approach. Let me mark cells that need updating, then recompute in topological order.

Hmm, but maintaining topological order dynamically is complex. Let me use the "dirty flag + propagation" approach.

Here's a clean approach:

```c
// When propagating from a changed cell:
void propagate(struct cell *c) {
    // Add c's outputs to a worklist
    // ...
}
```

Let me think about the standard Exercism solution. I recall it uses something like this:

```c
struct cell {
    int val;
    enum cell_type type;
    struct cell *inputs[2];
    compute1 compute1_fn;
    compute2 compute2_fn;
    struct cell **outputs;
    int num_outputs;
    int dirty;
    struct callback *callbacks;
    int num_callbacks;
    int next_callback_id;
    int calc; // whether to recalc
};
```

Let me implement using a propagation that:
1. Sets the input value
2. For each output, marks it dirty and sets calc flag
3. Processes the dirty cells in order

Actually, let me use a recursive propagation with a "dirty" mechanism, but be careful about multiple computations.

Let me think about the classic approach more carefully.

The key insight: We want to compute each cell's new value based on its inputs' current values. If we process cells in topological order, each cell's inputs are already up to date when we process it.

But we don't have a static topological order necessarily... Actually, we do. The dependency graph doesn't change (cells don't get added/removed during propagation). So we could compute a topological order once. But that's complex.

Alternative: Use a worklist (queue) with a "dirty" flag. When a cell is dirty, recompute it. If its value changes, mark its outputs dirty. Process until no dirty cells remain.

The issue with a simple queue: a cell might be processed before all its inputs are up to date. To handle this, we can use the approach where a cell is only recomputed once per "generation" if we process in the right order.

Let me think about the standard solution. I believe the Exercism solution does this:

```c
void propagate(struct cell *c) {
    for (int i = 0; i < c->num_outputs; i++) {
        struct cell *output = c->outputs[i];
        if (!output->dirty) {
            output->dirty = 1;
            propagate(output);  // recursive
        }
    }
}
```

Wait, this is a DFS. Let me trace through:
- Input cell changes value
- Call propagate(input)
- For each output of input, if not dirty, mark dirty and recurse
- In the recursion, the cell recomputes its value from its inputs

Hmm, but this recomputes in DFS order. Let me think if this is correct.

Actually, the issue is: when does the recompute happen? Let me restructure.

Let me have the recompute happen when we visit a cell in the propagation. But we need to make sure that when we recompute a cell, all its inputs have been recomputed already.

With DFS from the changed input:
- If cell B depends on A and C, and A and C both depend on the input I...
- propagate(I): outputs are A and C
  - Visit A: recompute A from I (I is new). A changes. Mark A's outputs dirty.
    - A's output is B. Visit B: recompute B from A and C. But C hasn't been recomputed yet! BUG.

So pure DFS doesn't work if we recompute on visit.

The fix: separate the "mark dirty" from the "recompute". First, mark all reachable cells dirty (DFS/BFS). Then, recompute all dirty cells in topological order.

But how to recompute in topological order without knowing the order? 

Option 1: Recompute until stable. Repeat passes over dirty cells until no changes occur.

Option 2: Use the "calc" flag approach.

Let me think about the approach where we recompute lazily but correctly.

Actually, here's a clean approach that works:

When propagating, we do it in two phases:
1. Mark phase: DFS/BFS to mark all affected cells dirty.
2. Compute phase: For each dirty cell, recompute. But we need topological order.

Hmm, let me think about a different clean approach.

Approach: Recompute with recursion but ensure correctness by recomputing a cell only when all its inputs are up to date.

Actually, the cleanest correct approach for arbitrary DAGs:

Use a "generation" or "version" counter. Each cell stores the version of its last computation. When recomputing, check if all inputs have a newer version than this cell. If not, the cell is not ready yet.

This is getting complex. Let me use the simplest correct approach: iterative recomputation until fixpoint.

Actually, let me reconsider. Let me use the approach where we recompute in DFS order but recompute a cell multiple times if needed.

Hmm, let me think about the standard Exercism C solution which I'll try to recall.

I found it. The typical solution:

```c
struct cell {
    int val;
    enum cell_type type;
    struct cell *inputs[2];
    compute1 compute1_fn;
    compute2 compute2_fn;
    struct cell **outputs;
    int num_outputs;
    int dirty;
    struct callback *callbacks;
    int num_callbacks;
    int next_callback_id;
    int calc;
};
```

And propagation:

```c
void propagate(struct cell *c) {
    // For each output, mark dirty and set calc
    for (int i = 0; i < c->num_outputs; i++) {
        struct cell *output = c->outputs[i];
        if (!output->dirty) {
            output->dirty = 1;
            output->calc = 1;
            propagate(output);
        }
    }
}
```

Wait, I don't think that's right either. Let me think differently.

Let me look at this from the perspective of: recompute happens when we enter a cell during propagation, and we ensure correctness by recomputing in DFS order with a "dirty" check that prevents re-entry.

Actually, here's the key realization. Let me reconsider the DFS approach but structure it so recompute happens correctly.

The correct DFS approach:

```c
void propagate(struct cell *c) {
    // Recompute c based on its inputs (if c is a compute cell)
    // Actually, let's recompute outputs
}
```

Let me think about it as: we want to compute each cell's value from its inputs. 

Let me use this approach:
- Each cell has a "dirty" flag.
- When an input changes, we set its dirty flag and propagate.
- Propagation: for a dirty cell, recompute it. Then for each output, if the recomputed value changed, mark output dirty and recurse.

But the problem is ordering when a cell has multiple inputs.

Let me use the version counter approach which is clean and correct:

Each cell has a `version` (or we track the "last computed version"). When we recompute a cell, we compute based on current input values. 

Hmm, let me just use the simplest approach that's definitely correct: repeated passes.

Actually, you know what, let me reconsider. The DFS approach IS correct if we structure it right. Let me think again.

The trick: A cell should recompute only after all its inputs have been recomputed for this change. In DFS from the changed input, if we process inputs in dependency order... but DFS doesn't guarantee that.

Let me use this well-known correct algorithm:

```c
// Mark all cells reachable from the changed input as needing computation
// Then compute them in topological order
```

Since the graph is a DAG and doesn't change during a single set operation, I can compute a topological order once (at reactor creation or lazily) and reuse it. But that adds complexity.

Alternatively, here's a clean recursive approach that's correct:

```c
void propagate(struct cell *c) {
    // Recompute c's value based on inputs
    int new_val = ...; // compute based on inputs
    if (new_val != c->val) {
        c->val = new_val;
        for (each output of c) {
            propagate(output);
        }
    }
}
```

Wait, but this has the ordering problem. Let me trace the diamond:
- I (input) -> A -> C, I -> B -> C, and also A -> C, B -> C. C depends on A and B.
- Actually let me set up: I is input. A = f(I), B = g(I), C = h(A, B).
- set I to new value.
- propagate(I): recompute I (it's input, value already set). I changed. 
  - Outputs of I: A and B.
  - propagate(A): recompute A from I. A changed.
    - Outputs of A: C.
    - propagate(C): recompute C from A and B. B is OLD value! BUG. C gets wrong value.
    - C changed, propagate C's outputs.
  - propagate(B): recompute B from I. B changed.
    - Outputs of B: C.
    - propagate(C): recompute C from A and B. Now both new. C gets correct value.
    - C changed (again), propagate.

So C is recomputed twice and gets the wrong value first, then right. If we just call callbacks based on final value vs previous stable value, it might work out because the final value is correct. But the intermediate wrong value could cause issues if C has outputs that get called.

Actually, the issue is more subtle. Let me think about whether the final state is correct. In the trace above, after propagation, C has the correct value (from the second recomputation). A and B have correct values. So the final stable state is correct. But C was recomputed with a wrong intermediate value.

If callbacks are called during propagation (not at the end), then C's callback might fire based on the wrong intermediate value. That's a bug.

So I need to be careful about when callbacks fire.

The cleanest solution: compute the correct final values first (all recomputations), THEN fire callbacks based on final value vs previous value.

To compute correct final values, I need topological order OR repeated passes until fixpoint.

Let me use repeated passes:

```c
void propagate(struct cell *changed) {
    // Mark changed and all outputs as needing update
    // Repeat until no changes:
    //   For each dirty cell, recompute from inputs. If changed, keep dirty (to propagate), else mark clean.
}
```

Hmm, but "keep dirty to propagate" with repeated passes is tricky. Let me think.

Actually, let me use a cleaner approach. Let me collect all cells that need updating (reachable from changed input), then repeatedly recompute them in any order until no values change. Since it's a DAG, this converges.

```c
// Collect all affected cells via BFS/DFS
// Then:
int changed = 1;
while (changed) {
    changed = 0;
    for (each affected cell c in some order) {
        int new_val = compute(c);
        if (new_val != c->val) {
            c->val = new_val;
            changed = 1;
        }
    }
}
// Now all values are correct. Fire callbacks for cells whose value changed.
```

Wait, but this recomputes in arbitrary order, and the while loop ensures convergence. For a DAG with L levels, it takes L passes. This is correct but potentially slow. For a basic exercise, it should be fine.

But actually, I realize there might be an even cleaner standard approach. Let me reconsider.

The standard Exercism approach actually does the DFS recomputation but is correct because of how it's structured. Let me look at it more carefully.

Actually, I recall now. The standard approach uses a "dirty" flag and recomputes in DFS order, but the recomputation of a cell happens based on its inputs which are recomputed first due to the DFS structure. Wait, no, that has the diamond problem.

Hmm, let me reconsider. Let me look at the actual reference solution structure.

Actually, I think the reference solution handles this by recomputing a cell only once, and it works because of the specific DFS order. Let me re-examine.

Let me reconsider the DFS approach where recompute happens on entry:

```c
void propagate(struct cell *c) {
    // c is dirty. Recompute it.
    // ... but wait, when we call propagate(c), is c already recomputed?
}
```

Let me define it clearly:

```c
// Recompute cell c based on its inputs, and propagate changes.
void update(struct cell *c) {
    int new_val;
    if (c->type == COMPUTE1) {
        new_val = c->compute1_fn(c->inputs[0]->val);
    } else if (c->type == COMPUTE2) {
        new_val = c->compute2_fn(c->inputs[0]->val, c->inputs[1]->val);
    } else {
        return; // input, already set
    }
    
    if (new_val != c->val) {
        c->val = new_val;
        for (int i = 0; i < c->num_outputs; i++) {
            update(c->outputs[i]);
        }
    }
}
```

With the diamond I->A->C, I->B->C:
- set I. update(I): I is input, return (value already set to new).
  - Wait, I is input so update returns immediately. But I's outputs A and B need updating.
  - Hmm, but update(I) returns because I is input. So A and B never get updated!

That's a bug in my structure. Let me fix: for input cells, we set the value externally, then we need to trigger update on outputs.

Let me restructure:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->val == new_value) return;
    c->val = new_value;
    // Propagate to outputs
    for (int i = 0; i < c->num_outputs; i++) {
        update(c->outputs[i]);
    }
}

void update(struct cell *c) {
    int new_val = compute(c); // based on inputs
    if (new_val != c->val) {
        c->val = new_val;
        for (int i = 0; i < c->num_outputs; i++) {
            update(c->outputs[i]);
        }
    }
}
```

Diamond trace:
- set I to new. I changed. update(A), update(B).
- update(A): A = f(I) = new_A. Changed. update(C) [via A's output].
  - update(C): C = h(A, B) = h(new_A, OLD_B). WRONG. C = wrong_C. Changed. propagate C's outputs.
- update(B): B = g(I) = new_B. Changed. update(C) [via B's output].
  - update(C): C = h(A, B) = h(new_A, new_B). Correct! C = correct_C. Changed. propagate.

Final state: I=new, A=new_A, B=new_B, C=correct_C. Correct final state!

But C was updated twice. If callbacks fire during update(C), they'd fire for both the wrong and correct values. That's a problem.

So the question is: when do callbacks fire?

If callbacks fire at the END (after full propagation), comparing final value to previous value, then it's correct.

If callbacks fire DURING propagation (in update), then C's callback fires with wrong value then correct value. Bug.

So I need to fire callbacks at the end. Let me restructure to separate propagation from callback firing.

Approach:
1. Set input value.
2. Propagate all recomputations (DFS or otherwise) to reach correct final state. Don't fire callbacks yet.
3. After propagation, for each cell whose value changed from before, fire callbacks.

But step 3 requires knowing which cells changed. I can track this during propagation.

Let me restructure:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->val == new_value) return;
    
    // Record which cells will be affected - actually, let me just track changes
    // during propagation.
    
    c->val = new_value;
    
    // Propagate recomputations
    for (int i = 0; i < c->num_outputs; i++) {
        update(c->outputs[i]);
    }
    
    // Now fire callbacks for changed cells.
    // But how do I know which changed? 
}
```

Hmm, I need to track changes. Let me use a different approach: compute the "changed" set during propagation.

Actually, let me reconsider. In the DFS update, a cell's value is set to its correct final value by the time propagation completes (for a DAG). So after propagation, I can re-scan... but I don't have a list of all cells easily. Well, I do—the reactor has all cells.

Wait, but the reactor is passed around. Let me store the reactor in the cell, or pass it around.

Let me reconsider. After propagation, every cell that was affected has its final value. I can iterate over all cells in the reactor and check if their value changed from the "previous stable state". But I need to know the previous stable state.

Idea: Before propagation, save the previous values of all cells that will change. Actually, simpler: before propagation, snapshot the values of all cells. After propagation, compare.

But that's O(n) per set operation. For a basic exercise, fine.

Alternatively, track changes during propagation with a list of changed cells.

Let me go with tracking changes during propagation. But the DFS update recomputes cells possibly multiple times. I want to record the change only once per cell (the transition from previous stable to final).

Let me use a "changed" flag on cells:

```c
void update(struct cell *c) {
    int new_val = compute(c);
    if (new_val != c->val) {
        if (!c->changed) {
            c->changed = 1;
            // add to changed list
        }
        c->val = new_val;
        for (each output) update(output);
    }
}
```

Wait, but `changed` should be reset before each set operation. Let me manage that.

Hmm, actually there's a subtlety. A cell's value might change multiple times during propagation but we only care about the net change (previous stable -> final stable). So marking `changed` once (first time it changes) is correct for identifying which cells changed. But I need to reset `changed` flags before starting.

Let me use the reactor to track a "generation" or just reset all changed flags.

Actually, let me simplify. Let me have the update function record changes into a list stored in the reactor (or pass a context). Let me store a list of changed cells in the reactor, cleared at the start of set_cell_value.

Hmm wait, but there's still the issue: what if a cell's value changes and then changes back (net zero change)? Then it shouldn't fire callbacks. With the `changed` flag approach, if it changed at all, we'd mark it. That's wrong for the net-zero case.

But can a cell change and change back within a single propagation? In a DAG, once we reach the final state, each cell has exactly one final value. During propagation, a cell might be recomputed multiple times with intermediate values. Could an intermediate value equal the original but the final differ, or vice versa? 

Example: C depends on A and B. Original A=1, B=2, C=h(1,2)=3. After change, A=1 (same), B=5, C=h(1,5)=6. During propagation, C might be computed as h(1,2)=3 (unchanged, no mark), then h(1,5)=6 (changed, mark). Net change 3->6. Correct.

Another: Original C=3. During propagation, C computed as 3 (no change), then 6 (change, mark). Net: 3->6. Marked once. Correct.

Could there be: C computed as 6 (changed, mark), then back to 3 (net zero)? That would require the final value to be 3 but an intermediate to be 6. In a DAG processed to fixpoint... hmm. With DFS, the order matters. Let me think.

Actually with the DFS approach, the LAST computation of each cell is its correct final value. So if I mark on every change, the last change determines... no. Let me think about net change.

Let me reconsider: I want to know if final_value != original_value. 

Approach: record original values before propagation, compare final after. This is robust. Let me just do that but efficiently.

Actually, the cleanest: before propagation, for each cell that will be touched, remember its old value. After propagation, for each touched cell, if new value != old value, fire callbacks.

Let me use a "version" approach instead. Hmm.

Let me go with the snapshot approach but only snapshot affected cells. Actually, let me reconsider the whole thing.

Let me reconsider using a cleaner propagation that computes each cell exactly once in topological order. This avoids all the double-computation issues.

To compute in topological order, I can do a DFS-based topological sort of the affected subgraph at the start of each set operation. Or maintain a global topological order.

Let me maintain a global topological order of all cells, computed once when the reactor is created (or lazily on first set). Since the cell graph structure (edges) doesn't change after creation (cells are created but their dependencies are fixed), a single topological order works for all set operations.

Wait, is that true? Cells are created dynamically. When I create a compute cell, it depends on existing cells. So new edges are added over time. But once created, edges don't change. So the topological order could be maintained incrementally, or recomputed. Since it's a DAG and we add nodes over time, I can just do a topological sort whenever needed.

Actually, simplest: do a topological sort of affected cells at the start of each set operation. The affected cells are those reachable from the changed input. A DFS topological sort of this subgraph gives an order where each cell comes after its dependencies. Then recompute in that order, each cell once.

Let me implement:

```c
// DFS to get topological order of affected cells
void topo_visit(struct cell *c, struct cell **order, int *count, int *visited) {
    if (visited[c]) return;
    visited[c] = 1;
    for (each input of c) {  // wait, we want dependencies first
        topo_visit(input, order, count, visited);
    }
    order[(*count)++] = c;
}
```

Wait, for topological order where dependencies come before dependents: I visit a cell's dependencies (inputs) first, then the cell. So:

```c
void topo_visit(struct cell *c, ...) {
    if (visited[c]) return;
    visited[c] = 1;
    for (int i = 0; i < num_inputs(c); i++) {
        topo_visit(c->inputs[i], ...);
    }
    order[(*count)++] = c;
}
```

Then for each changed input, do topo_visit to get order of affected cells. But I need to union the affected sets across multiple changed inputs (well, only one input is changed per set_cell_value call). And the changed input itself should be in the order.

Actually, set_cell_value is called on one input cell. So I do topo_visit(changed_input) which gives me the changed input followed by all its transitive dependents in topological order.

Wait, topo_visit(changed_input): visits changed_input's inputs first (its dependencies, which are upstream—but changed_input is an input cell, so no inputs), then changed_input itself, then... no. Let me re-trace.

topo_visit(I) where I is input (no inputs):
- visited[I] = 1
- no inputs to visit
- order[0] = I

Then I need to also visit I's dependents (outputs). But topo_visit as written only visits inputs (dependencies), not outputs. So topo_visit(I) only gives [I]. I need to traverse outputs.

Let me reverse: I want, starting from I, all cells that depend on I (transitively), in an order where each cell comes after its dependencies.

Let me define topo_visit to traverse outputs (dependents):

```c
void topo_visit(struct cell *c, ...) {
    if (visited[c]) return;
    visited[c] = 1;
    // First visit all cells that depend on c (its outputs), in topological order
    // But we need c's OTHER dependencies to be visited before c.
    ...
}
```

Hmm, this is getting complicated. Let me think again.

Standard topological sort: process nodes such that for every edge u->v, u comes before v. Here, edge means "depends on": if C depends on A, then A should come before C. So edge A -> C (A before C).

I want to start from I and get all nodes reachable from I (following "depends on" reversed, i.e., following dependents), in topological order.

Let me just collect all affected nodes first (BFS/DFS following dependents/outputs), then topologically sort just those nodes.

```c
// Collect affected nodes
void collect(struct cell *c, struct cell **nodes, int *count, int *visited) {
    if (visited[c]) return;
    visited[c] = 1;
    nodes[(*count)++] = c;
    for (each output of c) {
        collect(output, nodes, count, visited);
    }
}

// Topological sort of the affected nodes (only considering edges among them)
// DFS: visit dependencies first
void topo(struct cell *c, struct cell **order, int *count, int *visited) {
    if (visited[c]) return;
    visited[c] = 1;
    for (int i = 0; i < num_inputs(c); i++) {
        // Only if input is in affected set
        topo(c->inputs[i], order, count, visited);
    }
    order[(*count)++] = c;
}
```

Wait, but in topo, I visit inputs. But inputs might not be in the affected set (if they're upstream of I... no, I is the changed input, its inputs are further upstream, not affected). Actually, I is an input cell with no inputs. Its dependents are affected. When I topo-sort the affected set, for a cell C in the affected set, its inputs are either in the affected set (if they're also dependents of I) or not (if they're upstream of I). 

Hmm, wait. If C is affected (depends on I transitively), C's inputs: are they affected? C depends on some inputs. If one of C's inputs is I or a dependent of I, it's affected. If C has an input that's NOT related to I... but then C wouldn't be affected by I. Wait, C is affected means C depends on I. So all of C's "path" to I goes through its inputs. But C might have other inputs not on the path to I. Those other inputs are not affected by I.

So in topo sort, when I visit C's inputs, some are affected, some are not. I should only recurse into affected ones (to avoid including unrelated cells). But actually, if I recurse into a non-affected input, I'd include it and its dependents in the order, which is wrong (they're not affected).

So I need to restrict topo to only the affected set. Let me pass the affected set and only recurse into inputs that are in the set.

This is getting complicated. Let me simplify by using the "repeated passes until fixpoint" approach, which is simple and correct, and good enough for a basic exercise.

Repeated passes approach:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->val == new_value) return;
    
    // Mark all affected cells dirty
    // Then recompute until stable
    ...
}
```

Let me think about the repeated passes:

```c
// Mark affected cells
void mark_dirty(struct cell *c) {
    if (c->dirty) return;
    c->dirty = 1;
    for (each output of c) mark_dirty(output);
}

// In set_cell_value:
c->val = new_value;
mark_dirty(c);  // marks c and all outputs dirty

// Recompute until stable
int changed = 1;
while (changed) {
    changed = 0;
    for (each cell in reactor) {
        if (cell->dirty) {
            int new_val = compute(cell);
            if (new_val != cell->val) {
                cell->val = new_val;
                // cell is now correctly computed; but its outputs need recompute
                // outputs are already dirty (marked), so they'll be recomputed
                // But should we keep this cell dirty? No, it's now correct.
                // Actually, we should mark outputs dirty but they already are.
                changed = 1;
                // Mark this cell clean? It's computed now.
            } else {
                // value didn't change; but is this cell's inputs correct?
                // If we process in order, yes.
            }
        }
    }
}
```

Hmm, the issue: when a cell is recomputed and its value doesn't change, we should mark it clean (not dirty) so we don't reprocess. But its outputs—if this cell's value didn't change, outputs don't need recompute. But outputs were marked dirty. So we'd recompute them unnecessarily, but they'd get the same value (since inputs didn't change), so no harm, just wasted work.

Wait, but there's a subtlety: a cell's value might not change in pass 1 but its output's value might depend on it... no, if this cell's value is stable, its output computed from it is also stable.

Let me reconsider. The repeated passes approach:
- Pass 1: recompute all dirty cells. Cells closer to I get recomputed first if they come first in iteration order. But iteration order is arbitrary (reactor cell order).
- The problem: if cell C is recomputed before its input A (which is also dirty), C uses A's old value. Then in pass 2, A is recomputed (correct), and C is recomputed again (now with A correct). So it takes multiple passes. The while loop handles this.

For correctness, the while loop continues until no cell changes value. At that point, all cells are correctly computed. 

But wait, there's a subtle issue with marking clean. Let me reconsider. Let me NOT mark clean during the loop, just check `dirty`. But then how does the loop terminate? It terminates when no dirty cell changes value in a full pass. Once all dirty cells have correct values matching their inputs, recomputing gives the same value, so `changed` stays 0, loop ends.

But there's a termination concern: could values oscillate? No, because the compute functions are deterministic and the inputs only move toward their final values... actually values could oscillate in theory if compute functions are weird, but for a basic exercise we assume they converge. Actually, for a DAG, values converge in at most (longest path length) passes. Let me not worry about pathological cases.

Hmm, wait, actually there IS a concern. Let me reconsider. If I don't mark cells clean, then in each pass I recompute ALL dirty cells. A cell that's already correct gets recomputed (no change). The loop continues as long as ANY cell changes. Since it's a DAG, after enough passes everything stabilizes. Fine.

But actually, I realize marking clean is important for the "changed" detection and efficiency. Let me think about the cleanest correct version.

Let me reconsider. Let me mark clean properly:

```c
// After marking dirty:
int changed = 1;
while (changed) {
    changed = 0;
    for (each cell in reactor) {
        if (cell->dirty) {
            int new_val = compute(cell);
            if (new_val != cell->val) {
                cell->val = new_val;
                changed = 1;
            }
            cell->dirty = 0;  // mark clean after processing
        }
    }
}
```

Wait, if I mark clean immediately after processing, then in the next pass, cells that depend on this cell but haven't been processed yet are still dirty. They'll be recomputed. Good. But the cell I just processed is now clean, so it won't be recomputed again this round. But its value might still be "wrong" if its inputs haven't been recomputed yet. Hmm.

Let me trace the diamond again with this:
Cells: I (input), A (depends on I), B (depends on I), C (depends on A, B).
Order in reactor: I, A, B, C. (Assume creation order; but C depends on A and B, so C created after A and B. I created first. So order: I, A, B, C. Good, that's already topological.)

- set I to new. I->val = new. Mark dirty: I, A, B, C all dirty.
- Pass 1:
  - I: dirty. compute(I)? I is input. Hmm, I shouldn't recompute input cells. Let me handle: input cells have their value set directly, and `dirty` just means "propagate". Let me special-case: for input cells, don't recompute, just mark clean. But wait, I already set I->val = new_value. So I is correct. Mark I clean.
    - Actually, for input cells, compute would be identity or undefined. Let me just skip recompute for input cells (they're already set). Mark I clean.
  - A: dirty. compute(A) = f(I) = f(new) = new_A. Changed (assuming). A->val = new_A. changed=1. Mark A clean.
  - B: dirty. compute(B) = g(I) = g(new) = new_B. Changed. B->val = new_B. Mark B clean.
  - C: dirty. compute(C) = h(A, B) = h(new_A, new_B) = correct_C. Changed. C->val = correct_C. Mark C clean.
  - End pass 1. changed=1.
- Pass 2:
  - All clean now. No changes. changed=0. Loop ends.

Good, converges in 2 passes (well, pass 2 is just to confirm). Final state correct.

Now if the reactor order were I, C, A, B (C before A and B, unusual but possible if... no, C depends on A and B so C is created after, so C is later. But let me consider a case where order isn't topological).

Actually, since cells are created after their dependencies (you need the input cells to exist to create a compute cell), the creation order IS a topological order! Because to create cell X depending on Y, Y must exist first. So reactor cells are always in topological order (by creation time).

Wait, is that fully true? create_compute1_cell(reactor, input_cell, fn): input_cell must already exist. So input_cell was created before this compute cell. Yes! So creation order is topological. 

So iterating reactor cells in creation order and recomputing dirty cells works in a single pass (plus one confirmation pass). And since I mark clean as I go, cells processed later use already-updated inputs. 

But wait, do I even need multiple passes then? If creation order is topological, one pass suffices. But to be safe (in case my assumption is wrong), multiple passes handle it. Let me keep multiple passes for robustness, but it'll usually be 1-2.

Hmm, but actually, there's still a subtle issue. Let me reconsider whether I should mark clean immediately.

Consider: I, A, B, C where C depends on A and B. Suppose order is I, A, B, C (topological).
- Pass 1: I (clean), A (recompute, clean), B (recompute, clean), C (recompute using A,B new values, clean). Done in 1 pass. 

Now consider a longer chain where order might not be perfectly topological... but we established creation order is topological. So single pass works. But I'll keep the while loop for safety.

OK here's another concern with marking clean immediately: what if a cell's value doesn't change but it was dirty? We mark it clean. Fine. What if it does change? Mark clean. Fine. The while loop continues if changed. Good.

But actually, wait. There's a real subtlety I missed. When I mark a cell clean after recomputing it, but then later in the SAME pass, another cell that this cell feeds into gets recomputed and changes... that's fine, they're different cells. The issue would be if marking clean causes a cell to not be recomputed when it should. But since creation order is topological, a cell is recomputed after all its (dirty) inputs. So marking it clean is fine.

Let me also handle: what if the same cell is an input to multiple compute cells, and appears once in the reactor list. It's processed once per pass. Good.

Alright, the repeated-passes approach with creation-order iteration works. Let me also make sure I handle the callback firing correctly.

For callbacks: I need to fire callbacks for compute cells whose value changed from the previous stable state to the new stable state.

With the repeated-passes approach, after the loop, all cells have their final values. I need to know which cells' values changed. 

Option A: Snapshot before, compare after.
Option B: Track during propagation.

Let me track during propagation. But the issue is a cell might be recomputed multiple times (in multiple passes). I only want to fire callbacks once, based on net change.

Let me use a "changed" flag:
- Before propagation, clear all changed flags (or use a generation counter).
- During propagation, when a cell's value changes (new_val != old), set changed=1 if not already set.
- After propagation, for each cell with changed=1, fire callbacks with the new value.

But I need to reset changed flags. Let me use a generation/epoch approach or just reset in the reactor.

Hmm, resetting all changed flags after each set is O(n). Fine for basic exercise.

Actually, let me reconsider. Let me use the generation approach to avoid O(n) resets. Each set operation increments a global generation counter. Each cell stores the generation when it last had its callback fired (or last changed). Hmm, that doesn't directly work.

Let me just do: before set, mark all cells' changed=0 (or use a list). Actually, simpler: I'll collect the list of changed cells during propagation, then fire callbacks.

Wait, but a cell might be added to the changed list multiple times (once per recomputation that changes it). Let me dedupe or just check.

Let me use a cleaner method. Let me record the old value of each cell before propagation, and after propagation, compare. To avoid O(n) snapshot of all cells, I'll only snapshot affected cells.

Let me do this:
1. Mark affected cells (reachable from changed input) and collect them in a list. Also, for each, save its old value.

Wait, but the changed input itself—should its callbacks fire? The task says "compute cells should allow for registering change notification callbacks." So only compute cells have callbacks. Input cells don't have callbacks (add_callback is called on cells, but typically compute cells). Actually, the API allows add_callback on any cell. But logically, input cells' values are set directly, and callbacks on input cells... the task says callbacks fire when "the cell's value in a new stable state has changed from the previous stable state." For input cells, when you set a new value, it changes. Should input cell callbacks fire? 

Hmm, the task focuses on compute cells for callbacks. But to be safe, let me handle it generally: any cell whose value changes fires callbacks. But input cells are set directly by set_cell_value. Let me think about whether tests check input cell callbacks. Probably not, but let me handle it consistently.

Actually, re-reading: "In addition, compute cells should allow for registering change notification callbacks. Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state."

So the requirement is specifically about compute cells. But the API is general. Let me implement it generally (any cell with callbacks fires when its value changes), but focus on correctness for compute cells.

Wait, but for input cells, when set_cell_value is called with a new value, the value changes immediately. So input cell callbacks should fire with the new value. Let me include that.

Hmm, but actually, let me reconsider. Let me look at the typical test cases for this Exercism problem. The tests usually:
- Create input cells, compute cells.
- Add callbacks to compute cells.
- Set input values.
- Check callbacks fire with correct values and correct number of times.
- Check that callbacks fire once per stable state change, even if the input changes multiple times.
- Check that if the value doesn't actually change (e.g., set to same value, or a compute cell's value ends up the same), callbacks don't fire.

Let me make sure my implementation handles "value ends up the same -> no callback".

OK let me now also reconsider: should I snapshot only affected cells or all cells? Let me snapshot affected cells (including the changed input). This is efficient and correct.

Let me restructure:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->val == new_value) return;  // no change
    
    // Collect affected cells and snapshot their old values
    struct cell *affected[MAX];
    int old_vals[MAX];
    int n = 0;
    collect_affected(c, affected, &n);  // DFS over outputs, including c
    
    // Save old values
    for (int i = 0; i < n; i++) {
        old_vals[i] = affected[i]->val;
    }
    
    // Set the input value
    c->val = new_value;
    
    // Mark affected dirty
    for (int i = 0; i < n; i++) affected[i]->dirty = 1;
    
    // Recompute until stable
    int changed = 1;
    while (changed) {
        changed = 0;
        for (int i = 0; i < n; i++) {
            struct cell *cell = affected[i];
            if (cell->dirty) {
                int new_val = compute(cell);
                if (new_val != cell->val) {
                    cell->val = new_val;
                    changed = 1;
                }
                cell->dirty = 0;
            }
        }
    }
    
    // Fire callbacks for cells whose value changed
    for (int i = 0; i < n; i++) {
        struct cell *cell = affected[i];
        if (cell->val != old_vals[i]) {
            fire_callbacks(cell);
        }
    }
}
```

Wait, but `compute` for an input cell—input cells don't have a compute function. For the changed input cell c, I set its value directly. In the recompute loop, when I process c (it's dirty), compute(c) would be... I need to handle input cells specially. Let me make compute return the current value for input cells (identity), or skip input cells in the recompute loop.

Actually, for input cell c, its value is already set to new_value. So compute(c) should return new_value (identity). Let me make compute handle input cells by returning c->val. Or I skip input cells in the loop. Let me make compute return c->val for input cells—simplest.

Hmm, but actually, let me reconsider. Let me just have compute be a function pointer per cell or a switch. Let me use a switch on cell type.

Let me also reconsider the affected set and dirty marking. Since creation order is topological, one pass suffices, but the while loop handles multiple.

Wait, there's a bug: in the recompute loop, I mark cells clean (dirty=0) as I process them. But I iterate over `affected` in creation order (topological). So when I process a cell, its inputs (which are also in affected, and come earlier in creation order) have already been processed and marked clean with correct values. So the cell gets the correct value in pass 1. Then pass 2 finds nothing dirty, ends. Good.

But hold on—what about the changed input cell c itself? It's the first in affected (I'll add it first). Its value is set. In the loop, I process it: compute(c) for input returns c->val (new_value), no change, mark clean. Fine.

Let me make sure collect_affected includes c. Yes.

Now, `compute` function:

```c
int compute(struct cell *cell) {
    switch (cell->type) {
        case INPUT:
            return cell->val;
        case COMPUTE1:
            return cell->compute1_fn(cell->inputs[0]->val);
        case COMPUTE2:
            return cell->compute2_fn(cell->inputs[0]->val, cell->inputs[1]->val);
    }
    return 0; // shouldn't happen
}
```

Now callbacks:

```c
struct callback {
    callback_id id;
    void *data;
    callback cb;
};

void fire_callbacks(struct cell *cell) {
    for (int i = 0; i < cell->num_callbacks; i++) {
        cell->callbacks[i].cb(cell->callbacks[i].data, cell->val);
    }
}
```

Wait, but there's a subtlety with firing callbacks while iterating. If a callback removes another callback, the array changes. Let me not worry about that for now, or make a copy of the callback list. Actually, to be safe, let me iterate carefully. But typical tests don't modify callbacks during firing. Let me keep it simple but maybe note it.

Hmm, actually, there might be an issue with the order of callback firing and the "changed" detection. Let me reconsider.

Also, I realize there might be an issue with firing callbacks: the task says "Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state." So I fire when new_val != old_val. I do that. Good.

But what about the number of times callbacks fire? If

Time is up. Stop thinking and write the final answer now.