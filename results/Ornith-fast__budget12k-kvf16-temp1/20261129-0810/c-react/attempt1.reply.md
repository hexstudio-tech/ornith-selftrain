Looking at this task, I need to implement a reactive system with input cells, compute cells, value propagation, and change notification callbacks.

Let me analyze the requirements:
- Reactor holds cells
- Input cells are settable, compute cells derive values from inputs
- Changing an input propagates to a stable state
- Callbacks fire when a compute cell's value changes between stable states

I'll use reverse-dependency edges (dependents) for propagation and a topological sort for deterministic ordering.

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

react.c
```c
#include <stdlib.h>
#include "react.h"

/* ------------------------------------------------------------------ */
/* Internal structures                                                 */
/* ------------------------------------------------------------------ */

struct cb_entry {
    callback_id id;
    void       *ctx;
    callback    fn;
};

struct cell {
    int value;

    /* type: 0 = input, 1 = compute1, 2 = compute2 */
    int type;
    int id;

    struct cell *inputs[2];
    int (*compute1)(int);
    int (*compute2)(int, int);

    /* reverse graph: cells that directly depend on this cell */
    struct cell **dependents;
    int  num_dependents;
    int  capacity_dependents;

    /* change-notification callbacks */
    struct cb_entry *callbacks;
    int  num_callbacks;
    int  capacity_callbacks;
    callback_id next_callback_id;
};

struct reactor {
    struct cell **cells;
    int  num_cells;
    int  capacity_cells;
};

/* ------------------------------------------------------------------ */
/* Small helpers                                                       */
/* ------------------------------------------------------------------ */

static struct cell *new_cell(struct reactor *r, int type)
{
    struct cell *c = calloc(1, sizeof(*c));
    if (c == NULL)
        abort();
    c->type = type;
    c->next_callback_id = 1;
    return c;
}

static void reactor_add_cell(struct reactor *r, struct cell *c)
{
    if (r->num_cells == r->capacity_cells) {
        int newcap = r->capacity_cells ? r->capacity_cells * 2 : 8;
        struct cell **tmp = realloc(r->cells, (size_t)newcap * sizeof(*tmp));
        if (tmp == NULL)
            abort();
        r->cells = tmp;
        r->capacity_cells = newcap;
    }
    c->id = r->num_cells;
    r->cells[r->num_cells++] = c;
}

static void add_dependent(struct cell *from, struct cell *to)
{
    if (from->num_dependents == from->capacity_dependents) {
        int newcap = from->capacity_dependents ? from->capacity_dependents * 2 : 4;
        struct cell **tmp = realloc(from->dependents, (size_t)newcap * sizeof(*tmp));
        if (tmp == NULL)
            abort();
        from->dependents = tmp;
        from->capacity_dependents = newcap;
    }
    from->dependents[from->num_dependents++] = to;
}

static int compute_cell(struct cell *c)
{
    switch (c->type) {
    case 1:
        return c->compute1(c->inputs[0]->value);
    case 2:
        return c->compute2(c->inputs[0]->value, c->inputs[1]->value);
    default:
        return c->value;
    }
}

/* ------------------------------------------------------------------ */
/* reactor                                                             */
/* ------------------------------------------------------------------ */

struct reactor *create_reactor(void)
{
    struct reactor *r = calloc(1, sizeof(*r));
    if (r == NULL)
        abort();
    return r;
}

void destroy_reactor(struct reactor *r)
{
    if (r == NULL)
        return;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        free(c->dependents);
        free(c->callbacks);
        free(c);
    }
    free(r->cells);
    free(r);
}

/* ------------------------------------------------------------------ */
/* cells                                                               */
/* ------------------------------------------------------------------ */

struct cell *create_input_cell(struct reactor *r, int initial_value)
{
    struct cell *c = new_cell(r, 0);
    c->value = initial_value;
    reactor_add_cell(r, c);
    return c;
}

struct cell *create_compute1_cell(struct reactor *r, struct cell *in, compute1 fn)
{
    struct cell *c = new_cell(r, 1);
    c->inputs[0] = in;
    c->compute1 = fn;
    reactor_add_cell(r, c);
    add_dependent(in, c);
    c->value = c->compute1(in->value);
    return c;
}

struct cell *create_compute2_cell(struct reactor *r, struct cell *a,
                                  struct cell *b, compute2 fn)
{
    struct cell *c = new_cell(r, 2);
    c->inputs[0] = a;
    c->inputs[1] = b;
    c->compute2 = fn;
    reactor_add_cell(r, c);
    add_dependent(a, c);
    add_dependent(b, c);
    c->value = c->compute2(a->value, b->value);
    return c;
}

int get_cell_value(struct cell *c)
{
    return c->value;
}

void set_cell_value(struct cell *c, int new_value)
{
    if (c == NULL || c->type != 0)
        return;

    struct reactor *r = c->reactor;

    /* snapshot previous stable-state values */
    int *old = malloc((size_t)r->num_cells * sizeof(int));
    if (old == NULL)
        abort();
    for (int i = 0; i < r->num_cells; i++)
        old[i] = r->cells[i]->value;

    /* apply the new input value */
    c->value = new_value;

    /*
     * Topologically sort all cells so that every cell appears after the
     * cells it depends on (DFS post-order over the dependents graph gives
     * dependents-before-dependencies, so we walk it backwards).
     */
    struct cell **order = malloc((size_t)r->num_cells * sizeof(*order));
    char *visited = calloc((size_t)r->num_cells, 1);
    if (order == NULL || visited == NULL)
        abort();

    int order_len = 0;

    /* iterative post-order DFS to avoid deep recursion */
    struct {
        struct cell *c;
        int child_idx;
    } stack[1];
    stack[0].c = NULL;
    stack[0].child_idx = 0;

    struct cell *cur = r->cells[0];
    int sp = 0;

    while (1) {
        /* find an unvisited start node when the stack is empty */
        if (sp == 0) {
            int found = 0;
            for (int i = 0; i < r->num_cells; i++) {
                if (!visited[i]) {
                    cur = r->cells[i];
                    found = 1;
                    break;
                }
            }
            if (!found)
                break;
            visited[cur->id] = 1;
            sp = 1;
            stack[0].c = cur;
            stack[0].child_idx = 0;
            continue;
        }

        struct cell *node = stack[sp - 1].c;
        int i = stack[sp - 1].child_idx;

        if (i < node->num_dependents) {
            stack[sp - 1].child_idx = i + 1;
            struct cell *child = node->dependents[i];
            if (!visited[child->id]) {
                visited[child->id] = 1;
                stack[sp].c = child;
                stack[sp].child_idx = 0;
                sp++;
            }
        } else {
            order[order_len++] = node;
            sp--;
        }
    }

    /* recompute in topological order (dependencies first) */
    for (int i = order_len - 1; i >= 0; i--) {
        struct cell *cell = order[i];
        if (cell->type != 0)
            cell->value = compute_cell(cell);
    }

    /* fire callbacks for cells whose value changed from the previous state */
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->value != old[i]) {
            for (int j = 0; j < cell->num_callbacks; j++)
                cell->callbacks[j].fn(cell->callbacks[j].ctx, cell->value);
        }
    }

    free(old);
    free(order);
    free(visited);
}

/* ------------------------------------------------------------------ */
/* callbacks                                                           */
/* ------------------------------------------------------------------ */

callback_id add_callback(struct cell *c, void *ctx, callback fn)
{
    if (c->num_callbacks == c->capacity_callbacks) {
        int newcap = c->capacity_callbacks ? c->capacity_callbacks * 2 : 4;
        struct cb_entry *tmp = realloc(c->callbacks, (size_t)newcap * sizeof(*tmp));
        if (tmp == NULL)
            abort();
        c->callbacks = tmp;
        c->capacity_callbacks = newcap;
    }
    callback_id id = c->next_callback_id++;
    c->callbacks[c->num_callbacks].id  = id;
    c->callbacks[c->num_callbacks].ctx = ctx;
    c->callbacks[c->num_callbacks].fn  = fn;
    c->num_callbacks++;
    return id;
}

void remove_callback(struct cell *c, callback_id id)
{
    for (int i = 0; i < c->num_callbacks; i++) {
        if (c->callbacks[i].id == id) {
            for (int j = i; j < c->num_callbacks - 1; j++)
                c->callbacks[j] = c->callbacks[j + 1];
            c->num_callbacks--;
            return;
        }
    }
}
```