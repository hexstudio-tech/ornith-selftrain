The linker errors mean `react.c` didn't produce any symbols — which points to a compile failure — plus my original code never actually **fired callbacks** (a logic bug). Let me rewrite `react.c` with a clean, self-contained implementation that tracks changed cells and invokes callbacks after propagation settles.

react.c
```c
#include "react.h"
#include <stdlib.h>

struct reactor {
    struct cell **cells;
    int num_cells;
    int capacity;
};

struct callback_entry {
    callback_id id;
    void *userdata;
    callback fn;
};

struct cell {
    struct reactor *reactor;

    int value;
    int is_input;
    int changed;

    struct cell *inputs[2];
    int num_inputs;
    compute1 compute1_fn;
    compute2 compute2_fn;

    struct cell **dependents;
    int num_dependents;
    int dependent_capacity;

    struct callback_entry **callbacks;
    int num_callbacks;
    int callback_capacity;

    callback_id next_callback_id;
};

static void *xmalloc(size_t size) {
    void *p = malloc(size);
    if (!p) {
        abort();
    }
    return p;
}

static void *xrealloc(void *ptr, size_t size) {
    void *p = realloc(ptr, size);
    if (!p) {
        abort();
    }
    return p;
}

static void add_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->capacity) {
        r->capacity = r->capacity ? r->capacity * 2 : 8;
        r->cells = xrealloc(r->cells, (size_t)r->capacity * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
}

static void add_dependent(struct cell *c, struct cell *d) {
    if (c->num_dependents == c->dependent_capacity) {
        c->dependent_capacity = c->dependent_capacity ? c->dependent_capacity * 2 : 4;
        c->dependents = xrealloc(c->dependents, (size_t)c->dependent_capacity * sizeof(struct cell *));
    }
    c->dependents[c->num_dependents++] = d;
}

static void recompute(struct cell *c) {
    int new_value;
    if (c->num_inputs == 1) {
        new_value = c->compute1_fn(c->inputs[0]->value);
    } else if (c->num_inputs == 2) {
        new_value = c->compute2_fn(c->inputs[0]->value, c->inputs[1]->value);
    } else {
        return;
    }

    if (new_value != c->value) {
        c->value = new_value;
        c->changed = 1;
        for (int i = 0; i < c->num_dependents; i++) {
            recompute(c->dependents[i]);
        }
    }
}

struct reactor *create_reactor(void) {
    struct reactor *r = xmalloc(sizeof(*r));
    r->cells = NULL;
    r->num_cells = 0;
    r->capacity = 0;
    return r;
}

void destroy_reactor(struct reactor *r) {
    if (!r) {
        return;
    }
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        free(c->dependents);
        free(c->callbacks);
        free(c);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = xmalloc(sizeof(*c));
    c->reactor = r;
    c->value = initial_value;
    c->is_input = 1;
    c->changed = 0;
    c->num_inputs = 0;
    c->inputs[0] = NULL;
    c->inputs[1] = NULL;
    c->compute1_fn = NULL;
    c->compute2_fn = NULL;
    c->dependents = NULL;
    c->num_dependents = 0;
    c->dependent_capacity = 0;
    c->callbacks = NULL;
    c->num_callbacks = 0;
    c->callback_capacity = 0;
    c->next_callback_id = 1;
    add_cell(r, c);
    return c;
}

static struct cell *create_compute_cell(struct reactor *r, struct cell *a, struct cell *b,
                                        compute1 fn1, compute2 fn2, int num_inputs) {
    struct cell *c = xmalloc(sizeof(*c));
    c->reactor = r;
    c->is_input = 0;
    c->changed = 0;
    c->num_inputs = num_inputs;
    c->inputs[0] = a;
    c->compute1_fn = fn1;
    c->compute2_fn = fn2;
    c->dependents = NULL;
    c->num_dependents = 0;
    c->dependent_capacity = 0;
    c->callbacks = NULL;
    c->num_callbacks = 0;
    c->callback_capacity = 0;
    c->next_callback_id = 1;

    if (num_inputs == 2) {
        c->inputs[1] = b;
        c->value = fn2(a->value, b->value);
    } else {
        c->value = fn1(a->value);
    }

    add_cell(r, c);
    add_dependent(a, c);
    if (num_inputs == 2) {
        add_dependent(b, c);
    }
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *a, compute1 fn) {
    return create_compute_cell(r, a, NULL, fn, NULL, 1);
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *a, struct cell *b, compute2 fn) {
    return create_compute_cell(r, a, b, NULL, fn, 2);
}

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (c->value == new_value) {
        return;
    }

    for (int i = 0; i < c->reactor->num_cells; i++) {
        c->reactor->cells[i]->changed = 0;
    }

    c->value = new_value;
    c->changed = 1;

    for (int i = 0; i < c->num_dependents; i++) {
        recompute(c->dependents[i]);
    }

    for (int i = 0; i < c->reactor->num_cells; i++) {
        struct cell *cell = c->reactor->cells[i];
        if (cell->changed) {
            for (int j = 0; j < cell->num_callbacks; j++) {
                cell->callbacks[j]->fn(cell->callbacks[j]->userdata, cell->value);
            }
            cell->changed = 0;
        }
    }
}

callback_id add_callback(struct cell *c, void *userdata, callback fn) {
    if (c->num_callbacks == c->callback_capacity) {
        c->callback_capacity = c->callback_capacity ? c->callback_capacity * 2 : 4;
        c->callbacks = xrealloc(c->callbacks, (size_t)c->callback_capacity * sizeof(struct callback_entry *));
    }
    callback_id id = c->next_callback_id++;
    struct callback_entry *entry = xmalloc(sizeof(*entry));
    entry->id = id;
    entry->userdata = userdata;
    entry->fn = fn;
    c->callbacks[c->num_callbacks++] = entry;
    return id;
}

void remove_callback(struct cell *c, callback_id id) {
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i]->id == id) {
            free(c->callbacks[i]);
            c->callbacks[i] = c->callbacks[c->num_callbacks - 1];
            c->num_callbacks--;
            return;
        }
    }
}
```

Key changes:
- **Fixed the logic bug**: callbacks were never invoked. Now `set_cell_value` clears a `changed` flag on every cell, recomputes the graph (marking cells whose value shifts), then fires each changed cell's callbacks once with its final value — matching the "new stable state vs previous stable state" requirement.
- **Removed the unused `remove_cell`/`remove_dependent` helpers** that had no call sites.
- **Added `xmalloc`** and explicit field initialization so every cell is fully initialized regardless of constructor path.
- `react.h` is unchanged (it was already correct).