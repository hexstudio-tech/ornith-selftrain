Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

Let me design the solution:
- **Reactor**: holds all cells
- **Cells**: either input (settable) or compute (derived from inputs)
- **Propagation**: topological order recomputation when inputs change
- **Callbacks**: fired when a compute cell's value changes between stable states

```c
path/react.c
```

```c
#include "react.h"
#include <stdlib.h>
#include <string.h>

enum cell_type { INPUT, COMPUTE };

struct callback {
    callback_id id;
    void *data;
    callback fn;
};

struct cell {
    enum cell_type type;
    struct reactor *reactor;
    int index;      /* index within reactor->cells */
    int value;

    /* compute cell specifics */
    struct cell **inputs;
    size_t num_inputs;
    compute1 func1;
    compute2 func2;

    /* reverse edges: cells that depend on this one */
    struct cell **dependents;
    size_t num_dependents;
    size_t cap_dependents;

    struct callback *callbacks;
    size_t num_callbacks;
    size_t cap_callbacks;

    /* DFS state used during topological sort */
    int visited;
};

struct reactor {
    struct cell **cells;
    size_t num_cells;
    size_t cap_cells;
};

/* ---- small dynamic helpers ---- */

static void *xmalloc(size_t n) {
    void *p = malloc(n);
    if (!p) exit(1);
    return p;
}

static void *xrealloc(void *p, size_t n) {
    void *q = realloc(p, n);
    if (!q) exit(1);
    return q;
}

/* ---- reactor lifecycle ---- */

struct reactor *create_reactor(void) {
    struct reactor *r = xmalloc(sizeof(*r));
    r->num_cells = 0;
    r->cap_cells = 8;
    r->cells = xmalloc(r->cap_cells * sizeof(*r->cells));
    return r;
}

static void free_cell(struct cell *c) {
    free(c->inputs);
    free(c->dependents);
    free(c->callbacks);
    free(c);
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (size_t i = 0; i < r->num_cells; i++) {
        free_cell(r->cells[i]);
    }
    free(r->cells);
    free(r);
}

/* ---- cell registration / growth ---- */

static void reactor_add_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->cap_cells) {
        r->cap_cells *= 2;
        r->cells = xrealloc(r->cells, r->cap_cells * sizeof(*r->cells));
    }
    r->cells[r->num_cells++] = c;
}

static void cell_add_dependent(struct cell *parent, struct cell *child) {
    if (parent->num_dependents == parent->cap_dependents) {
        if (parent->cap_dependents == 0) parent->cap_dependents = 4;
        else parent->cap_dependents *= 2;
        parent->dependents = xrealloc(parent->dependents,
                                      parent->cap_dependents * sizeof(*parent->dependents));
    }
    parent->dependents[parent->num_dependents++] = child;
}

/* ---- cell creation ---- */

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = xmalloc(sizeof(*c));
    c->type = INPUT;
    c->reactor = r;
    c->index = (int)r->num_cells;
    c->value = initial_value;
    c->inputs = NULL;
    c->num_inputs = 0;
    c->func1 = NULL;
    c->func2 = NULL;
    c->dependents = NULL;
    c->num_dependents = 0;
    c->cap_dependents = 0;
    c->callbacks = NULL;
    c->num_callbacks = 0;
    c->cap_callbacks = 0;
    c->visited = 0;
    reactor_add_cell(r, c);
    return c;
}

static struct cell *create_compute_cell(struct reactor *r, struct cell *a,
                                        struct cell *b, compute1 f1, compute2 f2) {
    struct cell *c = xmalloc(sizeof(*c));
    c->type = COMPUTE;
    c->reactor = r;
    c->index = (int)r->num_cells;
    c->value = 0;
    c->func1 = f1;
    c->func2 = f2;
    c->dependents = NULL;
    c->num_dependents = 0;
    c->cap_dependents = 0;
    c->callbacks = NULL;
    c->num_callbacks = 0;
    c->cap_callbacks = 0;
    c->visited = 0;

    c->num_inputs = (b != NULL) ? 2 : 1;
    c->inputs = xmalloc(c->num_inputs * sizeof(*c->inputs));
    c->inputs[0] = a;
    if (b != NULL) c->inputs[1] = b;

    cell_add_dependent(a, c);
    if (b != NULL) cell_add_dependent(b, c);

    reactor_add_cell(r, c);
    c->value = c->compute(c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *a, compute1 f) {
    return create_compute_cell(r, a, NULL, f, NULL);
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *a,
                                  struct cell *b, compute2 f) {
    return create_compute_cell(r, a, b, NULL, f);
}

/* ---- value access ---- */

int get_cell_value(struct cell *c) {
    return c->value;
}

/* ---- callbacks ---- */

callback_id add_callback(struct cell *c, void *data, callback fn) {
    if (c->num_callbacks == c->cap_callbacks) {
        if (c->cap_callbacks == 0) c->cap_callbacks = 4;
        else c->cap_callbacks *= 2;
        c->callbacks = xrealloc(c->callbacks, c->cap_callbacks * sizeof(*c->callbacks));
    }
    static callback_id next_id = 1;
    callback_id id = next_id++;
    c->callbacks[c->num_callbacks].id = id;
    c->callbacks[c->num_callbacks].data = data;
    c->callbacks[c->num_callbacks].fn = fn;
    c->num_callbacks++;
    return id;
}

void remove_callback(struct cell *c, callback_id id) {
    for (size_t i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i].id == id) {
            for (size_t j = i; j + 1 < c->num_callbacks; j++) {
                c->callbacks[j] = c->callbacks[j + 1];
            }
            c->num_callbacks--;
            return;
        }
    }
}

/* ---- propagation ---- */

static void dfs(struct cell *c, int *state, struct cell **order, size_t *n) {
    state[c->index] = 1; /* in progress */
    for (size_t i = 0; i < c->num_inputs; i++) {
        struct cell *in = c->inputs[i];
        if (state[in->index] != 2) {
            dfs(in, state, order, n);
        }
    }
    state[c->index] = 2; /* done */
    order[(*n)++] = c;
}

static void compute_topo_order(struct reactor *r, struct cell **order, int *state) {
    for (size_t i = 0; i < r->num_cells; i++) state[r->cells[i]->index] = 0;
    size_t n = 0;
    for (size_t i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        if (state[c->index] != 2) {
            dfs(c, state, order, n);
        }
    }
}

static void set_cell_value(struct cell *c, int new_value) {
    if (c->type != INPUT) return;
    if (c->value == new_value) return;

    struct reactor *r = c->reactor;

    size_t n = r->num_cells;
    struct cell **order = xmalloc(n * sizeof(*order));
    int *state = xmalloc(n * sizeof(*state));
    compute_topo_order(r, order, state);

    c->value = new_value;

    /* recompute in topological order, collecting changed cells */
    struct cell **changed = xmalloc(n * sizeof(*changed));
    size_t n_changed = 0;

    for (size_t i = 0; i < n; i++) {
        struct cell *cell = order[i];
        if (cell->type != COMPUTE) continue;
        int newv;
        if (cell->num_inputs == 1) {
            newv = cell->func1(cell->inputs[0]->value);
        } else {
            newv = cell->func2(cell->inputs[0]->value, cell->inputs[1]->value);
        }
        if (newv != cell->value) {
            cell->value = newv;
            changed[n_changed++] = cell;
        }
    }

    /* fire callbacks for cells whose value changed in the new stable state */
    for (size_t i = 0; i < n_changed; i++) {
        struct cell *cell = changed[i];
        for (size_t j = 0; j < cell->num_callbacks; j++) {
            cell->callbacks[j].fn(cell->callbacks[j].data, cell->value);
        }
    }

    free(changed);
    free(state);
    free(order);
}
```

```c
path/react.h
```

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

**Key design decisions:**

1. **Graph representation**: Each cell keeps a list of `dependents` (reverse edges) and `inputs`. This lets us build the dependency graph.

2. **Topological propagation**: On `set_cell_value`, I compute a topological order via DFS post-order (dependencies processed before dependents), then recompute every compute cell exactly once in that order. This guarantees a correct stable state even with diamond dependencies, avoiding the exponential blow-up of naive recursion.

3. **Callback semantics**: Callbacks are collected during recomputation into a `changed` list, then fired *after* the full propagation completes. This ensures callbacks observe the value in the new *stable* state and only fire when the value actually changed from the previous stable state.

4. **Efficiency**: Each cell is recomputed once per set (O(V+E)), and callbacks fire at most once per cell per change.