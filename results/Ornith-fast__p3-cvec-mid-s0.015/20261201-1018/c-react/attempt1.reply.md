Looking at this task, I need to implement a reactive system with:
- Input cells (settable) and compute cells (derived)
- Value propagation to a stable state
- Change-detection callbacks on compute cells

My approach: maintain a dependency graph (inputs/dependents per cell), and on `set_cell_value`, do a topological sort and single-pass recompute, tracking which cells actually changed to fire callbacks.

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

enum cell_type { INPUT, COMPUTE1, COMPUTE2 };

struct callback {
    callback_id id;
    void *data;
    callback func;
};

struct cell {
    int value;
    enum cell_type type;

    struct cell *inputs[2];
    compute1 func1;
    compute2 func2;

    /* cells that depend on this cell */
    struct cell **dependents;
    int num_dependents;
    int dependent_capacity;

    /* change-notification callbacks */
    struct callback **callbacks;
    int num_callbacks;
    int callback_capacity;

    callback_id next_callback_id;

    struct reactor *reactor;

    int changed;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int cell_capacity;
};

/* ------------------------------------------------------------------ */
/* helpers                                                             */
/* ------------------------------------------------------------------ */

static struct cell *new_cell(struct reactor *r, enum cell_type type)
{
    struct cell *c = calloc(1, sizeof(*c));
    if (!c)
        exit(1);

    c->type = type;
    c->next_callback_id = 1;
    c->reactor = r;

    if (r->num_cells == r->cell_capacity) {
        r->cell_capacity = r->cell_capacity ? r->cell_capacity * 2 : 4;
        r->cells = realloc(r->cells,
                           r->cell_capacity * sizeof(*r->cells));
        if (!r->cells)
            exit(1);
    }
    r->cells[r->num_cells++] = c;
    return c;
}

static void add_dependent(struct cell *parent, struct cell *child)
{
    if (parent->num_dependents == parent->dependent_capacity) {
        parent->dependent_capacity =
            parent->dependent_capacity ? parent->dependent_capacity * 2 : 4;
        parent->dependents = realloc(
            parent->dependents,
            parent->dependent_capacity * sizeof(*parent->dependents));
        if (!parent->dependents)
            exit(1);
    }
    parent->dependents[parent->num_dependents++] = child;
}

static int cell_indegree(struct cell *c)
{
    switch (c->type) {
    case COMPUTE1: return 1;
    case COMPUTE2: return 2;
    default:       return 0;
    }
}

/* Kahn's algorithm; returns cells in dependency order. */
static struct cell **topo_sort(struct reactor *r, int *out_count)
{
    int n = r->num_cells;
    struct cell **order = malloc((n > 0 ? n : 1) * sizeof(*order));
    int *indeg = calloc(n, sizeof(*indeg));
    int *queue = malloc((n > 0 ? n : 1) * sizeof(*queue));
    int count = 0, head = 0, tail = 0;

    if (!order || !indeg || !queue)
        exit(1);

    for (int i = 0; i < n; i++)
        indeg[i] = cell_indegree(r->cells[i]);

    for (int i = 0; i < n; i++)
        if (indeg[i] == 0)
            queue[tail++] = i;

    while (head < tail) {
        int idx = queue[head++];
        order[count++] = r->cells[idx];
        struct cell *c = r->cells[idx];
        for (int j = 0; j < c->num_dependents; j++) {
            struct cell *d = c->dependents[j];
            int didx = (int)(d - r->cells);
            if (--indeg[didx] == 0)
                queue[tail++] = didx;
        }
    }

    free(indeg);
    free(queue);
    *out_count = count;
    return order;
}

static void propagate(struct reactor *r)
{
    int count;
    struct cell **order = topo_sort(r, &count);

    /* Recompute every compute cell in dependency order. */
    for (int i = 0; i < count; i++) {
        struct cell *c = order[i];
        if (c->type == INPUT)
            continue;

        int new_value;
        if (c->type == COMPUTE1)
            new_value = c->func1(c->inputs[0]->value);
        else
            new_value = c->func2(c->inputs[0]->value, c->inputs[1]->value);

        if (new_value != c->value) {
            c->value = new_value;
            c->changed = 1;
        }
    }

    /* Fire callbacks for cells whose value changed. */
    for (int i = 0; i < count; i++) {
        struct cell *c = order[i];
        if (c->changed) {
            for (int j = 0; j < c->num_callbacks; j++) {
                struct callback *cb = c->callbacks[j];
                cb->func(cb->data, c->value);
            }
            c->changed = 0;
        }
    }

    free(order);
}

/* ------------------------------------------------------------------ */
/* public API                                                          */
/* ------------------------------------------------------------------ */

struct reactor *create_reactor(void)
{
    struct reactor *r = calloc(1, sizeof(*r));
    if (!r)
        exit(1);
    return r;
}

void destroy_reactor(struct reactor *r)
{
    if (!r)
        return;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        for (int j = 0; j < c->num_callbacks; j++)
            free(c->callbacks[j]);
        free(c->callbacks);
        free(c->dependents);
        free(c);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value)
{
    struct cell *c = new_cell(r, INPUT);
    c->value = initial_value;
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *input1,
                                  compute1 func)
{
    struct cell *c = new_cell(r, COMPUTE1);
    c->inputs[0] = input1;
    c->func1 = func;
    add_dependent(input1, c);
    c->value = func(input1->value);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *input1,
                                  struct cell *input2, compute2 func)
{
    struct cell *c = new_cell(r, COMPUTE2);
    c->inputs[0] = input1;
    c->inputs[1] = input2;
    c->func2 = func;
    add_dependent(input1, c);
    add_dependent(input2, c);
    c->value = func(input1->value, input2->value);
    return c;
}

int get_cell_value(struct cell *c)
{
    return c->value;
}

void set_cell_value(struct cell *c, int new_value)
{
    if (c->type != INPUT)
        return;                 /* only input cells are settable */
    if (c->value == new_value)
        return;                 /* nothing changed */
    c->value = new_value;
    propagate(c->reactor);
}

callback_id add_callback(struct cell *c, void *data, callback func)
{
    if (c->num_callbacks == c->callback_capacity) {
        c->callback_capacity =
            c->callback_capacity ? c->callback_capacity * 2 : 4;
        c->callbacks = realloc(
            c->callbacks, c->callback_capacity * sizeof(*c->callbacks));
        if (!c->callbacks)
            exit(1);
    }
    struct callback *cb = malloc(sizeof(*cb));
    if (!cb)
        exit(1);
    cb->id = c->next_callback_id++;
    cb->data = data;
    cb->func = func;
    c->callbacks[c->num_callbacks++] = cb;
    return cb->id;
}

void remove_callback(struct cell *c, callback_id id)
{
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i]->id == id) {
            free(c->callbacks[i]);
            for (int j = i; j < c->num_callbacks - 1; j++)
                c->callbacks[j] = c->callbacks[j + 1];
            c->num_callbacks--;
            return;
        }
    }
}
```