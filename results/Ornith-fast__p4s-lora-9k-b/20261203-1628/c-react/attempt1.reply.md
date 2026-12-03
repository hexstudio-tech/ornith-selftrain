Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change callbacks.

My design:
- Each cell tracks its dependents (cells that compute from it)
- `set_cell_value` does a BFS propagation, recomputing affected compute cells
- Track changed cells (deduplicated) and fire callbacks once per propagation
- Store a back-reference to the reactor for queue sizing

react.c
```c
#include "react.h"

#include <stdlib.h>

enum cell_type { INPUT, COMPUTE1, COMPUTE2 };

struct callback_entry {
    callback_id id;
    void *context;
    callback func;
};

struct cell {
    struct reactor *reactor;

    int value;
    int type;

    struct cell *input1;
    struct cell *input2;
    compute1 func1;
    compute2 func2;

    struct cell **dependents;
    int num_dependents;
    int cap_dependents;

    struct callback_entry *callbacks;
    int num_callbacks;
    int cap_callbacks;

    callback_id next_callback_id;

    int changed_flag;
};

struct reactor {
    struct cell **cells;
    int num_cells;
    int cap_cells;
};

static void reactor_add_cell(struct reactor *r, struct cell *c) {
    if (r->num_cells == r->cap_cells) {
        r->cap_cells = r->cap_cells ? r->cap_cells * 2 : 8;
        r->cells = realloc(r->cells, r->cap_cells * sizeof(struct cell *));
    }
    r->cells[r->num_cells++] = c;
}

static void add_dependent(struct cell *parent, struct cell *child) {
    if (parent->num_dependents == parent->cap_dependents) {
        parent->cap_dependents =
            parent->cap_dependents ? parent->cap_dependents * 2 : 4;
        parent->dependents =
            realloc(parent->dependents,
                    parent->cap_dependents * sizeof(struct cell *));
    }
    parent->dependents[parent->num_dependents++] = child;
}

struct reactor *create_reactor(void) {
    struct reactor *r = malloc(sizeof(struct reactor));
    r->cells = NULL;
    r->num_cells = 0;
    r->cap_cells = 0;
    return r;
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        free(c->dependents);
        free(c->callbacks);
        free(c);
    }
    free(r->cells);
    free(r);
}

static struct cell *new_cell(struct reactor *r, int type) {
    struct cell *c = malloc(sizeof(struct cell));
    c->reactor = r;
    c->value = 0;
    c->type = type;
    c->input1 = NULL;
    c->input2 = NULL;
    c->func1 = NULL;
    c->func2 = NULL;
    c->dependents = NULL;
    c->num_dependents = 0;
    c->cap_dependents = 0;
    c->callbacks = NULL;
    c->num_callbacks = 0;
    c->cap_callbacks = 0;
    c->next_callback_id = 0;
    c->changed_flag = 0;
    reactor_add_cell(r, c);
    return c;
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = new_cell(r, INPUT);
    c->value = initial_value;
    c->changed_flag = 0;
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in,
                                  compute1 f) {
    struct cell *c = new_cell(r, COMPUTE1);
    c->input1 = in;
    c->func1 = f;
    add_dependent(in, c);
    c->value = f(in->value);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *in1,
                                  struct cell *in2, compute2 f) {
    struct cell *c = new_cell(r, COMPUTE2);
    c->input1 = in1;
    c->input2 = in2;
    c->func2 = f;
    add_dependent(in1, c);
    add_dependent(in2, c);
    c->value = f(in1->value, in2->value);
    return c;
}

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (c->type != INPUT) return;
    if (c->value == new_value) return;

    c->value = new_value;

    struct reactor *r = c->reactor;
    int n = r->num_cells;

    struct cell **queue = malloc(n * sizeof(struct cell *));
    int *in_queue = calloc(n, sizeof(int));
    struct cell **changed = malloc(n * sizeof(struct cell *));
    int num_changed = 0;

    int head = 0, tail = 0;
    queue[tail++] = c;
    c->changed_flag = 1;
    in_queue[c - r->cells] = 1;

    while (head < tail) {
        struct cell *cur = queue[head++];
        in_queue[cur - r->cells] = 0;

        for (int i = 0; i < cur->num_dependents; i++) {
            struct cell *dep = cur->dependents[i];
            int new_val;
            if (dep->type == COMPUTE1) {
                new_val = dep->func1(dep->input1->value);
            } else {
                new_val = dep->func2(dep->input1->value, dep->input2->value);
            }
            if (dep->value != new_val) {
                dep->value = new_val;
                if (!dep->changed_flag) {
                    dep->changed_flag = 1;
                    changed[num_changed++] = dep;
                }
                if (!in_queue[dep - r->cells]) {
                    in_queue[dep - r->cells] = 1;
                    queue[tail++] = dep;
                }
            }
        }
    }

    for (int i = 0; i < num_changed; i++) {
        struct cell *cc = changed[i];
        for (int j = 0; j < cc->num_callbacks; j++) {
            cc->callbacks[j].func(cc->callbacks[j].context, cc->value);
        }
    }

    c->changed_flag = 0;
    for (int i = 0; i < num_changed; i++) {
        changed[i]->changed_flag = 0;
    }

    free(queue);
    free(in_queue);
    free(changed);
}

callback_id add_callback(struct cell *c, void *ctx, callback f) {
    if (c->num_callbacks == c->cap_callbacks) {
        c->cap_callbacks = c->cap_callbacks ? c->cap_callbacks * 2 : 4;
        c->callbacks =
            realloc(c->callbacks, c->cap_callbacks * sizeof(struct callback_entry));
    }
    callback_id id = c->next_callback_id++;
    c->callbacks[c->num_callbacks].id = id;
    c->callbacks[c->num_callbacks].context = ctx;
    c->callbacks[c->num_callbacks].func = f;
    c->num_callbacks++;
    return id;
}

void remove_callback(struct cell *c, callback_id id) {
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i].id == id) {
            for (int j = i; j < c->num_callbacks - 1; j++) {
                c->callbacks[j] = c->callbacks[j + 1];
            }
            c->num_callbacks--;
            return;
        }
    }
}
```