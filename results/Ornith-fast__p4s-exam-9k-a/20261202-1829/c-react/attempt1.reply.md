Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

My design:
- Each cell tracks its reverse-dependencies (cells that depend on it) so I can find affected cells on change.
- On `set_cell_value`, I do a DFS to collect affected cells in topological order (post-order + reverse), recompute them once, and fire callbacks only for cells whose value actually changed.
- A generation counter on the reactor serves as the "visited" marker to avoid clearing state between propagations.

react.c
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
    dep_t *deps;        /* cells that depend on this cell */
    cb_t *callbacks;
    long visited_gen;   /* generation in which this cell was visited */
    struct cell *next;  /* link in reactor's cell list */
};

struct reactor {
    struct cell *cells;
    callback_id next_cb_id;
    long generation;
};

/* ---- dependency helpers ---- */

static void add_dep(struct cell *depender, struct cell *dependent) {
    for (dep_t *d = depender->deps; d; d = d->next) {
        if (d->dependent == dependent) return;
    }
    dep_t *nd = malloc(sizeof(dep_t));
    if (!nd) exit(1);
    nd->dependent = dependent;
    nd->next = depender->deps;
    depender->deps = nd;
}

static void free_deps(struct cell *c) {
    dep_t *p = c->deps;
    while (p) {
        dep_t *n = p->next;
        free(p);
        p = n;
    }
    c->deps = NULL;
}

/* ---- propagation ---- */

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
        ctx->items = realloc(ctx->items, (size_t)ctx->cap * sizeof(struct cell *));
        if (!ctx->items) exit(1);
    }
    ctx->items[ctx->count++] = cell;
}

static void propagate(struct cell *start) {
    struct reactor *r = start->reactor;
    r->generation++;
    prop_ctx ctx = { r, NULL, 0, 0 };
    prop_visit(start, &ctx);

    /* ctx.items is in post-order; iterate in reverse for topological order
       (dependencies before dependents). */
    for (int i = ctx.count - 1; i >= 0; i--) {
        struct cell *c = ctx.items[i];
        if (c->type == INPUT) continue;  /* already updated */

        int old = c->value;
        int nv;
        if (c->type == COMPUTE1) {
            nv = c->compute1_fn(c->inputs[0]->value);
        } else {
            nv = c->compute2_fn(c->inputs[0]->value, c->inputs[1]->value);
        }
        c->value = nv;

        if (nv != old) {
            for (cb_t *cb = c->callbacks; cb; cb = cb->next) {
                cb->fn(cb->user_data, c->value);
            }
        }
    }
    free(ctx.items);
}

/* ---- reactor lifecycle ---- */

struct reactor *create_reactor(void) {
    struct reactor *r = malloc(sizeof(struct reactor));
    if (!r) exit(1);
    r->cells = NULL;
    r->next_cb_id = 1;
    r->generation = 0;
    return r;
}

void destroy_reactor(struct reactor *r) {
    struct cell *c = r->cells;
    while (c) {
        struct cell *next = c->next;
        cb_t *cb = c->callbacks;
        while (cb) {
            cb_t *n = cb->next;
            free(cb);
            cb = n;
        }
        free_deps(c);
        free(c);
        c = next;
    }
    free(r);
}

/* ---- cell creation ---- */

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = malloc(sizeof(struct cell));
    if (!c) exit(1);
    c->value = initial_value;
    c->type = INPUT;
    c->reactor = r;
    c->inputs[0] = NULL;
    c->inputs[1] = NULL;
    c->compute1_fn = NULL;
    c->compute2_fn = NULL;
    c->deps = NULL;
    c->callbacks = NULL;
    c->visited_gen = 0;
    c->next = r->cells;
    r->cells = c;
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 fn) {
    struct cell *c = malloc(sizeof(struct cell));
    if (!c) exit(1);
    c->value = fn(in->value);
    c->type = COMPUTE1;
    c->reactor = r;
    c->inputs[0] = in;
    c->inputs[1] = NULL;
    c->compute1_fn = fn;
    c->compute2_fn = NULL;
    c->deps = NULL;
    c->callbacks = NULL;
    c->visited_gen = 0;
    add_dep(in, c);
    c->next = r->cells;
    r->cells = c;
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1,
                                  struct cell *in2, compute2 fn) {
    struct cell *c = malloc(sizeof(struct cell));
    if (!c) exit(1);
    c->value = fn(in1->value, in2->value);
    c->type = COMPUTE2;
    c->reactor = r;
    c->inputs[0] = in1;
    c->inputs[1] = in2;
    c->compute1_fn = NULL;
    c->compute2_fn = fn;
    c->deps = NULL;
    c->callbacks = NULL;
    c->visited_gen = 0;
    add_dep(in1, c);
    if (in2 != in1) add_dep(in2, c);
    c->next = r->cells;
    r->cells = c;
    return c;
}

/* ---- access / mutation ---- */

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (c->value == new_value) return;
    c->value = new_value;
    propagate(c);
}

/* ---- callbacks ---- */

callback_id add_callback(struct cell *c, void *user_data, callback cb) {
    cb_t *n = malloc(sizeof(cb_t));
    if (!n) exit(1);
    n->user_data = user_data;
    n->fn = cb;
    n->id = c->reactor->next_cb_id++;
    n->next = c->callbacks;
    c->callbacks = n;
    return n->id;
}

void remove_callback(struct cell *c, callback_id id) {
    cb_t **pp = &c->callbacks;
    while (*pp) {
        if ((*pp)->id == id) {
            cb_t *old = *pp;
            *pp = old->next;
            free(old);
            return;
        }
        pp = &(*pp)->next;
    }
}
```

react.h (unchanged)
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