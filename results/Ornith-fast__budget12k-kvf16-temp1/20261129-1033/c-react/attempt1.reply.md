Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

My approach:
- Each cell tracks its dependencies; compute cells recompute from dependencies
- On `set_cell_value`, I perform a topological sort and recompute all compute cells in dependency order
- Callbacks fire only when a compute cell's value actually changes from its previous stable state
- I maintain a per-reactor callback ID counter

```c
#include "react.h"
#include <stdlib.h>

struct callback {
    int id;
    void *data;
    callback func;
    int active;
};

struct cell {
    struct reactor *reactor;
    int idx;
    int value;
    int is_input;

    compute1 func1;
    compute2 func2;

    struct cell **deps;
    int dep_count;
    int dep_capacity;

    struct callback **callbacks;
    int callback_count;
    int callback_capacity;
};

struct reactor {
    struct cell **cells;
    int cell_count;
    int cell_capacity;
    int callback_id_counter;
};

static void push_cell(struct cell ***arr, int *count, int *capacity, struct cell *c) {
    if (*count == *capacity) {
        *capacity = *capacity ? *capacity * 2 : 4;
        *arr = realloc(*arr, (size_t)*capacity * sizeof(struct cell *));
    }
    (*arr)[(*count)++] = c;
}

static void push_callback(struct callback ***arr, int *count, int *capacity, struct callback *cb) {
    if (*count == *capacity) {
        *capacity = *capacity ? *capacity * 2 : 4;
        *arr = realloc(*arr, (size_t)*capacity * sizeof(struct callback *));
    }
    (*arr)[(*count)++] = cb;
}

static int compute_cell_value(struct cell *cell) {
    if (cell->func1) {
        return cell->func1(cell->deps[0]->value);
    }
    return cell->func2(cell->deps[0]->value, cell->deps[1]->value);
}

static void topo_visit(struct reactor *r, int idx, struct cell **order, int *order_count, int *state) {
    if (state[idx] != 0) {
        return;
    }
    state[idx] = 1;
    struct cell *cell = r->cells[idx];
    for (int j = 0; j < cell->dep_count; j++) {
        topo_visit(r, cell->deps[j]->idx, order, order_count, state);
    }
    order[(*order_count)++] = cell;
}

static void fire_callbacks(struct cell *cell, int newval) {
    for (int i = 0; i < cell->callback_count; i++) {
        struct callback *cb = cell->callbacks[i];
        if (cb->active) {
            cb->func(cb->data, newval);
        }
    }
}

struct reactor *create_reactor(void) {
    return calloc(1, sizeof(struct reactor));
}

void destroy_reactor(struct reactor *r) {
    if (!r) {
        return;
    }
    for (int i = 0; i < r->cell_count; i++) {
        struct cell *c = r->cells[i];
        for (int j = 0; j < c->callback_count; j++) {
            free(c->callbacks[j]);
        }
        free(c->callbacks);
        free(c->deps);
        free(c);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(struct cell));
    if (!c) {
        return NULL;
    }
    c->reactor = r;
    c->idx = r->cell_count;
    c->value = initial_value;
    c->is_input = 1;
    push_cell(&r->cells, &r->cell_count, &r->cell_capacity, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in1, compute1 func) {
    struct cell *c = calloc(1, sizeof(struct cell));
    if (!c) {
        return NULL;
    }
    c->reactor = r;
    c->idx = r->cell_count;
    c->func1 = func;
    push_cell(&r->cells, &r->cell_count, &r->cell_capacity, c);
    push_cell(&c->deps, &c->dep_count, &c->dep_capacity, in1);
    c->value = func(in1->value);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2, compute2 func) {
    struct cell *c = calloc(1, sizeof(struct cell));
    if (!c) {
        return NULL;
    }
    c->reactor = r;
    c->idx = r->cell_count;
    c->func2 = func;
    push_cell(&r->cells, &r->cell_count, &r->cell_capacity, c);
    push_cell(&c->deps, &c->dep_count, &c->dep_capacity, in1);
    push_cell(&c->deps, &c->dep_count, &c->dep_capacity, in2);
    c->value = func(in1->value, in2->value);
    return c;
}

int get_cell_value(struct cell *cell) {
    return cell->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (!c->is_input) {
        return;
    }
    struct reactor *r = c->reactor;

    c->value = new_value;

    int n = r->cell_count;
    struct cell **order = malloc((size_t)n * sizeof(struct cell *));
    int *state = calloc((size_t)n, sizeof(int));
    int order_count = 0;

    for (int i = 0; i < n; i++) {
        if (state[i] == 0) {
            topo_visit(r, i, order, &order_count, state);
        }
    }

    for (int i = 0; i < order_count; i++) {
        struct cell *cell = order[i];
        if (!cell->is_input) {
            int newval = compute_cell_value(cell);
            if (newval != cell->value) {
                fire_callbacks(cell, newval);
            }
            cell->value = newval;
        }
    }

    free(order);
    free(state);
}

callback_id add_callback(struct cell *cell, void *data, callback cb) {
    struct reactor *r = cell->reactor;
    if (cell->callback_count == cell->callback_capacity) {
        push_callback(&cell->callbacks, &cell->callback_count, &cell->callback_capacity, NULL);
    }
    struct callback *c = malloc(sizeof(struct callback));
    if (!c) {
        return -1;
    }
    c->id = r->callback_id_counter++;
    c->data = data;
    c->func = cb;
    c->active = 1;
    cell->callbacks[cell->callback_count++] = c;
    return c->id;
}

void remove_callback(struct cell *cell, callback_id id) {
    for (int i = 0; i < cell->callback_count; i++) {
        if (cell->callbacks[i]->id == id) {
            cell->callbacks[i]->active = 0;
            return;
        }
    }
}
```

**react.h** — this header is complete and requires no changes:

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
- **Topological propagation**: `set_cell_value` reorders all cells so dependencies are recomputed before dependents, guaranteeing a correct new stable state in one pass.
- **Change detection**: callbacks only fire when a compute cell's recomputed value differs from its current value (which holds the previous stable value since a single `set` fully resolves the graph before returning).
- **Single callback per change**: each cell is visited once per propagation, so callbacks never fire multiple times for one change, even through diamond dependencies.
- **Lifecycle**: cells and callbacks are freed in `destroy_reactor`; removed callbacks are marked inactive rather than immediately freed to keep IDs stable.