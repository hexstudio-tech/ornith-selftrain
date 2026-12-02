Looking at this task, I need to implement a reactive system with:
- Reactors containing cells
- Input cells (settable) and compute cells (derived)
- Value propagation to a stable state
- Change callbacks that fire when a compute cell's value changes between stable states

My approach: maintain a dependency graph (each cell tracks its deps and dependents), and on value change, compute a topological order and recompute cells in that order, firing callbacks only when values actually change.

react.c
```c
#include "react.h"
#include <stdlib.h>

typedef enum {
    CELL_INPUT,
    CELL_COMPUTE1,
    CELL_COMPUTE2
} cell_type;

struct callback_entry {
    callback_id id;
    void *data;
    callback cb;
};

struct cell {
    struct reactor *reactor;
    int index;
    int value;
    cell_type type;

    struct cell **deps;
    int num_deps;
    int cap_deps;

    struct cell **dependents;
    int num_dependents;
    int cap_dependents;

    compute1 fn1;
    compute2 fn2;

    struct callback_entry *callbacks;
    int num_callbacks;
    int cap_callbacks;
    callback_id next_id;
};

/* ---- dynamic array helpers ---- */

static void reactor_add_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->capacity) {
        r->capacity = r->capacity ? r->capacity * 2 : 8;
        r->cells = realloc(r->cells, (size_t)r->capacity * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
}

static void cell_add_dep(struct cell *c, struct cell *d) {
    if (c->num_deps == c->cap_deps) {
        c->cap_deps = c->cap_deps ? c->cap_deps * 2 : 4;
        c->deps = realloc(c->deps, (size_t)c->cap_deps * sizeof(struct cell *));
    }
    c->deps[c->num_deps++] = d;

    if (d->num_dependents == d->cap_dependents) {
        d->cap_dependents = d->cap_dependents ? d->cap_dependents * 2 : 4;
        d->dependents = realloc(d->dependents, (size_t)d->cap_dependents * sizeof(struct cell *));
    }
    d->dependents[d->num_dependents++] = c;
}

/* ---- topological ordering ---- */

static void dfs_topo(struct cell *c, int *state, struct cell **order, int *count) {
    int idx = c->index;
    if (state[idx] != 0) {      /* 0 = white, 1/2 = visited (handles cycles) */
        return;
    }
    state[idx] = 1;
    for (int i = 0; i < c->num_deps; i++) {
        dfs_topo(c->deps[i], state, order, count);
    }
    state[idx] = 2;
    order[(*count)++] = c;
}

static void compute_order(struct reactor *r, struct cell **order) {
    int *state = calloc((size_t)r->num_cells, sizeof(int));
    int count = 0;
    for (int i = 0; i < r->num_cells; i++) {
        if (state[i] == 0) {
            dfs_topo(r->cells[i], state, order, &count);
        }
    }
    free(state);
}

/* ---- callbacks ---- */

static void fire_callbacks(struct cell *c) {
    struct callback_entry *snap = malloc(sizeof(struct callback_entry) * (c->num_callbacks ? c->num_callbacks : 1));
    for (int i = 0; i < c->num_callbacks; i++) {
        snap[i] = c->callbacks[i];
    }
    for (int i = 0; i < c->num_callbacks; i++) {
        snap[i].cb(snap[i].data, c->value);
    }
    free(snap);
}

static void recompute(struct cell *c) {
    int new_val;
    if (c->type == CELL_COMPUTE1) {
        new_val = c->fn1(c->deps[0]->value);
    } else {
        new_val = c->fn2(c->deps[0]->value, c->deps[1]->value);
    }
    if (c->value != new_val) {
        c->value = new_val;
        fire_callbacks(c);
    }
}

static void propagate(struct cell *changed) {
    struct reactor *r = changed->reactor;
    struct cell **order = malloc(sizeof(struct cell *) * (r->num_cells ? r->num_cells : 1));
    compute_order(r, order);
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = order[i];
        if (c->type != CELL_INPUT) {
            recompute(c);
        }
    }
    free(order);
}

/* ---- public API ---- */

struct reactor *create_reactor(void) {
    return calloc(1, sizeof(struct reactor));
}

void destroy_reactor(struct reactor *r) {
    if (!r) {
        return;
    }
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        free(c->deps);
        free(c->dependents);
        free(c->callbacks);
        free(c);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->value = initial_value;
    c->type = CELL_INPUT;
    reactor_add_cell(r, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 fn) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->type = CELL_COMPUTE1;
    c->fn1 = fn;
    cell_add_dep(c, in);
    c->value = fn(in->value);
    reactor_add_cell(r, c);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2, compute2 fn) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->type = CELL_COMPUTE2;
    c->fn2 = fn;
    cell_add_dep(c, in1);
    cell_add_dep(c, in2);
    c->value = fn(in1->value, in2->value);
    reactor_add_cell(r, c);
    return c;
}

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (c->type != CELL_INPUT) {
        return;
    }
    if (c->value == new_value) {
        return;
    }
    c->value = new_value;
    propagate(c);
}

callback_id add_callback(struct cell *c, void *data, callback cb) {
    if (c->num_callbacks == c->cap_callbacks) {
        c->cap_callbacks = c->cap_callbacks ? c->cap_callbacks * 2 : 4;
        c->callbacks = realloc(c->callbacks, (size_t)c->cap_callbacks * sizeof(struct callback_entry));
    }
    callback_id id = c->next_id++;
    c->callbacks[c->num_callbacks++] = (struct callback_entry){ id, data, cb };
    return id;
}

void remove_callback(struct cell *c, callback_id id) {
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i].id == id) {
            c->callbacks[i] = c->callbacks[c->num_callbacks - 1];
            c->num_callbacks--;
            return;
        }
    }
}
```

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