The linker errors indicate `react.c` failed to compile, so no object file was produced (all symbols undefined). The culprit is my `set_cell_value` referencing `affected[i]->dirty`, but I never declared a `dirty` field in the struct. Let me fix that and also clean up the `add_callback` implementation by storing the reactor pointer in the cell.

```c
#include "react.h"
#include <stdlib.h>

enum cell_type {
    INPUT,
    COMPUTE1,
    COMPUTE2
};

struct callback {
    callback_id id;
    void *data;
    callback cb;
};

struct cell {
    int val;
    enum cell_type type;
    int dirty;

    struct reactor *reactor;

    struct cell *inputs[2];
    compute1 compute1_fn;
    compute2 compute2_fn;

    struct cell **outputs;
    size_t num_outputs;
    size_t outputs_capacity;

    struct callback *callbacks;
    size_t num_callbacks;
    size_t callbacks_capacity;
};

struct reactor {
    struct cell **cells;
    size_t num_cells;
    size_t cells_capacity;

    callback_id next_callback_id;
};

static int compute_cell(struct cell *c) {
    switch (c->type) {
        case INPUT:
            return c->val;
        case COMPUTE1:
            return c->compute1_fn(c->inputs[0]->val);
        case COMPUTE2:
            return c->compute2_fn(c->inputs[0]->val, c->inputs[1]->val);
    }
    return 0;
}

static void push_output(struct cell *parent, struct cell *child) {
    if (parent->num_outputs == parent->outputs_capacity) {
        parent->outputs_capacity = parent->outputs_capacity ? parent->outputs_capacity * 2 : 4;
        parent->outputs = realloc(parent->outputs, parent->outputs_capacity * sizeof(*parent->outputs));
    }
    parent->outputs[parent->num_outputs++] = child;
}

static void reactor_add_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->cells_capacity) {
        r->cells_capacity = r->cells_capacity ? r->cells_capacity * 2 : 8;
        r->cells = realloc(r->cells, r->cells_capacity * sizeof(*r->cells));
    }
    r->cells[r->num_cells++] = c;
}

static callback_id reactor_next_id(struct reactor *r) {
    return ++r->next_callback_id;
}

static void add_callback_to_cell(struct cell *c, void *data, callback cb, struct reactor *r) {
    if (c->num_callbacks == c->callbacks_capacity) {
        c->callbacks_capacity = c->callbacks_capacity ? c->callbacks_capacity * 2 : 4;
        c->callbacks = realloc(c->callbacks, c->callbacks_capacity * sizeof(*c->callbacks));
    }
    struct callback *entry = &c->callbacks[c->num_callbacks++];
    entry->id = reactor_next_id(r);
    entry->data = data;
    entry->cb = cb;
}

static void remove_callback_from_cell(struct cell *c, callback_id id) {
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

static void fire_callbacks(struct cell *c) {
    for (size_t i = 0; i < c->num_callbacks; i++) {
        c->callbacks[i].cb(c->callbacks[i].data, c->val);
    }
}

struct reactor *create_reactor(void) {
    struct reactor *r = calloc(1, sizeof(*r));
    return r;
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (size_t i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        free(c->callbacks);
        free(c->outputs);
        free(c);
    }
    free(r->cells);
    free(r);
}

static struct cell *make_cell(struct reactor *r, enum cell_type type) {
    struct cell *c = calloc(1, sizeof(*c));
    c->type = type;
    c->reactor = r;
    reactor_add_cell(r, c);
    return c;
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = make_cell(r, INPUT);
    c->val = initial_value;
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 fn) {
    struct cell *c = make_cell(r, COMPUTE1);
    c->inputs[0] = in;
    c->compute1_fn = fn;
    push_output(in, c);
    c->val = compute_cell(c);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *a, struct cell *b, compute2 fn) {
    struct cell *c = make_cell(r, COMPUTE2);
    c->inputs[0] = a;
    c->inputs[1] = b;
    c->compute2_fn = fn;
    push_output(a, c);
    push_output(b, c);
    c->val = compute_cell(c);
    return c;
}

int get_cell_value(struct cell *c) {
    return c->val;
}

void set_cell_value(struct cell *c, int new_value) {
    if (c->type != INPUT) return;
    if (c->val == new_value) return;

    struct cell *affected[1024];
    int old_vals[1024];
    int visited[1024];
    int n = 0;

    struct cell *stack[1024];
    int top = 0;
    stack[top++] = c;
    visited[0] = 1;

    while (top > 0) {
        struct cell *cur = stack[--top];
        affected[n] = cur;
        old_vals[n] = cur->val;
        n++;
        for (size_t i = 0; i < cur->num_outputs; i++) {
            struct cell *out = cur->outputs[i];
            if (!visited[out - c]) {
                visited[out - c] = 1;
                stack[top++] = out;
            }
        }
    }

    c->val = new_value;
    for (int i = 0; i < n; i++) affected[i]->dirty = 1;

    int changed = 1;
    while (changed) {
        changed = 0;
        for (int i = 0; i < n; i++) {
            struct cell *cell = affected[i];
            if (cell->dirty) {
                int nv = compute_cell(cell);
                if (nv != cell->val) {
                    cell->val = nv;
                    changed = 1;
                }
                cell->dirty = 0;
            }
        }
    }

    for (int i = 0; i < n; i++) {
        struct cell *cell = affected[i];
        if (cell->val != old_vals[i]) {
            fire_callbacks(cell);
        }
    }
}

callback_id add_callback(struct cell *c, void *data, callback cb) {
    if (c->type != COMPUTE1 && c->type != COMPUTE2) return -1;
    add_callback_to_cell(c, data, cb, c->reactor);
    return c->callbacks[c->num_callbacks - 1].id;
}

void remove_callback(struct cell *c, callback_id id) {
    remove_callback_from_cell(c, id);
}
```

The header file `react.h` is unchanged. The fix:
1. Added the missing `int dirty;` field to `struct cell` (this was the compile error causing all symbols to be undefined).
2. Added `struct reactor *reactor;` to `struct cell`, set in `make_cell`, so `add_callback` can cleanly retrieve the reactor to generate callback IDs.