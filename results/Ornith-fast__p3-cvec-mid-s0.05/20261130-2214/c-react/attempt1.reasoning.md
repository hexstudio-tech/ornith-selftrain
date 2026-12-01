Let me implement a reactive system in C.

Let me think about the design.

We have:
- A `reactor` that owns all cells.
- Cells can be input cells or compute cells.
- Input cells have a settable value.
- Compute cells have a value computed from inputs.
- When an input changes, propagate to compute cells.
- Callbacks: register callbacks that fire when a cell's value changes from previous stable state.

Let me design the data structures.

```c
struct reactor {
    struct cell **cells;
    size_t cell_count;
    size_t cell_cap;
};
```

Actually, let me think carefully.

Cell types:
- INPUT
- COMPUTE1
- COMPUTE2

Each cell has:
- type
- value
- for input: settable value
- for compute: pointers to input cells, the compute function
- callbacks list

Let me write:

```c
#include "react.h"
#include <stdlib.h>
#include <string.h>

typedef enum {
    CELL_INPUT,
    CELL_COMPUTE1,
    CELL_COMPUTE2
} cell_type;

struct callback {
    callback_id id;
    void *user;
    callback cb;
    struct callback *next;
};

struct cell {
    cell_type type;
    int value;
    int prev_value; // for change detection

    // input
    // (value is the input)

    // compute
    struct cell **inputs;   // dependencies
    size_t input_count;
    compute1 fn1;
    compute2 fn2;

    // callbacks
    struct callback *callbacks;
    callback_id next_cb_id;

    struct reactor *reactor;
    struct cell *next; // for reactor's list
};
```

Wait, I need to think about propagation.

Approach: Use a topological-ish propagation. Since compute cells depend on input cells, and there should be no cycles (assume DAG).

When we set a cell value:
1. If it's an input cell, set the value.
2. Propagate: BFS/DFS over dependents, recomputing each compute cell.
3. After stable, compare values with previous and fire callbacks.

Let me think about dependency tracking. Each cell has:
- `inputs`: list of cells it depends on (for compute cells)
- `outputs`: list of cells that depend on it (for dependency propagation)

Actually, let me maintain for each cell a list of "downstream" cells.

Let me write the propagation algorithm.

When set_cell_value(cell, new_value):
- If cell is input: set value.
- Then propagate.

Propagation: I'll use a queue of cells to process. Start with the changed input. For each cell, recompute based on inputs. If value changes, mark for callback and enqueue downstream.

Actually, let me do a topological propagation.

Let me maintain `outputs` (dependents) for each cell.

```c
void propagate(struct cell *start, int start_new_value) {
    // BFS
    // Use a queue
}
```

Actually, let me think about the algorithm more concretely.

When we set an input cell:
1. Set the input value.
2. Create a queue, enqueue the input cell.
3. While queue not empty:
   - Dequeue cell c.
   - For each dependent (output) d of c:
     - Recompute d's value from its inputs.
     - If d's value changed from prev, enqueue d and mark for callback.
4. After processing, fire callbacks for changed cells.

Wait, but I need to track which cells changed to fire callbacks.

Let me refine.

```c
struct queue_item {
    struct cell *cell;
};
```

Actually simpler: I'll use a dynamic array as a queue.

Let me write the full code.

```c
#include "react.h"
#include <stdlib.h>
#include <string.h>

typedef enum {
    CELL_INPUT,
    CELL_COMPUTE1,
    CELL_COMPUTE2
} cell_type;

struct callback {
    callback_id id;
    void *user;
    callback cb;
    struct callback *next;
};

struct cell {
    cell_type type;
    int value;
    int prev_value;

    struct cell **inputs;
    size_t input_count;
    size_t input_cap;

    struct cell **outputs;
    size_t output_count;
    size_t output_cap;

    compute1 fn1;
    compute2 fn2;

    struct callback *callbacks;
    callback_id next_cb_id;

    struct reactor *reactor;
    struct cell *next;
};

struct reactor {
    struct cell *cells;
    size_t count;
    size_t cap;
};
```

Helper to add dependency:

```c
static void add_dep(struct cell *parent, struct cell *child) {
    // child depends on parent: add child to parent->outputs, add parent to child->inputs
    ...
}
```

Let me write carefully.

create_reactor:

```c
struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(*r));
    return r;
}
```

create_input_cell:

```c
struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(*c));
    c->type = CELL_INPUT;
    c->value = initial_value;
    c->prev_value = initial_value;
    c->reactor = r;
    // add to reactor list
    ...
    return c;
}
```

create_compute1_cell:

```c
struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 fn) {
    struct cell *c = calloc(1, sizeof(*c));
    c->type = CELL_COMPUTE1;
    c->fn1 = fn;
    c->reactor = r;
    add_dep(in, c);
    // initial compute
    c->value = fn(in->value);
    c->prev_value = c->value;
    // add to reactor
    ...
}
```

create_compute2_cell similar.

Now the add to reactor list. I'll just append to a dynamic array.

```c
static void reactor_add_cell(struct reactor *r, struct cell *c) {
    if (r->count == r->cap) {
        r->cap = r->cap ? r->cap * 2 : 16;
        r->cells = realloc(r->cells, r->cap * sizeof(*r->cells));
    }
    r->cells[r->count++] = c;
}
```

add_dep:

```c
static void add_input(struct cell *child, struct cell *parent) {
    if (child->input_count == child->input_cap) {
        child->input_cap = child->input_cap ? child->input_cap * 2 : 4;
        child->inputs = realloc(child->inputs, child->input_cap * sizeof(*child->inputs));
    }
    child->inputs[child->input_count++] = parent;
}

static void add_output(struct cell *parent, struct cell *child) {
    if (parent->output_count == parent->output_cap) {
        parent->output_cap = parent->output_cap ? parent->output_cap * 2 : 4;
        parent->outputs = realloc(parent->outputs, parent->output_cap * sizeof(*parent->outputs));
    }
    parent->outputs[parent->output_count++] = child;
}

static void add_dep(struct cell *parent, struct cell *child) {
    add_input(child, parent);
    add_output(parent, child);
}
```

Propagation:

```c
static void recompute_cell(struct cell *c) {
    if (c->type == CELL_COMPUTE1) {
        c->value = c->fn1(c->inputs[0]->value);
    } else if (c->type == CELL_COMPUTE2) {
        c->value = c->fn2(c->inputs[0]->value, c->inputs[1]->value);
    }
}
```

set_cell_value:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->type != CELL_INPUT) return; // or error
    if (c->value == new_value) return; // no change, nothing to do
    
    struct reactor *r = c->reactor;
    
    // queue
    struct cell **queue = malloc(sizeof(*queue) * (r->count + 1));
    int head = 0, tail = 0;
    
    c->value = new_value;
    queue[tail++] = c;
    
    while (head < tail) {
        struct cell *cur = queue[head++];
        for (size_t i = 0; i < cur->output_count; i++) {
            struct cell *out = cur->outputs[i];
            int old = out->value;
            recompute_cell(out);
            if (out->value != old) {
                out->prev_value = old; // hmm
                queue[tail++] = out;
            }
        }
    }
    
    // fire callbacks
    ...
}
```

Wait, I need to track prev_value properly. Let me think.

The idea: prev_value holds the value from the previous stable state. When we set an input, we compute new values. For each compute cell that changes, we compare new value to prev_value. If different, fire callbacks and update prev_value.

Actually, let me keep prev_value as the "last committed value". 

For input cell: prev_value = initial, then on set, prev_value = new.
For compute cells: prev_value = initial computed value. On propagation, if value changes, prev_value = new value, fire callbacks.

Let me restructure:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->type != CELL_INPUT) return;
    if (c->value == new_value) return;
    
    struct reactor *r = c->reactor;
    
    struct cell **queue = malloc(sizeof(*queue) * (r->count + 1));
    int head = 0, tail = 0;
    
    c->prev_value = c->value;
    c->value = new_value;
    queue[tail++] = c;
    
    while (head < tail) {
        struct cell *cur = queue[head++];
        for (size_t i = 0; i < cur->output_count; i++) {
            struct cell *out = cur->outputs[i];
            out->prev_value = out->value;
            recompute_cell(out);
            if (out->value != out->prev_value) {
                queue[tail++] = out;
            }
        }
    }
    
    // fire callbacks for all changed cells
    for (int i = 0; i < tail; i++) {
        struct cell *cell = queue[i];
        if (cell->value != cell->prev_value) {
            struct callback *cb = cell->callbacks;
            while (cb) {
                cb->cb(cb->user, cell->value);
                cb = cb->next;
            }
        }
    }
    
    free(queue);
}
```

Wait, there's an issue: I set out->prev_value = out->value BEFORE recomputing. Then if value changed, prev_value holds old, value holds new. Good.

But note: queue[i] for i from 0 to tail-1 includes the input and all changed compute cells. For each, if value != prev_value, fire callbacks.

The input cell: prev_value = old, value = new (different), so fire callbacks. Good.

Now, one concern: a compute cell might be enqueued multiple times if multiple inputs change. But since we recompute based on current input values, and we process in BFS order, by the time we reach it, all its inputs should be final. Actually, is that guaranteed?

BFS order: we process the input first, then its outputs. When we process an output, we recompute based on current input values. Since we process in order of distance from the input (BFS), by the time we process a cell, all its inputs have been processed (their values are final). 

But wait — could a cell be enqueued more than once? Yes, if it has multiple changed inputs. The first time it's enqueued, we set prev_value and recompute. But then when a second changed input triggers it again, we set prev_value again (to the value after first recompute) and recompute again. That's fine because we use the latest.

Actually the concern is: when we dequeue a cell and process its outputs, are all the cell's inputs final? In BFS, a cell at distance d is dequeued after all cells at distance < d. Since each input is at a smaller distance (DAG property), yes, inputs are final when we process. Good.

But there's subtlety: prev_value assignment. For a cell enqueued multiple times:
- First enqueue: we set prev_value = value_before_any_change, recompute to new. value != prev, so it's in queue.
- Second time (triggered by second input change): we set prev_value = value_after_first_recompute, recompute to final. value != prev, in queue.
- When dequeued (only the last occurrence matters for output processing? No...).

Hmm, wait. When we dequeue, we process outputs. If a cell appears multiple times in the queue, we process its outputs multiple times. That's wasteful but correct (idempotent-ish, since outputs recomputed from final inputs).

Actually, processing outputs multiple times is fine.

But there's a subtle bug: the prev_value for callback. Let me trace.

Say compute cell X depends on inputs A and B. A changes, B changes.

Initial: A=a0, B=b0, X = f(a0,b0) = x0. prev_X = x0.

Set A = a1.
- prev_A = a0, A = a1. queue = [A].
- Dequeue A. Process outputs: X.
  - prev_X = x0. recompute: X = f(a1, b0) = x1. x1 != x0. queue = [A, X].
- Dequeue X. Process outputs: (whatever X outputs).
- Fire callbacks:
  - A: value a1 != prev a0. Fire.
  - X: value x1 != prev x0. But wait, X's prev_value is now x1 (set during first processing of X). So value == prev, no callback! BUG.

The problem: I set out->prev_value = out->value at the start of processing the edge, overwriting the original prev. So the second trigger overwrites prev.

I need to NOT overwrite prev_value prematurely. Instead, track changes separately.

Let me use a separate approach: track which cells changed and their old values.

Better approach: 
- Keep prev_value as the committed last value.
- During propagation, for each compute cell, compute new value. Compare to prev_value. If different, record (cell, new) and update prev_value.
- But a cell might be recomputed multiple times; only the final comparison matters.

To handle this, I'll:
- Have a "dirty" list or track changes in a separate structure.
- When recomputing a cell, if new value != prev_value, mark it as changed (record old value and new value), update prev_value, and enqueue.

But if recomputed multiple times, the last one wins. The recorded change should reflect the transition from the last committed prev to the final value.

Let me use a "changes" array of {cell, new_value}. When I recompute a cell:
```
new = recompute(out)
if (new != out->prev_value) {
    out->prev_value = new;
    changes[n].cell = out;
    changes[n].value = new;
    n++;
    enqueue(out);
}
```

Since I only update prev_value when there's a change, and record the final change, multiple recomputations: each recomputation compares against the current prev_value (which may have been updated by a prior recompute in this same run). The final recompute produces the final prev_value and final change record.

Wait but if recomputed twice:
- First: new1. If new1 != prev (x0), set prev=x1, record (X, x1), enqueue.
- Second: new2 = f(a1,b1). If new2 != prev (x1), set prev=x2, record (X, x2) (overwriting). enqueue.
- Final: prev = x2, change record (X, x2). 

But what if new1 == prev (no change) but new2 != prev? Then only second records. Good.

What if new1 != prev but new2 == new1? 
- First: record (X, x1), prev = x1.
- Second: new2 == prev (x1), no record, but still enqueue (since we enqueue when recomputing? or only when changed?).

Hmm, do I enqueue when recomputed even if unchanged? Let me enqueue always when a change propagates to it. Actually, I should enqueue a cell if any of its inputs changed (i.e., it was triggered). But to avoid redundant work, enqueue when the cell's value changed OR it was triggered by a changed input.

Let me reconsider. The trigger condition: a cell is "dirty" if any input changed. I recompute it. If its value changed from prev, record change and propagate to outputs. If value unchanged, don't propagate (outputs don't need update).

So:
```
recompute(out):
  new = ...
  if (new != out->prev_value) {
     out->prev_value = new;
     record change;
     enqueue(out);
  }
```

But this misses the case where out is triggered but value unchanged — then we don't enqueue, which is correct (no propagation needed).

But the earlier bug: if X triggered twice, first changes (record, enqueue), second changes again (record overwrite, enqueue). Good.

If X triggered twice, first changes, second same as first: first records, second no record, but is X enqueued? Yes (from first). Good.

If X triggered twice, first no change, second changes: first no record, not enqueued. Second records, enqueued. Good.

Great. Now the changes array. I need to size it. Max changes = number of cells (each changes at most once... well, recorded at most once since we only record on change and prev updates). Actually each cell recorded at most once because once recorded, prev = new, and any later recompute compares to new; if same, no record; if different... wait, can a cell be recorded twice with different values?

A cell is recorded when new != prev. After recording, prev = new. If recomputed again and new2 != new, record again. So a cell could be recorded twice!

Example: X depends on A. A changes a0->a1. But also A changes again a1->a2 in separate set_cell_value calls — those are separate propagations. Within one propagation, can X be recomputed twice with different results?

X depends on A and B. Both change.
- Recompute X with A=a1, B=b0 -> x1. Record (X,x1). prev=x1. Enqueue X.
- Recompute X with A=a1, B=b1 -> x2. If x2 != x1, record (X,x2). prev=x2.

So X recorded twice with different values. The final record (X, x2) is what matters. The changes array should have the latest record per cell.

To handle: I'll store changes in an array, and when firing, for each cell, use its recorded value. But if a cell appears multiple times, the last one wins. When firing, I can just iterate and for each change call the callback; duplicates would call twice. To avoid, I can dedupe or just accept duplicates (but that's wrong).

Better: track changes in a way that each cell appears once with its final value.

Approach: Use an array of {cell, new_value} but also a "changed" flag per cell. When recording, if cell not already changed in this run, add to list and mark. If already changed, just update its new_value.

Let me implement:

```c
struct change {
    struct cell *cell;
    int value;
};

// in set_cell_value:
struct change *changes = malloc(sizeof(*changes) * (r->count + 1));
int nchanges = 0;
int *changed_flag = calloc(r->count, sizeof(int)); // or use a marker
```

Hmm, need a way to mark. I'll use a separate pointer array `struct cell *changed_cells` and search, or use a flag.

Actually simpler: since each cell can be recorded multiple times but we want last, I'll just store all changes and dedupe at fire time using a simple linear search (reactors are small in tests).

Actually, let me just store changes and when firing, dedupe by scanning.

Let me write:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (!c || c->type != CELL_INPUT) return;
    if (c->value == new_value) return;
    
    struct reactor *r = c->reactor;
    
    size_t cap = r->count + 1;
    struct cell **queue = malloc(cap * sizeof(*queue));
    struct change *changes = malloc(cap * sizeof(*changes));
    int head = 0, tail = 0, nch = 0;
    
    c->prev_value = c->value;
    c->value = new_value;
    queue[tail++] = c;
    
    while (head < tail) {
        struct cell *cur = queue[head++];
        for (size_t i = 0; i < cur->output_count; i++) {
            struct cell *out = cur->outputs[i];
            int nv = recompute(out);
            if (nv != out->prev_value) {
                out->prev_value = nv;
                changes[nch].cell = out;
                changes[nch].value = nv;
                nch++;
                queue[tail++] = out;
            }
        }
    }
    
    // dedupe changes and fire
    for (int i = 0; i < nch; i++) {
        // find latest for this cell
    }
    ...
}
```

For dedupe: I'll iterate changes, and for each, check if cell already fired; if not, fire and mark.

Actually, since later entries are the final values, I iterate from end to start, firing each cell once.

```c
for (int i = nch - 1; i >= 0; i--) {
    struct change *ch = &changes[i];
    // check if already fired (search earlier)
    int fired = 0;
    for (int j = i - 1; j >= 0; j--) {
        if (changes[j].cell == ch->cell) { fired = 1; break; }
    }
    if (fired) continue;
    struct callback *cb = ch->cell->callbacks;
    while (cb) {
        cb->cb(cb->user, ch->value);
        cb = cb->next;
    }
}
```

This dedupes.

Now add_callback and remove_callback.

```c
callback_id add_callback(struct cell *c, void *user, callback cb) {
    struct callback *newcb = calloc(1, sizeof(*newcb));
    newcb->id = c->next_cb_id++;
    newcb->user = user;
    newcb->cb = cb;
    newcb->next = c->callbacks;
    c->callbacks = newcb;
    return newcb->id;
}

void remove_callback(struct cell *c, callback_id id) {
    struct callback *prev = NULL;
    struct callback *cur = c->callbacks;
    while (cur) {
        if (cur->id == id) {
            if (prev) prev->next = cur->next;
            else c->callbacks = cur->next;
            free(cur);
            return;
        }
        prev = cur;
        cur = cur->next;
    }
}
```

get_cell_value:
```c
int get_cell_value(struct cell *c) {
    return c->value;
}
```

destroy_reactor:
```c
void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (size_t i = 0; i < r->count; i++) {
        struct cell *c = r->cells[i];
        struct callback *cb = c->callbacks;
        while (cb) {
            struct callback *next = cb->next;
            free(cb);
            cb = next;
        }
        free(c->inputs);
        free(c->outputs);
        free(c);
    }
    free(r->cells);
    free(r);
}
```

Now, a concern: recompute needs to handle both types. Let me write recompute as a static function returning int.

```c
static int recompute_cell(struct cell *c) {
    if (c->type == CELL_COMPUTE1) {
        return c->fn1(c->inputs[0]->value);
    } else if (c->type == CELL_COMPUTE2) {
        return c->fn2(c->inputs[0]->value, c->inputs[1]->value);
    }
    return c->value;
}
```

Now the create functions.

For create_compute1_cell, after adding dep, compute initial value.

Let me also handle the reactor list adding in each create function.

Let me write the full file.

Let me double check the add_dep usage. For compute1:
```c
struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 fn) {
    struct cell *c = calloc(1, sizeof(*c));
    c->type = CELL_COMPUTE1;
    c->fn1 = fn;
    c->reactor = r;
    add_input(c, in);
    add_output(in, c);
    c->value = fn(in->value);
    c->prev_value = c->value;
    reactor_add_cell(r, c);
    return c;
}
```

Now let me also make sure I include necessary headers: stdlib.h, string.h (maybe not needed).

Let me reconsider the queue size. Max cells that can be enqueued: each cell enqueued at most... well, could be enqueued multiple times if triggered multiple times. So queue size could exceed r->count. Let me size the queue dynamically or size generously.

Max possible enqueues: In the worst case, each cell could be enqueued once per changed input. Number of changed inputs <= r->count. Each changed input triggers its outputs. Hmm, the total enqueues could be up to sum over cells of (number of changed inputs). That could exceed r->count.

To be safe, I'll use a dynamic queue (realloc) or size it as r->count * (max in-degree + 1). Simpler: use dynamic array with realloc.

Actually, let me just use a growable queue.

Let me write:

```c
struct cell **queue = NULL;
size_t qcap = 0, tail = 0, head = 0;

#define QUEUE_PUSH(x) do { \
    if (tail == qcap) { qcap = qcap ? qcap*2 : 16; queue = realloc(queue, qcap*sizeof(*queue);} \
    queue[tail++] = (x); \
} while(0)
```

Hmm macros are ugly. Let me just write inline with a helper or inline code.

Actually, let me just size queue generously: each cell can be enqueued at most (1 + in_degree) times. Sum of in_degrees = total edges. So cap = count + edges. Let me compute edges.

Actually simpler: dynamic queue. Let me write a small push function using a struct.

Let me restructure with a queue struct.

```c
struct dynq {
    struct cell **items;
    size_t cap;
    size_t len;
};

static void dq_push(struct dynq *q, struct cell *c) {
    if (q->len == q->cap) {
        q->cap = q->cap ? q->cap * 2 : 16;
        q->items = realloc(q->items, q->cap * sizeof(*q->items));
    }
    q->items[q->len++] = c;
}
```

And changes similarly or fixed size. Changes: each cell recorded at most... could be multiple times. Let me also use dynamic changes array.

Actually let me just make both dynamic.

Let me write the complete file now.

Let me reconsider: do I need string.h? Not really. I'll include stdlib.h.

Let me write everything.

One more consideration: The `reactor_add_cell` uses realloc; ensure initial cap.

Also need to make sure create functions handle NULL reactor gracefully (tests always pass reactor).

Let me also double-check the callback firing: callbacks get called with user pointer and new value.

Let me write it all out.

Actually, let me reconsider whether compute cells should be allowed to be set — no, only input cells. set_cell_value on non-input returns without doing anything (or we could error). I'll just guard.

Let me also think: should set_cell_value recompute even if input value unchanged? If new == current, nothing changes, no callbacks. Good, I guard with `if (c->value == new_value) return;`.

But wait — what if the input value is set to the same value but there are callbacks? The spec says "Call a cell's callbacks when the cell's value in a new stable state has changed from the previous stable state." So no change = no callback. Good.

Let me finalize.

Let me write the complete react.c:

```c
#include "react.h"
#include <stdlib.h>

typedef enum {
    CELL_INPUT,
    CELL_COMPUTE1,
    CELL_COMPUTE2
} cell_type;

struct callback {
    callback_id id;
    void *user;
    callback cb;
    struct callback *next;
};

struct cell {
    cell_type type;
    int value;
    int prev_value;

    struct cell **inputs;
    size_t input_count;
    size_t input_cap;

    struct cell **outputs;
    size_t output_count;
    size_t output_cap;

    compute1 fn1;
    compute2 fn2;

    struct callback *callbacks;
    callback_id next_cb_id;

    struct reactor *reactor;
};

struct reactor {
    struct cell **cells;
    size_t count;
    size_t cap;
};

// ---- helpers ----

static void vec_push(struct cell ***arr, size_t *n, size_t *cap, struct cell *v) {
    if (*n == *cap) {
        *cap = *cap ? *cap * 2 : 4;
        *arr = realloc(*arr, *cap * sizeof(**arr));
    }
    (*arr)[(*n)++] = v;
}

static void add_dep(struct cell *parent, struct cell *child) {
    vec_push(&child->inputs, &child->input_count, &child->input_cap, parent);
    vec_push(&parent->outputs, &parent->output_count, &parent->output_cap, child);
}

static void reactor_add_cell(struct reactor *r, struct cell *c) {
    vec_push(&r->cells, &r->count, &r->cap, c);
}

static int recompute_cell(struct cell *c) {
    if (c->type == CELL_COMPUTE1) {
        return c->fn1(c->inputs[0]->value);
    }
    if (c->type == CELL_COMPUTE2) {
        return c->fn2(c->inputs[0]->value, c->inputs[1]->value);
    }
    return c->value;
}

// ---- public API ----

struct reactor *create_reactor(void) {
    return calloc(1, sizeof(struct reactor));
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (size_t i = 0; i < r->count; i++) {
        struct cell *c = r->cells[i];
        struct callback *cb = c->callbacks;
        while (cb) {
            struct callback *nx = cb->next;
            free(cb);
            cb = nx;
        }
        free(c->inputs);
        free(c->outputs);
        free(c);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(*c));
    c->type = CELL_INPUT;
    c->value = initial_value;
    c->prev_value = initial_value;
    c->reactor = r;
    react... wait
}
```

Let me finish the create functions and set.

Actually let me write cleanly.

For set_cell_value, I'll write with dynamic queue and changes.

Let me write the changes struct:
```c
struct change {
    struct cell *cell;
    int value;
};
```

Dynamic for both.

Let me write set_cell_value:

```c
void set_cell_value(struct cell *c, int new_value) {
    if (!c || c->type != CELL_INPUT) return;
    if (c->value == new_value) return;

    struct reactor *r = c->reactor;

    struct cell **queue = NULL;
    size_t qcap = 0, qhead = 0, qtail = 0;
    struct change *changes = NULL;
    size_t chcap = 0, nch = 0;

    struct change *push_change = ... // inline

    c->prev_value = c->value;
    c->value = new_value;

    // push input
    if (qtail == qcap) { qcap = 16; queue = malloc(qcap*sizeof*); }
    queue[qtail++] = c;

    while (qhead < qtail) {
        struct cell *cur = queue[qhead++];
        for (size_t i = 0; i < cur->output_count; i++) {
            struct cell *out = cur->outputs[i];
            int nv = recompute_cell(out);
            if (nv != out->prev_value) {
                out->prev_value = nv;
                // push change
                if (nch == chcap) { chcap = chcap ? chcap*2 : 16; changes = realloc(changes, chcap*sizeof*); }
                changes[nch].cell = out;
                changes[nch].value = nv;
                nch++;
                // push to queue
                if (qtail == qcap) { qcap *= 2; queue = realloc(queue, qcap*sizeof*); }
                queue[qtail++] = out;
            }
        }
    }

    // fire (dedupe, last wins)
    for (long i = (long)nch - 1; i >= 0; i--) {
        struct change *ch = &changes[i];
        int fired = 0;
        for (long j = i - 1; j >= 0; j--) {
            if (changes[j].cell == ch->cell) { fired = 1; break; }
        }
        if (fired) continue;
        struct callback *cb = ch->cell->callbacks;
        while (cb) {
            cb->cb(cb->user, ch->value);
            cb = cb->next;
        }
    }

    free(queue);
    free(changes);
}
```

This works. Let me assemble the complete file.

Wait, I should double check: the input cell's prev_value is set to old value, value to new. It will be in changes? No — the input is not added to changes (only compute outputs are). But I need to fire callbacks for the input too!

In my current logic, only compute outputs are added to `changes`. The input cell is in the queue but not in changes. So its callbacks won't fire.

I need to add the input to changes as well. Let me add the input to changes before the loop.

```c
c->prev_value = c->value_old;
c->value = new_value;
// add input to changes
push_change(c, new_value);
queue push c;
```

Let me incorporate.

Actually, let me restructure to always push input to changes.

Let me write final version.

Let me reconsider memory: queue and changes dynamic. Good.

Let me also make sure I don't free twice etc.

Also, `create_compute2_cell`.

Let me write the complete file now.

I'll be careful with the code.

Let me also reconsider: what if a compute cell has no change but is triggered — we don't add to changes, don't enqueue. Correct.

Edge: input change that results in no compute changes (e.g., idempotent function). Then only input in changes, input callbacks fire. Good.

Let me write.

Actually, I realize I should double check the dedup loop handles the input correctly. The input is changes[0] (pushed first). Then compute cells appended. Dedup from end. Input at index 0, will be fired unless duplicated (won't be). Good.

Let me finalize.

I'll write react.c fully.

Let me make sure includes and everything compile.

Final react.c:

I'll write it out completely.