Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

Let me design the data structures and propagation algorithm:
- A `reactor` holds a list of cells
- `input` cells hold settable values; `compute` cells derive values from input cells
- On `set_cell_value`, propagate changes by recomputing compute cells until stable, then fire callbacks for cells whose final value differs from their previous stable value

react.c
```c
#include "react.h"
#include <stdlib.h>

#define INPUT 0
#define COMPUTE 1

struct callback {
    callback_id id;
    void *user;
    callback cb;
};

struct cell {
    int type;
    int value;

    /* For compute cells */
    struct cell *inputs[2];
    int num_inputs;
    compute1 fn1;
    compute2 fn2;

    /* Callbacks */
    struct callback *callbacks;
    size_t num_callbacks;
    size_t callbacks_capacity;

    /* Propagation tracking */
    int changed;

    struct reactor *reactor;
};

struct reactor {
    struct cell **cells;
    size_t num_cells;
    size_t capacity;

    callback_id next_callback_id;
};

static struct cell **grow_cells(struct reactor *r) {
    if (r->num_cells == r->capacity) {
        size_t new_cap = r->capacity ? r->capacity * 2 : 8;
        struct cell **nc = realloc(r->cells, new_cap * sizeof(struct cell *));
        if (!nc) {
            return NULL;
        }
        r->cells = nc;
        r->capacity = new_cap;
    }
    return r->cells;
}

static struct cell *add_cell(struct reactor *r) {
    struct cell **nc = grow_cells(r);
    if (!nc) {
        return NULL;
    }
    struct cell *c = calloc(1, sizeof(struct cell));
    if (!c) {
        return NULL;
    }
    c->reactor = r;
    c->id_counter = 0;
    nc[r->num_cells++] = c;
    return c;
}

struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(struct reactor));
    return r;
}

static void free_cell(struct cell *c) {
    if (!c) {
        return;
    }
    free(c->callbacks);
    free(c);
}

void destroy_reactor(struct reactor *r) {
    if (!r) {
        return;
    }
    for (size_t i = 0; i < r->num_cells; i++) {
        free_cell(r->cells[i]);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    if (!r) {
        return NULL;
    }
    struct cell *c = add_cell(r);
    if (!c) {
        return NULL;
    }
    c->type = INPUT;
    c->value = initial_value;
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in,
                                  compute1 fn) {
    if (!r || !in) {
        return NULL;
    }
    struct cell *c = add_cell(r);
    if (!c) {
        return NULL;
    }
    c->type = COMPUTE;
    c->num_inputs = 1;
    c->inputs[0] = in;
    c->fn1 = fn;
    c->value = fn(in->value);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1,
                                  struct cell *in2, compute2 fn) {
    if (!r || !in1 || !in2) {
        return NULL;
    }
    struct cell *c = add_cell(r);
    if (!c) {
        return NULL;
    }
    c->type = COMPUTE;
    c->num_inputs = 2;
    c->inputs[0] = in1;
    c->inputs[1] = in2;
    c->fn2 = fn;
    c->value = fn(in1->value, in2->value);
    return c;
}

int get_cell_value(struct cell *c) {
    if (!c) {
        return 0;
    }
    return c->value;
}

static void recompute(struct cell *c) {
    if (c->num_inputs == 1) {
        c->value = c->fn1(c->inputs[0]->value);
    } else {
        c->value = c->fn2(c->inputs[0]->value, c->inputs[1]->value);
    }
}

static void propagate(struct reactor *r) {
    int changed = 1;
    while (changed) {
        changed = 0;
        for (size_t i = 0; i < r->num_cells; i++) {
            struct cell *c = r->cells[i];
            if (c->type != COMPUTE) {
                continue;
            }
            int old = c->value;
            recompute(c);
            if (c->value != old) {
                c->changed = 1;
                changed = 1;
            } else {
                c->changed = 0;
            }
        }
    }

    for (size_t i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        if (c->type != COMPUTE) {
            continue;
        }
        if (c->changed) {
            for (size_t j = 0; j < c->num_callbacks; j++) {
                c->callbacks[j].cb(c->callbacks[j].user, c->value);
            }
        }
        c->changed = 0;
    }
}

void set_cell_value(struct cell *c, int new_value) {
    if (!c || c->type != INPUT) {
        return;
    }
    if (c->value == new_value) {
        return;
    }
    c->value = new_value;
    propagate(c->reactor);
}

callback_id add_callback(struct cell *c, void *user, callback cb) {
    if (!c || c->type != COMPUTE) {
        return -1;
    }
    if (c->num_callbacks == c->callbacks_capacity) {
        size_t new_cap = c->callbacks_capacity ? c->callbacks_capacity * 2 : 4;
        struct callback *nc = realloc(c->callbacks, new_cap * sizeof(struct callback));
        if (!nc) {
            return -1;
        }
        c->callbacks = nc;
        c->callbacks_capacity = new_cap;
    }
    callback_id id = c->reactor->next_callback_id++;
    c->callbacks[c->num_callbacks].id = id;
    c->callbacks[c->num_callbacks].user = user;
    c->callbacks[c->num_callbacks].cb = cb;
    c->num_callbacks++;
    return id;
}

void remove_callback(struct cell *c, callback_id id) {
    if (!c) {
        return;
    }
    for (size_t j = 0; j < c->num_callbacks; j++) {
        if (c->callbacks[j].id == id) {
            for (size_t k = j + 1; k < c->num_callbacks; k++) {
                c->callbacks[k - 1] = c->callbacks[k];
            }
            c->num_callbacks--;
            return;
        }
    }
}
```

Wait, I referenced `c->id_counter` and `c->reactor->next_callback_id` but need to make sure the field names are consistent. Let me fix the struct to remove the unused `id_counter` and ensure correctness.

react.c
```c
#include "react.h"
#include <stdlib.h>

#define INPUT 0
#define COMPUTE 1

struct callback {
    callback_id id;
    void *user;
    callback cb;
};

struct cell {
    int type;
    int value;

    /* For compute cells */
    struct cell *inputs[2];
    int num_inputs;
    compute1 fn1;
    compute2 fn2;

    /* Callbacks */
    struct callback *callbacks;
    size_t num_callbacks;
    size_t callbacks_capacity;

    /* Propagation tracking */
    int changed;

    struct reactor *reactor;
};

struct reactor {
    struct cell **cells;
    size_t num_cells;
    size_t capacity;

    callback_id next_callback_id;
};

static struct cell **grow_cells(struct reactor *r) {
    if (r->num_cells == r->capacity) {
        size_t new_cap = r->capacity ? r->capacity * 2 : 8;
        struct cell **nc = realloc(r->cells, new_cap * sizeof(struct cell *));
        if (!nc) {
            return NULL;
        }
        r->cells = nc;
        r->capacity = new_cap;
    }
    return r->cells;
}

static struct cell *add_cell(struct reactor *r) {
    struct cell **nc = grow_cells(r);
    if (!nc) {
        return NULL;
    }
    struct cell *c = calloc(1, sizeof(struct cell));
    if (!c) {
        return NULL;
    }
    c->reactor = r;
    nc[r->num_cells++] = c;
    return c;
}

struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(struct reactor));
    return r;
}

static void free_cell(struct cell *c) {
    if (!c) {
        return;
    }
    free(c->callbacks);
    free(c);
}

void destroy_reactor(struct reactor *r) {
    if (!r) {
        return;
    }
    for (size_t i = 0; i < r->num_cells; i++) {
        free_cell(r->cells[i]);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    if (!r) {
        return NULL;
    }
    struct cell *c = add_cell(r);
    if (!c) {
        return NULL;
    }
    c->type = INPUT;
    c->value = initial_value;
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in,
                                  compute1 fn) {
    if (!r || !in) {
        return NULL;
    }
    struct cell *c = add_cell(r);
    if (!c) {
        return NULL;
    }
    c->type = COMPUTE;
    c->num_inputs = 1;
    c->inputs[0] = in;
    c->fn1 = fn;
    c->value = fn(in->value);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1,
                                  struct cell *in2, compute2 fn) {
    if (!r || !in1 || !in2) {
        return NULL;
    }
    struct cell *c = add_cell(r);
    if (!c) {
        return NULL;
    }
    c->type = COMPUTE;
    c->num_inputs = 2;
    c->inputs[0] = in1;
    c->inputs[1] = in2;
    c->fn2 = fn;
    c->value = fn(in1->value, in2->value);
    return c;
}

int get_cell_value(struct cell *c) {
    if (!c) {
        return 0;
    }
    return c->value;
}

static void recompute(struct cell *c) {
    if (c->num_inputs == 1) {
        c->value = c->fn1(c->inputs[0]->value);
    } else {
        c->value = c->fn2(c->inputs[0]->value, c->inputs[1]->value);
    }
}

static void propagate(struct reactor *r) {
    int changed = 1;
    while (changed) {
        changed = 0;
        for (size_t i = 0; i < r->num_cells; i++) {
            struct cell *c = r->cells[i];
            if (c->type != COMPUTE) {
                continue;
            }
            int old = c->value;
            recompute(c);
            if (c->value != old) {
                c->changed = 1;
                changed = 1;
            } else {
                c->changed = 0;
            }
        }
    }

    for (size_t i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        if (c->type != COMPUTE) {
            continue;
        }
        if (c->changed) {
            for (size_t j = 0; j < c->num_callbacks; j++) {
                c->callbacks[j].cb(c->callbacks[j].user, c->value);
            }
        }
        c->changed = 0;
    }
}

void set_cell_value(struct cell *c, int new_value) {
    if (!c || c->type != INPUT) {
        return;
    }
    if (c->value == new_value) {
        return;
    }
    c->value = new_value;
    propagate(c->reactor);
}

callback_id add_callback(struct cell *c, void *user, callback cb) {
    if (!c || c->type != COMPUTE) {
        return -1;
    }
    if (c->num_callbacks == c->callbacks_capacity) {
        size_t new_cap = c->callbacks_capacity ? c->callbacks_capacity * 2 : 4;
        struct callback *nc = realloc(c->callbacks, new_cap * sizeof(struct callback));
        if (!nc) {
            return -1;
        }
        c->callbacks = nc;
        c->callbacks_capacity = new_cap;
    }
    callback_id id = c->reactor->next_callback_id++;
    c->callbacks[c->num_callbacks].id = id;
    c->callbacks[c->num_callbacks].user = user;
    c->callbacks[c->num_callbacks].cb = cb;
    c->num_callbacks++;
    return id;
}

void remove_callback(struct cell *c, callback_id id) {
    if (!c) {
        return;
    }
    for (size_t j = 0; j < c->num_callbacks; j++) {
        if (c->callbacks[j].id == id) {
            for (size_t k = j + 1; k < c->num_callbacks; k++) {
                c->callbacks[k - 1] = c->callbacks[k];
            }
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

**Explanation of the implementation:**

- **Data model**: A `reactor` owns a dynamically-grown array of `cell` pointers. Each `cell` tracks its `type` (INPUT/COMPUTE), current `value`, up to two `inputs`, the compute function, a dynamic array of callbacks, a `changed` flag used during propagation, and a back-pointer to its reactor.

- **Creation**: Input cells store the initial value directly. Compute cells immediately evaluate their function against their inputs' current values.

- **Propagation (`set_cell_value`)**: Only input cells can be set. If the value is unchanged, nothing happens. Otherwise the new value is stored and `propagate` runs: it repeatedly sweeps over all compute cells, recomputing each and setting `changed=1` when a cell's value actually moves. The loop continues until a full sweep makes no changes (reaching a stable state).

- **Callbacks**: After stabilization, any compute cell with `changed==1` fires all its registered callbacks with the user pointer and new value, then resets the flag. Cells whose value ended up identical to the previous stable state do not fire callbacks.

- **Callback management**: `add_callback` appends a record and returns a unique id; `remove_callback` removes by id with O(n) shifting.

- **Cleanup**: `destroy_reactor` frees every cell (and its callbacks array) then the reactor itself.