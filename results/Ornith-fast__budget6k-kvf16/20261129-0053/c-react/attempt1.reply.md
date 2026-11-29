I'll implement a reactive system with a reactor containing cells, using topological propagation (appending cells preserves topological order since inputs always precede dependents), and callback notification only for cells whose value actually changes.

react.c
```c
#include "react.h"

#include <stdlib.h>

enum cell_type { INPUT, COMPUTE1, COMPUTE2 };

struct callback_entry {
    callback_id id;
    void *user;
    callback func;
};

struct cell {
    int value;
    enum cell_type type;
    struct reactor *reactor;

    /* compute cell wiring */
    compute1 func1;
    compute2 func2;
    struct cell *in1;
    struct cell *in2;

    /* cells that depend on this cell (reverse edges) */
    struct cell **dependents;
    int num_dependents;
    int cap_dependents;

    /* change callbacks */
    struct callback_entry *callbacks;
    int num_callbacks;
    int cap_callbacks;
    callback_id next_callback_id;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int capacity;
};

/* ---- internal helpers ------------------------------------------------- */

static void reactor_add_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->capacity) {
        r->capacity = r->capacity ? r->capacity * 2 : 8;
        r->cells = realloc(r->cells, (size_t)r->capacity * sizeof(*r->cells));
    }
    r->cells[r->num_cells++] = c;
}

static void add_dependent(struct cell *c, struct cell *dep) {
    if (c->num_dependents == c->cap_dependents) {
        c->cap_dependents = c->cap_dependents ? c->cap_dependents * 2 : 4;
        c->dependents =
            realloc(c->dependents, (size_t)c->cap_dependents * sizeof(*c->dependents));
    }
    c->dependents[c->num_dependents++] = dep;
}

static void add_callback_entry(struct cell *c, void *user, callback func,
                               callback_id *out_id) {
    if (c->num_callbacks == c->cap_callbacks) {
        c->cap_callbacks = c->cap_callbacks ? c->cap_callbacks * 2 : 4;
        c->callbacks =
            realloc(c->callbacks, (size_t)c->cap_callbacks * sizeof(*c->callbacks));
    }
    callback_id id = c->next_callback_id++;
    c->callbacks[c->num_callbacks].id = id;
    c->callbacks[c->num_callbacks].user = user;
    c->callbacks[c->num_callbacks].func = func;
    c->num_callbacks++;
    *out_id = id;
}

static void free_cell(struct cell *c) {
    free(c->dependents);
    free(c->callbacks);
    free(c);
}

/* ---- reactor lifecycle ------------------------------------------------ */

struct reactor *create_reactor(void) {
    return calloc(1, sizeof(struct reactor));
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

/* ---- cell creation ---------------------------------------------------- */

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->type = INPUT;
    c->value = initial_value;
    c->reactor = r;
    reactor_add_cell(r, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 func) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->type = COMPUTE1;
    c->reactor = r;
    c->func1 = func;
    c->in1 = in;
    c->value = func(in->value);
    reactor_add_cell(r, c);
    add_dependent(in, c);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2,
                                  compute2 func) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->type = COMPUTE2;
    c->reactor = r;
    c->func2 = func;
    c->in1 = in1;
    c->in2 = in2;
    c->value = func(in1->value, in2->value);
    reactor_add_cell(r, c);
    add_dependent(in1, c);
    add_dependent(in2, c);
    return c;
}

/* ---- accessors -------------------------------------------------------- */

int get_cell_value(struct cell *c) {
    return c->value;
}

/* ---- callbacks -------------------------------------------------------- */

callback_id add_callback(struct cell *c, void *user, callback cb) {
    callback_id id = -1;
    add_callback_entry(c, user, cb, &id);
    return id;
}

void remove_callback(struct cell *c, callback_id id) {
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i].id == id) {
            for (int j = i; j < c->num_callbacks - 1; j++) {
                c->callbacks[j] = c->callbacks[j + 1];
            }
            c->num_callbacks--;
            return;
        }
    }
}

/* ---- propagation ------------------------------------------------------ */

static void fire_callbacks(struct cell *c, int new_value) {
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i].id != -1) {
            c->callbacks[i].func(c->callbacks[i].user, new_value);
        }
    }
}

void set_cell_value(struct cell *c, int new_value) {
    if (c->type != INPUT) {
        return;
    }
    if (c->value == new_value) {
        return;
    }
    c->value = new_value;

    struct reactor *r = c->reactor;

    /* Recompute every compute cell in topological order. Because cells are
     * appended in creation order and inputs always precede their dependents,
     * iterating the reactor's cell list in order yields a valid topological
     * order. Each compute cell is visited exactly once, so after its
     * recomputation its value is final. */
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        int newval;
        int changed = 0;

        if (cell->type == COMPUTE1) {
            newval = cell->func1(cell->in1->value);
            changed = (newval != cell->value);
        } else if (cell->type == COMPUTE2) {
            newval = cell->func2(cell->in1->value, cell->in2->value);
            changed = (newval != cell->value);
        } else {
            continue;
        }

        if (changed) {
            cell->value = newval;
            fire_callbacks(cell, newval);
        }
    }
}
```