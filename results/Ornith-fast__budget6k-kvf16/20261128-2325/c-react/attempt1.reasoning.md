Let me analyze this task. I need to implement a basic reactive system in C.

The system has:
- `reactor` - a container for cells
- `input` cells - have settable values
- `compute` cells - values computed in terms of other cells
- Callbacks for change notification

Let me look at the header file to understand the API:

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

This is the classic Exercism "react" exercise. Let me implement it.

Let me think about the data structures:

```c
struct reactor {
    struct cell **cells;
    size_t num_cells;
    size_t cells_capacity;
};

struct cell {
    struct reactor *reactor;
    int type;  // INPUT or COMPUTE
    int value;
    
    // For input cells
    // For compute cells
    struct cell *inputs[2];  // up to 2 input cells
    compute1 compute1_fn;
    compute2 compute2_fn;
    int num_inputs;
    
    // Callbacks
    struct callback *callbacks;
    size_t num_callbacks;
    size_t callbacks_capacity;
    
    // For change tracking
    int has_changed;  // whether value changed in current propagation
    int dirty;  // whether this cell needs recomputation
};

struct callback {
    void *user_data;
    callback cb;
    callback_id id;
};
```

Let me think about the propagation algorithm.

When `set_cell_value` is called on an input cell:
1. Set the new value
2. Mark input cell as changed
3. Propagate changes to compute cells

The propagation needs to:
1. Recompute compute cells whose inputs changed
2. Continue until no more changes (stable state)
3. For each compute cell, compare new value with previous value, if changed, call callbacks

Let me think about a robust algorithm. A common approach:

For each propagation:
1. Record the "before" values of all compute cells (or track which cells changed)
2. Recompute all affected compute cells in topological order (or iterate until stable)
3. Compare final values with before values, fire callbacks for changed cells

Let me use an approach where I iterate over all cells repeatedly until no changes occur.

Actually, let me think about this more carefully. The classic approach:

```
set_cell_value(cell, new_value):
    if cell is not input: error
    if cell.value == new_value: return  # no change
    
    # Save old values for change detection
    # Propagate
    cell.value = new_value
    cell.changed = true
    
    changed = true
    while changed:
        changed = false
        for each compute cell c in reactor:
            new_val = c.compute(c.inputs)
            if new_val != c.value:
                c.value = new_val
                changed = true
                c.changed = true
    
    # Fire callbacks for changed compute cells
    for each compute cell c in reactor:
        if c.changed:
            for each callback in c.callbacks:
                callback(c.user_data, c.value)
            c.changed = false
```

Wait, but there's a subtlety. The callbacks should be called when the cell's value in a new stable state has changed from the previous stable state. So we compare the final value with the value before the propagation started.

Let me refine. I'll track the "old value" of each compute cell before propagation, and after propagation, compare.

Actually, let me use a cleaner approach. Let me track a `dirty` flag and use topological propagation.

Hmm, but computing topological order dynamically is complex. Let me use the iterative approach which is simpler and handles cycles (well, cycles would loop forever, but reactive systems shouldn't have cycles).

Let me refine the iterative approach:

```c
void set_cell_value(struct cell *cell, int new_value) {
    // Only input cells can be set
    if (cell->type != INPUT) return; // or handle error
    
    if (cell->value == new_value) {
        return; // no change, nothing to do
    }
    
    cell->value = new_value;
    
    // Propagate to compute cells
    int changed = 1;
    while (changed) {
        changed = 0;
        for (int i = 0; i < reactor->num_cells; i++) {
            struct cell *c = reactor->cells[i];
            if (c->type == COMPUTE) {
                int new_val;
                if (c->num_inputs == 1) {
                    new_val = c->compute1_fn(c->inputs[0]->value);
                } else {
                    new_val = c->compute2_fn(c->inputs[0]->value, c->inputs[1]->value);
                }
                if (new_val != c->value) {
                    c->value = new_val;
                    changed = 1;
                }
            }
        }
    }
    
    // Fire callbacks
    for (int i = 0; i < reactor->num_cells; i++) {
        struct cell *c = reactor->cells[i];
        if (c->type == COMPUTE) {
            // Need to know if it changed...
        }
    }
}
```

The problem with the iterative approach for callback firing is that I need to know which cells actually changed from the previous stable state. Let me track that.

I'll add a `changed` flag to each cell. When a compute cell's value changes during propagation, set `changed = 1`. After propagation completes, fire callbacks for cells with `changed = 1`, then reset the flag.

But wait, I need to capture the state before propagation. Let me think.

Actually, the `changed` flag approach works:
- Before propagation, all cells have `changed = 0`.
- During propagation, if a compute cell's value changes, set `changed = 1`.
- The input cell's change is recorded separately (we know it changed since we're in set_cell_value).
- After propagation, fire callbacks for compute cells with `changed = 1`.

But there's a subtle issue: what if a cell's value changes during propagation but then changes back to the original by the end? In that case, `changed` would be set to 1 during propagation but the final value equals the initial value. Hmm.

Actually, the spec says "Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state." So we should only fire callbacks if the final value differs from the initial value.

So I need to track the initial value. Let me save the initial value before propagation and compare at the end.

Let me restructure:

```c
void set_cell_value(struct cell *cell, int new_value) {
    if (cell->type != INPUT) return;
    if (cell->value == new_value) return;
    
    // Save old values of compute cells
    // Actually, let me track changes differently
    
    cell->value = new_value;
    
    // Propagate
    int changed = 1;
    while (changed) {
        changed = 0;
        for (each compute cell c) {
            int new_val = compute(c);
            if (new_val != c->value) {
                c->value = new_val;
                c->changed = 1;
                changed = 1;
            }
        }
    }
    
    // Fire callbacks for compute cells that changed
    for (each compute cell c) {
        if (c->changed) {
            for (each callback) {
                callback(user_data, c->value);
            }
            c->changed = 0;
        }
    }
}
```

Hmm, but the `changed` flag set to 1 during propagation might be set even if the value ends up the same. Let me think of an example.

Suppose compute cell C = A + B. Initially A=1, B=1, so C=2. Now set A=3. Propagation: C = 3+1 = 4, changed. C->changed = 1. Final C=4, initial C=2. 4 != 2, so fire callback. Correct.

Now a trickier case. Suppose C = A + B, D = C - A. Initially A=1, B=1, C=2, D=1. Set A=3. 
- Propagation 1: C = 3+1 = 4 (changed, C->changed=1). D = 4-3 = 1 (no change from 1, D->changed stays 0).
- Propagation 2: C = 4 (no change). Done.
- Final: C=4 (was 2, changed), D=1 (was 1, no change).
- Fire callback for C only. Correct.

Now the case where value changes and changes back. Suppose C = A * B. Hmm, hard to construct with addition. Let me think of C = A - B, D = C + B = A. Set A... no.

Actually let me think. C = A + B, where we want C to end up the same but change during propagation. 

Consider a diamond: A -> B, A -> C, B -> D, C -> D. D = B + C. B = A + 1, C = A + 2, D = B + C = 2A + 3.

Set A from 0 to 5. Initial: A=0, B=1, C=2, D=3.
- Propagation: B = 5+1 = 6 (changed), C = 5+2 = 7 (changed), D = B+C. But B and C order matters.
  - If we process B first: B=6 (changed), then C=7 (changed), then D = 6+7 = 13 (changed from 3).
  - Actually D changes to 13. Final D = 2*5+3 = 13. Correct.
  - D->changed = 1. Correct.

To construct a case where D changes and changes back, I'd need a compute function that's non-monotonic. Like D = B * C where... hmm. Actually, the issue would be: D changes to some intermediate value, then changes back to original. But if D's inputs end up the same as before, D's value would be the same as before. So D can only "change back" if its inputs change back, but inputs don't change back in a monotonic propagation... 

Actually, the inputs to D are B and C. If B and C change and then change back, then D would change and change back. But do B and C change back? Only if their inputs change back, which requires A to change back. But we set A once. So no.

Hmm, but actually the concern is: during propagation, could a cell's value be set to X, then later set to Y, where Y == initial value but X != initial value? 

For that, the cell's inputs must produce X first, then produce the initial value. This means the inputs changed to produce X, then changed back to produce the initial value. This requires a cycle or non-monotonic behavior.

In a DAG (no cycles), propagation in topological order processes each node once, so values are set exactly once per node. In that case, the `changed` flag correctly reflects whether the final value differs from initial.

But with the iterative approach (not topological), a node might be processed multiple times. Could its value oscillate? In a DAG with the iterative approach, values only move "forward" toward their final values. Let me think...

Actually, in the iterative approach, we keep iterating until no changes. Each iteration, cells get closer to their final values. A cell's value changes only when its inputs changed. Since it's a DAG, eventually it settles. But could a cell's value go: initial -> X -> initial? 

For that, the cell's inputs would need to produce X, then produce initial. But inputs are processed in the same loop. Let's say cell D depends on B and C. In one iteration, B and C get new values, D gets a value based on those. In the next iteration, if B and C don't change, D doesn't change. So D is computed at most... hmm, D is recomputed each iteration but only changes if B or C changed. 

Let me think about whether D can oscillate. D = f(B, C). In iteration 1, B and C have their final values (if they're leaves or their dependencies settled). Then D = f(final B, final C) = final D. It won't change again. So no oscillation for D.

But what if B and C don't settle in iteration 1? E.g., B depends on A (input), C depends on B. Then:
- Iteration 1: A is set. B = f(A) = new B. C = g(B_old) = old C (because C processed before B, or B processed before C...). 

Order matters. If we process in cell creation order, and C is created before B, then in iteration 1, C is computed with old B, then B is computed with new A. In iteration 2, C is computed with new B.

So C: old -> old (iter 1) -> new (iter 2). C changes once. Fine.

Could a cell change to X, then back to old? Let's see. C depends on B. B depends on A. 
- Iteration 1: B = new_B (based on new A). C = g(B). If C processed after B: C = g(new_B) = new_C. If C processed before B: C = g(old_B) = old_C (no change).
- Iteration 2: B = new_B (no change). C = g(new_B) = new_C (if it was old_C in iter 1).

So C either changes once (to new_C) or stays old_C then changes to new_C. Never oscillates.

I think for DAGs, the `changed` flag approach works correctly. But to be safe, let me use the "compare final value with saved initial value" approach, which is definitely correct.

Let me use a different, cleaner approach. I'll save the old value of each compute cell before propagation, and after propagation, compare.

Actually, the `changed` flag set during propagation is equivalent to "did the value change at least once during propagation." For a DAG, this equals "did the final value differ from initial" because values move monotonically toward final. Wait, is that true?

Consider: C's value goes from 2 to 5 to 2? For that, C's inputs would need to go from (a1,b1)->2 to (a2,b2)->5 to (a3,b3)->2. But inputs only change once each in a DAG propagation (each input settles to its final value and stays). So C is computed with final inputs, giving final value. It can't go 2 -> 5 -> 2.

Hmm, wait. Let me reconsider. In the iterative approach, in each full iteration, ALL cells are recomputed. So:
- Iteration 1: recompute all cells. Some change.
- Iteration 2: recompute all cells. Some change based on iteration 1 values.
- ...

A cell C recomputed in iteration k+1 uses the values of its inputs from iteration k. If inputs settled in iteration k (didn't change in iteration k), then C = f(settled inputs) = final C in iteration k+1, and stays in iteration k+2. So C changes at most... it could change in iteration 1 (from initial to something), iteration 2 (to something else), etc., until it settles. Each change is a move toward final. Can it overshoot and come back?

For C to change from V1 to V2 to V3 where V3 = initial: f(inputs_k) = V2, f(inputs_{k+1}) = V3 = initial. This means inputs changed from producing V1... wait I'm confusing myself.

Let me just be safe and track the initial value. Save old values, compare at end. This is robust and simple.

Let me redesign:

```c
struct cell {
    struct reactor *reactor;
    int type;  // 0 = input, 1 = compute
    int value;
    
    struct cell *inputs[2];
    int num_inputs;
    compute1 compute1_fn;
    compute2 compute2_fn;
    
    // callbacks
    struct callback *callbacks;
    size_t num_callbacks;
    size_t callbacks_capacity;
    
    // tracking
    int changed;  // set during propagation if value changed
};
```

Hmm, let me reconsider using the `changed` flag but be careful. Actually, let me just save old values. Let me add a way to iterate all cells.

Actually, you know what, let me reconsider. The `changed` flag approach: set it to 1 whenever a compute cell's value changes during propagation. After propagation, for cells with `changed == 1`, fire callbacks and reset. 

I argued this is correct for DAGs. But let me double check the "change and change back" scenario more rigorously.

Claim: In the iterative propagation on a DAG, a cell's value, as a function of iteration, converges monotonically in the sense that once it reaches its fixed point, it stays. And the sequence of values it takes... could it revisit the initial value?

Let me think of it as: the propagation computes a sequence of global states S_0, S_1, S_2, ... where S_0 is the state right after setting the input, and S_{k+1} is obtained by recomputing all compute cells from S_k. The fixed point S_* is the stable state.

For a cell C, its value in S_0 is v_0, in S_1 is v_1, etc. We have v_0 = initial value (for compute cells; the input cell has new value in S_0). Wait, S_0 is after setting input, so input cell has new value, compute cells have old values.

The question: can v_j = v_0 for some j > 0 but v_i != v_0 for some i < j? I.e., value changes away from initial and comes back.

Hmm, consider C = B - A (compute). A is input, B is input. Initially A=0, B=0, C=0. Set A=5. S_0: A=5, B=0, C=0. 
- Iteration 1: C = B - A = 0 - 5 = -5. So C: 0 -> -5. changed.
- Iteration 2: C = -5 (no change). Done.
- Final C = -5, initial = 0. Changed. Fire callback. Correct.

Now C = A - B, D = C + B = A. Wait D = C + B. Let's see. A, B inputs. C = A - B. D = C + B.
Initially A=0, B=0: C=0, D=0. Set A=5. S_0: A=5, B=0, C=0, D=0.
- Iteration 1: C = A - B = 5. D = C + B = 5 + 0 = 5. 
  - C: 0 -> 5 (changed). D: 0 -> 5 (changed).
- Iteration 2: C = 5 (no change). D = 5 (no change). Done.
- Final: C=5, D=5. Both changed. Correct.

Now the tricky one. Let me construct where D changes and comes back. D = C + B where C = A - B. So D = A. If I set A, D = A always. So D changes from 0 to 5. Not back to 0.

What if D = C - A where C = A + B? D = B. Set A. D = B unchanged. So D never changes. Good, D->changed stays 0.

Hmm, let me think of D = f(...) that oscillates. Since each cell is a deterministic function of its inputs, and inputs converge monotonically (in a DAG, each input's value is computed and then frozen once its dependencies settle), each cell's value is eventually frozen. The question is whether during the transient it could return to initial.

Let me think about D = C - C... no, that's degenerate.

OK here's a cleaner argument. In a DAG, process in topological order. Each cell is computed exactly once in topological order (if we do it right). With the iterative approach, a cell might be computed multiple times, but its value only changes when one of its inputs changed in the previous iteration. 

Consider the "settling time" of each cell: the iteration at which its value reaches the fixed point and never changes again. Leaves (depending only on inputs) settle at iteration 1. A cell settles at most 1 iteration after its latest-settling input. So settling times are finite and bounded by DAG depth.

Now, can a cell's value equal initial at iteration j > 0 but differ at some earlier iteration? Suppose cell C settles at iteration t. For iterations < t, C changes each iteration (by definition of settling time being the first time it stops changing... wait, settling time is when it FIRST reaches fixed point). Hmm, let me define settling time as the smallest t such that value at t == value at t+1 == ... == fixed point.

Actually, let me reconsider. Let me define: C "changes at iteration k" if value(iteration k) != value(iteration k-1). C is "stable from iteration t onward" if value(t) == value(t+1) == ... 

For C to revisit initial: value(j) = v_0 for some j, but value(i) != v_0 for i < j (i >= 1).

Hmm, I really can't easily construct this for a DAG with reasonable functions, but let me just be safe.

Actually, let me reconsider. I'll just use the approach of saving old values. It's clean and definitely correct.

Wait, actually there might be an even simpler robust approach. Let me reconsider the whole design.

Let me reconsider: I think the cleanest correct approach is:

1. Before propagation, note the current value of every compute cell (they're the "previous stable state" values).
2. Set the input value.
3. Propagate: iterate recomputing compute cells until stable.
4. After propagation, for each compute cell, if its value differs from the noted previous value, fire its callbacks.

This is definitely correct. Let me implement it. I'll store previous values... actually I don't need to store them all; I can just compare. But I need the previous values during propagation. Let me store them.

Hmm, but actually the `changed` flag approach is what most solutions use and it IS correct. Let me think once more...

Actually, I realize the concern about "change and change back" is real in theory but let me think about whether the iterative approach can even cause it.

Key insight: In the iterative approach, when we recompute a cell, we use the CURRENT values of its inputs (from the most recent computation in this or a previous iteration). 

Let me reconsider with the ordering within a single iteration. In one iteration, we go through cells in order. When we compute cell C, we use the latest values of its inputs, which might have been updated earlier in THIS iteration or from the PREVIOUS iteration.

So within iteration k, cell C uses inputs' values as of iteration k (possibly mid-iteration). 

Now, the value of C at the end of iteration k. Let's call it C_k. 

Claim: C_k converges to C_* (fixed point), and once C_k = C_{k+1}, then C_{k+1} = C_{k+2}, etc. (once stable, stays stable). This is because if all inputs are stable, C is stable.

Now, can C_k = C_0 (initial) for some k > 0 with C_j != C_0 for some 1 <= j < k?

Consider the inputs of C. Their values also converge. Let's think about when inputs stabilize. Let t be the iteration after which all inputs of C are stable (= their fixed points). For k >= t, C_k = f(stable inputs) = C_*. So for k >= t, C_k = C_*.

For k < t, C_k could be various values. Could C_k = C_0 for some k < t? 

C_0 is the initial value = f(initial inputs) = f(I_0) where I_0 are initial input values.
C_k = f(inputs at iteration k). For C_k = C_0, we'd need f(inputs_k) = f(I_0). If f is injective in the relevant sense, this requires inputs_k = I_0 (the initial input values). But inputs are changing toward their fixed points. Could they return to initial values?

The inputs of C are compute cells (or input cells). Their values: input cells are set once and don't change. Compute cell inputs converge to fixed points. Could a compute cell input return to its initial value? By the same argument recursively.

For a compute cell input E (child of C's parent), E converges to E_*. E_0 = initial. Could E_k = E_0 for k > 0? E depends on ITS inputs. E_0 = f_E(I_E0). E_k = f_E(inputs at k). For E_k = E_0, need inputs at k to give same as initial.

This is getting recursive. In general, for monotonic functions and a DAG, I believe values converge monotonically and don't oscillate. But for non-monotonic functions, oscillation is possible in principle... but wait, in a DAG with this propagation, there's no real oscillation because each cell's value is determined by current inputs and inputs only move toward fixed points.

Hmm, let me just try to construct an oscillation:

C = A + B. A = input. B =

Time is up. Stop thinking and write the final answer now.