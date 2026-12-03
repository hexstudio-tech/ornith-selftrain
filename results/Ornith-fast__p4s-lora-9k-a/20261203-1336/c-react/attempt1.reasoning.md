Let me analyze this task. I need to implement a basic reactive system in C.

Let me understand the requirements:
1. A reactor contains cells
2. Input cells have settable values
3. Compute cells have values computed from other cells
4. When an input value changes, values propagate to reach a new stable state
5. Compute cells can register change notification callbacks
6. Callbacks are called when a cell's value changes from the previous stable state

Let me look at the API:
- `struct reactor *create_reactor(void);` - create a reactor
- `void destroy_reactor(struct reactor *);` - free all cells
- `struct cell *create_input_cell(struct reactor *, int initial_value);` - create input cell
- `struct cell *create_compute1_cell(struct reactor *, struct cell *, compute1);` - create compute cell with 1 input
- `struct cell *create_compute2_cell(struct reactor *, struct cell *, struct cell *, compute2);` - create compute cell with 2 inputs
- `int get_cell_value(struct cell *);` - get value
- `void set_cell_value(struct cell *, int new_value);` - set value
- `typedef void (*callback)(void *, int);` - callback type
- `typedef int callback_id;` - callback id
- `callback_id add_callback(struct cell *, void *, callback);` - add callback
- `void remove_callback(struct cell *, callback_id);` - remove callback

Let me design the data structures.

```c
struct reactor {
    struct cell **cells;
    int num_cells;
    int capacity;
};

struct cell {
    int value;
    int is_input;
    struct reactor *reactor;
    
    // For compute cells
    struct cell *inputs[2];
    int num_inputs;
    compute1 compute1_func;
    compute2 compute2_func;
    
    // For input cells
    // (value is stored directly)
    
    // Callbacks
    struct callback **callbacks;
    int num_callbacks;
    int capacity;
    
    int next_callback_id;
    
    // For propagation
    int dirty; // whether value needs recomputation
    int computed; // whether value has been computed
};
```

Let me think about the propagation algorithm.

When an input cell's value is set:
1. Mark it as changed
2. Propagate to compute cells that depend on it
3. Recompute compute cells in topological order
4. For each compute cell, if its value changes, call its callbacks

Let me think about a simpler approach. Since we need to handle DAGs (reactive systems are typically DAGs), I can do a topological sort or just repeatedly recompute until stable.

Actually, let me think about a clean approach:

When `set_cell_value` is called on an input cell:
1. Set the new value
2. Do a propagation:
   - Mark the input cell as needing update
   - Use a worklist/bFS approach or topological order

Let me use a topological sort approach. Actually, let me use a simpler approach that handles cycles gracefully (though cycles shouldn't happen in a valid reactive system).

Approach: 
- When a value is set, mark the cell as dirty
- Propagate: process cells in topological order, recomputing any cell whose inputs have changed

Let me think about the "changed from previous stable state" requirement for callbacks.

The key insight: callbacks should be called when the cell's value in a NEW stable state has changed from the PREVIOUS stable state.

So the algorithm:
1. Record the previous values of all cells (or track which cells change)
2. Set the input value
3. Propagate changes
4. For each compute cell, if its new value differs from its old value, call its callbacks

Let me implement this with a propagation that tracks changes.

Here's my plan:

```c
struct cell {
    int value;
    int is_input;
    
    struct cell *inputs[2];
    int num_inputs;
    compute1 compute1_func;
    compute2 compute2_func;
    
    // downstream cells (cells that depend on this cell)
    struct cell **downstream;
    int num_downstream;
    int capacity_downstream;
    
    // callbacks
    struct callback *callbacks;
    int num_callbacks;
    int capacity_callbacks;
    int next_callback_id;
    
    // propagation state
    int dirty;
};

struct callback {
    callback_id id;
    void *data;
    callback func;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int capacity;
};
```

Let me think about the propagation more carefully.

When we set an input cell's value:
1. Set the new value
2. Mark all cells that depend on it (transitively) as dirty
3. Process in topological order: for each dirty cell, recompute its value from its inputs. If the value changed, mark downstream cells as dirty and record the change for callback purposes.

Actually, let me use a cleaner approach with a topological sort.

Let me do a BFS-based propagation:

```c
void propagate(struct cell *input) {
    // Mark input as dirty
    input->dirty = 1;
    
    // BFS queue
    struct cell **queue = malloc(...);
    int head = 0, tail = 0;
    queue[tail++] = input;
    
    while (head < tail) {
        struct cell *c = queue[head++];
        if (!c->dirty) continue;  // Actually need to handle this
        c->dirty = 0;
        
        for (int i = 0; i < c->num_downstream; i++) {
            struct cell *d = c->downstream[i];
            // recompute d
            int new_val = compute(d);
            if (new_val != d->value) {
                d->value = new_val;
                if (!d->dirty) {
                    queue[tail++] = d;
                }
                d->dirty = 1;
            }
        }
    }
}
```

Hmm, this is getting complicated. Let me think again.

Actually, the cleanest approach for a DAG:

1. Topological sort all cells
2. When input changes, iterate through topological order, recomputing each compute cell
3. Track which cells changed value

Let me implement topological sort. Since cells are created in order and compute cells reference only previously created cells (presumably), I might be able to use creation order. But to be safe, let me do a proper topological sort.

Actually, let me think about whether compute cells can reference cells created later. In a typical reactive system, no - you can only reference existing cells. So creation order should be a valid topological order. But let me do a proper topological sort to be safe.

Let me use Kahn's algorithm or DFS-based topological sort.

Actually, let me keep it simple. Let me use a worklist approach that handles the propagation correctly.

Here's a clean algorithm:

```c
void set_cell_value(struct cell *c, int new_value) {
    // Only input cells can be set
    if (c->is_input) {
        if (c->value == new_value) return;  // No change
        c->value = new_value;
        
        // Propagate
        // Mark this cell as needing propagation
        // Use BFS
    }
}
```

Let me think about tracking changes for callbacks.

I'll maintain a list of "changed" cells during propagation. When a compute cell's value changes, I add it to the changed list. After propagation, I call callbacks for all changed cells.

Let me write the full implementation:

```c
#include "react.h"
#include <stdlib.h>

struct callback {
    callback_id id;
    void *data;
    callback func;
};

struct cell {
    int value;
    int is_input;
    
    struct cell *inputs[2];
    int num_inputs;
    compute1 compute1_func;
    compute2 compute2_func;
    
    struct cell **downstream;
    int num_downstream;
    int capacity_downstream;
    
    struct callback **callbacks;
    int num_callbacks;
    int capacity_callbacks;
    int next_callback_id;
    
    int dirty;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int capacity;
};

struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(struct reactor));
    return r;
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        for (int j = 0; j < c->num_callbacks; j++) {
            free(c->callbacks[j]);
        }
        free(c->callbacks);
        free(c->downstream);
        free(c);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->value = initial_value;
    c->is_input = 1;
    c->next_callback_id = 1;
    
    if (r->num_cells == r->capacity) {
        r->capacity = r->capacity ? r->capacity * 2 : 4;
        r->cells = realloc(r->cells, r->capacity * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
    return c;
}

static int compute_cell(struct cell *c) {
    if (c->is_input) return c->value;
    if (c->num_inputs == 1) {
        return c->compute1_func(c->inputs[0]->value);
    }
    return c->compute2_func(c->inputs[0]->value, c->inputs[1]->value);
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 func) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->is_input = 0;
    c->num_inputs = 1;
    c->inputs[0] = in;
    c->compute1_func = func;
    c->next_callback_id = 1;
    
    // Add c as downstream of in
    // ...
    
    // Compute initial value
    c->value = compute_cell(c);
    
    // Add to reactor
    // ...
    
    return c;
}
```

Let me write a helper to add downstream relationship.

```c
static void add_downstream(struct cell *upstream, struct cell *downstream) {
    if (upstream->num_downstream == upstream->capacity_downstream) {
        upstream->capacity_downstream = upstream->capacity_downstream ? upstream->capacity_downstream * 2 : 4;
        upstream->downstream = realloc(upstream->downstream, upstream->capacity_downstream * sizeof(struct cell *));
    }
    upstream->downstream[upstream->num_downstream++] = downstream;
}
```

Now the propagation. Let me think about the algorithm again.

When an input cell's value changes:
1. Set the new value
2. Propagate to all downstream compute cells
3. Track which cells changed
4. Call callbacks for changed cells

For propagation, I'll use a topological order. Let me compute the topological order once (or use creation order).

Actually, let me use a simple approach: repeatedly propagate until no changes. But that could be inefficient. Let me use a proper topological sort.

Hmm, but the reactor structure could be modified... no, actually cells are created and the graph is fixed after creation (you can't add/remove cells or edges). So I can do a topological sort once.

Wait, but callbacks are added/removed. That doesn't affect the graph structure. So the graph is static after creation.

Let me do a topological sort lazily (once) and cache it.

Actually, let me use a simpler and robust approach: BFS propagation with a dirty flag.

```c
void propagate(struct cell *input) {
    // input value already set
    // Mark input as dirty
    input->dirty = 1;
    
    // Use a queue
    int queue_size = r->num_cells;
    struct cell **queue = malloc(queue_size * sizeof(struct cell *));
    int head = 0, tail = 0;
    queue[tail++] = input;
    
    while (head < tail) {
        struct cell *c = queue[head++];
        c->dirty = 0;
        
        for (int i = 0; i < c->num_downstream; i++) {
            struct cell *d = c->downstream[i];
            int new_val = compute_cell(d);
            if (new_val != d->value) {
                d->value = new_val;
                d->dirty = 1;
                queue[tail++] = d;
            }
        }
    }
    
    free(queue);
}
```

Wait, there's an issue. If a cell is added to the queue but then recomputed and found unchanged, it shouldn't propagate further. Let me think.

Actually the issue is: a cell d is added to the queue when its upstream changes. When we process d, we recompute it. If it changed, we add its downstream. If it didn't change (because maybe another upstream also changed but net effect is same), we don't propagate.

But there's a subtle issue: what if d is already in the queue, and then another upstream changes d again? We'd process d twice. That's fine, just slightly inefficient. The dirty flag helps avoid re-adding.

Hmm wait, but there's a bug. Let me reconsider. When we process cell c (which is dirty), we recompute its downstream d. But we don't recompute c itself in this loop. c was recomputed when its own upstream was processed (or c is the input which we set directly).

Let me trace through:
- input cell I has value set to new_value
- I is added to queue, marked dirty
- Process I: for each downstream d of I, recompute d. If d changed, add d to queue.
- Process d: for each downstream e of d, recompute e. If e changed, add e to queue.
- etc.

This looks correct. Each cell is recomputed based on its current input values. Since we process in BFS order from the input, by the time we process a cell, all its upstreams that could have changed have been processed... 

Wait, is that true? In BFS, we process cells in order of distance from the input. But a cell might have multiple upstreams at different distances. If upstream A is at distance 1 and upstream B is at distance 2, then when we process the cell (at distance 2 or 3), has B been processed?

Hmm, let me think. If the cell C depends on A and B, and A depends on input I. Then:
- I is distance 0
- A is distance 1
- C is distance 2 (via A) or distance 1 (via B, if B depends directly on I)

Wait, this depends on the graph. Let me think of a concrete case.

I -> A -> C
I -> B -> C

So C depends on A and B. A depends on I. B depends on I.
- I is distance 0
- A is distance 1, B is distance 1
- C is distance 2

BFS order: I, A, B, C. When we process C, both A and B have been processed. Good.

Another case:
I -> A -> C
I -> B
B -> C

Same as above essentially.

What about:
I -> A -> B -> C
I -> C

C depends on B and I.
- I distance 0
- A distance 1, C distance 1 (via I)
- B distance 2 (via A)
- C distance 3 (via A -> B)

BFS: I, A, C, B. When we process C at distance 1, B hasn't been processed yet! So C is computed using the old value of B. Then B is processed, B changes, but C is already processed and won't be recomputed.

This is a bug with pure BFS. I need topological order.

So let me use topological sort instead.

Let me do a topological sort using Kahn's algorithm (based on in-degree) or DFS.

Actually, since cells are created in dependency order (a compute cell can only reference previously created cells), the creation order IS a valid topological order. Let me verify: when you create a compute cell, you pass in cells that already exist. So they were created before. Therefore, creation order is a topological order.

But to be safe and robust, let me do a proper topological sort.

Let me use DFS-based topological sort:

```c
void topo_sort(struct reactor *r, struct cell **order, int *count) {
    // Mark all as unvisited
    for (int i = 0; i < r->num_cells; i++) {
        r->cells[i]->visited = 0;
    }
    
    // DFS
    for (int i = 0; i < r->num_cells; i++) {
        if (!r->cells[i]->visited) {
            dfs(r->cells[i], order, count, r);
        }
    }
}

void dfs(struct cell *c, struct cell **order, int *count, struct reactor *r) {
    c->visited = 1;
    for (int i = 0; i < c->num_downstream; i++) {
        struct cell *d = c->downstream[i];
        if (!d->visited) {
            dfs(d, order, count, r);
        }
    }
    order[(*count)++] = c;
}
```

Wait, this gives reverse topological order (leaves first). Let me think. DFS post-order gives reverse topological order for a DAG. So I should reverse it, or process it in reverse.

Actually, let me think about what order I need. I need to process cells such that when I process a cell, all its inputs have been processed. That's topological order (upstreams before downstreams).

DFS post-order: a node is added to the order after all its descendants (downstream). So the order is: downstream first, then upstream. That's reverse topological order. To get topological order, I reverse it.

Hmm, wait. Let me reconsider. In DFS, when we visit node c, we first visit all its downstream (children), then add c. So c is added after all its children. The resulting order has children before parents. For a DAG where edges go from upstream to downstream, this means downstream before upstream. To process upstream before downstream, I reverse.

Alternatively, I can just iterate in reverse post-order.

Let me just compute the order and reverse it.

Actually, let me reconsider. Let me use the creation order since it's guaranteed to be topological. But let me add a topological sort for robustness.

Hmm, actually, let me reconsider the whole approach. Let me just use creation order as topological order, since it's guaranteed. This is simplest.

Wait, but is it guaranteed? The problem says compute cells are computed "in terms of other cells". It doesn't explicitly say they must be created first. But logically, you can only reference cells that exist. So creation order is topological.

Let me use creation order but also handle the general case with a topological sort to be safe. Actually, let me just do the topological sort to be robust.

Let me reconsider. I'll compute the topological order once and cache it.

Actually, let me simplify. Let me just use a repeated propagation until stable, but that has the BFS ordering issue... no.

OK here's a clean robust approach:

1. On first set_cell_value (or lazily), compute topological order of all cells.
2. On set_cell_value:
   a. Set input value.
   b. Iterate through topological order. For each compute cell, recompute its value. Track changes.
   c. After iteration, call callbacks for changed cells.

This is O(V + E) per set, which is efficient.

Let me implement this.

```c
struct reactor {
    struct cell **cells;
    int num_cells;
    int capacity;
    
    struct cell **topo_order;
    int topo_count;
    int topo_computed;
};
```

Let me write the topological sort:

```c
static void topo_dfs(struct cell *c, struct reactor *r) {
    c->visited = 1;
    for (int i = 0; i < c->num_downstream; i++) {
        struct cell *d = c->downstream[i];
        if (!d->visited) {
            topo_dfs(d, r);
        }
    }
    r->topo_order[r->topo_count++] = c;
}

static void compute_topo_order(struct reactor *r) {
    for (int i = 0; i < r->num_cells; i++) {
        r->cells[i]->visited = 0;
    }
    r->topo_count = 0;
    for (int i = 0; i < r->num_cells; i++) {
        if (!r->cells[i]->visited) {
            topo_dfs(r->cells[i], r);
        }
    }
    // topo_order is in reverse topological order (downstream first)
    // reverse it
    for (int i = 0; i < r->topo_count / 2; i++) {
        struct cell *tmp = r->topo_order[i];
        r->topo_order[i] = r->topo_order[r->topo_count - 1 - i];
        r->topo_order[r->topo_count - 1 - i] = tmp;
    }
    r->topo_computed = 1;
}
```

Wait, I need to be careful. Let me reconsider the DFS.

In topo_dfs, I visit c, then visit all downstream d (recursively), then add c to order. So c is added after all its downstream. The order is: [most downstream, ..., most upstream]. This is reverse topological order.

To process upstream first, I reverse. After reversal, order is: [most upstream, ..., most downstream]. 

Hmm wait, let me double check. If I have I -> A -> B:
- topo_dfs(I): visit I, visit A (topo_dfs(A): visit A, visit B (topo_dfs(B): visit B, no downstream, add B), add A), add I.
- order = [B, A, I]
- This is reverse topological (B is downstream, I is upstream).
- Reverse: [I, A, B]. This is topological (I upstream first). 

Now, when I iterate in topological order [I, A, B] and recompute each compute cell:
- I is input, skip (or its value is already set).
- A: recompute from I. 
- B: recompute from A.

Good.

But wait, there's a subtlety. The topological order includes all cells. When I iterate, I should recompute compute cells. Input cells don't need recomputation (their value is set directly). Actually, I can just recompute all cells based on their inputs, but input cells don't have inputs, so I skip them or handle them specially.

Let me just recompute compute cells in topological order:

```c
void propagate(struct reactor *r) {
    if (!r->topo_computed) {
        compute_topo_order(r);
    }
    
    // Track changes
    // ...
    
    for (int i = 0; i < r->topo_count; i++) {
        struct cell *c = r->topo_order[i];
        if (c->is_input) continue;
        int new_val = compute_cell(c);
        if (new_val != c->value) {
            c->value = new_val;
            // record change
        }
    }
}
```

Now for tracking changes and calling callbacks. Let me maintain a list of changed cells during propagation.

Actually, I realize I should think about whether to call callbacks during propagation or after. The requirement is: "Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state."

So I need to compare new value with previous value. If different, call callbacks. Let me collect changed cells and call their callbacks after propagation.

But the order of calling callbacks? The problem doesn't specify. Let me call them in topological order (or the order cells changed). Let me think about what's natural. Probably topological order makes sense.

Let me collect changed cells in a list during propagation, then call callbacks.

Actually, let me reconsider. Let me store the "previous value" and compare. Let me just track a list of cells whose value changed.

```c
void set_cell_value(struct cell *c, int new_value) {
    if (!c->is_input) return;  // Only input cells can be set
    if (c->value == new_value) return;  // No change
    
    c->value = new_value;
    
    struct reactor *r = ...; // need access to reactor
    propagate(r);
}
```

Wait, I need to get the reactor from the cell. Let me store a pointer to the reactor in each cell.

```c
struct cell {
    struct reactor *reactor;
    ...
};
```

Let me now think about the changed cells tracking.

```c
void propagate(struct reactor *r) {
    if (!r->topo_computed) {
        compute_topo_order(r);
    }
    
    // Collect changed cells
    struct cell **changed = malloc(r->num_cells * sizeof(struct cell *));
    int num_changed = 0;
    
    for (int i = 0; i < r->topo_count; i++) {
        struct cell *c = r->topo_order[i];
        if (c->is_input) continue;
        int new_val = compute_cell(c);
        if (new_val != c->value) {
            c->value = new_val;
            changed[num_changed++] = c;
        }
    }
    
    // Call callbacks for changed cells
    for (int i = 0; i < num_changed; i++) {
        struct cell *c = changed[i];
        for (int j = 0; j < c->num_callbacks; j++) {
            c->callbacks[j]->func(c->callbacks[j]->data, c->value);
        }
    }
    
    free(changed);
}
```

This looks good. Let me now think about edge cases.

1. What if a compute cell's value doesn't change but its downstream does? That can't happen - if the compute cell's value doesn't change, its downstream won't change either (assuming deterministic computation). So tracking changes at compute cells is sufficient.

Wait, but what about the input cell itself? Input cells don't have callbacks (only compute cells can have callbacks per the spec). Actually, let me re-read.

"In addition, compute cells should allow for registering change notification callbacks."

So only compute cells have callbacks. Good.

2. What about the initial computation? When a compute cell is created, I compute its initial value. That's fine.

3. Callback IDs. Each cell has its own next_callback_id starting at 1. Actually, should callback IDs be unique across the whole reactor or per-cell? The spec says `callback_id add_callback(struct cell *, void *, callback);` and `void remove_callback(struct cell *, callback_id);`. The remove takes a cell and a callback_id, so IDs are per-cell. Let me make them per-cell starting at 1.

Actually, let me reconsider. It might be safer to make them globally unique, but since remove takes a cell, per-cell is fine. Let me use per-cell IDs starting at 1.

4. Removing callbacks. When a callback is removed, I should free it and remove it from the list.

Let me now write the full implementation.

```c
#include "react.h"
#include <stdlib.h>

struct callback {
    callback_id id;
    void *data;
    callback func;
};

struct cell {
    struct reactor *reactor;
    int value;
    int is_input;
    
    struct cell *inputs[2];
    int num_inputs;
    compute1 compute1_func;
    compute2 compute2_func;
    
    struct cell **downstream;
    int num_downstream;
    int capacity_downstream;
    
    struct callback **callbacks;
    int num_callbacks;
    int capacity_callbacks;
    int next_callback_id;
    
    int visited;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int capacity;
    
    struct cell **topo_order;
    int topo_count;
    int topo_computed;
};

struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(struct reactor));
    return r;
}

static void add_downstream(struct cell *upstream, struct cell *downstream) {
    if (upstream->num_downstream == upstream->capacity_downstream) {
        upstream->capacity_downstream = upstream->capacity_downstream ? upstream->capacity_downstream * 2 : 4;
        upstream->downstream = realloc(upstream->downstream, upstream->capacity_downstream * sizeof(struct cell *));
    }
    upstream->downstream[upstream->num_downstream++] = downstream;
}

static int compute_cell(struct cell *c) {
    if (c->is_input) return c->value;
    if (c->num_inputs == 1) {
        return c->compute1_func(c->inputs[0]->value);
    }
    return c->compute2_func(c->inputs[0]->value, c->inputs[1]->value);
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        for (int j = 0; j < c->num_callbacks; j++) {
            free(c->callbacks[j]);
        }
        free(c->callbacks);
        free(c->downstream);
        free(c);
    }
    free(r->topo_order);
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->value = initial_value;
    c->is_input = 1;
    c->next_callback_id = 1;
    
    if (r->num_cells == r->capacity) {
        r->capacity = r->capacity ? r->capacity * 2 : 4;
        r->cells = realloc(r->cells, r->capacity * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 func) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->is_input = 0;
    c->num_inputs = 1;
    c->inputs[0] = in;
    c->compute1_func = func;
    c->next_callback_id = 1;
    c->value = func(in->value);
    
    add_downstream(in, c);
    
    if (r->num_cells == r->capacity) {
        r->capacity = r->capacity ? r->capacity * 2 : 4;
        r->cells = realloc(r->cells, r->capacity * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2, compute2 func) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->is_input = 0;
    c->num_inputs = 2;
    c->inputs[0] = in1;
    c->inputs[1] = in2;
    c->compute2_func = func;
    c->value = func(in1->value, in2->value);
    
    add_downstream(in1, c);
    add_downstream(in2, c);
    
    if (r->num_cells == r->capacity) {
        r->capacity = r->capacity ? r->capacity * 2 : 4;
        r->cells = realloc(r->cells, r->capacity * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
    return c;
}

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (!c->is_input) return;
    if (c->value == new_value) return;
    c->value = new_value;
    
    struct reactor *r = c->reactor;
    
    if (!r->topo_computed) {
        // compute topo order
        for (int i = 0; i < r->num_cells; i++) {
            r->cells[i]->visited = 0;
        }
        r->topo_count = 0;
        for (int i = 0; i < r->num_cells; i++) {
            if (!r->cells[i]->visited) {
                // DFS
                // iterative or recursive
            }
        }
        // reverse
        r->topo_computed = 1;
    }
    
    // propagate
    struct cell **changed = malloc(r->num_cells * sizeof(struct cell *));
    int num_changed = 0;
    
    for (int i = 0; i < r->topo_count; i++) {
        struct cell *cell = r->topo_order[i];
        if (cell->is_input) continue;
        int new_val = compute_cell(cell);
        if (new_val != cell->value) {
            cell->value = new_val;
            changed[num_changed++] = cell;
        }
    }
    
    for (int i = 0; i < num_changed; i++) {
        struct cell *cell = changed[i];
        for (int j = 0; j < cell->num_callbacks; j++) {
            cell->callbacks[j]->func(cell->callbacks[j]->data, cell->value);
        }
    }
    
    free(changed);
}
```

Now let me implement the topological sort properly. Let me use an iterative DFS or recursive DFS. Recursive is simpler but might stack overflow for large graphs. For this task, recursive should be fine.

Let me write a helper:

```c
static void topo_dfs(struct cell *c, struct reactor *r) {
    c->visited = 1;
    for (int i = 0; i < c->num_downstream; i++) {
        struct cell *d = c->downstream[i];
        if (!d->visited) {
            topo_dfs(d, r);
        }
    }
    r->topo_order[r->topo_count++] = c;
}
```

And in set_cell_value:

```c
if (!r->topo_computed) {
    for (int i = 0; i < r->num_cells; i++) {
        r->cells[i]->visited = 0;
    }
    r->topo_count = 0;
    for (int i = 0; i < r->num_cells; i++) {
        if (!r->cells[i]->visited) {
            topo_dfs(r->cells[i], r);
        }
    }
    // reverse
    for (int i = 0; i < r->topo_count / 2; i++) {
        struct cell *tmp = r->topo_order[i];
        r->topo_order[i] = r->topo_order[r->topo_count - 1 - i];
        r->topo_order[r->topo_count - 1 - i] = tmp;
    }
    r->topo_computed = 1;
}
```

Wait, I need to allocate topo_order. Let me allocate it when creating the reactor or lazily.

Let me allocate it lazily in the topo computation.

Now, add_callback and remove_callback:

```c
callback_id add_callback(struct cell *c, void *data, callback func) {
    if (c->num_callbacks == c->capacity_callbacks) {
        c->capacity_callbacks = c->capacity_callbacks ? c->capacity_callbacks * 2 : 4;
        c->callbacks = realloc(c->callbacks, c->capacity_callbacks * sizeof(struct callback *));
    }
    struct callback *cb = calloc(1, sizeof(struct callback));
    cb->id = c->next_callback_id++;
    cb->data = data;
    cb->func = func;
    c->callbacks[c->num_callbacks++] = cb;
    return cb->id;
}

void remove_callback(struct cell *c, callback_id id) {
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i]->id == id) {
            free(c->callbacks[i]);
            // shift
            for (int j = i; j < c->num_callbacks - 1; j++) {
                c->callbacks[j] = c->callbacks[j + 1];
            }
            c->num_callbacks--;
            return;
        }
    }
}
```

Let me now put it all together and review.

Wait, I need to double-check the topological sort. There's a subtle issue: what if there's a cycle? The problem says it's a reactive system, which should be a DAG. But if there's a cycle, the DFS visited flag would prevent infinite recursion (it would just skip visited nodes), but the topological order would be incomplete. For a DAG, this is fine.

Actually, wait. With the visited flag, if there's a cycle A -> B -> A, then topo_dfs(A) visits A, then visits B, then tries to visit A (already visited, skip), adds B, adds A. So order = [B, A]. This is incomplete but won't infinite loop. For a DAG, it's fine.

Let me also reconsider: do I need to handle the case where a compute cell references the same cell twice? E.g., create_compute2_cell(r, X, X, func). Then X has two downstream edges to the same cell. That's fine, just processed twice (idempotent).

Let me also reconsider the propagation correctness with topological order. Since topo order guarantees upstream before downstream, when I process each compute cell, all its inputs have been processed (their values updated if needed). So compute_cell gives the correct new value. 

Now, one concern: the input cell's value is set before propagation. When I iterate topo order and skip input cells, the input cell's value is already the new value. So compute cells that depend on it will use the new value. 

Let me also think: should I recompute input cells? No, their value is set directly. I skip them.

Let me also handle the case where set_cell_value is called but the value doesn't change. I return early. Good, no propagation needed.

Time is up. Stop thinking and write the final answer now.