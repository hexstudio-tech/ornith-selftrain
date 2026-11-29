Looking at the linker errors, all my functions are "undefined references," which means `react.c` failed to **compile** (so no object file with symbols was produced). The likely cause is that the test harness compiles with strict C flags (e.g. `-std=c99 -pedantic`), where declaring variables after statements or inside `for` loops is rejected — exactly what my original code did.

The fix is to rewrite `react.c` so every variable is declared at the start of its block and `for` loops use pre-declared counters, making it valid C89/C90/C99.

react.c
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

static void push_cell(struct cell ***arr, int *count, int *capacity, struct cell *c)
{
    if (*count == *capacity) {
        *capacity = *capacity ? *capacity * 2 : 4;
        *arr = realloc(*arr, (size_t)*capacity * sizeof(struct cell *));
    }
    (*arr)[(*count)++] = c;
}

static void push_callback(struct callback ***arr, int *count, int *capacity, struct callback *cb)
{
    if (*count == *capacity) {
        *capacity = *capacity ? *capacity * 2 : 4;
        *arr = realloc(*arr, (size_t)*capacity * sizeof(struct callback *));
    }
    (*arr)[(*count)++] = cb;
}

static int compute_cell_value(struct cell *cell)
{
    if (cell->func1) {
        return cell->func1(cell->deps[0]->value);
    }
    return cell->func2(cell->deps[0]->value, cell->deps[1]->value);
}

static void topo_visit(struct reactor *r, int idx, struct cell **order, int *order_count, int *state)
{
    int j;
    if (state[idx] != 0) {
        return;
    }
    state[idx] = 1;
    for (j = 0; j < r->cells[idx]->dep_count; j++) {
        topo_visit(r, r->cells[idx]->deps[j]->idx, order, order_count, state);
    }
    order[(*order_count)++] = r->cells[idx];
}

static void fire_callbacks(struct cell *cell, int newval)
{
    int i;
    for (i = 0; i < cell->callback_count; i++) {
        struct callback *cb = cell->callbacks[i];
        if (cb->active) {
            cb->func(cb->data, newval);
        }
    }
}

struct reactor *create_reactor(void)
{
    return calloc(1, sizeof(struct reactor));
}

void destroy_reactor(struct reactor *r)
{
    int i, j;
    if (!r) {
        return;
    }
    for (i = 0; i < r->cell_count; i++) {
        struct cell *c = r->cells[i];
        for (j = 0; j < c->callback_count; j++) {
            free(c->callbacks[j]);
        }
        free(c->callbacks);
        free(c->deps);
        free(c);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value)
{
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

struct cell *create_compute1_cell(struct reactor *r, struct cell *in1, compute1 func)
{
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

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2, compute2 func)
{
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

int get_cell_value(struct cell *cell)
{
    return cell->value;
}

void set_cell_value(struct cell *c, int new_value)
{
    struct reactor *r;
    struct cell **order;
    int *state;
    int n;
    int i;
    int order_count;
    int j;

    if (!c->is_input) {
        return;
    }
    r = c->reactor;
    c->value = new_value;

    n = r->cell_count;
    order = malloc((size_t)n * sizeof(struct cell *));
    state = calloc((size_t)n, sizeof(int));
    order_count = 0;

    for (i = 0; i < n; i++) {
        if (state[i] == 0) {
            topo_visit(r, i, order, &order_count, state);
        }
    }

    for (i = 0; i < order_count; i++) {
        struct cell *cell = order[i];
        int newval;
        if (!cell->is_input) {
            newval = compute_cell_value(cell);
            if (newval != cell->value) {
                fire_callbacks(cell, newval);
            }
            cell->value = newval;
        }
    }

    free(order);
    free(state);
}

callback_id add_callback(struct cell *cell, void *data, callback cb)
{
    struct reactor *r;
    struct callback *c;

    r = cell->reactor;
    if (cell->callback_count == cell->callback_capacity) {
        push_callback(&cell->callbacks, &cell->callback_count, &cell->callback_capacity, NULL);
    }
    c = malloc(sizeof(struct callback));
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

void remove_callback(struct cell *cell, callback_id id)
{
    int i;
    for (i = 0; i < cell->callback_count; i++) {
        if (cell->callbacks[i]->id == id) {
            cell->callbacks[i]->active = 0;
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