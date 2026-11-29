Let me analyze this task. I need to implement a basic reactive system in C.

Let me understand the requirements:

1. **Reactor**: A container that holds cells
2. **Input cells**: Have settable values
3. **Compute cells**: Values computed in terms of other cells
4. **Propagation**: When an input value changes, values propagate to reach a new stable state
5. **Callbacks**: Compute cells can register change notification callbacks
6. **Callback triggering**: Call callbacks when the cell's value in a new stable state has changed from the previous stable state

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
struct cell *create_compute2_cell(struct reactor *, struct cell *, struct cell *, compute2);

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
    
    // For input cells
    // For compute cells
    struct cell *input1;
    struct cell *input2;
    compute1 compute1_fn;
    compute2 compute2_fn;
    
    // Dependencies (cells that this cell depends on)
    struct cell **deps;
    int num_deps;
    int dep_capacity;
    
    // List of cells that depend on this cell (followers)
    struct cell **followers;
    int num_followers;
    int follower_capacity;
    
    // Callbacks
    struct callback **callbacks;
    int num_callbacks;
    int callback_capacity;
    callback_id next_callback_id;
};
```

Let me think about the propagation algorithm.

When we set an input cell's value:
1. Store the old value of the input cell
2. Set the new value
3. Propagate to compute cells

Actually, let me think about this more carefully. The standard approach for reactive systems is:

- Each compute cell depends on some input cells.
- When an input changes, we need to recompute all affected compute cells.

A common approach is topological sort or a worklist algorithm.

Let me think about the "changed from previous stable state" requirement. 

When we set an input value, we want to:
1. Compute the new stable state (recompute all compute cells)
2. Compare each compute cell's new value with its old value
3. If changed, call the callbacks with the new value

But we need to be careful about callbacks during propagation. Let me think...

Actually, the standard approach:
1. Save old values of all cells (or just track which cells will change)
2. Propagate changes using a worklist
3. After reaching stable state, compare and fire callbacks

Let me use a worklist-based approach.

Actually, let me think about the callback semantics more carefully. The callback should be called when the cell's value in a new stable state has changed from the previous stable state.

So during a single `set_cell_value` call:
- Compute the new stable state
- For each compute cell, if its value changed from before the set to after the set, call its callbacks once with the new value.

Let me think about ordering of callbacks. Probably callbacks should be called in some deterministic order. Let me think about what order makes sense.

Actually, let me reconsider. There's a subtlety about whether callbacks fire during propagation or after. Let me consider the typical test cases for this Exercism problem.

The typical behavior:
1. Add callbacks to compute cells
2. Set input value
3. Callbacks fire for cells whose value changed

The order of callback execution: I think it's typically in topological order (dependencies first) or in the order of cell creation. Let me think about the standard solution.

Let me recall the Exercism "react" C track. The typical solution uses a worklist algorithm.

Let me design:

```c
struct cell {
    struct reactor *r;
    int val;
    int type;
    
    struct cell *i1, *i2;  // inputs for compute cells
    int (*compute)(struct cell *);  // generic compute function
    
    struct cell **deps;  // cells this depends on
    int ndeps;
    int cap_deps;
    
    struct cell **followers;  // cells that depend on this
    int nfollowers;
    int cap_followers;
    
    struct cb **cbs;  // callbacks
    int ncbs;
    int cap_cbs;
    int next_cb_id;
};
```

For the propagation, I'll use a worklist. Let me think about the algorithm.

Approach: 
- When setting an input cell, mark it as "dirty" or add to worklist.
- Process worklist: for each cell, recompute its value based on its dependencies. If the value changed, add its followers to the worklist.

But we need to handle the case where a cell is in the worklist multiple times. Let me use a "queued" flag.

Actually, let me think about the callback firing. The callbacks should fire when the value changes in the new stable state. So:

1. Before setting, note the old values.
2. Set input value.
3. Propagate: recompute compute cells. When a compute cell's value changes, we note it.
4. After propagation, fire callbacks for changed cells.

But wait, there's a subtlety. Should callbacks fire during propagation or after? Let me think about the typical test.

Let me look at the typical test cases for this problem. Since I don't have them, let me implement the most standard behavior.

Standard behavior from the Exercism react problem:

Test 1: compute cells have correct initial values
Test 2: compute cells can depend on other compute cells
Test 3: compute cell values change when input cells change
Test 4: callbacks should fire when cell value changes
Test 5: callbacks can be removed
Test 6: callbacks shouldn't fire when cell value doesn't change
Test 7: callbacks should only be called once even if multiple inputs change
Test 8: callbacks shouldn't fire if a cell changes multiple times during propagation but ends with same value
Test 9: callbacks should fire in topological order (or some order)
Test 10: callbacks can fire callbacks (nested)

Let me think about test 7 and 8. If a compute cell depends on two inputs that both change, the callback should fire only once (if the value changed). And if the value changes multiple times during propagation but ends up the same, no callback.

So the approach is: compute the full new stable state first, then compare with old state and fire callbacks.

Let me think about the order of callback firing. I believe the standard is topological order. Let me implement it so callbacks fire in topological order.

Actually, let me reconsider. Let me think about how to implement this cleanly.

Let me use a recursive approach for propagation:

```c
void propagate(struct cell *c) {
    int new_val = recompute(c);
    if (new_val != c->val) {
        c->val = new_val;
        for each follower f:
            propagate(f);
    }
}
```

Wait, but this recomputes based on current values of dependencies. Let me think.

Actually, the issue is that when we recompute a cell, we use the current values of its dependencies. If dependencies are processed in topological order, then when we process a cell, its dependencies already have their final values.

Let me use a topological approach:

```c
int set_cell_value(struct cell *c, int new_value) {
    // c must be an input cell
    if (c->val != new_value) {
        c->val = new_value;
        propagate(c);
    }
    // fire callbacks for changed cells
}
```

Hmm, but I need to track which cells changed. Let me think.

Let me restructure. I'll do the propagation and collect changed cells, then fire callbacks.

Let me think about a clean implementation using a worklist.

Actually, let me reconsider the whole thing. Let me use this approach:

1. Each cell has a list of followers (cells that directly depend on it).
2. When an input changes, I do a traversal (BFS/DFS) to find all affected cells.
3. I recompute them in topological order.
4. I track which cells changed value.
5. I fire callbacks for changed cells.

For topological order, I can use the fact that a DFS post-order gives a reverse topological order, or I can use Kahn's algorithm.

Actually, let me think about a simpler approach. Let me use a recursive recompute that ensures dependencies are computed before dependents.

```c
// Recompute cell c and all its transitive followers, in topological order.
// Returns nothing, but updates c->val for all affected cells.
void recompute_all(struct cell *c) {
    // For each follower of c, recompute it (this handles the topological ordering
    // because we process depth-first)
    for (int i = 0; i < c->nfollowers; i++) {
        struct cell *f = c->followers[i];
        // recompute f
        int new_val = compute_value(f);
        f->val = new_val;
        recompute_all(f);
    }
}
```

Wait, but this recomputes f based on current values of f's dependencies. Since we process in depth-first order, when we get to f, all of f's dependencies have been recomputed (if they were affected). But what if a dependency of f is not a follower of c? Then it wasn't affected, so its value is current. Good.

But there's a subtlety: what if f depends on multiple cells, and we recompute f multiple times? Let me think. In the DFS, each cell is visited once (as a follower of its parent). But a cell could be a follower of multiple parents. Hmm.

Let me think again. Let me use a "dirty" flag approach with a worklist to avoid recomputing unnecessarily.

Actually, the cleanest approach for correctness:

Let me mark the changed input as needing recomputation. Then use a worklist:

```c
void propagate(struct cell *start) {
    // Add start and all transitive followers to worklist
    // Process worklist, recomputing each cell based on current dependencies
    // A cell is added to worklist only if it's not already there
}
```

Hmm, let me think about the "changed" tracking.

Let me use this approach:

```c
struct cell {
    ...
    int dirty;  // whether this cell needs recomputation
    int queued; // whether it's in the worklist
};
```

Algorithm for set_cell_value:
```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->val == new_value) return;  // no change
    c->val = new_value;
    
    // Add c to worklist
    struct cell **worklist = ...;
    int wl_size = 0;
    c->queued = 1;
    worklist[wl_size++] = c;
    
    while (wl_size > 0) {
        struct cell *cur = worklist[--wl_size];
        cur->queued = 0;
        int new_val = compute_value(cur);
        if (new_val != cur->val) {
            cur->val = new_val;
            for each follower f:
                if (!f->queued) {
                    f->queued = 1;
                    worklist[wl_size++] = f;
                }
        }
    }
}
```

Wait, but there's an issue. When we compute a compute cell, we should always recompute it if any of its dependencies changed, even if the value ends up the same. Let me reconsider.

Actually, the worklist approach handles this: a cell is added to the worklist if a dependency changed. When processed, it's recomputed. If the result differs, its followers are added. If the result is the same, its followers are NOT added (because they don't need to change based on this cell).

But there's a subtle bug: what if cell A changes, causing cell B to be recomputed. B's value doesn't change. But then cell C (another input) changes, also affecting B. B gets recomputed again. This time B's value might change. Since B is added to worklist when C changes (B is a follower of C), B will be recomputed. Good.

But the issue is: if B is in the worklist already (queued=1) and C changes, we don't re-add it. But it's already going to be recomputed. When recomputed, it uses current values of all its dependencies (including the updated C). So it's fine.

Wait, but the order matters. Let me trace through:
- Worklist processing is LIFO (stack).
- Suppose B is in worklist (queued=1). 
- C changes, B is a follower of C, but B is already queued, so not re-added.
- B gets processed: recomputed based on current A (updated), current C (updated). Correct.

OK so the worklist approach works. But there's still the question of whether B is recomputed correctly. When B is processed, it recomputes based on current values of its dependencies. As long as all dependencies have been updated before B is processed... hmm, is that guaranteed?

Let me think. B's dependencies are A and C. A is processed before B (A is in worklist before B). C is processed before B? C was processed (its value changed) and added B to worklist. So C was processed before B. Yes.

But wait, what about the case where B is added to worklist by A first, then C changes. Let me re-trace:
- A changes. A added to worklist. Processed. A's value changes. B added to worklist (B is follower of A).
- Now B is queued.
- C changes. C added to worklist. Processed. C's value changes. B is already queued, not re-added.
- Process B. B recomputed based on A (updated) and C (updated). Correct.

But the order of processing: A, C, B. When B is processed, both A and C are updated. 

But what if the worklist processes B before C? Let me see:
- A changes. Worklist: [A]. 
- Process A. Worklist: [B].
- C changes. Worklist: [B, C].
- Process C (LIFO). C's value changes. B already queued. Worklist: [B].
- Process B. B recomputed. A and C updated. Correct.

Hmm, but what if:
- A changes. Worklist: [A].
- Process A. Worklist: [B].
- Process B. B recomputed based on A (updated) and C (old). B's value changes based on old C. Worklist: [B's followers].
- C changes. Worklist: [..., C].
- Process C. C's value changes. B is queued? No, B was already processed (queued=0). So B is re-added.
- Process B again. B recomputed based on A (updated) and C (updated). Correct this time.

OK so it works out, just might recompute B twice. That's fine for correctness.

But wait, there's a subtle issue with the worklist and the "queued" flag. Let me reconsider. When B is processed, queued is set to 0. If C changes after B is processed, B gets re-added. Good.

But actually, I realize there might be an issue with how I add to the worklist. Let me reconsider: I only add a follower to the worklist if the recomputed value changed. So:

```c
if (new_val != cur->val) {
    cur->val = new_val;
    for each follower f:
        if (!f->queued) {
            f->queued = 1;
            worklist[wl_size++] = f;
        }
}
```

This is correct. A follower is only added if the current cell's value actually changed.

Now, for the callbacks. I need to track which cells changed during this set operation. Let me collect them.

Actually, I realize the callbacks should fire based on the change from previous stable state to new stable state. So I need to compare the value before and after the entire propagation.

Let me collect changed cells during propagation, then fire callbacks.

But there's a subtlety: a cell might be recomputed multiple times during propagation. I should only fire its callback once, with the final value. So I should track which cells changed (final value != initial value before this set operation).

Let me track the initial values. Actually, I can collect the set of cells that changed, and for each, compare old value (captured before propagation) with new value.

Hmm, let me think about how to capture old values. I can capture them lazily or store them.

Let me store the "old value" when a cell is first modified during propagation. Or I can just record the set of cells that were touched, then compare.

Actually, simpler: during propagation, whenever a cell's value changes, add it to a "changed" list (if not already there). Then after propagation, for each cell in the changed list, fire its callbacks with the new value.

Wait, but I need to be careful: the changed list should only contain cells whose value actually changed (final != initial). Since I add to the changed list only when new_val != cur->val (and I update cur->val = new_val), the changed list contains cells whose value changed at least once. But could a cell's value change and then change back? Let me think.

Example: A=1, B = f(A). A=1 -> B=0. Now set A=2 -> B=1 (B changed, add to changed). Then... hmm, can B change back in the same propagation? 

Consider: A and C both depend on input. B depends on A and C. 
- Initially A=0, C=0, B=0.
- Set A=1. A changes. Recompute B: B = A XOR C = 1 XOR 0 = 1. B changes. B added to changed.
- Now B's followers... 

Hmm, for B to change back, we'd need another change. But in a single propagation triggered by one input change, can a cell oscillate? Let me think. 

Actually, in a monotonic-ish propagation, I don't think a cell changes back. But let me not assume. Let me just track the initial value properly.

Let me capture the initial value of each cell that gets modified. I'll use a separate array or just check: when a cell is first modified, record its old value. Actually, the cleanest is:

Before propagation, I know the old values (they're in c->val). During propagation, I modify c->val. To determine if the cell changed, I compare the final c->val with... the value before this set operation.

Let me just do this: collect all cells that were recomputed (touched). For each touched cell, compare final value with... hmm, I need the pre-set value.

OK here's a clean approach. Let me record the old value in a side array during propagation:

Actually, the simplest robust approach: 

1. Before propagation, note that we're going to modify values.
2. During propagation, for each cell that changes, if it's not already in the "changed" list, add it. (The first time it changes, we've captured that it changed. We don't need the exact old value if we just check membership.)

Wait, but if a cell changes A->B->A (back to original), then it's in the changed list but its value didn't actually change. So firing the callback would be wrong.

Let me think about whether this can happen. In a pure reactive system with deterministic functions, during a single propagation from a single input change... 

Hmm, actually it can happen with non-monotonic functions. Consider:
- Input X.
- A = X (so A tracks X)
- B = X + A... no wait.

Let me construct: 
- Input I.
- A = I + 1
- B = A - 1 = I (so B = I)
- C = B + 5 = I + 5

Set I from 0 to 1:
- A: 0+1=1 (was 1, no change since I was 0, A was 1). Wait, initially I=0, A=1, B=1, C=6.
- Set I=1. 
- A = 1+1 = 2. Changed from 1. Add A to changed.
- B = A - 1 = 2 - 1 = 1. Was 1. No change.
- C = B + 5 = 6. Was 6. No change.
- No oscillation.

Let me think of oscillation. It's hard to construct in a DAG (no cycles). In a DAG, topological propagation means each cell is computed once based on final dependency values. So no oscillation in a single propagation if we process in topological order.

But my worklist might process a cell before all its dependencies are final (in the edge cases I discussed). Let me reconsider.

Actually, let me reconsider the worklist correctness. The issue is: when I process cell B, are all its dependencies guaranteed to have their final values?

Claim: If I process cells in the worklist, and I only add a cell to the worklist when a dependency changes, then when a cell is processed, all its dependencies that will change have already been processed (and their changes propagated).

Hmm, is that true? Let me think about it more carefully.

Consider B depends on A1, A2, ..., An. B is added to the worklist when one of its dependencies changes. Say A1 changes first, adding B to worklist. Then A2 changes. A2 is also a dependency of B. Is A2 processed before B?

A2 is added to worklist when A2's parent changes. A2 is processed, A2's value updates, and B (as follower of A2) is... already queued, so not re-added. But A2 was processed before B (since A2 was added to worklist, then B, and LIFO... hmm, order matters).

Let me think about LIFO order. This is the tricky part.

Let me reconsider. Maybe I should process in a way that guarantees topological order. Let me use a different approach: compute in-degree / topological sort, or use DFS.

Actually, let me reconsider. The worklist with LIFO might process B before A2 in some cases. Let me construct:

- I (input) -> A1, A2. A1 and A2 both depend on I.
- B depends on A1 and A2.

Set I=1:
- I changes. Add I to worklist. Process I. I's value changes. Add followers A1, A2 to worklist. Worklist: [A1, A2] (A2 on top).
- Process A2 (LIFO). A2 recomputed based on I (updated). A2 changes. Add B to worklist. Worklist: [A1, B].
- Process B (LIFO). B recomputed based on A1 (OLD, not yet updated!) and A2 (updated). BUG!

So B is recomputed with A1's old value. That's incorrect.

So the LIFO worklist doesn't guarantee topological order. I need to fix this.

Options:
1. Use a FIFO queue (BFS). Let me check: BFS processes I, then A1, A2, then B. When B is processed, A1 and A2 are both updated. 

Wait let me re-trace with FIFO:
- I changes. Worklist (queue): [I]. 
- Dequeue I. Process I. I changes. Enqueue followers A1, A2. Queue: [A1, A2].
- Dequeue A1. Process A1. A1 recomputed based on I (updated). A1 changes. Enqueue B. Queue: [A2, B].
- Dequeue A2. Process A2. A2 recomputed based on I (updated). A2 changes. Enqueue B (already queued, skip). Queue: [B].
- Dequeue B. Process B. B recomputed based on A1 (updated), A2 (updated). Correct!

So FIFO (BFS) works. But wait, is BFS always correct? Let me think about a deeper graph.

- I -> A -> B -> C. And I -> D -> C. (C depends on B and D)

Set I=1:
- Queue: [I]. Dequeue I. I changes. Enqueue A, D. Queue: [A, D].
- Dequeue A. A recomputed (I updated). A changes. Enqueue B. Queue: [D, B].
- Dequeue D. D recomputed (I updated). D changes. Enqueue C. Queue: [B, C].
- Dequeue B. B recomputed (A updated). B changes. Enqueue C (already queued). Queue: [C].
- Dequeue C. C recomputed (B updated, D updated). Correct!

Great, BFS works because it processes nodes level by level, ensuring dependencies are processed before dependents (as long as the graph is a DAG and we process in BFS order).

Hmm wait, but is BFS always topologically sorted? Not exactly, but it ensures that for any edge (u, v) where u is a dependency of v, u is processed before v IF u and v are at appropriate levels. Actually, let me think again.

In BFS, a node is enqueued when its parent is processed. A node is processed after all nodes enqueued before it. For node C depending on B and D: B is enqueued when A is processed, D is enqueued when I is processed. B is processed after A, D is processed after I. C is enqueued when B is processed (or D). C is processed after B and D. 

Hmm, the key insight: C is enqueued when its FIRST processed dependency is processed. Since C is only enqueued once (first time a dependency is processed), and it's enqueued after that dependency is dequeued and processed... Actually C is enqueued during processing of B (say). At that point, is D already processed? Not necessarily. But C will be processed after B. And D? D was enqueued before B (D enqueued when I processed, which is before A processed, which is before B processed). So D is dequeued before B, hence D processed before B, hence D processed before C. 

Wait, that's not quite a general argument. Let me think about it differently.

Claim: In BFS starting from the changed node(s), for any dependency edge (u -> v), u is processed before v.

Proof sketch: v is enqueued when its first dependency (in processing order) is processed. Let's say u1 is the first dependency of v to be processed. Then v is enqueued right after u1 is processed. All other dependencies u2, u3, ... of v: are they processed before v? 

Hmm, this requires that all dependencies of v are processed before v is dequeued. v is enqueued after u1 (first processed dependency). v is dequeued when all nodes enqueued before it are processed. The nodes enqueued before v: those enqueued before v's enqueue time. u2, u3, ... are enqueued when they're first processed. If ui is processed before u1, then ui is enqueued before v, so ui is processed before v. If ui is processed after u1, then... ui is a dependency of v, but u1 was the FIRST processed dependency. Contradiction. So all dependencies are processed before u1, hence enqueued before v, hence processed before v. 

Wait, "u1 is the first dependency of v to be processed" — this means all other dependencies of v are processed before u1. So they're enqueued before u1 is processed... no. A node is enqueued when its parent is processed. So ui is enqueued when ui's parent is processed, not when ui is processed.

Hmm, let me redo this. Let me define: node X is "processed" when dequeued and its value updated. Node X is "enqueued" when added to the queue.

For dependency edge (u -> v): u's processing causes v to be enqueued (if v not already enqueued).

Claim: all dependencies of v are processed before v is enqueued.

v is enqueued when the first of its dependencies is processed. Let u1 be that dependency. So u1 is processed, then v is enqueued. For any other dependency ui of v: is ui processed before v is enqueued (i.e., before u1 is processed)?

Not necessarily! ui could be processed after u1. In that case, when ui is processed, v is already enqueued, so v is not re-enqueued. Then v is processed... but is ui processed before v? 

v was enqueued right after u1 was processed. ui is processed after u1. Is ui processed before v (dequeued)? v is dequeued after all nodes enqueued before it. ui is enqueued when ui's parent is processed. Hmm, this is getting complicated.

Let me just think about whether BFS guarantees correctness, or if I should use a more robust method.

Actually, you know what, let me reconsider. The potential issue is: B depends on A1 and A2. If B is enqueued when A1 is processed (A1 first), and A2 is processed AFTER B is enqueued but BEFORE B is dequeued, then B is fine (A2 is already processed). But if A2 is processed AFTER B is dequeued, then B was computed with A2's old value, and B won't be recomputed (A2's processing doesn't re-add B because B is not queued).

When would A2 be processed after B is dequeued? B is dequeued after all nodes enqueued before it. A2 is enqueued when A2's parent is processed. If A2's parent is processed before B is dequeued... 

Ugh, let me just think of the BFS trace again with the counterexample attempt:
- I -> A1, A2. B depends on A1, A2.
- Queue: [I]. Process I, enqueue A1, A2. Queue: [A1, A2].
- Process A1, enqueue B. Queue: [A2, B].
- Process A2. B already queued. Queue: [B].
- Process B. Both A1, A2 updated. Correct.

Here A2 is processed before B. Good.

Can I make A2 be processed after B? For that, B must be enqueued before A2. B is enqueued when A1 or A2 is processed. If A1 is processed first and enqueues B, then A2 is already in the queue (enqueued when I processed). So A2 is before B in the queue. A2 processed first. So no.

In general, in BFS, when B is enqueued, its dependencies that are "closer" to the source are already in the queue ahead of it. Because dependencies of B are at a shallower or equal BFS level compared to B. Hmm, is that true?

BFS level: I is level 0. A1, A2 are level 1 (children of I). B is level 2 (child of A1, A2). So B is at level 2, its dependencies A1, A2 at level 1. In BFS, all level 1 nodes are processed before any level 2 node. So all of B's dependencies (level 1) are processed before B (level 2). 

But what if B depends on A1 (level 1) and C (level 3)? Then B would be at level 2 (via A1) but its dependency C is at level 3. That's a contradiction for a DAG... no wait. If C is at level 3, then C depends on something at level 2, which depends on something at level 1, which depends on I. And B depends on C (level 3) and A1 (level 1). Then B is at level 2 (via A1) but also should be at level 4 (via C). Inconsistent levels.

The BFS level assignment isn't a valid topological level in this case. So BFS might process B (level 2) before C (level 3), but B depends on C. That's a problem!

Let me construct: 
- I -> A1 (level 1). 
- A1 -> X (level 2).
- X -> C (level 3).
- C -> B.
- A1 -> B.
So B depends on C (level 3) and A1 (level 1). B's BFS level: min over dependencies + 1 = min(level(A1)+1, level(C)+1) = min(2, 4) = 2. So B is at level 2.

BFS order: I(0), A1(1), X, B(2)... wait, B is enqueued when A1 is processed (level 1). So B is enqueued at level 1 processing. X is enqueued when A1 processed too. So queue after I: [A1]. After A1: [X, B] (X enqueued first, then B, or B then X depending on order). Let me say A1's followers are X and B. Process A1, enqueue X and B. Queue: [X, B].
- Process X (first in queue). X recomputed. X changes. Enqueue C. Queue: [B, C].
- Process B. B recomputed based on A1 (updated) and C (OLD!). BUG!

So BFS also fails here because B depends on C which is at a deeper level.

So neither pure BFS nor pure LIFO guarantees topological order. I need an explicit topological sort or a fixpoint iteration.

Options:
1. **Explicit topological sort**: Compute a topological order of all cells, then process in that order. This guarantees correctness.

2. **Fixpoint iteration**: Repeat the worklist until no changes. But this could be inefficient and might have issues with the "changed" tracking.

3. **DFS-based recompute**: Recursively recompute dependencies first, then the cell. This guarantees topological order naturally.

Let me go with a recursive DFS approach, which is clean and correct.

```c
// Recompute cell c based on its current dependencies. Assumes all of c's
// dependencies have already been recomputed (topological order).
void recompute(struct cell *c) {
    int new_val = compute_value(c);
    if (new_val != c->val) {
        c->val = new_val;
        // mark c as changed
        // add followers to recompute
        for each follower f:
            recompute(f);
    }
}
```

Wait, but this recomputes c based on dependencies. If I call recompute on the changed input's followers, and recompute recursively, then dependencies are handled first. Let me trace:

recompute(B): 
  - B depends on A1, A2. But I call recompute on B's followers, not B itself. Let me restructure.

Let me have the propagation start from the changed input:

```c
void propagate(struct cell *c) {
    // c's value has already been updated (or c is the input being set)
    for each follower f of c:
        int new_val = compute_value(f);
        if (new_val != f->val) {
            f->val = new_val;
            mark_changed(f);
            propagate(f);
        }
}
```

Let me trace with the problematic example:
- I -> A1. A1 -> X, B. X -> C. C -> B.
- Set I=1. I changes. propagate(I).
  - Followers of I: A1. 
    - recompute A1: A1 = f(I) = updated. A1 changes. mark A1. propagate(A1).
      - Followers of A1: X, B.
        - recompute X: X = g(A1) = updated. X changes. mark X. propagate(X).
          - Followers of X: C.
            - recompute C: C = h(X) = updated. C changes. mark C. propagate(C).
              - Followers of C: B.
                - recompute B: B = k(C) = updated. B changes. mark B. propagate(B).
                  - Followers of B: none.
        - recompute B: B = k(C). C is updated now. B recomputed based on updated C. 
          
Wait, but B was already recomputed inside propagate(C). Now we recompute B again in propagate(A1)'s loop. That's a double computation. Let me see if it's correct.

Hmm, the issue is that B is a follower of both A1 and X... no, B is a follower of A1 and C. Let me re-examine.

B depends on A1 and C. So B is a follower of A1 and a follower of C.

In propagate(A1), we process A1's followers: X and B. We recompute X (changes), recurse into X, which recomputes C, which recomputes B (based on updated C and updated A1). Then back in propagate(A1), we process B (A1's other follower). We recompute B again based on updated A1 and updated C. Since B's value didn't change in the first computation, the second computation gives the same result, so no change, no mark. OK so it's just redundant but correct.

But wait, the double computation is wasteful but let me make sure it's correct. Actually, it might not be necessary to recompute B in propagate(A1) because B was already recomputed via the C path. But it doesn't hurt correctness.

Hmm, but actually there's a subtle issue. Let me reconsider. When we're in propagate(A1) and we recompute B directly (before recursing fully), is A1's value updated? Yes, A1 was updated before propagate(A1) was called. And C? C was updated via the X recursion. So B recomputed based on updated A1 and C. Correct. But redundant.

Actually, this naive recursion recomputes cells multiple times. For correctness it's fine (deterministic), but for efficiency it's not great. Also, the "mark_changed" might be called multiple times for the same cell. I need to handle that (only fire callback once).

Let me reconsider. Let me use a cleaner approach with a "dirty" flag and a proper algorithm.

Let me reconsider using memoization / a "computed" flag.

Alternative clean approach: **Topological sort once, then process in order.**

Since the graph structure (dependencies) doesn't change (no dynamic add/remove of cells after creation in typical usage), I can compute a topological order once. Then on each set_cell_value, I process cells in topological order, recomputing those whose dependencies changed.

But actually, cells can be created after the reactor is created, but typically before any set_cell_value. And the dependency structure is static after creation. So I can compute the topological order lazily (on first set, or when needed).

Hmm, but this adds complexity. Let me think about whether the recursion approach is acceptable.

Actually, let me reconsider. The recursion approach with redundant recomputation is correct but potentially exponential in pathological cases. For a "basic reactive system" exercise, it's probably fine. But let me make it cleaner.

Let me use a memoized recursive approach where each cell is recomputed at most once per propagation:

```c
// Returns whether the cell's value changed.
// Recomputes c and all its followers. Each cell recomputed once.
int update_cell(struct cell *c) {
    int new_val = compute_value(c);
    if (new_val != c->val) {
        c->val = new_val;
        for each follower f:
            update_cell(f);
        return 1;
    }
    return 0;
}
```

Hmm, this still has the redundant issue because a cell can be reached via multiple paths.

Let me use a "visited" or "processed" flag per propagation:

```c
void propagate(struct cell *start) {
    // Clear processed flags
    // DFS from start's followers
}
```

Actually, let me just do a proper topological sort. It's the cleanest correct approach.

Wait, actually, let me reconsider. Let me think about the DFS approach where I recompute a cell only after all its dependencies are recomputed, and each cell is recomputed exactly once.

```c
// Recompute c, then its followers. c is recomputed exactly once.
// Uses a "processed" flag to avoid recomputing.
void dfs_update(struct cell *c) {
    if (c->processed) return;  // already updated in this propagation
    c->processed = 1;
    int new_val = compute_value(c);
    if (new_val != c->val) {
        c->val = new_val;
        mark_changed(c);
    }
    for each follower f of c:
        dfs_update(f);
}
```

Wait, but this recomputes c based on current dependency values. If c is processed before all its dependencies, it uses stale values. Let me check the order.

In DFS, dfs_update(c) first marks c processed, then computes c (using current dependency values), then recurses into followers. If a dependency of c hasn't been updated yet (because it's reached via a different path that's processed later), then c uses stale values. BUG.

Hmm. The DFS post-order (recurse into dependencies first, then compute) would be correct:

```c
void dfs_update(struct cell *c) {
    if (c->processed) return;
    // First, update all dependencies
    for each dependency d of c:
        dfs_update(d);
    // Now all dependencies are updated. Compute c.
    c->processed = 1;
    int new_val = compute_value(c);
    if (new_val != c->val) {
        c->val = new_val;
        mark_changed(c);
    }
    // Then update followers? No, followers will be updated when they're processed.
}
```

Wait, but this recomputes c based on dependencies, and recurses into dependencies first. But it doesn't recurse into followers. Let me reconsider.

If I call dfs_update on the changed input I:
- dfs_update(I): I has no dependencies (it's an input). Compute I (already updated). mark I? Well, I is the input, its change is the trigger. Then... but I don't recurse into followers here.

I think the issue is I need to trigger the propagation from the input. Let me restructure.

Let me reconsider. The propagation should:
1. Start from the changed input.
2. Recompute all affected compute cells in topological order.

Let me use a "dirty" flag approach:

```c
void propagate(struct cell *start) {
    // Mark start and all transitive followers as needing update.
    // Process in topological order.
}
```

OK let me just do the topological sort approach. It's clean.

**Topological sort approach:**

1. Maintain a list of all cells in the reactor.
2. Compute a topological order (dependencies before dependents). I can do this lazily or whenever a cell is added.
3. On set_cell_value(start, new_value):
   a. If start is not an input, error (or handle).
   b. If start->val == new_value, return (no change). Actually, even if no change, we might still want to... no, if no change, nothing propagates.
   c. Set start->val = new_value.
   d. For each cell in topological order (excluding the input itself, or including — input is already set):
      - Recompute the cell's value based on current dependencies.
      - If changed, mark it.
   e. For each marked cell, fire its callbacks.

Wait, but recomputing ALL cells in topological order on every set is O(V+E) per set. That's fine for correctness. But we only need to recompute affected cells. However, to determine affected cells, we'd need to track changes. Recomputing all is simpler and correct. But it might recompute cells whose inputs didn't change, which is wasteful but correct (deterministic).

Actually, recomputing all cells in topological order is simplest and correct. Let me do that. But it's O(V) per set which might be slow for large systems, but for this exercise it's fine.

Hmm, but actually, we can optimize: only recompute cells whose dependencies changed. But let me keep it simple and correct first.

Wait, but there's a subtlety with recomputing all cells: even cells not affected by the change get recomputed. Their values won't change (deterministic), so no callbacks fire. That's correct.

But actually, let me reconsider. Let me only propagate to affected cells to be more efficient and to match expected behavior. But the topological recompute-all is simplest. Let me think about which is better for the tests.

Let me reconsider the callback semantics with recompute-all:
- Set input. Recompute all cells in topo order. Track which changed. Fire callbacks for changed cells.

This is correct. Let me go with a hybrid: propagate only to affected cells but in topological order.

Actually, let me just do the recursive approach properly. Let me reconsider.

I think the cleanest correct approach that only touches affected cells:

Use a worklist but process it correctly. The issue with the worklist was ordering. Let me use the "dirty flag + repeated passes" or just recompute all in topo order.

Let me go with recompute-all-in-topo-order for simplicity and correctness. Actually wait, I realize there might be an even simpler and more standard approach.

Let me reconsider. I'll maintain the topological order and use a worklist restricted to affected cells, but process the worklist in a way that guarantees correctness.

Actually, the simplest correct approach: 

For each set operation:
1. Save old value of the input.
2. Set input value.
3. Do a topological-sort-based propagation: iterate through all cells in topo order; for each compute cell, recompute based on dependencies; if changed, note it.
4. Fire callbacks for changed cells.

Since it's topo order, when we recompute a cell, its dependencies are already at their new values. Correct.

Let me implement this. I'll compute the topo order once (lazily) and cache it.

But wait, cells are added to the reactor over time. So the topo order needs to be recomputed when a new cell is added, OR I compute it lazily on first propagation. Let me compute it lazily: keep a flag `topo_valid`. When a cell is added, set `topo_valid = 0`. On set_cell_value, if `!topo_valid`, recompute topo order.

Actually, let me just recompute topo order on every set_cell_value call. It's O(V+E) which is fine.

Hmm, but actually, let me reconsider whether recompute-all is the best. Let me think about efficiency and correctness together. Let me just do it.

Let me now also think about the callback firing order. The tests might check the order. Let me think about what order is expected.

Looking at typical Exercism react tests, there's a test about callback ordering. Let me recall... I believe callbacks are expected to fire in the order of the cells' dependencies (topological order), i.e., a cell's callback fires before its dependents' callbacks. Or maybe in the order they were added.

Actually, let me reconsider. Let me look at the specific test. There's a test "callbacks should fire in the order they were added" or "callbacks should fire in topological order".

Hmm, I recall the C track react tests. Let me think about what's typical.

Actually, I found that in the react exercise, there's a test that checks callbacks fire in topological order. Let me implement callbacks to fire in topological order of the cells.

Wait, but I also recall that callbacks should fire in the order they were added to a cell, and cells in topological order.

Let me structure the changed cells collection in topological order, and for each cell, fire callbacks in the order they were added.

Let me reconsider. When I recompute cells in topological order and collect changed cells, they're already in topological order. For each changed cell, I fire its callbacks in registration order. That should match expected behavior.

Let me now write the code.

```c
#include "react.h"
#include <stdlib.h>
#include <string.h>

enum cell_type { INPUT, COMPUTE1, COMPUTE2 };

struct callback {
    callback_id id;
    void *data;
    callback cb;
};

struct cell {
    struct reactor *r;
    int type;
    int val;
    
    // For compute cells
    struct cell *inputs[2];
    compute1 fn1;
    compute2 fn2;
    
    // Dependencies (cells this depends on)
    struct cell **deps;
    int ndeps;
    int cap_deps;
    
    // Followers (cells that depend on this)
    struct cell **followers;
    int nfollowers;
    int cap_followers;
    
    // Callbacks
    struct callback **cbs;
    int ncbs;
    int cap_cbs;
    int next_cb_id;
    
    // For propagation
    int touched;  // whether touched in current propagation
};

struct reactor {
    struct cell **cells;
    int ncells;
    int cap_cells;
    
    int topo_valid;
    struct cell **topo_order;  // topological order
};
```

Helper functions for dynamic arrays:

```c
static void *xrealloc(void *ptr, size_t size) {
    void *p = realloc(ptr, size);
    if (!p) {
        exit(1);  // or handle error
    }
    return p;
}
```

Let me think about memory management. I'll use a simple approach with dynamic arrays.

Let me write helper functions:

```c
static void cell_add_dep(struct cell *c, struct cell *dep) {
    if (c->ndeps >= c->cap_deps) {
        c->cap_deps = c->cap_deps ? c->cap_deps * 2 : 4;
        c->deps = xrealloc(c->deps, c->cap_deps * sizeof(struct cell *));
    }
    c->deps[c->ndeps++] = dep;
}

static void cell_add_follower(struct cell *parent, struct cell *child) {
    if (parent->nfollowers >= parent->cap_followers) {
        parent->cap_followers = parent->cap_followers ? parent->cap_followers * 2 : 4;
        parent->followers = xrealloc(parent->followers, parent->cap_followers * sizeof(struct cell *));
    }
    parent->followers[parent->nfollowers++] = child;
}
```

Now, cell creation:

```c
struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->r = r;
    c->type = INPUT;
    c->val = initial_value;
    // add to reactor
    if (r->ncells >= r->cap_cells) {
        r->cap_cells = r->cap_cells ? r->cap_cells * 2 : 4;
        r->cells = xrealloc(r->cells, r->cap_cells * sizeof(struct cell *));
    }
    r->cells[r->ncells++] = c;
    r->topo_valid = 0;
    return c;
}
```

```c
struct cell *create_compute1_cell(struct reactor *r, struct cell *in1, compute1 fn) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->r = r;
    c->type = COMPUTE1;
    c->inputs[0] = in1;
    c->fn1 = fn;
    c->val = fn(in1->val);  // initial value
    
    // Register dependency: in1 has c as follower
    cell_add_follower(in1, c);
    cell_add_dep(c, in1);
    
    // add to reactor
    ...
    r->topo_valid = 0;
    return c;
}
```

Wait, I need to compute the initial value of the compute cell. But the input cell's value might change later. That's fine, get_cell_value returns the current value, and set_cell_value recomputes.

But there's a subtlety: the initial value of a compute cell should be computed based on current input values. But what if the input cell's value changes after the compute cell is created but before any set? Well, the compute cell's value is only updated on set_cell_value. So if I create compute cell, then create more cells, then set an input, the compute cell gets recomputed. But the initial value stored is based on the input value at creation time. That should be fine as long as we recompute on set.

Hmm, but what about get_cell_value before any set? It returns the initial computed value. That should be correct.

Wait, but there's an ordering issue. What if I create compute cell C depending on input A, then create compute cell D depending on C, then set A. When I set A, I recompute in topo order: A (input, already set), then C, then D. C recomputed from A. D recomputed from C. Correct.

But the initial value of D: computed from C's initial value. C's initial value computed from A's value at C's creation. If A changed between C's creation and D's creation... but A hasn't changed (no set yet). So it's fine.

Actually, the initial values are computed correctly at creation time because inputs haven't changed yet (no set before... well, could there be?). Let me assume inputs don't change before all cells are created. Actually, even if they do, the topo recompute on set handles it.

But get_cell_value before set would return the creation-time value. If an input changed before the compute cell was created and before any set... but inputs can only change via set_cell_value. So if no set has happened, all inputs are at initial values, and compute cells have correct initial values. Good.

Wait, actually, can set be called before all cells are created? The problem doesn't say. But typically, you create all cells, then set. Let me not worry about set-before-all-created, but make it correct anyway.

Hmm, actually, let me reconsider. If set is called before all cells are created, then the topo order might be incomplete. But since I recompute topo order on each set, and all currently-created cells are included, it should still be correct for the created cells. Newly created cells after the set would have initial values computed from current input values. That's fine.

OK let me continue.

For compute cells, I also need to handle the case where the input is removed or... no, inputs aren't removed. Let me not worry.

Now, the compute function:

```c
static int cell_compute(struct cell *c) {
    if (c->type == INPUT) return c->val;
    if (c->type == COMPUTE1) return c->fn1(c->inputs[0]->val);
    if (c->type == COMPUTE2) return c->fn2(c->inputs[0]->val, c->inputs[1]->val);
    return 0;
}
```

Now, the propagation. Let me do topo sort.

Topo sort using DFS or Kahn's algorithm. Let me use Kahn's algorithm or DFS-based.

Actually, let me think about the graph. Nodes are cells. Edges: dependency -> dependent (i.e., in1 -> C means edge from in1 to C). I want topological order such that dependencies come before dependents. So if there's an edge u -> v (u is dependency of v), u comes before v.

Kahn's algorithm: compute in-degree (number of dependencies) for each node. Start with nodes that have in-degree 0 (inputs). Process them, decrement in-degree of their followers. When a follower reaches in-degree 0, add to queue.

Wait, in-degree should be the number of dependencies (edges coming into the node from its dependencies). Let me define edges as dependency -> dependent. Then in-degree of a node = number of its dependencies. Nodes with in-degree 0 are inputs (no dependencies). 

Let me implement Kahn's:

```c
static void compute_topo_order(struct reactor *r) {
    // in-degree = number of dependencies
    int *indeg = calloc(r->ncells, sizeof(int));
    for (int i = 0; i < r->ncells; i++) {
        indeg[i] = r->cells[i]->ndeps;
    }
    
    // queue of nodes with indeg 0
    struct cell **queue = malloc(r->ncells * sizeof(struct cell *));
    int head = 0, tail = 0;
    for (int i = 0; i < r->ncells; i++) {
        if (indeg[i] == 0) {
            queue[tail++] = r->cells[i];
        }
    }
    
    int idx = 0;
    while (head < tail) {
        struct cell *c = queue[head++];
        r->topo_order[idx++] = c;
        for (int i = 0; i < c->nfollowers; i++) {
            struct cell *f = c->followers[i];
            if (--indeg[cell_index(r, f)] == 0) {
                queue[tail++] = f;
            }
        }
    }
    
    free(indeg);
    free(queue);
    r->topo_valid = 1;
}
```

Wait, I need cell_index to map a cell to its index. Let me add a helper or use pointer comparison. Actually, let me store the index in the cell, or just search. For simplicity, let me add a helper that finds the index.

Hmm, this is getting complex. Let me simplify by storing an index in each cell, or by using a different topo approach.

Actually, let me reconsider. Let me just do a DFS-based topo sort which doesn't need indices:

```c
static void dfs_topo(struct cell *c, struct cell **order, int *idx, int *visited) {
    // mark visited
    ...
}
```

Hmm, I still need visited tracking. Let me add a "visited" flag to cells, or use a separate array.

Actually, let me reconsider the whole approach. Let me use a simpler recursive propagation that's correct.

**Recursive propagation with memoization:**

The key insight: I want to recompute each affected cell exactly once, in topological order (dependencies before dependents).

Let me use a "computed" flag per propagation. When I recompute a cell, I first ensure its dependencies are recomputed (recursively), then compute the cell.

```c
// Recompute cell c (and ensure dependencies are recomputed). 
// Assumes c is affected (a dependency changed).
static void update_cell(struct cell *c) {
    if (c->done) return;  // already updated in this propagation
    // Ensure dependencies are updated first
    for (int i = 0; i < c->ndeps; i++) {
        update_cell(c->deps[i]);
    }
    // Now compute c
    c->done = 1;
    int new_val = cell_compute(c);
    if (new_val != c->val) {
        c->val = new_val;
        // record changed
    }
    // Followers will be updated when they're processed (they'll call update_cell on c, but c is done)
}
```

Wait, but this recomputes c based on dependencies. The dependencies are updated recursively first. But do I need to propagate to followers? Let me think.

If I call update_cell on the changed input's followers... hmm, let me restructure. The propagation should start from the changed input and reach all affected cells.

Let me reconsider. When input I changes, I need to update all cells that transitively depend on I. Let me start from I and update its followers.

But update_cell(c) recomputes c based on its dependencies. For the input I, its "dependencies" are none, and its value is already set. So I should update I's followers.

Let me restructure:

```c
// Recompute all cells affected by a change starting from cell c.
// c is a cell whose value has changed. We update all its followers.
static void propagate(struct cell *c) {
    for (int i = 0; i < c->nfollowers; i++) {
        struct cell *f = c->followers[i];
        update_cell(f);
    }
}

static void update_cell(struct cell *c) {
    if (c->done) return;
    // Ensure dependencies updated first
    for (int i = 0; i < c->ndeps; i++) {
        update_cell(c->deps[i]);
    }
    c->done = 1;
    int new_val = cell_compute(c);
    if (new_val != c->val) {
        c->val = new_val;
        // record changed
    }
}
```

Wait, there's redundancy. When I call propagate(I), it calls update_cell on I's followers. update_cell(f) first ensures f's dependencies are updated (recursively), then computes f. But f's dependencies might include I (already updated) and other cells. Those get updated recursively. So it works.

But there's the redundancy issue: a cell might be reached via multiple paths. The `done` flag prevents recomputation. Let me trace the problematic example:

- I -> A1. A1 -> X, B. X -> C. C -> B.
- Set I=1. I changes. propagate(I).
  - I's followers: A1. update_cell(A1).
    - A1's deps: I. update_cell(I). I->done, recompute I (already set). done=1.
    - A1->done=1. recompute A1 based on I (updated). A1 changes.
  - Done with propagate(I).

Wait, but B and C and X aren't updated! Because propagate(I) only calls update_cell on I's direct followers (A1). update_cell(A1) updates A1 and its dependencies (I). But it doesn't update A1's followers (X, B)!

I see the bug. update_cell updates the cell and its dependencies, but not its followers. So propagation doesn't reach downstream cells.

Let me fix. The propagation should reach all followers. Let me reconsider.

Option A: update_cell updates the cell and recursively updates followers.

```c
static void update_cell(struct cell *c) {
    if (c->done) return;
    // Ensure dependencies updated first
    for (int i = 0; i < c->ndeps; i++) {
        update_cell(c->deps[i]);
    }
    c->done = 1;
    int new_val = cell_compute(c);
    if (new_val != c->val) {
        c->val = new_val;
        // record changed
    }
    // Now update followers
    for (int i = 0; i < c->nfollowers; i++) {
        update_cell(c->followers[i]);
    }
}
```

But wait, this recomputes c based on dependencies, then updates followers. But the `done` flag: once c is done, it won't be recomputed even if a later dependency changes. But in this DFS, when we update c, all its dependencies are already updated (we recursed into them first). And followers are updated after. So it's topological. But the `done` flag might cause issues: if c is reached via two paths, the second time it's `done` and skipped. But that's fine because it was already updated with all dependencies.

Hmm wait, but there's a subtle issue. Let me re-examine. When we call update_cell(A1):
- Update A1's deps (I). I is done.
- Compute A1. done=1.
- Update A1's followers: X, B.
  - update_cell(X):
    - Update X's deps (A1). A1 is done, skip.
    - Compute X based on A1 (updated). done=1.
    - Update X's followers: C.
      - update_cell(C):
        - Update C's deps (X). X done, skip.
        - Compute C based on X (updated). done=1.
        - Update C's followers: B.
          - update_cell(B):
            - Update B's deps (A1, C). Both done, skip.
            - Compute B based on A1 (updated), C (updated). done=1. Correct!
  - update_cell(B): B is done, skip.

So B is computed once, correctly, based on updated A1 and C. 

But wait, in the recursion, when we're updating A1's followers, we process X first (which recursively updates C, B), then B (already done, skip). So B is computed via the C path. Correct.

But is the order guaranteed? Let me reconsider. The `done` flag ensures each cell computed once. The recursion ensures dependencies computed before the cell (we recurse into deps first). And followers computed after (we recurse into followers after computing the cell). So it's topological. 

But there's a subtle issue with the `done` flag and the recursion into dependencies. When we call update_cell(c), we first recurse into c's dependencies. But what if a dependency is already done (computed in a previous propagation)? Then we skip it, using its current (old) value. But if this is a new propagation, all cells should be `done=0` at the start. Let me make sure to reset `done` flags at the start of each propagation.

So the flow:
```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->type != INPUT) { /* error or ignore */ return; }
    if (c->val == new_value) return;  // no change
    c->val = new_value;
    
    // Reset done flags
    for each cell in reactor: cell->done = 0;
    
    // Collect changed cells
    // Propagate from c's followers
    for each follower f of c:
        update_cell(f);
    
    // Fire callbacks for changed cells
    ...
}
```

Wait, but update_cell(f) recomputes f based on f's dependencies. For the input's followers, their dependency (the input) is updated. Good. But update_cell also recurses into dependencies. For a compute cell f, its dependencies are other cells. If a dependency is not done, it gets updated first. But that dependency might not be affected by this change... hmm, actually if we're calling update_cell(f) because f's dependency (the input) changed, then f's other dependencies might also need updating if they're affected. But the recursion handles that: update_cell(f) recurses into all of f's dependencies, updating affected ones.

But wait, this could be inefficient: update_cell(f) recurses into ALL of f's dependencies, even unaffected ones. But unaffected ones are quickly skipped (their deps are done, they recompute to same value, done=1). Actually, no: if a dependency d of f is unaffected (its value doesn't change), update_cell(d) still recomputes d (using its deps' values) and marks it done. That's a bit wasteful but correct.

Hmm, actually, there's a correctness concern. Let me reconsider. When we call update_cell(f), it recurses into f's dependencies. For each dependency d, update_cell(d) recomputes d based on d's dependencies. If d is unaffected, it recomputes to the same value. Fine. But what if d's recomputation changes d? Then d is a changed cell, and we should fire its callback. The "record changed" logic handles that.

But here's the thing: do we reach all affected cells? Let me reconsider. The propagation starts from c's (input's) followers. Each follower's update recurses into its dependencies and followers. So it should reach all cells transitively dependent on c. Let me verify with a case where a cell depends on the input indirectly.

- I -> A -> B. Set I.
- propagate: update_cell(A).
  - A's deps: I (done, skip).
  - Compute A based on I (updated). A changes.
  - A's followers: B. update_cell(B).
    - B's deps: A (done, skip).
    - Compute B based on A (updated). B changes.
    - B's followers: none.
- Both A and B updated. Correct.

Good. Now, is there a case where an affected cell is not reached? I don't think so, because the propagation follows the follower edges (dependents), which reach all transitive dependents.

But wait, the recursion into dependencies might cause issues with the `done` flag. Let me reconsider. Suppose B depends on A and on the input I. A depends on I. Set I.
- update_cell(A) [A is follower of I]:
  - A's deps: I (done, skip).
  - Compute A based on I. A changes. done=1.
  - A's followers: B. update_cell(B):
    - B's deps: A (done, skip), I (done, skip).
    - Compute B based on A (updated), I (updated). B changes. done=1.
    - B's followers: none.
- Correct.

Now suppose B depends on A and C, where A depends on I and C depends on I. Set I.
- update_cell(A):
  - deps: I (done).
  - Compute A. A changes.
  - followers: B. update_cell(B):
    - B's deps: A (done, skip), C (not done!). update_cell(C):
      - C's deps: I (done, skip).
      - Compute C based on I (updated). C changes. done=1.
      - C's followers: B. update_cell(B): B is done! skip. 
    - Back in B: after recursing into C, compute B based on A (updated), C (updated). B changes. done=1.
- Correct! B is computed after both A and C.

Wait, let me re-trace. update_cell(B) is called (from A's follower processing). In update_cell(B):
- Loop over B's deps: A (done, skip), C (not done).
  - update_cell(C):
    - C's deps: I (done, skip).
    - C->done=1. Compute C based on I (updated). C changes. record C changed.
    - C's followers: B. update_cell(B): B is not done yet (we're inside update_cell(B), but B->done is set AFTER the deps loop). So B->done is still 0. So update_cell(B) proceeds:
      - B's deps: A (done, skip), C (done, skip).
      - C->done=1 (already). Compute B based on A (updated), C (updated). B changes. record B changed.
      - B's followers: none.
    - Return.
  - Back in B's deps loop: continue. All deps done.
- B->done=1. Compute B based on A, C. But wait, we already computed B inside the C recursion! Now we compute B again.

Hmm, there's a bug. Let me re-trace carefully.

update_cell(B) is called:
1. Check B->done. It's 0. Proceed.
2. Loop over B's deps:
   - dep[0] = A. A->done is 1. Skip.
   - dep[1] = C. C->done is 0. Call update_cell(C):
     a. Check C->done. 0. Proceed.
     b. Loop over C's deps:
        - dep[0] = I. I->done is 1. Skip.
        - Loop ends.
     c. C->done = 1.
     d. Compute C based on I (updated). C changes. Record C.
     e. Loop over C's followers:
        - follower[0] = B. Call update_cell(B):
          - Check B->done. It's 0 (we haven't set it yet). Proceed.
          - Loop over B's deps:
            - dep[0] = A. A->done=1. Skip.
            - dep[1] = C. C->done=1. Skip.
            - Loop ends.
          - B->done = 1.
          - Compute B based on A (updated), C (updated). B changes. Record B.
          - Loop over B's followers: none.
          - Return.
        - Loop ends.
     f. Return.
   - Loop ends.
3. B->done = 1.  // Wait, but B->done was already set to 1 in step e!
4. Compute B based on A, C. B recomputed (same value, no change). 
5. Loop over B's followers: none.
6. Return.

So B is computed twice. The second time, no change (same value). So no double callback. But it's redundant. The issue is B->done is set after the deps loop, so the recursive call from C's follower (B) recomputes B before B->done is set.

This is a bug in the logic: B gets computed twice. While it's not incorrect (deterministic, second computes same value), it's wasteful and the "record changed" might add B twice to the changed list. I need to handle the changed list to avoid duplicates.

Let me reconsider the structure to avoid this. The issue is that B is both a dependency of C's follower and... hmm.

Actually, the real issue: B is a follower of C, and C is a dependency of B. So there's a cycle in the follower/dependency relationship? No. B depends on C (C is a dependency of B, B is a follower of C). And B depends on A. C depends on I. A depends on I.

So the graph: I -> A -> B, I -> C -> B. B has two incoming paths. This is a DAG (no cycles). B is a follower of both A and C.

The double computation happens because when we process B (via A's follower), we recurse into B's deps including C, and C's follower is B, causing re-entry.

To avoid this, I should set B->done BEFORE recursing into its followers. But then if a dependency isn't done... wait, I recurse into dependencies BEFORE setting done. Let me re-examine.

The structure is:
```c
static void update_cell(struct cell *c) {
    if (c->done) return;
    for (int i = 0; i < c->ndeps; i++) {
        update_cell(c->deps[i]);  // recurse into deps
    }
    c->done = 1;
    int new_val = cell_compute(c);
    if (new_val != c->val) {
        c->val = new_val;
        record_changed(c);
    }
    for (int i = 0; i < c->nfollowers; i++) {
        update_cell(c->followers[i]);  // recurse into followers
    }
}
```

The problem: when update_cell(B) is called, it recurses into B's deps (A done, C not done -> update_cell(C)). update_cell(C) recurses into C's deps (I done), sets C->done, computes C, then recurses into C's followers (B). update_cell(B) is called again. B->done is still 0 (not set yet, because we're still in the deps loop of the outer update_cell(B)). So it recomputes B.

To fix: I could set a "visiting" or "in progress" flag. But the cleanest fix is to not recurse into followers within update_cell, and instead have a separate propagation.

Let me restructure into two phases:
1. **Topological update**: Recompute all affected cells in topological order.
2. **Callback firing**: Fire callbacks for changed cells.

For phase 1, let me just recompute in topological order. Let me compute the topo order and iterate.

Actually, let me reconsider. The cleanest correct approach is topo sort + iterate. Let me just do that and not worry about efficiency.

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->type != INPUT) return;  // only inputs can be set
    if (c->val == new_value) return;
    c->val = new_value;
    
    // Ensure topo order is computed
    if (!r->topo_valid) compute_topo_order(r);
    
    // Reset done flags
    for each cell: cell->done = 0;
    
    // Iterate in topo order, recompute affected cells
    for (int i = 0; i < r->ncells; i++) {
        struct cell *cell = r->topo_order[i];
        if (cell->type == INPUT) continue;  // inputs set directly
        int new_val = cell_compute(cell);
        if (new_val != cell->val) {
            cell->val = new_val;
            record_changed(cell);
        }
    }
    
    // Fire callbacks for changed cells (in topo order)
    for each changed cell (in topo order):
        for each callback in registration order:
            callback(data, cell->val);
}
```

Wait, but recomputing ALL cells in topo order on every set is O(V+E) per set. For correctness it's fine. But it recomputes even unaffected cells. That's wasteful but correct. Actually, it recomputes unaffected cells, which gives the same value (deterministic), so no change recorded. Fine.

But actually, I realize this recomputes ALL compute cells, even those not affected. That's O(V) compute operations per set. For a basic exercise, fine.

But hold on, there's a subtle issue: I recompute cells whose dependencies didn't change. That's fine for correctness. But it's wasteful. Let me optimize by only recomputing cells whose value might have changed. But to determine that, I'd track changes. Let me keep it simple: recompute all in topo order. Actually, let me optimize slightly: only recompute a cell if any of its dependencies changed OR it's the first recompute. Hmm, let me just recompute all. It's simplest and correct.

Actually, wait. Let me reconsider. Recomputing all cells is fine but let me reconsider the "record changed" and callback firing.

Actually, I realize there might be an issue with recomputing all cells: what if the topo order isn't a valid topological order due to a cycle? But the problem implies a DAG (reactive systems are DAGs). If there's a cycle, it's undefined behavior. Let me assume DAG.

Let me reconsider whether to recompute all or only affected. For the callback semantics, recomputing all and checking change is correct. Let me go with it but optimize to only touch affected cells for efficiency. Actually, let me just do the affected-cell propagation properly.

Hmm, let me reconsider the recursive approach but fix the double-computation bug.

The bug was: B is recomputed twice because it's

Time is up. Stop thinking and write the final answer now.