Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

Let me analyze the requirements:
- Input cells have settable values
- Compute cells derive values from other cells (via `compute1` or `compute2`)
- Changing an input propagates through the graph
- Callbacks fire only when a cell's value actually changes in the new stable state

My approach: maintain a dependency graph, use topological ordering for correct propagation (handling diamond dependencies), and compare old vs. new values to decide when to fire callbacks.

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

struct reactor {
    struct cell **cells;
    int num_cells;
    int cap;
};

struct callback {
    callback_id id;
    void *data;
    callback func;
};

struct cell {
    int value;
    int is_input;
    struct reactor *r;

    struct cell *in1;
    struct cell *in2;
    compute1 c1;
    compute2 c2;

    struct cell **dependents;
    int num_dependents;
    int dep_cap;

    struct callback **callbacks;
    int num_callbacks;
    int cb_cap;

    int topo;
    int visited;
};

static void reactor_add_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->cap) {
        r->cap = r->cap ? r->cap * 2 : 4;
        r->cells = realloc(r->cells, (size_t)r->cap * sizeof(struct cell *));
        if (!r->cells) {
            exit(1);
        }
    }
    r->cells[r->num_cells++] = c;
}

static void add_dependent(struct cell *d, struct cell *c) {
    if (d->num_dependents == d->dep_cap) {
        d->dep_cap = d->dep_cap ? d->dep_cap * 2 : 4;
        d->dependents = realloc(d->dependents,
                                (size_t)d->dep_cap * sizeof(struct cell *));
        if (!d->dependents) {
            exit(1);
        }
    }
    d->dependents[d->num_dependents++] = c;
}

struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(struct reactor));
    if (!r) {
        exit(1);
    }
    return r;
}

static void free_cell(struct cell *c) {
    free(c->dependents);
    free(c->callbacks);
    free(c);
}

void destroy_reactor(struct reactor *r) {
    if (!r) {
        return;
    }
    for (int i = 0; i < r->num_cells; i++) {
        free_cell(r->cells[i]);
    }
    free(r->cells);
    free(r);
}

static struct cell *make_cell(struct reactor *r, int is_input) {
    struct cell *c = calloc(1, sizeof(struct cell));
    if (!c) {
        exit(1);
    }
    c->r = r;
    c->is_input = is_input;
    reactor_add_cell(r, c);
    return c;
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = make_cell(r, 1);
    c->value = initial_value;
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in1,
                                  compute1 f) {
    if (!in1) {
        return NULL;
    }
    struct cell *c = make_cell(r, 0);
    c->in1 = in1;
    c->c1 = f;
    add_dependent(in1, c);
    c->value = f(in1->value);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1,
                                  struct cell *in2, compute2 f) {
    if (!in1 || !in2) {
        return NULL;
    }
    struct cell *c = make_cell(r, 0);
    c->in1 = in1;
    c->in2 = in2;
    c->c2 = f;
    add_dependent(in1, c);
    add_dependent(in2, c);
    c->value = f(in1->value, in2->value);
    return c;
}

int get_cell_value(struct cell *c) {
    if (!c) {
        return 0;
    }
    return c->value;
}

static int topo_counter;

static void topo_visit(struct cell *c) {
    if (c->visited) {
        return;
    }
    c->visited = 1;
    if (c->in1) {
        topo_visit(c->in1);
    }
    if (c->in2) {
        topo_visit(c->in2);
    }
    c->topo = topo_counter++;
}

static int cmp_topo(const void *a, const void *b) {
    struct cell *ca = *(const struct cell *const *)a;
    struct cell *cb = *(const struct cell *const *)b;
    return ca->topo - cb->topo;
}

static void topo_sort(struct reactor *r) {
    topo_counter = 0;
    for (int i = 0; i < r->num_cells; i++) {
        r->cells[i]->visited = 0;
    }
    for (int i = 0; i < r->num_cells; i++) {
        if (!r->cells[i]->visited) {
            topo_visit(r->cells[i]);
        }
    }
    qsort(r->cells, (size_t)r->num_cells, sizeof(struct cell *), cmp_topo);
}

static int compute_cell(struct cell *c) {
    if (c->c1) {
        return c->c1(c->in1->value);
    } else if (c->c2) {
        return c->c2(c->in1->value, c->in2->value);
    }
    return c->value;
}

static void fire_callbacks(struct cell *c) {
    struct callback **snap =
        malloc((size_t)(c->num_callbacks > 0 ? c->num_callbacks : 1) *
               sizeof(struct callback *));
    if (!snap) {
        return;
    }
    for (int i = 0; i < c->num_callbacks; i++) {
        snap[i] = c->callbacks[i];
    }
    for (int i = 0; i < c->num_callbacks; i++) {
        snap[i]->func(snap[i]->data, c->value);
    }
    free(snap);
}

void set_cell_value(struct cell *c, int new_value) {
    if (!c || !c->is_input) {
        return;
    }
    if (c->value == new_value) {
        return;
    }
    c->value = new_value;

    struct reactor *r = c->r;
    topo_sort(r);

    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->is_input) {
            continue;
        }
        int old = cell->value;
        int nv = compute_cell(cell);
        if (nv != old) {
            cell->value = nv;
            fire_callbacks(cell);
        }
    }
}

callback_id add_callback(struct cell *c, void *data, callback f) {
    if (!c || !f) {
        return -1;
    }
    static callback_id next_id = 0;
    callback_id id = next_id++;
    if (id == -1) {
        id = next_id++;
    }

    if (c->num_callbacks == c->cb_cap) {
        c->cb_cap = c->cb_cap ? c->cb_cap * 2 : 4;
        c->callbacks =
            realloc(c->callbacks, (size_t)c->cb_cap * sizeof(struct callback *));
        if (!c->callbacks) {
            return -1;
        }
    }
    struct callback *cb = malloc(sizeof(struct callback));
    if (!cb) {
        return -1;
    }
    cb->id = id;
    cb->data = data;
    cb->func = f;
    c->callbacks[c->num_callbacks++] = cb;
    return id;
}

void remove_callback(struct cell *c, callback_id id) {
    if (!c) {
        return;
    }
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i]->id == id) {
            free(c->callbacks[i]);
            for (int j = i + 1; j < c->num_callbacks; j++) {
                c->callbacks[j - 1] = c->callbacks[j];
            }
            c->num_callbacks--;
            return;
        }
    }
}
```