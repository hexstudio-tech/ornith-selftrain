The failures reveal two problems:
1. Initial compute cell values are never computed (all show `0`).
2. Change detection fires callbacks incorrectly (comparing against a stale/wrong baseline).

I'll add an initial computation pass after creating cells, and fix change tracking by recording each compute cell's value *before* propagation and comparing against the final value.

react.c
```c
#include "react.h"
#include <stdlib.h>
#include <string.h>

enum cell_type { CELL_INPUT, CELL_COMPUTE1, CELL_COMPUTE2 };

struct callback {
    callback_id id;
    void *owner;
    callback cb;
    struct callback *next;
};

struct cell {
    enum cell_type type;
    int value;
    int level;

    struct cell **inputs;
    int num_inputs;
    int inputs_cap;
    compute1 compute1_fn;
    compute2 compute2_fn;

    struct cell **dependents;
    int num_dependents;
    int dependents_cap;

    struct callback *callbacks;
    callback_id next_callback_id;

    struct reactor *reactor;

    int dirty;
    int prev;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int cap;
};

static void push_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->cap) {
        r->cap = r->cap ? r->cap * 2 : 8;
        r->cells = realloc(r->cells, r->cap * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
}

static void push_dependent(struct cell *c, struct cell *dep) {
    if (c->num_dependents == c->dependents_cap) {
        c->dependents_cap = c->dependents_cap ? c->dependents_cap * 2 : 4;
        c->dependents = realloc(c->dependents, c->dependents_cap * sizeof(struct cell *));
    }
    c->dependents[c->num_dependents++] = dep;
}

static void compute_cell(struct cell *c) {
    if (c->type == CELL_COMPUTE1)
        c->value = c->compute1_fn(c->inputs[0]->value);
    else
        c->value = c->compute2_fn(c->inputs[0]->value, c->inputs[1]->value);
}

static int max_level(struct reactor *r) {
    int max = 0;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        if (c->type != CELL_INPUT && c->level > max)
            max = c->level;
    }
    return max;
}

static void propagate_level(struct reactor *r, int lvl) {
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        if (c->type == CELL_INPUT || c->level != lvl || !c->dirty) continue;
        compute_cell(c);
        for (int j = 0; j < c->num_dependents; j++)
            c->dependents[j]->dirty = 1;
    }
}

static void initialize_cells(struct reactor *r) {
    int max = max_level(r);
    for (int lvl = 1; lvl <= max; lvl++)
        propagate_level(r, lvl);
}

struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(*r));
    return r;
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        struct callback *cb = c->callbacks;
        while (cb) {
            struct callback *next = cb->next;
            free(cb);
            cb = next;
        }
        free(c->inputs);
        free(c->dependents);
        free(c);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(*c));
    c->type = CELL_INPUT;
    c->value = initial_value;
    c->level = 0;
    c->prev = initial_value;
    c->dirty = 0;
    c->reactor = r;
    push_cell(r, c);
    return c;
}

static struct cell *create_compute_cell(struct reactor *r, struct cell **inputs, int num_inputs,
                                        compute1 fn1, compute2 fn2) {
    struct cell *c = calloc(1, sizeof(*c));
    c->type = fn2 ? CELL_COMPUTE2 : CELL_COMPUTE1;
    c->num_inputs = num_inputs;
    c->inputs_cap = num_inputs;
    c->inputs = malloc(num_inputs * sizeof(struct cell *));

    int max_level = 0;
    for (int i = 0; i < num_inputs; i++) {
        c->inputs[i] = inputs[i];
        push_dependent(inputs[i], c);
        if (inputs[i]->level > max_level)
            max_level = inputs[i]->level;
    }

    c->compute1_fn = fn1;
    c->compute2_fn = fn2;
    c->level = max_level + 1;
    c->reactor = r;
    c->dirty = 1;
    cell_compute:
    compute_cell(c);
    c->prev = c->value;
    push_cell(r, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 fn) {
    struct cell *inputs[1] = { in };
    return create_compute_cell(r, inputs, 1, fn, NULL);
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2, compute2 fn) {
    struct cell *inputs[2] = { in1, in2 };
    return create_compute_cell(r, inputs, 2, NULL, fn);
}

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (c->type != CELL_INPUT) return;
    c->value = new_value;

    struct reactor *r = c->reactor;

    int max = max_level(r);

    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->type == CELL_INPUT) continue;
        cell->dirty = 1;
        cell->prev = cell->value;
    }

    for (int lvl = 1; lvl <= max; lvl++)
        propagate_level(r, lvl);

    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->type == CELL_INPUT || cell->value == cell->prev) continue;

        struct callback *cb = cell->callbacks;
        while (cb) {
            struct callback *next = cb->next;
            cb->cb(cb->owner, cell->value);
            cb = next;
        }
    }
}

callback_id add_callback(struct cell *c, void *owner, callback cb) {
    struct callback *new_cb = calloc(1, sizeof(*new_cb));
    new_cb->id = c->next_callback_id++;
    new_cb->owner = owner;
    new_cb->cb = cb;
    new_cb->next = c->callbacks;
    c->callbacks = new_cb;
    return new_cb->id;
}

void remove_callback(struct cell *c, callback_id id) {
    struct callback *prev = NULL;
    struct callback *cur = c->callbacks;
    while (cur) {
        if (cur->id == id) {
            if (prev) prev->next = cur->next;
            else c->callbacks = cur->next;
            free(cur);
            return;
        }
        prev = cur;
        cur = cur->next;
    }
}
```

Wait, I have a typo (`cell_compute:` label). Let me fix that.

react.c
```c
#include "react.h"
#include <stdlib.h>
#include <string.h>

enum cell_type { CELL_INPUT, CELL_COMPUTE1, CELL_COMPUTE2 };

struct callback {
    callback_id id;
    void *owner;
    callback cb;
    struct callback *next;
};

struct cell {
    enum cell_type type;
    int value;
    int level;

    struct cell **inputs;
    int num_inputs;
    int inputs_cap;
    compute1 compute1_fn;
    compute2 compute2_fn;

    struct cell **dependents;
    int num_dependents;
    int dependents_cap;

    struct callback *callbacks;
    callback_id next_callback_id;

    struct reactor *reactor;

    int dirty;
    int prev;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int cap;
};

static void push_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->cap) {
        r->cap = r->cap ? r->cap * 2 : 8;
        r->cells = realloc(r->cells, r->cap * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
}

static void push_dependent(struct cell *c, struct cell *dep) {
    if (c->num_dependents == c->dependents_cap) {
        c->dependents_cap = c->dependents_cap ? c->dependents_cap * 2 : 4;
        c->dependents = realloc(c->dependents, c->dependents_cap * sizeof(struct cell *));
    }
    c->dependents[c->num_dependents++] = dep;
}

static void compute_cell(struct cell *c) {
    if (c->type == CELL_COMPUTE1)
        c->value = c->compute1_fn(c->inputs[0]->value);
    else
        c->value = c->compute2_fn(c->inputs[0]->value, c->inputs[1]->value);
}

static int max_level(struct reactor *r) {
    int max = 0;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        if (c->type != CELL_INPUT && c->level > max)
            max = c->level;
    }
    return max;
}

static void propagate_level(struct reactor *r, int lvl) {
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        if (c->type == CELL_INPUT || c->level != lvl || !c->dirty) continue;
        compute_cell(c);
        for (int j = 0; j < c->num_dependents; j++)
            c->dependents[j]->dirty = 1;
    }
}

static void initialize_cells(struct reactor *r) {
    int max = max_level(r);
    for (int lvl = 1; lvl <= max; lvl++)
        propagate_level(r, lvl);
}

struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(*r));
    return r;
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        struct callback *cb = c->callbacks;
        while (cb) {
            struct callback *next = cb->next;
            free(cb);
            cb = next;
        }
        free(c->inputs);
        free(c->dependents);
        free(c);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(*c));
    c->type = CELL_INPUT;
    c->value = initial_value;
    c->level = 0;
    c->prev = initial_value;
    c->dirty = 0;
    c->reactor = r;
    push_cell(r, c);
    return c;
}

static struct cell *create_compute_cell(struct reactor *r, struct cell **inputs, int num_inputs,
                                        compute1 fn1, compute2 fn2) {
    struct cell *c = calloc(1, sizeof(*c));
    c->type = fn2 ? CELL_COMPUTE2 : CELL_COMPUTE1;
    c->num_inputs = num_inputs;
    c->inputs_cap = num_inputs;
    c->inputs = malloc(num_inputs * sizeof(struct cell *));

    int max_level = 0;
    for (int i = 0; i < num_inputs; i++) {
        c->inputs[i] = inputs[i];
        push_dependent(inputs[i], c);
        if (inputs[i]->level > max_level)
            max_level = inputs[i]->level;
    }

    c->compute1_fn = fn1;
    c->compute2_fn = fn2;
    c->level = max_level + 1;
    c->reactor = r;
    c->dirty = 1;
    compute_cell(c);
    c->prev = c->value;
    push_cell(r, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 fn) {
    struct cell *inputs[1] = { in };
    return create_compute_cell(r, inputs, 1, fn, NULL);
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2, compute2 fn) {
    struct cell *inputs[2] = { in1, in2 };
    return create_compute_cell(r, inputs, 2, NULL, fn);
}

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (c->type != CELL_INPUT) return;
    c->value = new_value;

    struct reactor *r = c->reactor;

    int max = max_level(r);

    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->type == CELL_INPUT) continue;
        cell->dirty = 1;
        cell->prev = cell->value;
    }

    for (int lvl = 1; lvl <= max; lvl++)
        propagate_level(r, lvl);

    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->type == CELL_INPUT || cell->value == cell->prev) continue;

        struct callback *cb = cell->callbacks;
        while (cb) {
            struct callback *next = cb->next;
            cb->cb(cb->owner, cell->value);
            cb = next;
        }
    }
}

callback_id add_callback(struct cell *c, void *owner, callback cb) {
    struct callback *new_cb = calloc(1, sizeof(*new_cb));
    new_cb->id = c->next_callback_id++;
    new_cb->owner = owner;
    new_cb->cb = cb;
    new_cb->next = c->callbacks;
    c->callbacks = new_cb;
    return new_cb->id;
}

void remove_callback(struct cell *c, callback_id id) {
    struct callback *prev = NULL;
    struct callback *cur = c->callbacks;
    while (cur) {
        if (cur->id == id) {
            if (prev) prev->next = cur->next;
            else c->callbacks = cur->next;
            free(cur);
            return;
        }
        prev = cur;
        cur = cur->next;
    }
}
```

react.h (unchanged):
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