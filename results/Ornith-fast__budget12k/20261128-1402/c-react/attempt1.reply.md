Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

My design:
- Each cell tracks its value, whether it's an input, its compute function/inputs, a list of dependents, and its callbacks.
- On `set_cell_value`, I snapshot all old values, update the input, then recompute all compute cells in topological order (DFS post-order + reverse), and finally fire callbacks for any cell whose value changed.

react.c
```c
#include "react.h"

#include <stdlib.h>

/* ------------------------------------------------------------------ */
/* Internal data structures                                            */
/* ------------------------------------------------------------------ */

struct callback {
    callback_id id;
    void *data;
    callback fn;
};

struct cell {
    int value;
    int is_input;

    /* compute cell specifics */
    compute1 fn1;
    compute2 fn2;
    struct cell *in1;
    struct cell *in2;

    /* cells that directly depend on this cell */
    struct cell **dependents;
    int num_dependents;
    int cap_dependents;

    /* registered callbacks */
    struct callback **callbacks;
    int num_callbacks;
    int cap_callbacks;

    /* snapshot of the value in the previous stable state */
    int old_value;

    /* temporary marker used during topological sort */
    int visited;

    struct reactor *reactor;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int cap_cells;

    callback_id next_callback_id;
};

/* ------------------------------------------------------------------ */
/* Small helpers                                                       */
/* ------------------------------------------------------------------ */

static void add_cell_to_reactor(struct reactor *r, struct cell *cell)
{
    if (r->num_cells == r->cap_cells) {
        r->cap_cells = r->cap_cells ? r->cap_cells * 2 : 8;
        r->cells = realloc(r->cells,
                           (size_t)r->cap_cells * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = cell;
}

static void add_dependent(struct cell *cell, struct cell *dep)
{
    if (cell->num_dependents == cell->cap_dependents) {
        cell->cap_dependents = cell->cap_dependents ? cell->cap_dependents * 2 : 4;
        cell->dependents = realloc(cell->dependents,
                                   (size_t)cell->cap_dependents *
                                       sizeof(struct cell *));
    }
    cell->dependents[cell->num_dependents++] = dep;
}

static int compute_cell(struct cell *c)
{
    if (c->is_input) {
        return c->value;
    }
    if (c->fn1) {
        return c->fn1(c->in1->value);
    }
    if (c->fn2) {
        return c->fn2(c->in1->value, c->in2->value);
    }
    return 0; /* unreachable */
}

/* ------------------------------------------------------------------ */
/* Topological sort                                                    */
/* ------------------------------------------------------------------ */

static void dfs_visit(struct cell *c, struct cell **order, int *len)
{
    c->visited = 1;
    for (int i = 0; i < c->num_dependents; i++) {
        struct cell *d = c->dependents[i];
        if (!d->visited) {
            dfs_visit(d, order, len);
        }
    }
    order[(*len)++] = c; /* post-order: children before parents */
}

static struct cell **topo_sort(struct reactor *r, int *len)
{
    struct cell **order = malloc((size_t)(r->num_cells > 0 ? r->num_cells : 1) *
                                 sizeof(struct cell *));
    *len = 0;

    for (int i = 0; i < r->num_cells; i++) {
        r->cells[i]->visited = 0;
    }
    for (int i = 0; i < r->num_cells; i++) {
        if (!r->cells[i]->visited) {
            dfs_visit(r->cells[i], order, len);
        }
    }

    /* reverse post-order to obtain inputs-before-dependents order */
    for (int i = 0; i < *len / 2; i++) {
        struct cell *tmp = order[i];
        order[i] = order[*len - 1 - i];
        order[*len - 1 - i] = tmp;
    }
    return order;
}

/* ------------------------------------------------------------------ */
/* Reactor lifecycle                                                   */
/* ------------------------------------------------------------------ */

struct reactor *create_reactor(void)
{
    struct reactor *r = calloc(1, sizeof(struct reactor));
    if (r) {
        r->next_callback_id = 1;
    }
    return r;
}

void destroy_reactor(struct reactor *r)
{
    if (!r) {
        return;
    }
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        for (int j = 0; j < c->num_callbacks; j++) {
            free(c->callbacks[j]);
        }
        free(c->callbacks);
        free(c->dependents);
        free(c);
    }
    free(r->cells);
    free(r);
}

/* ------------------------------------------------------------------ */
/* Cell creation                                                       */
/* ------------------------------------------------------------------ */

static struct cell *create_cell(struct reactor *r, int is_input)
{
    struct cell *c = calloc(1, sizeof(struct cell));
    c->is_input = is_input;
    c->reactor = r;
    add_cell_to_reactor(r, c);
    return c;
}

struct cell *create_input_cell(struct reactor *r, int initial_value)
{
    struct cell *c = create_cell(r, 1);
    c->value = initial_value;
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in,
                                  compute1 fn)
{
    struct cell *c = create_cell(r, 0);
    c->fn1 = fn;
    c->in1 = in;
    add_dependent(in, c);
    c->value = compute_cell(c);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1,
                                  struct cell *in2, compute2 fn)
{
    struct cell *c = create_cell(r, 0);
    c->fn2 = fn;
    c->in1 = in1;
    c->in2 = in2;
    add_dependent(in1, c);
    add_dependent(in2, c);
    c->value = compute_cell(c);
    return c;
}

/* ------------------------------------------------------------------ */
/* Value access                                                        */
/* ------------------------------------------------------------------ */

int get_cell_value(struct cell *c)
{
    return c->value;
}

void set_cell_value(struct cell *c, int new_value)
{
    if (!c->is_input) {
        return; /* only input cells have settable values */
    }

    struct reactor *r = c->reactor;

    /* snapshot every cell's value from the previous stable state */
    for (int i = 0; i < r->num_cells; i++) {
        r->cells[i]->old_value = r->cells[i]->value;
    }

    /* apply the change to the input cell */
    c->value = new_value;

    /* recompute the whole network in dependency order */
    int len = 0;
    struct cell **order = topo_sort(r, &len);

    for (int i = 0; i < len; i++) {
        struct cell *cell = order[i];
        if (!cell->is_input) {
            cell->value = compute_cell(cell);
        }
    }

    /* fire callbacks for cells whose value changed */
    for (int i = 0; i < len; i++) {
        struct cell *cell = order[i];
        if (cell->value != cell->old_value) {
            for (int j = 0; j < cell->num_callbacks; j++) {
                cell->callbacks[j]->fn(cell->callbacks[j]->data, cell->value);
            }
        }
    }

    free(order);
}

/* ------------------------------------------------------------------ */
/* Callbacks                                                           */
/* ------------------------------------------------------------------ */

callback_id add_callback(struct cell *c, void *data, callback fn)
{
    if (c->num_callbacks == c->cap_callbacks) {
        c->cap_callbacks = c->cap_callbacks ? c->cap_callbacks * 2 : 4;
        c->callbacks = realloc(c->callbacks,
                               (size_t)c->cap_callbacks * sizeof(struct callback *));
    }

    struct callback *cb = malloc(sizeof(struct callback));
    cb->id = c->reactor->next_callback_id++;
    cb->data = data;
    cb->fn = fn;

    c->callbacks[c->num_callbacks++] = cb;
    return cb->id;
}

void remove_callback(struct cell *c, callback_id id)
{
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i]->id == id) {
            free(c->callbacks[i]);
            for (int j = i; j < c->num_callbacks - 1; j++) {
                c->callbacks[j] = c->callbacks[j + 1];
            }
            c->num_callbacks--;
            return;
        }
    }
}
```

react.h (unchanged, reproduced for completeness)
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