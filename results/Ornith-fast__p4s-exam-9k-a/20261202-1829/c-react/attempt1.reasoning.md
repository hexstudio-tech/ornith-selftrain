Let me analyze this task. I need to implement a basic reactive system in C.

Let me understand the requirements:

1. **Reactor**: A container that holds cells.
2. **Input cells**: Cells with settable values.
3. **Compute cells**: Cells with values computed in terms of other cells.
4. **Value propagation**: When an input value changes, values propagate to reach a new stable state.
5. **Callbacks**: Compute cells can register change notification callbacks. Callbacks are called when the cell's value changes in a new stable state from the previous stable state.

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

Let me design the data structures:

```c
struct reactor {
    // list of all cells
    // ...
};

struct cell {
    int value;
    int type; // input or compute
    struct reactor *reactor;
    
    // For input cells: nothing special
    // For compute cells:
    struct cell *inputs[2]; // up to 2 inputs
    compute1 compute1_fn;
    compute2 compute2_fn;
    int num_inputs;
    
    // Callbacks
    callback_id next_callback_id;
    // list of callbacks
    
    // Dependencies: which cells depend on this cell (for propagation)
    // reverse dependencies
};
```

Let me think about the propagation mechanism. 

When an input cell's value is set:
1. Update the input cell's value.
2. Find all compute cells that depend on it (directly or transitively).
3. Recompute them in topological order.
4. For each compute cell, if its value changed, propagate to its dependents.
5. After reaching a stable state, call callbacks for cells whose value changed.

Let me think about a clean implementation.

I'll use linked lists for dynamic allocation. Let me create a simple dynamic array or linked list.

Let me design:

```c
#include "react.h"
#include <stdlib.h>
#include <string.h>

struct cell;

typedef struct callback {
    void *user_data;
    callback fn;
    callback_id id;
    struct callback *next;
} callback;

struct cell {
    int value;
    int type; // 0 = input, 1 = compute1, 2 = compute2
    
    struct cell *inputs[2];
    compute1 compute1_fn;
    compute2 compute2_fn;
    
    // reverse dependencies: cells that depend on this cell
    struct dep *deps; // list of dependents
    
    // callbacks
    callback *callbacks;
    callback_id next_callback_id;
    
    struct reactor *reactor;
    
    struct cell *next; // for reactor's cell list
};

struct dep {
    struct cell *dependent;
    struct dep *next;
};

struct reactor {
    struct cell *cells;
    callback_id next_callback_id;
};
```

Wait, I need to think about how to track dependencies. When a compute cell is created, it should add itself as a dependent of its input cells.

Let me think about the propagation algorithm more carefully.

When we set_cell_value on an input cell:
1. Set the new value.
2. Collect all compute cells that need to be recomputed.
3. Recompute in topological order (dependencies before dependents).
4. Determine which cells changed value.
5. Call callbacks for changed cells.

For topological ordering, I can do a BFS/DFS from the changed input cell, collecting all affected compute cells, then sort them so that a cell comes after all its inputs.

Actually, let me think about a simpler approach. I'll compute the set of affected cells using a worklist algorithm:

1. Add the input cell to a worklist.
2. While worklist is not empty:
   - Take a cell from the worklist.
   - For each dependent of this cell:
     - Recompute the dependent's value based on its inputs.
     - If the dependent's value changed, add it to the worklist (so its dependents get recomputed too).

Wait, but there's a subtlety. If a cell has multiple inputs that change, we need to recompute it only after all its inputs have been updated. Actually, recomputing a cell based on its current input values is idempotent - if we recompute it and its inputs are already up to date, we get the correct value. But if we recompute it before all its inputs are updated, we might get a stale value and then need to recompute again.

Let me think... Actually, the worklist approach with recomputation handles this correctly, but might recompute some cells multiple times. Let me think about correctness.

Actually, let me use a proper topological sort approach. But first, let me think about whether there could be cycles. In a valid reactive system, there shouldn't be cycles (like a spreadsheet). The problem says "reach a new stable system state", implying acyclic.

Let me use a topological sort based on the affected subgraph.

Approach:
1. When set_cell_value is called on an input cell, set its value.
2. Do a DFS/BFS to find all affected compute cells (transitively).
3. Topologically sort the affected cells.
4. Recompute each in order.
5. Track which cells changed.
6. Call callbacks.

Actually, let me simplify. I'll use a worklist with a "dirty" flag approach:

For each compute cell, I can check if it needs recomputation. Actually, let me just recompute based on current input values and use a worklist.

Let me think again. The key insight: recomputing a compute cell from its inputs gives a deterministic result based on the inputs' current values. If I process cells in topological order (inputs before outputs), each cell is recomputed exactly once with correct inputs.

To find the affected cells and order them:

I'll do a DFS from the modified input, collecting affected cells. Then I'll topologically sort.

Actually, a cleaner way: assign a "level" or use post-order DFS.

Let me think about the simplest correct approach:

```
set_cell_value(input, new_value):
    if input.value == new_value:
        return  # no change
    input.value = new_value
    # Collect affected cells
    affected = []
    visited = {}
    def visit(cell):
        for dep in cell.deps:
            if dep not in visited:
                visited[dep] = true
                visit(dep)
                affected.append(dep)
    for dep in input.deps:
        if dep not in visited:
            visited[dep] = true
            visit(dep)
            affected.append(dep)
    # Now affected is in topological order (post-order DFS)
    # Recompute each
    for cell in affected:
        old_value = cell.value
        cell.value = recompute(cell)
        if cell.value != old_value:
            cell.changed = true
        else:
            cell.changed = false
    # Call callbacks for changed cells
    for cell in affected:
        if cell.changed:
            for cb in cell.callbacks:
                cb.cb(cb.user_data, cell.value)
```

Wait, the post-order DFS gives us cells in reverse topological order (a cell appears after all its dependencies in the DFS tree). Let me verify.

In post-order DFS, we append a node after visiting all its descendants. So a node appears in `affected` after all nodes reachable from it. Since dependents are "downstream", a cell appears before its dependents. So `affected` is in topological order. 

But wait, there's a subtlety with shared dependencies. Consider:
- A (input)
- B = f(A)
- C = g(B)
- D = h(B)

If we change A:
- visit(A): deps are B
  - visit(B): deps are C, D
    - visit(C): deps empty, append C
    - visit(D): deps empty, append D
  - append B
- append A? No wait, A is the input, we start by iterating over A's deps.

Hmm, let me redo. We start the DFS from A's dependents, not A itself.

```
for dep in input.deps:  # B
    visit(B)
```

visit(B):
  for dep in B.deps:  # C, D
    visit(C): append C
    visit(D): append D
  append B

affected = [C, D, B]

But this is wrong! B should come before C and D. The post-order DFS appends B after C and D, but B is a dependency of C and D.

So post-order DFS from dependents gives reverse topological order. I need to reverse it, OR start the DFS from the input itself.

Let me start DFS from the input cell:

```
visit(A):
  for dep in A.deps:  # B
    visit(B):
      for dep in B.deps:  # C, D
        visit(C): append C
        visit(D): append D
      append B
  append A
```

affected = [C, D, B, A]

Reversed: [A, B, C, D] - this is topological order!

So I should start DFS from the input (including it), collect in post-order, then reverse.

Actually, let me just include the input in the DFS and reverse the result. Or, since I'm setting the input's value first, I can just skip recomputing the input.

Let me reconsider. Let me start DFS from input:

```
visited = {}
affected = []
def visit(cell):
    visited[cell] = true
    for dep in cell.deps:
        if dep not in visited:
            visit(dep)
    affected.append(cell)

visit(input)
# affected is post-order, reverse for topological
affected.reverse()
# Now recompute, skipping input (or input is first, but we already set its value)
for cell in affected:
    if cell is input: continue
    recompute and track change
```

This works. Let me verify with the example:
visit(A) -> affected = [C, D, B, A], reversed = [A, B, C, D]. Recompute B, C, D in order. Correct.

Now, recursion could be deep for large systems, but for this task it should be fine. Actually, let me use an iterative approach to avoid stack overflow, or just use recursion since it's simpler. Let me use recursion for clarity but be mindful. Actually, for robustness, let me think about whether recursion is okay. The test cases are probably small, so recursion is fine.

Hmm, but let me reconsider. Actually, I realize there might be an issue with using recursion and the visited set across the whole propagation. Let me make sure the visited set prevents infinite loops (which shouldn't happen in acyclic graphs anyway).

Now for tracking changes and calling callbacks:

The requirement: "Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state."

So I need to compare the value before propagation and after propagation. For each compute cell in the affected set, if its value changed, call its callbacks.

Note: only cells whose value actually changed should have callbacks called. And we call callbacks once per propagation (not once per recompute).

Let me track the "old value" before propagation for affected cells. Actually, since I'm doing a single topological pass, I can capture the old value when I first visit each cell (before recomputing). But the affected list is built during DFS, before recomputation. So I can store old values in a map.

Let me restructure:

```
set_cell_value(cell, new_value):
    # Only input cells can be set
    if cell.type != input: return  # or handle gracefully
    if cell.value == new_value: return
    old_values = {}  # cell -> old value
    visited = {}
    affected = []
    
    def visit(c):
        visited[c] = true
        for dep in c.deps:
            if dep not in visited:
                visit(dep)
        affected.append(c)
    
    visit(cell)
    affected.reverse()
    
    # Capture old values
    for c in affected:
        old_values[c] = c.value
    
    # Recompute
    changed = []
    for c in affected:
        if c.type == input: continue  # already set
        new_val = recompute(c)
        c.value = new_val
        if new_val != old_values[c]:
            changed.append(c)
    
    # Call callbacks
    for c in changed:
        for cb in c.callbacks:
            cb.cb(cb.user_data, c.value)
```

This looks correct.

Now let me think about `recompute`:

```
recompute(cell):
    if cell.type == compute1:
        return cell.compute1_fn(cell.inputs[0].value)
    elif cell.type == compute2:
        return cell.compute2_fn(cell.inputs[0].value, cell.inputs[1].value)
```

Now let me think about the data structures and memory management.

For callbacks, I'll use a linked list per cell. Each callback has an id. Callback ids should be unique per reactor? Or per cell? The API uses `callback_id` as int. Let me make them unique per reactor to avoid collisions, or just increment per cell. Actually, to be safe, let me make them unique globally within a reactor. But since remove_callback takes a cell and an id, and ids are per-cell conceptually... Let me just use a per-reactor counter to ensure uniqueness. Actually, let me think.

When we remove a callback, we search the cell's callback list for the matching id. So ids just need to be unique within a cell's list. But using a global counter is simpler and avoids any confusion. Let me use a per-reactor counter.

Actually, let me use a per-cell next_id counter, starting from some value. Hmm, but if ids are per-cell, and I remove, there's no reuse issue since I just increment. Let me use a per-reactor counter for global uniqueness. That's cleanest.

Wait, but there's a subtlety: what if a callback is removed and re-added? The id should be different. With a global counter, that's handled.

Let me use per-reactor counter.

Now, let me also consider: callbacks registered on input cells? The API says "compute cells should allow for registering change notification callbacks." But `add_callback` takes a `struct cell *` generically. Let me allow callbacks on any cell, but only compute cells will have their values change through propagation... actually input cells can change too via set_cell_value. But the problem says compute cells. Let me support callbacks on any cell for generality. Actually, let me just support it on any cell - it doesn't hurt.

Hmm wait, but should callbacks be called for input cells? The problem says "compute cells should allow for registering change notification callbacks." Let me support it on any cell to be safe, since the API is generic. If a test only uses it on compute cells, supporting it on input cells too won't break anything.

Actually, let me reconsider. Let me support callbacks on all cells. In set_cell_value, if the input cell itself has callbacks... hmm, but the input cell's value change is the trigger. Should its own callbacks be called? The problem focuses on compute cells. Let me only call callbacks for compute cells that changed. Actually, let me include any cell that changed, including input. But typically input cells won't have callbacks. Let me just handle it uniformly - if a cell in the affected set changed, call its callbacks. This includes the input cell potentially. But since the input cell is the one being set, and we skip recomputing it, we still check if it changed (it did, since we set it to a new value). Hmm, should we call the input cell's callbacks?

Let me think about what makes sense. The problem says callbacks are for when "the cell's value in a new stable state has changed from the previous stable state." For an input cell being set, its value definitely changed. But the problem emphasizes compute cells. To be safe, let me only call callbacks for cells that are compute cells, OR just call for all changed cells. 

Actually, I'll call callbacks for all changed cells (including input if it has callbacks). This is the most general interpretation. But let me reconsider whether this could cause test failures... If a test registers a callback on an input cell and expects it NOT to be called, that would fail. But that seems unlikely. The problem says compute cells should support callbacks, implying input cells might not need to. But supporting it shouldn't hurt unless a test specifically checks that input cell callbacks aren't called.

Let me be conservative and only call callbacks for compute cells. Actually, let me think about this more. The safest interpretation that matches "compute cells should allow for registering change notification callbacks" is to support callbacks on compute cells. But the API is generic. I'll support on all cells but this is an edge case.

Hmm, let me just support on all cells uniformly. It's cleaner and more general. If the value changed, call callbacks.

Wait, actually, let me reconsider the whole thing. Let me re-read:

"In addition, compute cells should allow for registering change notification callbacks. Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state."

So callbacks are registered on cells (the API is generic, taking struct cell *). The callback is called when the cell's value changed. I'll support it on all cells.

But actually, there's a subtle point about when callbacks are called relative to propagation. All callbacks should be called after propagation reaches a stable state, based on the final values. And each callback is called once per propagation event (if the value changed). Let me make sure I call each callback exactly once per propagation.

Also, what order should callbacks be called? Probably in registration order. And for multiple changed cells, probably in topological order (dependencies first). Let me use topological order for the changed cells, which my affected list already provides.

Now, let me also think: should callbacks be called during propagation or after? After, based on stable state. Yes.

Let me also consider re-entrancy: what if a callback calls set_cell_value on another cell? This could get complicated. Let me not worry about that for now, as it's an edge case. Actually, let me think... if a callback modifies an input cell, that would trigger another propagation. This could cause issues. But the problem probably doesn't test this. Let me keep it simple.

Hmm, actually, there might be a subtle issue. Let me not overthink and implement the straightforward version.

Let me now write the code.

```c
#include "react.h"
#include <stdlib.h>

enum cell_type { INPUT, COMPUTE1, COMPUTE2 };

typedef struct dep {
    struct cell *dependent;
    struct dep *next;
} dep_t;

typedef struct cb {
    void *user_data;
    callback fn;
    callback_id id;
    struct cb *next;
} cb_t;

struct cell {
    int value;
    int type;
    struct reactor *reactor;
    struct cell *inputs[2];
    compute1 compute1_fn;
    compute2 compute2_fn;
    dep_t *deps;  // reverse dependencies (cells depending on this)
    cb_t *callbacks;
    struct cell *next;  // for reactor list
};

struct reactor {
    struct cell *cells;
    callback_id next_cb_id;
};
```

Wait, I need to forward declare `struct cell` in the .c file since the header only forward declares it. Let me define it fully in the .c file.

Let me write helper functions:

```c
static void add_dep(struct cell *depender, struct cell *dependent) {
    // dependent depends on depender
    dep_t *d = malloc(sizeof(dep_t));
    d->dependent = dependent;
    d->next = depender->deps;
    depender->deps = d;
}

static void remove_all_deps(struct cell *cell) {
    dep_t *p = cell->deps;
    while (p) {
        dep_t *next = p->next;
        free(p);
        p = next;
    }
    cell->deps = NULL;
}
```

Now the create functions:

```c
struct reactor *create_reactor(void) {
    struct reactor *r = malloc(sizeof(struct reactor));
    r->cells = NULL;
    r->next_cb_id = 1;
    return r;
}

void destroy_reactor(struct reactor *r) {
    struct cell *c = r->cells;
    while (c) {
        struct cell *next = c->next;
        // free callbacks
        cb_t *cb = c->callbacks;
        while (cb) {
            cb_t *next_cb = cb->next;
            free(cb);
            cb = next_cb;
        }
        remove_all_deps(c);
        free(c);
        c = next;
    }
    free(r);
}
```

```c
struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = malloc(sizeof(struct cell));
    c->value = initial_value;
    c->type = INPUT;
    c->reactor = r;
    c->inputs[0] = NULL;
    c->inputs[1] = NULL;
    c->compute1_fn = NULL;
    c->compute2_fn = NULL;
    c->deps = NULL;
    c->callbacks = NULL;
    c->next = r->cells;
    r->cells = c;
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 fn) {
    struct cell *c = malloc(sizeof(struct cell));
    c->value = fn(in->value);
    c->type = COMPUTE1;
    c->reactor = r;
    c->inputs[0] = in;
    c->inputs[1] = NULL;
    c->compute1_fn = fn;
    c->compute2_fn = NULL;
    c->deps = NULL;
    c->callbacks = NULL;
    // add reverse dependency
    add_dep(in, c);
    c->next = r->cells;
    r->cells = c;
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2, compute2 fn) {
    struct cell *c = malloc(sizeof(struct cell));
    c->value = fn(in1->value, in2->value);
    c->type = COMPUTE2;
    c->reactor = r;
    c->inputs[0] = in1;
    c->inputs[1] = in2;
    c->compute1_fn = NULL;
    c->compute2_fn = fn;
    c->deps = NULL;
    c->callbacks = NULL;
    add_dep(in1, c);
    add_dep(in2, c);
    c->next = r->cells;
    r->cells = c;
    return c;
}
```

Wait, there's a subtle issue with create_compute2_cell: if in1 and in2 are the same cell, we'd add two reverse dependencies. Let me handle that - only add if different. Actually, let me check: `add_dep(in1, c)` and `add_dep(in2, c)`. If in1 == in2, we add two deps pointing to c. During propagation, this would process c twice but the visited set prevents re-processing. It's not harmful but wasteful. Let me add a check to avoid duplicate deps.

Actually, for correctness it's fine because of the visited set. But let me dedupe to be clean. Hmm, let me just add a check.

Let me refine add_dep to avoid duplicates:

```c
static void add_dep(struct cell *depender, struct cell *dependent) {
    for (dep_t *d = depender->deps; d; d = d->next) {
        if (d->dependent == dependent) return;
    }
    dep_t *nd = malloc(sizeof(dep_t));
    nd->dependent = dependent;
    nd->next = depender->deps;
    depender->deps = nd;
}
```

Now get and set:

```c
int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (c->value == new_value) return;  // no-op
    // only input cells should be set, but let's allow any
    c->value = new_value;
    
    // Collect affected cells via DFS
    // Use a dynamic array
    ...
}
```

For the DFS, I need a visited set and an affected list. Let me use a simple approach with a dynamically allocated array and a visited flag on each cell. But setting visited flags requires clearing them after. Let me use a different approach.

Option 1: Use a hash set - overkill.
Option 2: Use an array of affected cells and check membership - O(n^2).
Option 3: Add a visited pointer to the cell, and a "generation" counter on the reactor to avoid clearing.

Let me use option 3 with a generation counter. But that requires adding fields to the cell. Let me add a `void *visited` pointer and a `long visited_gen` or use the reactor's generation.

Actually, simpler: let me add a `struct reactor *prop_reactor` and `long visited_gen` to cell, and a `current_gen` to reactor. During propagation, increment current_gen, and mark cells with current_gen.

Hmm, let me just add fields to the cell struct:

```c
struct cell {
    ...
    long visited_gen;
    struct reactor *prop_reactor;
};
```

Wait, but that complicates. Let me use a simpler approach: allocate an array for affected cells and use a visited flag stored separately.

Actually, let me reconsider. Since recursion depth could be an issue, and I need a visited set, let me use the generation approach. It's clean.

Let me add to cell:
```c
long visited_gen;  // last generation this cell was visited in
```

And to reactor:
```c
long generation;
```

In set_cell_value:
```c
r->generation++;
```

In DFS:
```c
void visit(struct cell *cell) {
    if (cell->visited_gen == r->generation) return;
    cell->visited_gen = r->generation;
    for (dep_t *d = cell->deps; d; d = d->next) {
        visit(d->dependent);
    }
    affected[affected_count++] = cell;
}
```

But I need a dynamic array for affected. Let me use a growing array or a linked list. Since I need to reverse, let me use a linked list and then reverse, or just collect and iterate in reverse.

Actually, let me collect into a dynamically growing array. Or, since post-order gives reverse topological, I can just iterate the linked list in reverse when recomputing. Let me use a linked list for affected and iterate it in reverse.

Hmm, reversing a linked list is a bit annoying. Let me just use an array with dynamic growth.

Actually, let me reconsider using recursion at all. For deep graphs, recursion could overflow the stack. But for this task, it's probably fine. Let me use recursion with an array.

Let me use a fixed reasonably-sized approach... no, let me do dynamic.

Let me write a helper that does the whole propagation:

```c
static void propagate(struct cell *start) {
    struct reactor *r = start->reactor;
    r->generation++;
    
    // Determine max possible affected = total cells. Let me count or use dynamic array.
    // I'll use a dynamic array.
    struct cell **affected = NULL;
    int count = 0, cap = 0;
    
    // DFS
    // Use explicit stack to avoid recursion? Let me use recursion for simplicity.
    // But recursion needs access to affected array. Let me use a static/global or pass around.
    ...
}
```

Passing around the array via recursion is awkward. Let me use a struct to hold state, or use the generation approach with a linked list for affected.

Let me use a linked list for affected (prepend during post-order), then I can iterate in reverse by... hmm.

Actually, let me just collect affected in a linked list during post-order (prepend), giving me the list in reverse-topological order. Then to recompute in topological order, I iterate the list in reverse. To iterate a singly linked list in reverse, I can reverse it first, or use recursion to print in reverse, or build a second list.

Let me just reverse the linked list after collection. Reversing a linked list is straightforward.

Plan:
1. DFS post-order, prepend to `affected` list. Now affected is in reverse-topological order (dependents before dependencies... wait let me check).

Post-order DFS: a node is appended after all its descendants. In our dep graph, edges go from depender to dependent (downstream). So descendants of a node are its dependents (transitively). So a node is appended before its dependents. So the list (in append order) has dependencies before dependents = topological order. But I'm prepending, so the list head is the last appended = the deepest dependent. So iterating the list from head gives dependents first = reverse topological.

If I want topological order (dependencies first), I should either not prepend (append, but linked list append is O(n)) or reverse the list after.

Let me not prepend, but instead collect in an array. Let me use recursion with a global-ish state.

OK here's my decision: I'll use recursion and a dynamically growing array stored in a small context struct. Let me pass a context struct to the recursive function.

```c
typedef struct {
    struct reactor *r;
    struct cell **items;
    int count;
    int cap;
} prop_ctx;

static void prop_visit(struct cell *cell, prop_ctx *ctx) {
    if (cell->visited_gen == ctx->r->generation) return;
    cell->visited_gen = ctx->r->generation;
    for (dep_t *d = cell->deps; d; d = d->next) {
        prop_visit(d->dependent, ctx);
    }
    if (ctx->count == ctx->cap) {
        ctx->cap = ctx->cap ? ctx->cap * 2 : 16;
        ctx->items = realloc(ctx->items, ctx->cap * sizeof(struct cell *));
    }
    ctx->items[ctx->count++] = cell;
}
```

Then in propagate:
```c
static void propagate(struct cell *start) {
    struct reactor *r = start->reactor;
    r->generation++;
    prop_ctx ctx = { r, NULL, 0, 0 };
    prop_visit(start, &ctx);
    // ctx.items is in topological order (dependencies first)
    // Recompute, skipping input
    for (int i = 0; i < ctx.count; i++) {
        struct cell *c = ctx.items[i];
        if (c->type == INPUT) continue;  // already set
        int old = c->value;  // wait, but value might have been updated by earlier recompute? No, topological order ensures inputs updated first.
        int newval;
        if (c->type == COMPUTE1) newval = c->compute1_fn(c->inputs[0]->value);
        else newval = c->compute2_fn(c->inputs[0]->value, c->inputs[1]->value);
        c->value = newval;
        if (newval != old) {
            // call callbacks
            for (cb_t *cb = c->callbacks; cb; cb = cb->next) {
                cb->fn(cb->user_data, c->value);
            }
        }
    }
    free(ctx.items);
}
```

Wait, there's an issue: I capture `old = c->value` at the time I process c. But since we process in topological order, all of c's inputs have already been recomputed (they appear earlier in the list). So c's inputs have their final values. And c's old value is its value from before this propagation (since it hasn't been recomputed yet). So `old` is correct. 

But wait, is it guaranteed that all of c's inputs appear before c in the topological order? Yes, because in post-order DFS, a node is visited (appended) after all its descendants, and its inputs are descendants (since input -> compute cell dep edge). So inputs are appended before c. Good.

Hold on, let me double check the dep direction. When compute cell C depends on input I, I called `add_dep(I, C)`, meaning I has a dep entry pointing to C. So when I traverse from I, I reach C. So the DFS starts at the modified input, follows deps to reach compute cells. The modified input is the root. Its direct dependents are compute cells reading it. Those compute cells' dependents are further compute cells. So the DFS tree root = modified input, leaves = deepest compute cells. Post-order: leaves first, root last. So the list has deepest compute cells first... 

wait no. Let me redo. Post-order appends a node after visiting its children (dependents). So a node is appended before its dependents. The root (modified input) is appended last. So the list order is: [deepest dependents ..., ..., direct dependents, root]. Reversed: [root, direct dependents, ..., deepest]. 

But I want topological order where dependencies come before dependents. The modified input is the dependency, so it should be first. Then its direct dependents, then deeper ones. So topological order = reversed post-order = [root, direct dependents, ..., deepest]. 

But in my code above, I append in post-order (ctx.items[count++] after visiting children). So ctx.items = [deepest, ..., direct, root]. That's reverse topological! I need to iterate in reverse, OR not reverse.

Hmm wait, let me recompute. Let me re-examine with the example:
- A (input), B = f(A), C = g(B), D = h(B)
- deps: A -> [B], B -> [C, D]

DFS from A:
- visit(A): mark A. deps of A: [B].
  - visit(B): mark B. deps of B: [C, D].
    - visit(C): mark C. deps of C: []. append C. items=[C]
    - visit(D): mark D. deps of D: []. append D. items=[C, D]
  - append B. items=[C, D, B]
- append A. items=[C, D, B, A]

So items = [C, D, B, A]. Topological order (dependencies first) = [A, B, C, D] or [A, B, D, C]. So I need to reverse items: [A, B, D, C]. Then recompute B, D, C (skip A). 

So I should iterate in reverse. Let me fix:

```c
for (int i = ctx.count - 1; i >= 0; i--) {
    struct cell *c = ctx.items[i];
    ...
}
```

Yes. Let me reverse the loop.

Alternatively, I realize I could just append in pre-order... no. Let me just iterate in reverse. That's clean.

Actually wait, let me reconsider. It might be cleaner to collect in topological order directly. Let me think about pre-order DFS. Pre-order appends a node before its children. So pre-order = [A, B, C, D] roughly. But pre-order doesn't guarantee topological order in general graphs (only in DFS trees where we process all deps first). Actually for our DAG with the dep structure, pre-order DFS from root gives: visit A (append A), then visit B (append B), then visit C (append C), then D (append D) = [A, B, C, D]. That's topological! 

But is pre-order always topological? In a DAG, DFS pre-order visits a node before all nodes reachable from it. So a node always comes before its dependents. That means dependencies come before dependents = topological order. Yes! Pre-order DFS gives a valid topological order for the reachable subgraph.

Wait, but there's a subtlety. Pre-order DFS: we visit node, then recurse into children. The order of appending: append node first (pre-order), then recurse. Let me verify:

visit(A): append A. items=[A]. Then deps [B]:
  visit(B): append B. items=[A, B]. Then deps [C, D]:
    visit(C): append C. items=[A, B, C]. deps [].
    visit(D): append D. items=[A, B, C, D]. deps [].

items = [A, B, C, D]. Topological! 

But wait, is this always topological? Consider a case where after visiting C, there's a dependency issue. Consider:
- A (input), B = f(A), C = g(A, B)? 

Hmm, let me think of: A -> B, A -> C, B -> C (C depends on both A and B).
deps: A -> [B, C], B -> [C].

Pre-order DFS from A:
visit(A): append A. deps [B, C]:
  visit(B): append B. deps [C]:
    visit(C): append C. deps [].
  (back to A's deps) visit(C): already visited, skip.
items = [A, B, C]. Topological! 

Another: A -> [C, B], B -> [C] (C depends on A and B, but A's deps list C before B).
deps: A -> [C, B] (in this order), B -> [C].
Pre-order DFS from A:
visit(A): append A. deps [C, B]:
  visit(C): append C. deps []. 
  visit(B): append B. deps [C]:
    visit(C): visited, skip.
items = [A, C, B]. But C depends on B, so B should come before C! This is NOT topological!

So pre-order DFS does NOT always give topological order. The issue is that we might visit C (via A's dep) before B, even though C depends on B.

So post-order + reverse is the correct approach. Let me use post-order and reverse.

Let me verify post-order + reverse for this case:
Post-order DFS from A:
visit(A): deps [C, B]:
  visit(C): append C.
  visit(B): deps [C]: visited. append B.
  append A.
items = [C, B, A]. Reverse: [A, B, C]. Topological! Correct.

So post-order + reverse is the way. Let me iterate the collected list in reverse.

OK so my propagate function should iterate ctx.items in reverse (from count-1 down to 0).

Let me also double check: in post-order, is it guaranteed that all dependencies of a node appear after it in the list (so before it in reverse)? Post-order: node appended after all its descendants. Its dependencies (inputs) are... wait. In the dep graph, edges go depender->dependent. The inputs of a compute cell C are cells that C depends on. So there's an

Time is up. Stop thinking and write the final answer now.