Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

My design:
- **Reactor** holds all cells and a cached topological order.
- **Cells** track their value, inputs, reverse-dependency edges (dependents), and callbacks.
- **Propagation** uses a topological sort so each compute cell is evaluated exactly once per change, in dependency order. Callbacks fire only when a cell's value actually changes.

react.c
```c
#include "react.h"
#include <stdlib.h>

enum cell_type { INPUT, COMPUTE1, COMPUTE2 };

struct callback {
    callback_id id;
    void *data;
    callback fn;
    int active;
};

struct cell {
    struct reactor *reactor;
    int type;
    int value;

    struct cell *inputs[2];
    compute1 fn1;
    compute2 fn2;

    struct cell **dependents;
    int num_dependents;
    int cap_dependents;

    struct callback **callbacks;
    int num_callbacks;
    int cap_callbacks;

    int dirty;

    /* topological sort helpers */
    int visited;      /* 0 = unvisited, 1 = in progress, 2 = done */
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int cap_cells;

    struct cell **topo;
    int topo_count;
    int topo_valid;

    int next_callback_id;
};

/* ---- small helpers ---- */

static void add_dependent(struct cell *parent, struct cell *child) {
    if (parent->num_dependents == parent->cap_dependents) {
        parent->cap_dependents = parent->cap_dependents ? parent->cap_dependents * 2 : 4;
        parent->dependents = realloc(parent->dependents,
                                     parent->cap_dependents * sizeof(struct cell *));
    }
    parent->dependents[parent->num_dependents++] = child;
}

static void add_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->cap_cells) {
        r->cap_cells = r->cap_cells ? r->cap_cells * 2 : 4;
        r->cells = realloc(r->cells, r->cap_cells * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
    c->reactor = r;
    r->topo_valid = 0;
}

/* ---- topological sort (DFS, post-order) ---- */

static int dfs_visit(struct cell *c, struct reactor *r,
                     struct cell **order, int *pos) {
    c->visited = 1;
    for (int i = 0; i < c->num_dependents; i++) {
        struct cell *d = c->dependents[i];
        if (d->visited == 1)
            return 0;                 /* back-edge => cycle */
        if (d->visited == 0) {
            if (!dfs_visit(d, r, order, pos))
                return 0;
        }
    }
    c->visited = 2;
    order[(*pos)++] = c;              /* post-order: dependents before dependents' dependents */
    return 1;
}

static int topo_sort(struct reactor *r) {
    for (int i = 0; i < r->num_cells; i++)
        r->cells[i]->visited = 0;

    r->topo = realloc(r->topo, r->num_cells * sizeof(struct cell *));
    int pos = 0;
    for (int i = 0; i < r->num_cells; i++) {
        if (r->cells[i]->visited == 0) {
            if (!dfs_visit(r->cells[i], r, r->topo, &pos))
                return 0;             /* cycle: cannot propagate */
        }
    }
    r->topo_count = pos;
    r->topo_valid = 1;
    return 1;
}

/* ---- propagation ---- */

static int recompute(struct cell *c) {
    if (c->type == INPUT)
        return c->value;
    if (c->type == COMPUTE1)
        return c->fn1(c->inputs[0]->value);
    return c->fn2(c->inputs[0]->value, c->inputs[1]->value);
}

void set_cell_value(struct cell *input, int new_value) {
    if (input->type != INPUT)
        return;
    if (input->value == new_value)
        return;

    input->value = new_value;
    input->dirty = true;

    if (!input->reactor->topo_valid) {
        if (!topo_sort(input->reactor))
            return;
    }
    struct reactor *r = input->reactor;

    /* process in topological order: sources first (high index) to leaves (low index) */
    for (int i = r->topo_count - 1; i >= 0; i--) {
        struct cell *c = r->topo[i];
        if (!c->dirty)
            continue;
        c->dirty = false;

        int old_value = c->value;
        int new_val = recompute(c);
        c->value = new_val;

        if (new_val != old_value) {
            for (int j = 0; j < c->num_callbacks; j++) {
                if (c->callbacks[j]->active)
                    c->callbacks[j]->fn(c->callbacks[j]->data, new_val);
            }
            for (int j = 0; j < c->num_dependents; j++)
                c->dependents[j]->dirty = true;
        }
    }
}

/* ---- creation / destruction ---- */

struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(struct reactor));
    r->topo = malloc(sizeof(struct cell *));
    r->topo_count = 0;
    r->topo_valid = 0;
    r->next_callback_id = 1;
    return r;
}

void destroy_reactor(struct reactor *r) {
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
    free(r->topo);
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->type = INPUT;
    c->value = initial_value;
    add_cell(r, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in0, compute1 fn) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->type = COMPUTE1;
    c->inputs[0] = in0;
    c->fn1 = fn;
    add_cell(r, c);
    add_dependent(in0, c);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in0,
                                  struct cell *in1, compute2 fn) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->type = COMPUTE2;
    c->inputs[0] = in0;
    c->inputs[1] = in1;
    c->fn2 = fn;
    add_cell(r, c);
    add_dependent(in0, c);
    add_dependent(in1, c);
    return c;
}

/* ---- access ---- */

int get_cell_value(struct cell *c) {
    return c->value;
}

/* ---- callbacks ---- */

callback_id add_callback(struct cell *c, void *data, callback fn) {
    if (c->num_callbacks == c->cap_callbacks) {
        c->cap_callbacks = c->cap_callbacks ? c->cap_callbacks * 2 : 4;
        c->callbacks = realloc(c->callbacks,
                               c->cap_callbacks * sizeof(struct callback *));
    }
    struct callback *cb = calloc(1, sizeof(struct callback));
    cb->id = c->reactor->next_callback_id++;
    cb->data = data;
    cb->fn = fn;
    cb->active = 1;
    c->callbacks[c->num_callbacks++] = cb;
    return cb->id;
}

void remove_callback(struct cell *c, callback_id id) {
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i]->id == id) {
            c->callbacks[i]->active = 0;
            return;
        }
    }
}
```