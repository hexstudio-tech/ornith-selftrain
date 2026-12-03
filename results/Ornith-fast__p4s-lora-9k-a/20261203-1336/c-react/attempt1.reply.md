Looking at this task, I need to implement a reactive system with:
- Input cells (settable values)
- Compute cells (values derived from other cells)
- Value propagation when inputs change
- Change callbacks on compute cells

My approach: maintain a reverse-edge graph (downstream cells), compute a topological order once, then on `set_cell_value` propagate changes in topological order and fire callbacks for cells whose values changed.

react.c
```c
#include "react.h"
#include <stdlib.h>

struct callback {
    callback_id id;
    void *data;
    callback func;
};

struct cell {
    struct reactor *reactor;

    int value;
    int is_input;

    /* compute cell dependencies */
    struct cell *inputs[2];
    int num_inputs;
    compute1 compute1_func;
    compute2 compute2_func;

    /* reverse edges: cells that depend on this cell */
    struct cell **downstream;
    int num_downstream;
    int capacity_downstream;

    /* callbacks */
    struct callback **callbacks;
    int num_callbacks;
    int capacity_callbacks;
    int next_callback_id;

    int visited;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int capacity;

    struct cell **topo_order;
    int topo_count;
    int topo_computed;
};

struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(struct reactor));
    return r;
}

static void add_downstream(struct cell *upstream, struct cell *downstream) {
    if (upstream->num_downstream == upstream->capacity_downstream) {
        upstream->capacity_downstream =
            upstream->capacity_downstream ? upstream->capacity_downstream * 2 : 4;
        upstream->downstream = realloc(
            upstream->downstream,
            upstream->capacity_downstream * sizeof(struct cell *));
    }
    upstream->downstream[upstream->num_downstream++] = downstream;
}

static int compute_cell(struct cell *c) {
    if (c->is_input) {
        return c->value;
    }
    if (c->num_inputs == 1) {
        return c->compute1_func(c->inputs[0]->value);
    }
    return c->compute2_func(c->inputs[0]->value, c->inputs[1]->value);
}

static void topo_dfs(struct cell *c, struct reactor *r) {
    c->visited = 1;
    for (int i = 0; i < c->num_downstream; i++) {
        struct cell *d = c->downstream[i];
        if (!d->visited) {
            topo_dfs(d, r);
        }
    }
    r->topo_order[r->topo_count++] = c;
}

static void compute_topo_order(struct reactor *r) {
    for (int i = 0; i < r->num_cells; i++) {
        r->cells[i]->visited = 0;
    }
    r->topo_count = 0;
    for (int i = 0; i < r->num_cells; i++) {
        if (!r->cells[i]->visited) {
            topo_dfs(r->cells[i], r);
        }
    }
    /* topo_dfs yields reverse topological order (downstream first); reverse it. */
    for (int i = 0; i < r->topo_count / 2; i++) {
        struct cell *tmp = r->topo_order[i];
        r->topo_order[i] = r->topo_order[r->topo_count - 1 - i];
        r->topo_order[r->topo_count - 1 - i] = tmp;
    }
    r->topo_computed = 1;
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
        free(c->downstream);
        free(c);
    }
    free(r->topo_order);
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->value = initial_value;
    c->is_input = 1;
    c->next_callback_id = 1;

    if (r->num_cells == r->capacity) {
        r->capacity = r->capacity ? r->capacity * 2 : 4;
        r->cells = realloc(r->cells, r->capacity * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 func) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->is_input = 0;
    c->num_inputs = 1;
    c->inputs[0] = in;
    c->compute1_func = func;
    c->next_callback_id = 1;
    c->value = func(in->value);

    add_downstream(in, c);

    if (r->num_cells == r->capacity) {
        r->capacity = r->capacity ? r->capacity * 2 : 4;
        r->cells = realloc(r->cells, r->capacity * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1,
                                  struct cell *in2, compute2 func) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->reactor = r;
    c->is_input = 0;
    c->num_inputs = 2;
    c->inputs[0] = in1;
    c->inputs[1] = in2;
    c->compute2_func = func;
    c->next_callback_id = 1;
    c->value = func(in1->value, in2->value);

    add_downstream(in1, c);
    add_downstream(in2, c);

    if (r->num_cells == r->capacity) {
        r->capacity = r->capacity ? r->capacity * 2 : 4;
        r->cells = realloc(r->cells, r->capacity * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
    return c;
}

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (!c->is_input) {
        return;
    }
    if (c->value == new_value) {
        return;
    }
    c->value = new_value;

    struct reactor *r = c->reactor;

    if (!r->topo_computed) {
        if (!r->topo_order) {
            r->topo_order = malloc(r->num_cells * sizeof(struct cell *));
        }
        compute_topo_order(r);
    }

    /* Propagate changes in topological order, collecting cells that changed. */
    struct cell **changed = malloc((r->num_cells ? r->num_cells : 1) *
                                   sizeof(struct cell *));
    int num_changed = 0;

    for (int i = 0; i < r->topo_count; i++) {
        struct cell *cell = r->topo_order[i];
        if (cell->is_input) {
            continue;
        }
        int new_val = compute_cell(cell);
        if (new_val != cell->value) {
            cell->value = new_val;
            changed[num_changed++] = cell;
        }
    }

    /* Fire callbacks for cells whose value changed in the new stable state. */
    for (int i = 0; i < num_changed; i++) {
        struct cell *cell = changed[i];
        for (int j = 0; j < cell->num_callbacks; j++) {
            cell->callbacks[j]->func(cell->callbacks[j]->data, cell->value);
        }
    }

    free(changed);
}

callback_id add_callback(struct cell *c, void *data, callback func) {
    if (c->num_callbacks == c->capacity_callbacks) {
        c->capacity_callbacks =
            c->capacity_callbacks ? c->capacity_callbacks * 2 : 4;
        c->callbacks = realloc(c->callbacks,
                               c->capacity_callbacks * sizeof(struct callback *));
    }
    struct callback *cb = calloc(1, sizeof(struct callback));
    cb->id = c->next_callback_id++;
    cb->data = data;
    cb->func = func;
    c->callbacks[c->num_callbacks++] = cb;
    return cb->id;
}

void remove_callback(struct cell *c, callback_id id) {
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