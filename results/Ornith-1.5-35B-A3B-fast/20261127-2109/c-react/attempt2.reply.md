The linker errors show that `react.c` only contains the `#include "react.h"` — none of the functions are actually implemented. I need to provide a full implementation in `react.c`.

The header is already complete and correct, so I only need to rewrite `react.c`.

react.c
```c
#include "react.h"
#include <stdlib.h>

enum cell_type { INPUT_CELL, COMPUTE1_CELL, COMPUTE2_CELL };

struct callback_entry {
    callback_id id;
    void *context;
    callback cb;
    struct callback_entry *next;
};

struct cell {
    int value;
    enum cell_type type;
    struct reactor *reactor;
    int index;

    compute1 fun1;
    compute2 fun2;

    struct cell **deps;
    int num_deps;
    int cap_deps;

    struct cell **downstream;
    int num_downstream;
    int cap_downstream;

    struct callback_entry *callbacks;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int cap_cells;
    callback_id next_callback_id;
};

/* ---- helpers ---- */

static void *xrealloc(void *ptr, size_t size) {
    void *p = realloc(ptr, size);
    if (!p) {
        free(ptr);
        exit(1);
    }
    return p;
}

static void add_downstream(struct cell *parent, struct cell *child) {
    if (parent->num_downstream == parent->cap_downstream) {
        parent->cap_downstream = parent->cap_downstream ? parent->cap_downstream * 2 : 4;
        parent->downstream = xrealloc(parent->downstream,
                                      (size_t)parent->cap_downstream * sizeof(struct cell *));
    }
    parent->downstream[parent->num_downstream++] = child;
}

static struct cell *register_cell(struct reactor *r, struct cell *c) {
    c->reactor = r;
    if (r->num_cells == r->cap_cells) {
        r->cap_cells = r->cap_cells ? r->cap_cells * 2 : 8;
        r->cells = xrealloc(r->cells, (size_t)r->cap_cells * sizeof(struct cell *));
    }
    c->index = r->num_cells;
    r->cells[r->num_cells++] = c;
    return c;
}

/* ---- reactor ---- */

struct reactor *create_reactor(void) {
    return calloc(1, sizeof(struct reactor));
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        struct callback_entry *e = c->callbacks;
        while (e) {
            struct callback_entry *n = e->next;
            free(e);
            e = n;
        }
        free(c->deps);
        free(c->downstream);
        free(c);
    }
    free(r->cells);
    free(r);
}

/* ---- cells ---- */

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->type = INPUT_CELL;
    c->value = initial_value;
    return register_cell(r, c);
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in1, compute1 fun) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->type = COMPUTE1_CELL;
    c->fun1 = fun;
    c->cap_deps = 2;
    c->deps = calloc(2, sizeof(struct cell *));
    c->deps[0] = in1;
    c->num_deps = 1;
    add_downstream(in1, c);
    c->value = fun(in1->value);
    return register_cell(r, c);
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1,
                                  struct cell *in2, compute2 fun) {
    struct cell *c = calloc(1, sizeof(struct cell));
    c->type = COMPUTE2_CELL;
    c->fun2 = fun;
    c->cap_deps = 2;
    c->deps = calloc(2, sizeof(struct cell *));
    c->deps[0] = in1;
    c->deps[1] = in2;
    c->num_deps = 2;
    add_downstream(in1, c);
    add_downstream(in2, c);
    c->value = fun(in1->value, in2->value);
    return register_cell(r, c);
}

int get_cell_value(struct cell *c) {
    return c->value;
}

/* ---- propagation ---- */

/* Post-order DFS over downstream edges. Reversing this order yields a
   topological order where every dependency is processed before its
   dependents. */
static void dfs_visit(struct reactor *r, struct cell *c,
                      int *visited, struct cell **order, int *count) {
    (void)r;
    visited[c->index] = 1;
    for (int i = 0; i < c->num_downstream; i++) {
        struct cell *d = c->downstream[i];
        if (!visited[d->index]) {
            dfs_visit(r, d, visited, order, count);
        }
    }
    order[(*count)++] = c;
}

static void fire_callbacks(struct cell *c, int newval) {
    int n = 0;
    for (struct callback_entry *e = c->callbacks; e; e = e->next) n++;
    struct callback_entry **arr = malloc((size_t)(n ? n : 1) * sizeof(struct callback_entry *));
    int i = 0;
    for (struct callback_entry *e = c->callbacks; e; e = e->next) arr[i++] = e;
    for (int j = 0; j < n; j++) {
        arr[j]->cb(arr[j]->context, newval);
    }
    free(arr);
}

static void propagate(struct cell *root) {
    struct reactor *r = root->reactor;
    int n = r->num_cells;
    int *visited = calloc((size_t)n, sizeof(int));
    struct cell **order = malloc((size_t)n * sizeof(struct cell *));
    int count = 0;
    dfs_visit(r, root, visited, order, &count);

    /* Recompute in reverse post-order (dependencies first). Each compute
       cell is visited exactly once, so its callback fires at most once. */
    for (int i = count - 1; i >= 0; i--) {
        struct cell *cell = order[i];
        if (cell == root) continue; /* root value already set */
        int old = cell->value;
        int nv;
        if (cell->type == COMPUTE1_CELL) {
            nv = cell->fun1(cell->deps[0]->value);
        } else {
            nv = cell->fun2(cell->deps[0]->value, cell->deps[1]->value);
        }
        cell->value = nv;
        if (nv != old) {
            fire_callbacks(cell, nv);
        }
    }

    free(visited);
    free(order);
}

void set_cell_value(struct cell *c, int new_value) {
    if (c->value == new_value) return;
    c->value = new_value;
    propagate(c);
}

/* ---- callbacks ---- */

callback_id add_callback(struct cell *c, void *context, callback cb) {
    struct callback_entry *e = malloc(sizeof(struct callback_entry));
    e->id = c->reactor->next_callback_id++;
    e->context = context;
    e->cb = cb;
    e->next = c->callbacks;
    c->callbacks = e;
    return e->id;
}

void remove_callback(struct cell *c, callback_id id) {
    struct callback_entry *prev = NULL;
    for (struct callback_entry *e = c->callbacks; e; e = e->next) {
        if (e->id == id) {
            if (prev) prev->next = e->next;
            else c->callbacks = e->next;
            free(e);
            return;
        }
        prev = e;
    }
}
```