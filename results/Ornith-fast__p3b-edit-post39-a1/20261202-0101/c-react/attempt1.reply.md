Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

My design:
- Each cell tracks its value, dependencies (inputs), and callbacks
- Cells are stored in creation order in the reactor, which forms a valid topological order (compute cells only depend on earlier-created cells)
- On `set_cell_value`, I recompute all compute cells in topological order, calling callbacks when a cell's value actually changes from its previous stable state

```c
#include "react.h"
#include <stdlib.h>

struct reactor {
    struct cell **cells;
    size_t num_cells;
    size_t capacity;
};

struct callback {
    callback_id id;
    void *data;
    callback fn;
};

struct cell {
    int value;
    int is_input;

    struct cell *inputs[2];
    int num_inputs;
    compute1 fn1;
    compute2 fn2;

    struct callback **callbacks;
    size_t num_callbacks;
    size_t capacity_callbacks;

    callback_id next_callback_id;

    struct reactor *reactor;
};

static void add_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->capacity) {
        r->capacity = r->capacity ? r->capacity * 2 : 8;
        r->cells = realloc(r->cells, r->capacity * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
}

static int recompute(struct cell *c) {
    if (c->num_inputs == 1) {
        return c->fn1(c->inputs[0]->value);
    } else if (c->num_inputs == 2) {
        return c->fn2(c->inputs[0]->value, c->inputs[1]->value);
    }
    return c->value;
}

struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(struct reactor));
    return r;
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (size_t i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        for (size_t j = 0; j < c->num_callbacks; j++) {
            free(c->callbacks[j]);
        }
        free(c->callbacks);
        free(c);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->value = initial_value;
    c->is_input = 1;
    c->num_inputs = 0;
    c->reactor = r;
    add_cell(r, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 fn) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->is_input = 0;
    c->num_inputs = 1;
    c->inputs[0] = in;
    c->fn1 = fn;
    c->reactor = r;
    add_cell(r, c);
    c->value = recompute(c);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1,
                                  struct cell *in2, compute2 fn) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->is_input = 0;
    c->num_inputs = 2;
    c->inputs[0] = in1;
    c->inputs[1] = in2;
    c->fn2 = fn;
    c->reactor = r;
    add_cell(r, c);
    c->value = recompute(c);
    return c;
}

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (!c->is_input) return;
    if (c->value == new_value) return;

    struct reactor *r = c->reactor;
    c->value = new_value;

    // Cells are stored in creation order, which is a valid topological order
    // because compute cells can only depend on previously created cells.
    // Recompute each compute cell once; by the time we reach it, all of its
    // inputs have already been updated to their new stable values.
    for (size_t i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->is_input) continue;

        int new_val = recompute(cell);
        if (new_val != cell->value) {
            cell->value = new_val;
            for (size_t j = 0; j < cell->num_callbacks; j++) {
                struct callback *cb = cell->callbacks[j];
                cb->fn(cb->data, new_val);
            }
        }
    }
}

callback_id add_callback(struct cell *c, void *data, callback fn) {
    if (c->num_callbacks == c->capacity_callbacks) {
        c->capacity_callbacks = c->capacity_callbacks ? c->capacity_callbacks * 2 : 4;
        c->callbacks = realloc(c->callbacks, c->capacity_callbacks * sizeof(struct callback *));
    }
    struct callback *cb = calloc(1, sizeof(struct callback));
    cb->id = c->next_callback_id++;
    cb->data = data;
    cb->fn = fn;
    c->callbacks[c->num_callbacks++] = cb;
    return cb->id;
}

void remove_callback(struct cell *c, callback_id id) {
    for (size_t i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i]->id == id) {
            // Shift remaining callbacks down to fill the gap.
            for (size_t j = i; j < c->num_callbacks - 1; j++) {
                c->callbacks[j] = c->callbacks[j + 1];
            }
            c->num_callbacks--;
            return;
        }
    }
}
```

**react.h** — this header is already correct and requires no changes:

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

Key design points:
- **Topological propagation**: Cells are kept in creation order in the reactor. Since a compute cell can only reference cells created before it, iteration order is a valid topological order, guaranteeing that when a compute cell is recomputed, all its inputs already hold their new stable values.
- **Callback semantics**: A cell's callbacks fire exactly once, with the new value, only when its value differs from the previous stable state — matching the "changed from previous stable state" requirement.
- **Efficient propagation**: `set_cell_value` early-returns when the input value is unchanged, avoiding needless recomputation.