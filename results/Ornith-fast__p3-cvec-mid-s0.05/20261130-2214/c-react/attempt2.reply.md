I'll remove the two unused variables (`push_change` and `r`).

react.c
```c
#include "react.h"
#include <stdlib.h>

typedef enum {
    CELL_INPUT,
    CELL_COMPUTE1,
    CELL_COMPUTE2
} cell_type;

struct callback {
    callback_id id;
    void *user;
    callback cb;
    struct callback *next;
};

struct cell {
    cell_type type;
    int value;
    int prev_value;

    struct cell **inputs;
    size_t input_count;
    size_t input_cap;

    struct cell **outputs;
    size_t output_count;
    size_t output_cap;

    compute1 fn1;
    compute2 fn2;

    struct callback *callbacks;
    callback_id next_cb_id;

    struct reactor *reactor;
};

struct reactor {
    struct cell **cells;
    size_t count;
    size_t cap;
};

/* ---- helpers ---- */

static void vec_push(struct cell ***arr, size_t *n, size_t *cap, struct cell *v) {
    if (*n == *cap) {
        *cap = *cap ? *cap * 2 : 4;
        *arr = realloc(*arr, *cap * sizeof(**arr));
    }
    (*arr)[(*n)++] = v;
}

static void add_dep(struct cell *parent, struct cell *child) {
    vec_push(&child->inputs, &child->input_count, &child->input_cap, parent);
    vec_push(&parent->outputs, &parent->output_count, &parent->output_cap, child);
}

static void reactor_add_cell(struct reactor *r, struct cell *c) {
    vec_push(&r->cells, &r->count, &r->cap, c);
}

static int recompute_cell(struct cell *c) {
    if (c->type == CELL_COMPUTE1) {
        return c->fn1(c->inputs[0]->value);
    }
    if (c->type == CELL_COMPUTE2) {
        return c->fn2(c->inputs[0]->value, c->inputs[1]->value);
    }
    return c->value;
}

/* ---- public API ---- */

struct reactor *create_reactor(void) {
    return calloc(1, sizeof(struct reactor));
}

void destroy_reactor(struct reactor *r) {
    if (!r) return;
    for (size_t i = 0; i < r->count; i++) {
        struct cell *c = r->cells[i];
        struct callback *cb = c->callbacks;
        while (cb) {
            struct callback *nx = cb->next;
            free(cb);
            cb = nx;
        }
        free(c->inputs);
        free(c->outputs);
        free(c);
    }
    free(r->cells);
    free(r);
}

struct cell *create_input_cell(struct reactor *r, int initial_value) {
    struct cell *c = calloc(1, sizeof(*c));
    c->type = CELL_INPUT;
    c->value = initial_value;
    c->prev_value = initial_value;
    c->reactor = r;
    reactor_add_cell(r, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 fn) {
    struct cell *c = calloc(1, sizeof(*c));
    c->type = CELL_COMPUTE1;
    c->fn1 = fn;
    c->reactor = r;
    add_dep(in, c);
    c->value = fn(in->value);
    c->prev_value = c->value;
    reactor_add_cell(r, c);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *a,
                                  struct cell *b, compute2 fn) {
    struct cell *c = calloc(1, sizeof(*c));
    c->type = CELL_COMPUTE2;
    c->fn2 = fn;
    c->reactor = r;
    add_dep(a, c);
    add_dep(b, c);
    c->value = fn(a->value, b->value);
    c->prev_value = c->value;
    reactor_add_cell(r, c);
    return c;
}

int get_cell_value(struct cell *c) {
    return c->value;
}

void set_cell_value(struct cell *c, int new_value) {
    if (!c || c->type != CELL_INPUT) return;
    if (c->value == new_value) return;

    struct change {
        struct cell *cell;
        int value;
    };
    struct change *changes = NULL;
    size_t chcap = 0, nch = 0;

    struct cell **queue = NULL;
    size_t qcap = 0, qhead = 0, qtail = 0;

    c->prev_value = c->value;
    c->value = new_value;

    /* record + enqueue the input cell */
    if (nch == chcap) { chcap = 16; changes = malloc(chcap * sizeof(*changes)); }
    changes[nch].cell = c;
    changes[nch].value = new_value;
    nch++;

    if (qtail == qcap) { qcap = 16; queue = malloc(qcap * sizeof(*queue)); }
    queue[qtail++] = c;

    while (qhead < qtail) {
        struct cell *cur = queue[qhead++];
        for (size_t i = 0; i < cur->output_count; i++) {
            struct cell *out = cur->outputs[i];
            int nv = recompute_cell(out);
            if (nv != out->prev_value) {
                out->prev_value = nv;

                if (nch == chcap) { chcap *= 2; changes = realloc(changes, chcap * sizeof(*changes)); }
                changes[nch].cell = out;
                changes[nch].value = nv;
                nch++;

                if (qtail == qcap) { qcap *= 2; queue = realloc(queue, qcap * sizeof(*queue)); }
                queue[qtail++] = out;
            }
        }
    }

    /* fire callbacks, deduplicating (last computed value wins) */
    for (long i = (long)nch - 1; i >= 0; i--) {
        struct change *ch = &changes[i];
        int fired = 0;
        for (long j = i - 1; j >= 0; j--) {
            if (changes[j].cell == ch->cell) { fired = 1; break; }
        }
        if (fired) continue;

        struct callback *cb = ch->cell->callbacks;
        while (cb) {
            cb->cb(cb->user, ch->value);
            cb = cb->next;
        }
    }

    free(queue);
    free(changes);
}

callback_id add_callback(struct cell *c, void *user, callback cb) {
    struct callback *newcb = calloc(1, sizeof(*newcb));
    newcb->id = c->next_cb_id++;
    newcb->user = user;
    newcb->cb = cb;
    newcb->next = c->callbacks;
    c->callbacks = newcb;
    return newcb->id;
}

void remove_callback(struct cell *c, callback_id id) {
    struct callback *prev = NULL;
    struct callback *cur = c->callbacks;
    while (cur) {
        if (cur->id == id) {
            if (prev) prev->next = cur->next;
            else c->callbacks = cur->next;
            free(cur);
            return;
        }
        prev = cur;
        cur = cur->next;
    }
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