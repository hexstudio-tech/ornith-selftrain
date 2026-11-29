Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

My design:
- **Reactor** holds a growable array of all cells and a callback ID counter.
- **Cell** stores its value, type, inputs, a `dependents` list (for reverse propagation), callbacks, and a `dirty` flag.
- **Propagation** uses a worklist/iterative approach: dirty compute cells are recomputed, and their dependents are marked dirty until the system stabilizes.
- **Callbacks** fire when a cell's value differs from its pre-propagation value (using a snapshot so intermediate changes that revert don't trigger callbacks).

react.c
```c
#include "react.h"
#include <stdlib.h>

#define TYPE_INPUT 0
#define TYPE_COMPUTE1 1
#define TYPE_COMPUTE2 2

struct reactor {
    struct cell **cells;
    int num_cells;
    int capacity_cells;
    int next_callback_id;
};

struct callback {
    callback_id id;
    void *context;
    callback func;
};

struct cell {
    int value;
    struct reactor *reactor;
    int type;

    struct cell *in1;
    struct cell *in2;
    void *compute;

    struct cell **dependents;
    int num_dependents;
    int capacity_dependents;

    struct callback **callbacks;
    int num_callbacks;
    int capacity_callbacks;

    int dirty;
};

/* ---- growable helpers ---- */

static void grow_cells(struct reactor *r) {
    if (r->num_cells >= r->capacity_cells) {
        r->capacity_cells = r->capacity_cells ? r->capacity_cells * 2 : 4;
        r->cells = realloc(r->cells, (size_t)r->capacity_cells * sizeof(struct cell *));
    }
}

static void add_cell(struct reactor *r, struct cell *c) {
    grow_cells(r);
    r->cells[r->num_cells++] = c;
}

static void grow_dependents(struct cell *c) {
    if (c->num_dependents >= c->capacity_dependents) {
        c->capacity_dependents = c->capacity_dependents ? c->capacity_dependents * 2 : 2;
        c->dependents = realloc(c->dependents,
                                (size_t)c->capacity_dependents * sizeof(struct cell *));
    }
}

static void add_dependent(struct cell *dep, struct cell *c) {
    grow_dependents(dep);
    dep->dependents[dep->num_dependents++] = c;
}

static void grow_callbacks(struct cell *c) {
    if (c->num_callbacks >= c->capacity_callbacks) {
        c->capacity_callbacks = c->capacity_callbacks ? c->capacity_callbacks * 2 : 2;
        c->callbacks = realloc(c->callbacks,
                               (size_t)c->capacity_callbacks * sizeof(struct callback *));
    }
}

/* ---- propagation ---- */

static void propagate(struct reactor *r) {
    int changed = 1;
    while (changed) {
        changed = 0;
        for (int i = 0; i < r->num_cells; i++) {
            struct cell *c = r->cells[i];
            if (c->type == TYPE_INPUT) continue;
            if (!c->dirty) continue;

            int new_val;
            if (c->type == TYPE_COMPUTE1) {
                new_val = ((compute1)c->compute)(c->in1->value);
            } else {
                new_val = ((compute2)c->compute)(c->in1->value, c->in2->value);
            }

            c->dirty = 0;
            if (new_val != c->value) {
                c->value = new_val;
                changed = 1;
                for (int j = 0; j < c->num_dependents; j++) {
                    c->dependents[j]->dirty = 1;
                }
            }
        }
    }
}

/* ---- reactor lifecycle ---- */

struct reactor *create_reactor(void) {
    return calloc(1, sizeof(struct reactor));
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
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

/* ---- cell creation ---- */

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->type = TYPE_INPUT;
    c->value = initial_value;
    add_cell(r, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in1, compute1 compute) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->type = TYPE_COMPUTE1;
    c->in1 = in1;
    c->compute = compute;
    c->value = compute(in1->value);
    add_dependent(in1, c);
    add_cell(r, c);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2,
                                  compute2 compute) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->type = TYPE_COMPUTE2;
    c->in1 = in1;
    c->in2 = in2;
    c->compute = compute;
    c->value = compute(in1->value, in2->value);
    add_dependent(in1, c);
    add_dependent(in2, c);
    add_cell(r, c);
    return c;
}

/* ---- accessors ---- */

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (!c || c->type != TYPE_INPUT) return;
    if (c->value == new_value) return;

    struct reactor *r = c->reactor;

    /* snapshot current values so we can detect net changes */
    int *old_values = malloc((size_t)(r->num_cells > 0 ? r->num_cells : 1) * sizeof(int));
    for (int i = 0; i < r->num_cells; i++) {
        old_values[i] = r->cells[i]->value;
    }

    c->value = new_value;

    for (int j = 0; j < c->num_dependents; j++) {
        c->dependents[j]->dirty = 1;
    }

    propagate(r);

    /* fire callbacks for cells whose value changed in the new stable state */
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->value == old_values[i]) continue;

        struct callback **to_call = malloc((size_t)cell->num_callbacks * sizeof(struct callback *));
        for (int k = 0; k < cell->num_callbacks; k++) {
            to_call[k] = cell->callbacks[k];
        }
        for (int k = 0; k < cell->num_callbacks; k++) {
            to_call[k]->func(to_call[k]->context, cell->value);
        }
        free(to_call);
    }

    free(old_values);
}

/* ---- callbacks ---- */

callback_id add_callback(struct cell *c, void *context, callback cb) {
    grow_callbacks(c);
    struct callback *cb_struct = calloc(1, sizeof(struct callback));
    cb_struct->id = c->reactor->next_callback_id++;
    cb_struct->context = context;
    cb_struct->func = cb;
    c->callbacks[c->num_callbacks++] = cb_struct;
    return cb_struct->id;
}

void remove_callback(struct cell *c, callback_id id) {
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i]->id == id) {
            free(c->callbacks[i]);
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

Key implementation decisions:

1. **Reverse dependency tracking** (`dependents`): each compute cell registers itself with its inputs so propagation only visits affected cells.

2. **Iterative stabilization**: `propagate` recomputes dirty compute cells, marking downstream cells dirty, looping until no values change. This correctly handles arbitrary creation/topological orders (assuming acyclic graphs).

3. **Snapshot-based callback detection**: `set_cell_value` captures all values before propagation and compares after, so callbacks fire only when a cell's value actually differs between stable states (handling cases where an intermediate change reverts).

4. **Callback snapshot during invocation**: callbacks are copied before firing so a callback that adds/removes callbacks during invocation doesn't corrupt iteration.