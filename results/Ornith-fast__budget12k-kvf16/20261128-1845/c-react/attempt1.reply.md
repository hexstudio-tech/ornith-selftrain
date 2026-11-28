Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

My approach:
- Each cell tracks its dependents (cells depending on it) and its inputs
- On `set_cell_value`, I perform a topological sort of all cells (so dependencies are always recomputed before dependents), recompute values, and fire callbacks only when a cell's value actually changed from its previous stable state.

```c
#include "react.h"
#include <stdlib.h>

enum cell_type { INPUT_CELL, COMPUTE1_CELL, COMPUTE2_CELL };

struct callback {
    callback_id id;
    void *userdata;
    callback func;
};

struct cell {
    int value;
    enum cell_type type;

    struct cell *in1;
    struct cell *in2;
    compute1 func1;
    compute2 func2;

    struct cell **dependents;
    int num_dependents;
    int cap_dependents;

    struct callback **callbacks;
    int num_callbacks;
    int cap_callbacks;

    int visited_token;

    struct reactor *reactor;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int cap_cells;

    callback_id next_callback_id;
    int token;
};

/* ------------------------------------------------------------------ */
/* helpers                                                             */
/* ------------------------------------------------------------------ */

static void add_dependent(struct cell *cell, struct cell *dep) {
    if (cell->num_dependents == cell->cap_dependents) {
        cell->cap_dependents = cell->cap_dependents ? cell->cap_dependents * 2 : 4;
        cell->dependents = realloc(cell->dependents,
                                   cell->cap_dependents * sizeof(struct cell *));
    }
    cell->dependents[cell->num_dependents++] = dep;
}

static struct cell *new_cell(struct reactor *r, enum cell_type type) {
    struct cell *cell = calloc(1, sizeof(struct cell));
    cell->reactor = r;
    cell->type = type;

    if (r->num_cells == r->cap_cells) {
        r->cap_cells = r->cap_cells ? r->cap_cells * 2 : 8;
        r->cells = realloc(r->cells, r->cap_cells * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = cell;
    return cell;
}

static void dfs_topo(struct cell *cell, struct cell **order, int *count, int token) {
    if (cell->visited_token == token) return;
    cell->visited_token = token;
    for (int i = 0; i < cell->num_dependents; i++) {
        dfs_topo(cell->dependents[i], order, count, token);
    }
    order[(*count)++] = cell;
}

static void notify_callbacks(struct cell *cell) {
    for (int i = 0; i < cell->num_callbacks; i++) {
        cell->callbacks[i]->func(cell->callbacks[i]->userdata, cell->value);
    }
}

/* ------------------------------------------------------------------ */
/* reactor                                                             */
/* ------------------------------------------------------------------ */

struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(struct reactor));
    r->next_callback_id = 1;
    return r;
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        free(cell->dependents);
        free(cell->callbacks);
        free(cell);
    }
    free(r->cells);
    free(r);
}

/* ------------------------------------------------------------------ */
/* cells                                                               */
/* ------------------------------------------------------------------ */

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *cell = new_cell(r, INPUT_CELL);
    cell->value = initial_value;
    return cell;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in1, compute1 f) {
    struct cell *cell = new_cell(r, COMPUTE1_CELL);
    cell->in1 = in1;
    cell->func1 = f;
    add_dependent(in1, cell);
    cell->value = f(in1->value);
    return cell;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2,
                                  compute2 f) {
    struct cell *cell = new_cell(r, COMPUTE2_CELL);
    cell->in1 = in1;
    cell->in2 = in2;
    cell->func2 = f;
    add_dependent(in1, cell);
    add_dependent(in2, cell);
    cell->value = f(in1->value, in2->value);
    return cell;
}

int get_cell_value(struct cell *cell) {
    return cell->value;
}

void set_cell_value(struct cell *input, int new_value) {
    if (input->type != INPUT_CELL) return;
    if (input->value == new_value) return;

    input->value = new_value;
    struct reactor *r = input->reactor;

    struct cell **order = malloc((r->num_cells ? r->num_cells : 1) * sizeof(struct cell *));
    int count = 0;
    r->token++;
    int token = r->token;
    for (int i = 0; i < r->num_cells; i++) {
        if (r->cells[i]->visited_token != token) {
            dfs_topo(r->cells[i], order, &count, token);
        }
    }

    for (int i = 0; i < count; i++) {
        struct cell *cell = order[i];
        int new_val;
        if (cell->type == COMPUTE1_CELL) {
            new_val = cell->func1(cell->in1->value);
        } else if (cell->type == COMPUTE2_CELL) {
            new_val = cell->func2(cell->in1->value, cell->in2->value);
        } else {
            continue;
        }
        if (new_val != cell->value) {
            cell->value = new_val;
            notify_callbacks(cell);
        }
    }

    free(order);
}

/* ------------------------------------------------------------------ */
/* callbacks                                                           */
/* ------------------------------------------------------------------ */

callback_id add_callback(struct cell *cell, void *userdata, callback cb) {
    if (cell->num_callbacks == cell->cap_callbacks) {
        cell->cap_callbacks = cell->cap_callbacks ? cell->cap_callbacks * 2 : 4;
        cell->callbacks = realloc(cell->callbacks,
                                  cell->cap_callbacks * sizeof(struct callback *));
    }
    struct callback *c = calloc(1, sizeof(struct callback));
    c->id = cell->reactor->next_callback_id++;
    c->userdata = userdata;
    c->func = cb;
    cell->callbacks[cell->num_callbacks++] = c;
    return c->id;
}

void remove_callback(struct cell *cell, callback_id id) {
    for (int i = 0; i < cell->num_callbacks; i++) {
        if (cell->callbacks[i]->id == id) {
            for (int j = i; j < cell->num_callbacks - 1; j++) {
                cell->callbacks[j] = cell->callbacks[j + 1];
            }
            free(cell->callbacks[cell->num_callbacks - 1]);
            cell->num_callbacks--;
            return;
        }
    }
}
```

**Key design decisions:**

1. **Topological sort** (`dfs_topo`): I traverse the `dependents` graph and post-order each node, which produces an ordering where every cell appears *after* all cells it depends on. This guarantees that when a compute cell is recomputed, all of its inputs already hold their new stable values — even for diamond-shaped dependency graphs.

2. **Change detection for callbacks**: A callback fires only when a compute cell's freshly computed value differs from its current value. Since we recompute in topological order, the value stored is the final stable-state value, so callbacks reflect the net change between stable states.

3. **No-op on unchanged input**: If `set_cell_value` is called with the same value, propagation is skipped entirely, so no spurious callbacks fire.

4. **Token-based visited tracking**: Avoids re-initializing a visited array on every `set_cell_value`.