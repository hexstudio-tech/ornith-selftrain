Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

My design:
- **reactor**: holds a list of all cells
- **cell**: stores value, type, compute function/inputs, source dependencies, reverse dependencies (for propagation), and callbacks
- **propagation**: on input change, DFS to find affected cells in topological order, recompute each once, fire callbacks for cells whose final value changed

```c
#include "react.h"
#include <stdlib.h>

enum cell_type { INPUT, COMPUTE1, COMPUTE2 };

struct dep {
    struct cell *cell;
    struct dep *next;
};

struct cb {
    callback_id id;
    void *u;
    callback func;
    struct cb *next;
};

struct cell {
    int value;
    struct reactor *reactor;
    enum cell_type type;

    compute1 c1;
    compute2 c2;
    struct cell *in1;
    struct cell *in2;

    struct dep *sources;
    struct dep *rdeps;

    callback_id next_cb_id;
    struct cb *callbacks;

    int visited;
};

struct reactor {
    struct cell **cells;
    size_t num_cells;
    size_t cap_cells;
};

static void add_cell_to_reactor(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->cap_cells) {
        r->cap_cells = r->cap_cells ? r->cap_cells * 2 : 8;
        r->cells = realloc(r->cells, r->cap_cells * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
}

static void add_dep(struct cell *depender, struct cell *source) {
    struct dep *d = malloc(sizeof(*d));
    d->cell = source;
    d->next = depender->sources;
    depender->sources = d;

    struct dep *rd = malloc(sizeof(*rd));
    rd->cell = depender;
    rd->next = source->rdeps;
    source->rdeps = rd;
}

static int compute_cell(struct cell *c) {
    if (c->type == COMPUTE1) return c->c1(c->in1->value);
    if (c->type == COMPUTE2) return c->c2(c->in1->value, c->in2->value);
    return c->value;
}

struct reactor *create_reactor(void) {
    return calloc(1, sizeof(struct reactor));
}

static void free_cell(struct cell *c) {
    struct dep *d = c->sources;
    while (d) {
        struct dep *n = d->next;
        free(d);
        d = n;
    }
    d = c->rdeps;
    while (d) {
        struct dep *n = d->next;
        free(d);
        d = n;
    }
    struct cb *cb = c->callbacks;
    while (cb) {
        struct cb *n = cb->next;
        free(cb);
        cb = n;
    }
    free(c);
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (size_t i = 0; i < r->num_cells; i++) {
        free_cell(r->cells[i]);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->type = INPUT;
    c->value = initial_value;
    c->next_cb_id = 1;
    add_cell_to_reactor(r, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in1, compute1 f) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->type = COMPUTE1;
    c->c1 = f;
    c->in1 = in1;
    c->next_cb_id = 1;
    add_dep(c, in1);
    c->value = compute_cell(c);
    add_cell_to_reactor(r, c);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2, compute2 f) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->type = COMPUTE2;
    c->c2 = f;
    c->in1 = in1;
    c->in2 = in2;
    c->next_cb_id = 1;
    add_dep(c, in1);
    add_dep(c, in2);
    c->value = compute_cell(c);
    add_cell_to_reactor(r, c);
    return c;
}

int get_cell_value(struct cell *c) {
    return c->value;
}

typedef struct {
    struct cell **order;
    int count;
} dfs_ctx;

static void dfs(struct cell *cell, dfs_ctx *ctx) {
    cell->visited = 1;
    for (struct dep *d = cell->rdeps; d; d = d->next) {
        if (!d->cell->visited) {
            dfs(d->cell, ctx);
        }
    }
    ctx->order[ctx->count++] = cell;
}

static void fire_callbacks(struct cell *c, int new_value) {
    for (struct cb *cb = c->callbacks; cb; cb = cb->next) {
        cb->func(cb->u, new_value);
    }
}

void set_cell_value(struct cell *c, int new_value) {
    if (c->value == new_value) return;
    c->value = new_value;

    int n = c->reactor->num_cells;
    struct cell **order = malloc((size_t)n * sizeof(struct cell *));
    dfs_ctx ctx = { order, 0 };
    dfs(c, &ctx);

    /* order holds post-order (dependents first); iterate reversed
       to process sources before dependents (topological order). */
    for (int i = ctx.count - 1; i >= 0; i--) {
        struct cell *cc = order[i];
        if (cc->type == INPUT) continue;
        int old = cc->value;
        int nv = compute_cell(cc);
        if (nv != old) {
            cc->value = nv;
            fire_callbacks(cc, nv);
        }
    }

    for (int i = 0; i < ctx.count; i++) {
        order[i]->visited = 0;
    }
    free(order);
}

callback_id add_callback(struct cell *c, void *u, callback func) {
    struct cb *cb = malloc(sizeof(*cb));
    cb->id = c->next_cb_id++;
    cb->u = u;
    cb->func = func;
    cb->next = c->callbacks;
    c->callbacks = cb;
    return cb->id;
}

void remove_callback(struct cell *c, callback_id id) {
    struct cb **pp = &c->callbacks;
    while (*pp) {
        if ((*pp)->id == id) {
            struct cb *tmp = *pp;
            *pp = tmp->next;
            free(tmp);
            return;
        }
        pp = &(*pp)->next;
    }
}
```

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

Key design decisions:

1. **Dependency tracking**: Each compute cell keeps a `sources` list (cells it reads) and each cell keeps an `rdeps` list (cells that read from it). This lets propagation reach exactly the affected cells.

2. **Topological propagation**: `set_cell_value` does a DFS following reverse-dependencies to collect affected cells in post-order, then processes them in reverse (topological) order. Each compute cell is recomputed exactly once, guaranteeing a correct stable state for a DAG.

3. **Callback semantics**: A callback fires only when a compute cell's value actually differs from its previous stable state, with the new value. Callbacks fire during propagation in topological order (sources before dependents).

4. **No-op optimization**: If the new input value equals the current value, nothing propagates.

5. **Memory**: `destroy_reactor` frees every cell along with its dependency links, callbacks, and the reactor's cell array.