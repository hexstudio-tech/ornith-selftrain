Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

**Design decisions:**
- Creation order is always a valid topological order (a compute cell's inputs must exist before it's created), so I can propagate by iterating cells in creation order.
- On `set_cell_value`, I recompute all compute cells in order, collecting those whose value actually changed, then notify callbacks once the system reaches its new stable state.
- I track all cells in the reactor for `destroy_reactor`.

react.c
```c
#include "react.h"
#include <stdlib.h>

enum cell_type { INPUT, COMPUTE1, COMPUTE2 };

struct callback_entry {
    callback_id id;
    void *data;
    callback func;
};

struct cell {
    struct reactor *reactor;
    int type;
    int value;

    /* For compute cells */
    compute1 compute1_func;
    compute2 compute2_func;
    struct cell *in1;
    struct cell *in2;

    /* Callbacks */
    struct callback_entry **callbacks;
    int num_callbacks;
    int callbacks_cap;
    callback_id next_id;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int cap;
};

static void reactor_add_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->cap) {
        r->cap = r->cap ? r->cap * 2 : 8;
        r->cells = realloc(r->cells, r->cap * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
}

struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(struct reactor));
    return r;
}

void destroy_reactor(struct reactor *r) {
    if (!r) {
        return;
    }
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        for (int j = 0; j < c->num_callbacks; j++) {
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
    c->reactor = r;
    c->type = INPUT;
    c->value = initial_value;
    reactor_add_cell(r, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in1, compute1 f) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->type = COMPUTE1;
    c->in1 = in1;
    c->compute1_func = f;
    c->value = f(in1->value);
    reactor_add_cell(r, c);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1,
                                  struct cell *in2, compute2 f) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->type = COMPUTE2;
    c->in1 = in1;
    c->in2 = in2;
    c->compute2_func = f;
    c->value = f(in1->value, in2->value);
    reactor_add_cell(r, c);
    return c;
}

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (c->value == new_value) {
        return;
    }
    c->value = new_value;

    /* Only input cells trigger propagation. */
    if (c->type != INPUT) {
        return;
    }

    struct reactor *r = c->reactor;

    /* Recompute every compute cell in creation (topological) order,
     * collecting cells whose value changed in the new stable state. */
    struct cell **changed = malloc((r->num_cells > 0 ? r->num_cells : 1) *
                                   sizeof(struct cell *));
    int num_changed = 0;

    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->type == INPUT) {
            continue;
        }
        int new_val;
        if (cell->type == COMPUTE1) {
            new_val = cell->compute1_func(cell->in1->value);
        } else {
            new_val = cell->compute2_func(cell->in1->value, cell->in2->value);
        }
        if (new_val != cell->value) {
            cell->value = new_val;
            changed[num_changed++] = cell;
        }
    }

    /* Notify callbacks once the system has settled. */
    for (int i = 0; i < num_changed; i++) {
        struct cell *cell = changed[i];
        for (int j = 0; j < cell->num_callbacks; j++) {
            cell->callbacks[j]->func(cell->callbacks[j]->data, cell->value);
        }
    }

    free(changed);
}

callback_id add_callback(struct cell *c, void *data, callback f) {
    if (c->num_callbacks == c->callbacks_cap) {
        c->callbacks_cap = c->callbacks_cap ? c->callbacks_cap * 2 : 4;
        c->callbacks = realloc(c->callbacks, c->callbacks_cap *
                               sizeof(struct callback_entry *));
    }
    struct callback_entry *e = calloc(1, sizeof(struct callback_entry));
    e->id = c->next_id++;
    e->data = data;
    e->func = f;
    c->callbacks[c->num_callbacks++] = e;
    return e->id;
}

void remove_callback(struct cell *c, callback_id id) {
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