Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

Let me design the solution:
- **Reactor** holds all cells
- **Cells** track value, dependencies (inputs), dependents (outputs), and callbacks
- **Propagation** uses a worklist (BFS) to recompute affected cells until stable
- **Callbacks** fire only for compute cells whose value actually changed

```c
path/react.c
```

```c
#include "react.h"
#include <stdlib.h>

struct cb {
    callback_id id;
    void *data;
    callback cb;
};

struct cell {
    int value;
    int is_input;

    struct cell *in1;
    struct cell *in2;
    int (*compute)(int, int);

    struct cell **outs;
    int num_outs;
    int cap_outs;

    struct cb **cbs;
    int num_cbs;
    int cap_cbs;

    int dirty;

    struct reactor *r;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int cap_cells;

    int cb_id_counter;
};

static struct cell *new_cell(struct reactor *r, int is_input) {
    struct cell *c = calloc(1, sizeof(struct cell));
    if (!c) return NULL;
    c->r = r;
    c->is_input = is_input;

    if (r->num_cells == r->cap_cells) {
        int newcap = r->cap_cells ? r->cap_cells * 2 : 8;
        struct cell **nc = realloc(r->cells, sizeof(struct cell *) * newcap);
        if (!nc) { free(c); return NULL; }
        r->cells = nc;
        r->cap_cells = newcap;
    }
    r->cells[r->num_cells++] = c;
    return c;
}

static void add_output(struct cell *parent, struct cell *child) {
    if (parent->num_outs == parent->cap_outs) {
        int newcap = parent->cap_outs ? parent->cap_outs * 2 : 4;
        struct cell **nc = realloc(parent->outs, sizeof(struct cell *) * newcap);
        if (!nc) return;
        parent->outs = nc;
        parent->cap_outs = newcap;
    }
    parent->outs[parent->num_outs++] = child;
}

struct reactor *create_reactor(void) {
    return calloc(1, sizeof(struct reactor));
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = new_cell(r, 1);
    if (!c) return NULL;
    c->value = initial_value;
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in1, compute1 f1) {
    struct cell *c = new_cell(r, 0);
    if (!c) return NULL;
    c->in1 = in1;
    c->in2 = NULL;
    c->compute = (int (*)(int, int))(void)f1;
    add_output(in1, c);
    c->value = f1(in1->value);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2,
                                  compute2 f2) {
    struct cell *c = new_cell(r, 0);
    if (!c) return NULL;
    c->in1 = in1;
    c->in2 = in2;
    c->compute = (int (*)(int, int))(void)f2;
    add_output(in1, c);
    add_output(in2, c);
    c->value = f2(in1->value, in2->value);
    return c;
}

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (!c->is_input) return;
    if (c->value == new_value) return;
    c->value = new_value;

    struct reactor *r = c->r;

    int cap = 8;
    struct cell **wl = malloc(sizeof(struct cell *) * cap);
    if (!wl) return;
    int len = 0;

    c->dirty = 1;
    wl[len++] = c;

    while (len > 0) {
        struct cell *cur = wl[--len];
        for (int i = 0; i < cur->num_outs; i++) {
            struct cell *out = cur->outs[i];
            int nv = out->compute(out->in1->value, out->in2->value);
            if (nv != out->value) {
                out->value = nv;
                out->dirty = 1;
                if (len == cap) {
                    cap *= 2;
                    struct cell **nw = realloc(wl, sizeof(struct cell *) * cap);
                    if (!nw) return;
                    wl = nw;
                }
                wl[len++] = out;
            }
        }
    }

    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (!cell->is_input && cell->dirty) {
            cell->dirty = 0;
            int j = 0;
            while (j < cell->num_cbs) {
                struct cb *cb = cell->cbs[j];
                cb->cb(cb->data, cell->value);
                if (j < cell->num_cbs && cell->cbs[j] == cb) {
                    j++;
                }
            }
        }
    }

    free(wl);
}

callback_id add_callback(struct cell *c, void *data, callback cb) {
    if (c->is_input) return -1;
    callback_id id = c->r->cb_id_counter++;
    if (c->num_cbs == c->cap_cbs) {
        int newcap = c->cap_cbs ? c->cap_cbs * 2 : 4;
        struct cb **nc = realloc(c->cbs, sizeof(struct cb *) * newcap);
        if (!nc) return -1;
        c->cbs = nc;
        c->cap_cbs = newcap;
    }
    struct cb *entry = calloc(1, sizeof(struct cb));
    if (!entry) return -1;
    entry->id = id;
    entry->data = data;
    entry->cb = cb;
    c->cbs[c->num_cbs++] = entry;
    return id;
}

void remove_callback(struct cell *c, callback_id id) {
    for (int i = 0; i < c->num_cbs; i++) {
        if (c->cbs[i]->id == id) {
            free(c->cbs[i]);
            for (int j = i; j < c->num_cbs - 1; j++) {
                c->cbs[j] = c->cbs[j + 1];
            }
            c->num_cbs--;
            return;
        }
    }
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        for (int j = 0; j < c->num_cbs; j++) {
            free(c->cbs[j]);
        }
        free(c->cbs);
        free(c->outs);
        free(c);
    }
    free(r->cells);
    free(r);
}
```