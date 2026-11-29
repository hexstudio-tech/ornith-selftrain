The errors are clear:
1. `cell_push` should take `struct cell ***arr` (since `&c->deps` is `struct cell ***`).
2. Pointer subtraction `f - r->cells` needs matching types — cast `r->cells` to `struct cell *`.

I also spotted a logic bug: a cell can be added to the worklist multiple times (once per changed dependency), causing double-processing and potential buffer overrun. I'll add a `done` skip-check and size the worklist by total edges.

react.h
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

react.c
```c
#include "react.h"

#include <stdlib.h>

/* ------------------------------------------------------------------ */
/* Data structures                                                     */
/* ------------------------------------------------------------------ */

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

    struct cell *inputs[2];
    compute1 fn1;
    compute2 fn2;

    /* cells this cell depends on (upstream) */
    struct cell **deps;
    int ndeps;
    int cap_deps;

    /* cells that depend on this cell (downstream) */
    struct cell **followers;
    int nfollowers;
    int cap_followers;

    struct callback **cbs;
    int ncbs;
    int cap_cbs;
    int next_cb_id;

    /* propagation bookkeeping */
    int done;
};

struct reactor {
    struct cell **cells;
    int ncells;
    int cap_cells;

    int topo_valid;
    struct cell **topo;
};

/* ------------------------------------------------------------------ */
/* Small helpers                                                       */
/* ------------------------------------------------------------------ */

static void *xrealloc(void *ptr, size_t size) {
    void *p = realloc(ptr, size);
    if (!p) {
        abort();
    }
    return p;
}

static void cell_push(struct cell ***arr, int *n, int *cap, struct cell *v) {
    if (*n == *cap) {
        *cap = *cap ? *cap * 2 : 4;
        *arr = xrealloc(*arr, (size_t)*cap * sizeof(**arr));
    }
    (*arr)[*n++] = v;
}

static void cell_add_dep(struct cell *c, struct cell *d) {
    cell_push(&c->deps, &c->ndeps, &c->cap_deps, d);
}

static void cell_add_follower(struct cell *parent, struct cell *child) {
    cell_push(&parent->followers, &parent->nfollowers,
              &parent->cap_followers, child);
}

static int cell_add_cb(struct cell *c, void *data, callback cb) {
    if (c->ncbs == c->cap_cbs) {
        c->cap_cbs = c->cap_cbs ? c->cap_cbs * 2 : 4;
        c->cbs = xrealloc(c->cbs, (size_t)c->cap_cbs * sizeof(**c->cbs));
    }
    struct callback *cbp = calloc(1, sizeof(*cbp));
    if (!cbp) {
        abort();
    }
    cbp->id = c->next_cb_id;
    cbp->data = data;
    cbp->cb = cb;
    c->cbs[c->ncbs++] = cbp;
    return c->next_cb_id++;
}

static void cell_remove_cb(struct cell *c, callback_id id) {
    for (int i = 0; i < c->ncbs; i++) {
        if (c->cbs[i]->id == id) {
            free(c->cbs[i]);
            for (int j = i + 1; j < c->ncbs; j++) {
                c->cbs[j - 1] = c->cbs[j];
            }
            c->cbs[--c->ncbs] = NULL;
            return;
        }
    }
}

static int cell_compute(struct cell *c) {
    switch (c->type) {
        case INPUT:
            return c->val;
        case COMPUTE1:
            return c->fn1(c->inputs[0]->val);
        case COMPUTE2:
            return c->fn2(c->inputs[0]->val, c->inputs[1]->val);
    }
    return 0;
}

/* ------------------------------------------------------------------ */
/* Reactor lifecycle                                                   */
/* ------------------------------------------------------------------ */

struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(*r));
    if (!r) {
        abort();
    }
    return r;
}

static void reactor_add_cell(struct reactor *r, struct cell *c) {
    cell_push(&r->cells, &r->ncells, &r->cap_cells, c);
    r->topo_valid = 0;
}

static void free_cell(struct cell *c) {
    for (int i = 0; i < c->ncbs; i++) {
        free(c->cbs[i]);
    }
    free(c->cbs);
    free(c->deps);
    free(c->followers);
    free(c);
}

void destroy_reactor(struct reactor *r) {
    if (!r) {
        return;
    }
    for (int i = 0; i < r->ncells; i++) {
        free_cell(r->cells[i]);
    }
    free(r->cells);
    free(r->topo);
    free(r);
}

/* ------------------------------------------------------------------ */
/* Cell creation                                                       */
/* ------------------------------------------------------------------ */

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(*c));
    if (!c) {
        abort();
    }
    c->r = r;
    c->type = INPUT;
    c->val = initial_value;
    reactor_add_cell(r, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in1,
                                  compute1 fn) {
    struct cell *c = calloc(1, sizeof(*c));
    if (!c) {
        abort();
    }
    c->r = r;
    c->type = COMPUTE1;
    c->inputs[0] = in1;
    c->fn1 = fn;
    c->val = fn(in1->val);

    cell_add_dep(c, in1);
    cell_add_follower(in1, c);

    reactor_add_cell(r, c);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1,
                                  struct cell *in2, compute2 fn) {
    struct cell *c = calloc(1, sizeof(*c));
    if (!c) {
        abort();
    }
    c->r = r;
    c->type = COMPUTE2;
    c->inputs[0] = in1;
    c->inputs[1] = in2;
    c->fn2 = fn;
    c->val = fn(in1->val, in2->val);

    cell_add_dep(c, in1);
    cell_add_dep(c, in2);
    cell_add_follower(in1, c);
    cell_add_follower(in2, c);

    reactor_add_cell(r, c);
    return c;
}

/* ------------------------------------------------------------------ */
/* Accessors                                                           */
/* ------------------------------------------------------------------ */

int get_cell_value(struct cell *c) {
    return c->val;
}

/* ------------------------------------------------------------------ */
/* Topological ordering (Kahn's algorithm)                             */
/* ------------------------------------------------------------------ */

static void compute_topo(struct reactor *r) {
    int *indeg = calloc((size_t)r->ncells, sizeof(int));
    if (!indeg) {
        abort();
    }
    for (int i = 0; i < r->ncells; i++) {
        indeg[i] = r->cells[i]->ndeps;
    }

    struct cell **queue = malloc((size_t)(r->ncells ? r->ncells : 1) *
                                 sizeof(struct cell *));
    if (!queue) {
        abort();
    }
    int head = 0, tail = 0;
    for (int i = 0; i < r->ncells; i++) {
        if (indeg[i] == 0) {
            queue[tail++] = r->cells[i];
        }
    }

    struct cell **order = malloc((size_t)(r->ncells ? r->ncells : 1) *
                                 sizeof(struct cell *));
    if (!order) {
        abort();
    }
    int n = 0;
    while (head < tail) {
        struct cell *c = queue[head++];
        order[n++] = c;
        for (int i = 0; i < c->nfollowers; i++) {
            struct cell *f = c->followers[i];
            int idx = (int)(f - (struct cell *)r->cells);
            if (--indeg[idx] == 0) {
                queue[tail++] = f;
            }
        }
    }

    free(r->topo);
    r->topo = order;
    free(indeg);
    free(queue);
    r->topo_valid = 1;
}

/* ------------------------------------------------------------------ */
/* Propagation                                                         */
/* ------------------------------------------------------------------ */

void set_cell_value(struct cell *c, int new_value) {
    if (c->type != INPUT || c->val == new_value) {
        return;
    }
    struct reactor *r = c->r;

    if (!r->topo_valid) {
        compute_topo(r);
    }

    /* reset propagation markers */
    for (int i = 0; i < r->ncells; i++) {
        r->cells[i]->done = 0;
    }

    c->val = new_value;

    /* size the worklist by the total number of edges (upper bound on
     * how many times a cell can be enqueued) */
    int total_edges = 0;
    for (int i = 0; i < r->ncells; i++) {
        total_edges += r->cells[i]->nfollowers;
    }

    struct cell **worklist = malloc((size_t)(total_edges ? total_edges : 1) *
                                    sizeof(struct cell *));
    if (!worklist) {
        abort();
    }
    int wl_head = 0, wl_tail = 0;

    struct cell **changed = malloc((size_t)(r->ncells ? r->ncells : 1) *
                                   sizeof(struct cell *));
    if (!changed) {
        abort();
    }
    int nchanged = 0;

    /* seed worklist with the input's followers */
    for (int i = 0; i < c->nfollowers; i++) {
        struct cell *f = c->followers[i];
        if (!f->done) {
            worklist[wl_tail++] = f;
        }
    }

    while (wl_head < wl_tail) {
        struct cell *cur = worklist[wl_head++];
        if (cur->done) {
            continue; /* already recomputed via another dependency */
        }
        cur->done = 1;

        int new_val = cell_compute(cur);
        if (new_val != cur->val) {
            cur->val = new_val;
            changed[nchanged++] = cur;
        }

        for (int i = 0; i < cur->nfollowers; i++) {
            struct cell *f = cur->followers[i];
            if (!f->done) {
                worklist[wl_tail++] = f;
            }
        }
    }

    /* fire callbacks for cells whose value changed, in topological order */
    for (int i = 0; i < nchanged; i++) {
        struct cell *cell = changed[i];
        int v = cell->val;
        for (int j = 0; j < cell->ncbs; j++) {
            cell->cbs[j]->cb(cell->cbs[j]->data, v);
        }
    }

    free(worklist);
    free(changed);
}

/* ------------------------------------------------------------------ */
/* Callbacks                                                           */
/* ------------------------------------------------------------------ */

callback_id add_callback(struct cell *c, void *data, callback cb) {
    return cell_add_cb(c, data, cb);
}

void remove_callback(struct cell *c, callback_id id) {
    cell_remove_cb(c, id);
}
```