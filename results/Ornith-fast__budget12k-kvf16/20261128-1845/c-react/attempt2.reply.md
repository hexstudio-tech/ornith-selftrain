Looking at the errors, they're all **undefined reference** (linker) errors for functions that ARE defined in `react.c`. This means `react.c` failed to compile—most likely due to **declarations after statements**, which is illegal in strict C90 mode (a common `-pedantic`/`-std=c90` setting). My original code had things like `struct reactor *r = ...` and `for (int i = ...)` after other statements.

I'll rewrite with all declarations at the top of each block (C90-compatible):

path/to/react.c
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

static void add_dependent(struct cell *cell, struct cell *dep) {
    if (cell->num_dependents == cell->cap_dependents) {
        cell->cap_dependents = cell->cap_dependents ? cell->cap_dependents * 2 : 4;
        cell->dependents = realloc(cell->dependents,
                                   cell->cap_dependents * sizeof(struct cell *));
    }
    cell->dependents[cell->num_dependents++] = dep;
}

static struct cell *new_cell(struct reactor *r, enum cell_type type) {
    struct cell *cell;
    cell = calloc(1, sizeof(struct cell));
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
    int i;
    if (cell->visited_token == token) return;
    cell->visited_token = token;
    for (i = 0; i < cell->num_dependents; i++) {
        dfs_topo(cell->dependents[i], order, count, token);
    }
    order[(*count)++] = cell;
}

static void notify_callbacks(struct cell *cell) {
    int i;
    for (i = 0; i < cell->num_callbacks; i++) {
        cell->callbacks[i]->func(cell->callbacks[i]->userdata, cell->value);
    }
}

struct reactor *create_reactor(void) {
    struct reactor *r;
    r = calloc(1, sizeof(struct reactor));
    r->next_callback_id = 1;
    return r;
}

void destroy_reactor(struct reactor *r) {
    int i;
    struct cell *cell;
    if (!r) return;
    for (i = 0; i < r->num_cells; i++) {
        cell = r->cells[i];
        free(cell->dependents);
        free(cell->callbacks);
        free(cell);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *cell;
    cell = new_cell(r, INPUT_CELL);
    cell->value = initial_value;
    return cell;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in1, compute1 f) {
    struct cell *cell;
    cell = new_cell(r, COMPUTE1_CELL);
    cell->in1 = in1;
    cell->func1 = f;
    add_dependent(in1, cell);
    cell->value = f(in1->value);
    return cell;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1, struct cell *in2,
                                  compute2 f) {
    struct cell *cell;
    cell = new_cell(r, COMPUTE2_CELL);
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
    struct reactor *r;
    struct cell **order;
    int count;
    int token;
    int i;
    struct cell *cell;
    int new_val;

    if (input->type != INPUT_CELL) return;
    if (input->value == new_value) return;

    input->value = new_value;
    r = input->reactor;

    order = malloc((r->num_cells ? r->num_cells : 1) * sizeof(struct cell *));
    count = 0;
    r->token++;
    token = r->token;
    for (i = 0; i < r->num_cells; i++) {
        if (r->cells[i]->visited_token != token) {
            dfs_topo(r->cells[i], order, &count, token);
        }
    }

    for (i = 0; i < count; i++) {
        cell = order[i];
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

callback_id add_callback(struct cell *cell, void *userdata, callback cb) {
    struct callback *c;
    if (cell->num_callbacks == cell->cap_callbacks) {
        cell->cap_callbacks = cell->cap_callbacks ? cell->cap_callbacks * 2 : 4;
        cell->callbacks = realloc(cell->callbacks,
                                  cell->cap_callbacks * sizeof(struct callback *));
    }
    c = calloc(1, sizeof(struct callback));
    c->id = cell->reactor->next_callback_id++;
    c->userdata = userdata;
    c->func = cb;
    cell->callbacks[cell->num_callbacks++] = c;
    return c->id;
}

void remove_callback(struct cell *cell, callback_id id) {
    int i;
    int j;
    for (i = 0; i < cell->num_callbacks; i++) {
        if (cell->callbacks[i]->id == id) {
            for (j = i; j < cell->num_callbacks - 1; j++) {
                cell->callbacks[j] = cell->callbacks[j + 1];
            }
            free(cell->callbacks[cell->num_callbacks - 1]);
            cell->num_callbacks--;
            return;
        }
    }
}
```

**What was wrong:** My first version declared variables after executable statements (e.g. `struct reactor *r = ...;` and `for (int i = ...; ...)`). Under a strict C90 compiler flag (common in these C tracks, often with `-pedantic`), that is a hard compile error, so `react.c` produced no object file—and the linker then reported every symbol it defines as "undefined reference."

**The fix:** Move every declaration to the top of its block and avoid `for`-loop declarations, making the file valid in both C90 and C11. The logic is unchanged:
- `dfs_topo` post-order traversal yields a topological order (dependencies recomputed before dependents), using a per-call `token` so already-visited cells aren't revisited.
- `set_cell_value` recomputes in that order and fires callbacks only when a compute cell's value actually changed, so callbacks reflect the net change between stable states.