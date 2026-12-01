Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

My design:
- **Reactor** holds a list of cells in creation order (which is a valid topological order since dependencies are always created before dependents).
- **Cells** store their value, whether they're inputs, and (for compute cells) the function + inputs.
- **Propagation**: on `set_cell_value`, recompute all compute cells in topological order (each computed once from finalized dependencies → correct stable state), track which changed, then fire callbacks.

Let me verify the key correctness points:
- Topological order guarantees each compute cell sees final dependency values when computed.
- Comparing before/after value per cell correctly captures "changed from previous stable state."
- Lazy deletion for callbacks (via `active` flag) avoids index issues during firing.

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

static struct cell *cell_add(struct reactor *r, struct cell *c) {
    if (r->n_cells == r->cap_cells) {
        int newcap = r->cap_cells ? r->cap_cells * 2 : 4;
        struct cell **nc = realloc(r->cells, newcap * sizeof(*nc));
        if (!nc) return NULL;
        r->cells = nc;
        r->cap_cells = newcap;
    }
    r->cells[r->n_cells++] = c;
    return c;
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    if (!r) return NULL;
    struct cell *c = calloc(1, sizeof(*c));
    if (!c) return NULL;
    c->r = r;
    c->value = initial_value;
    c->is_input = 1;
    return cell_add(r, c) ? c : NULL;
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
    return cell_add(r, c) ? c : NULL;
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
    return cell_add(r, c) ? c : NULL;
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
    // Each cell is computed exactly once using finalized dependency values,
    // yielding the new stable state.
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

    // Fire callbacks for cells whose value changed in this update.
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

**Explanation of key design decisions:**

1. **Topological order via creation order**: Since a compute cell's inputs must exist before it can be created, appending cells in creation order produces a valid topological sort. This makes propagation trivial and provably correct—each compute cell is evaluated once, after all its dependencies.

2. **Single recomputation per set**: Because of topo ordering, each compute cell's value is computed exactly once per `set_cell_value`, using already-finalized dependency values. Comparing against the stored value correctly detects a change from the previous stable state to the new stable state.

3. **Early return on unchanged input**: If the input value is identical, nothing can change, so no callbacks fire.

4. **Two-phase update**: First propagate to reach a stable state, then fire callbacks—matching the spec's "in a new stable state has changed" semantics.

5. **Lazy callback deletion**: `remove_callback` marks callbacks inactive rather than shifting the array, which keeps callback firing safe even if a callback removes others during the batch.