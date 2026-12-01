Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

My approach:
- Use a reactor that tracks all cells
- Each cell tracks its dependents (for propagation)
- On `set_cell_value`, do a topological sort of affected cells (DFS), recompute in order, then fire callbacks for changed values
- Include cycle detection when creating compute cells

react.c
```c
#include "react.h"
#include <stdlib.h>

enum cell_type {
    INPUT_CELL,
    COMPUTE1_CELL,
    COMPUTE2_CELL
};

struct callback {
    callback_id id;
    void *data;
    callback cb;
    int active;
};

struct cell {
    int value;
    int old_value;
    enum cell_type type;
    struct reactor *reactor;

    struct cell *inputs[2];
    compute1 compute1_fn;
    compute2 compute2_fn;

    struct cell **dependents;
    size_t dependent_count;
    size_t dependent_capacity;

    struct callback *callbacks;
    size_t callback_count;
    size_t callback_capacity;
    callback_id next_callback_id;

    int visited;
};

struct reactor {
    struct cell **cells;
    size_t cell_count;
    size_t cell_capacity;
};

static void *xmalloc(size_t n) {
    void *p = malloc(n);
    if (!p) exit(1);
    return p;
}

static void *xcalloc(size_t n, size_t s) {
    void *p = calloc(n, s);
    if (!p) exit(1);
    return p;
}

static void *xrealloc(void *p, size_t n) {
    void *q = realloc(p, n);
    if (!q) exit(1);
    return q;
}

static struct reactor *create_reactor(void) {
    struct reactor *r = xcalloc(1, sizeof(struct reactor));
    r->cell_capacity = 8;
    r->cells = xmalloc(sizeof(struct cell *) * r->cell_capacity);
    r->cell_count = 0;
    return r;
}

static struct cell *add_cell(struct reactor *r, struct cell *c) {
    if (r->cell_count == r->cell_capacity) {
        r->cell_capacity *= 2;
        r->cells = xrealloc(r->cells, sizeof(struct cell *) * r->cell_capacity);
    }
    r->cells[r->cell_count++] = c;
    return c;
}

static void add_dependent(struct cell *parent, struct cell *child) {
    if (parent->dependent_count == parent->dependent_capacity) {
        parent->dependent_capacity *= 2;
        parent->dependents = xrealloc(parent->dependents,
                                      sizeof(struct cell *) * parent->dependent_capacity);
    }
    parent->dependents[parent->dependent_count++] = child;
}

static void remove_dependent(struct cell *parent, struct cell *child) {
    for (size_t i = 0; i < parent->dependent_count; i++) {
        if (parent->dependents[i] == child) {
            for (size_t j = i; j + 1 < parent->dependent_count; j++) {
                parent->dependents[j] = parent->dependents[j + 1];
            }
            parent->dependent_count--;
            return;
        }
    }
}

static int cell_reachable(struct reactor *r, struct cell *start, struct cell *target) {
    int *visited = xcalloc(r->cell_count ? r->cell_count : 1, sizeof(int));
    struct cell **stack = xmalloc(sizeof(struct cell *) * (r->cell_count + 1));
    size_t top = 0;
    int found = 0;

    stack[top++] = start;
    while (top > 0) {
        struct cell *cur = stack[--top];
        if (cur == target) { found = 1; break; }
        if (visited[cur - r->cells]) continue;
        visited[cur - r->cells] = 1;
        for (size_t i = 0; i < cur->dependent_count; i++) {
            struct cell *dep = cur->dependents[i];
            if (cur == start && dep == target) continue; /* skip the direct edge we added */
            stack[top++] = dep;
        }
    }
    free(stack);
    free(visited);
    return found;
}

static struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = xcalloc(1, sizeof(struct cell));
    c->reactor = r;
    c->type = INPUT_CELL;
    c->value = initial_value;
    return add_cell(r, c);
}

static struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 fn) {
    struct cell *c = xcalloc(1, sizeof(struct cell));
    c->reactor = r;
    c->type = COMPUTE1_CELL;
    c->inputs[0] = in;
    c->compute1_fn = fn;

    add_dependent(in, c);
    if (cell_reachable(r, in, c)) {
        remove_dependent(in, c);
        free(c);
        return NULL;
    }

    c->value = fn(in->value);
    return add_cell(r, c);
}

static struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2, compute2 fn) {
    struct cell *c = xcalloc(1, sizeof(struct cell));
    c->reactor = r;
    c->type = COMPUTE2_CELL;
    c->inputs[0] = in1;
    c->inputs[1] = in2;
    c->compute2_fn = fn;

    add_dependent(in1, c);
    if (in2 != in1) add_dependent(in2, c);

    if (cell_reachable(r, in1, c) || (in2 != in1 && cell_reachable(r, in2, c))) {
        remove_dependent(in1, c);
        if (in2 != in1) remove_dependent(in2, c);
        free(c);
        return NULL;
    }

    c->value = fn(in1->value, in2->value);
    return add_cell(r, c);
}

static int compute_value(struct cell *c) {
    if (c->type == COMPUTE1_CELL) {
        return c->compute1_fn(c->inputs[0]->value);
    } else if (c->type == COMPUTE2_CELL) {
        return c->compute2_fn(c->inputs[0]->value, c->inputs[1]->value);
    }
    return c->value;
}

static void topo_visit(struct reactor *r, struct cell *c, int *visited,
                       struct cell **order, size_t *order_count) {
    visited[c - r->cells] = 1;
    for (size_t i = 0; i < c->dependent_count; i++) {
        struct cell *d = c->dependents[i];
        if (!visited[d - r->cells]) {
            topo_visit(r, d, visited, order, order_count);
        }
    }
    order[(*order_count)++] = c;
}

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (c->type != INPUT_CELL) return;
    if (c->value == new_value) return;

    struct reactor *r = c->reactor;
    size_t n = r->cell_count;

    int *visited = xcalloc(n ? n : 1, sizeof(int));
    struct cell **order = xmalloc(sizeof(struct cell *) * (n + 1));
    size_t order_count = 0;

    topo_visit(r, c, visited, order, &order_count);

    c->old_value = c->value;
    c->value = new_value;

    for (size_t i = 0; i < order_count; i++) {
        struct cell *cell = order[i];
        if (cell->type != INPUT_CELL) {
            cell->old_value = cell->value;
            cell->value = compute_value(cell);
        }
    }

    for (size_t i = 0; i < order_count; i++) {
        struct cell *cell = order[i];
        if (cell->type == INPUT_CELL) continue;
        if (cell->value != cell->old_value) {
            for (size_t j = 0; j < cell->callback_count; j++) {
                if (cell->callbacks[j].active) {
                    cell->callbacks[j].cb(cell->callbacks[j].data, cell->value);
                }
            }
        }
    }

    free(visited);
    free(order);
}

typedef void (*callback)(void *, int);
typedef int callback_id;

callback_id add_callback(struct cell *c, void *data, callback cb) {
    if (c->callback_count == c->callback_capacity) {
        c->callback_capacity *= 2;
        c->callbacks = xrealloc(c->callbacks,
                                sizeof(struct callback) * c->callback_capacity);
    }
    callback_id id = c->next_callback_id++;
    c->callbacks[c->callback_count].id = id;
    c->callbacks[c->callback_count].data = data;
    c->callbacks[c->callback_count].cb = cb;
    c->callbacks[c->callback_count].active = 1;
    c->callback_count++;
    return id;
}

void remove_callback(struct cell *c, callback_id id) {
    for (size_t i = 0; i < c->callback_count; i++) {
        if (c->callbacks[i].active && c->callbacks[i].id == id) {
            c->callbacks[i].active = 0;
            return;
        }
    }
}

void destroy_reactor(struct reactor *r) {
    for (size_t i = 0; i < r->cell_count; i++) {
        struct cell *c = r->cells[i];
        free(c->dependents);
        free(c->callbacks);
        free(c);
    }
    free(r->cells);
    free(r);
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