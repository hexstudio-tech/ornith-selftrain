The failures show:
1. `test_compute_cells_calculate_initial_value`: Expected 2 Was 0 - initial value not computed
2. `test_compute_cells_take_inputs_in_the_right_order`: Expected 21 Was 0
3. `test_compute_cells_can_depend_on_other_compute_cells`: Expected 32 Was 0
4. `test_callbacks_only_fire_on_change`: Expected 0 Was 1 - callback fired when it shouldn't
5. `test_callbacks_not_called_if_dependencies_change_but_output_value_doesnt_change`: Expected 0 Was 1

The key issue: initial values aren't computed (Was 0 for compute cells). This is because I never do an initial propagation after creating cells.

Also the callback fires when it shouldn't (value unchanged). This is because my `changed` tracking logic is flawed.

Let me redesign:

The core problem is:
1. Need to run initial propagation when cells are created (compute initial values).
2. Need correct change detection.

Let me think about the approach more carefully.

I'll use a level-based approach:
- Each cell has a level.
- On create, initialize compute cells' values by computing from inputs.
- On set_cell_value, mark dirty, propagate in level order, then fire callbacks.

For change tracking:
- Before propagation, snapshot "previous value" of each compute cell (its value before this run).
- Run propagation.
- Compare final value to previous; if different, it's a change.
- Fire callbacks for changed cells.

The cleanest way:

```c
static void compute_cell(struct cell *c) {
    if (c->type == CELL_COMPUTE1)
        c->value = c->compute1_fn(c->inputs[0]->value);
    else
        c->value = c->compute2_fn(c->inputs[0]->value, c->inputs[1]->value);
}
```

Initial initialization:
```c
static void initialize_cells(struct reactor *r) {
    int max_level = 0;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *c = r->cells[i];
        if (c->type != CELL_INPUT && c->level > max_level)
            max_level = c->level;
    }
    for (int lvl = 1; lvl <= max_level; lvl++) {
        for (int i = 0; i < r->num_cells; i++) {
            struct cell *c = r->cells[i];
            if (c->type == CELL_INPUT || c->level != lvl) continue;
            compute_cell(c);
        }
    }
}
```

Call this after each cell creation (or after each create_compute).

set_cell_value:
```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->type != CELL_INPUT) return;
    c->value = new_value;

    struct reactor *r = c->reactor;

    // mark dirty
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->type != CELL_INPUT) {
            cell->dirty = 1;
        }
    }

    // propagate
    int max_level = 0;
    for (int i = 0; i < r->num_cells; i++) {
        if (r->cells[i]->type != CELL_INPUT && r->cells[i]->level > max_level)
            max_level = r->cells[i]->level;
    }
    for (int lvl = 1; lvl <= max_level; lvl++) {
        for (int i = 0; i < r->num_cells; i++) {
            struct cell *cell = r->cells[i];
            if (cell->type == CELL_INPUT || cell->level != lvl || !cell->dirty) continue;
            compute_cell(cell);
            // propagate dirty to dependents
            for (int j = 0; j < cell->num_dependents; j++) {
                struct cell *dep = cell->dependents[j];
                dep->dirty = 1;
            }
        }
    }

    // fire callbacks
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->type == CELL_INPUT) continue;
        // compare to previous
        ...
    }
}
```

For change detection, I need to store the previous value before propagation. Let me add a `prev` field or track changes.

Actually, let me track changes properly. I'll store the value before computing each cell, then compare.

Let me use a `prev` field on each cell that I set before propagation.

Actually, let me just capture previous values in a temporary array, or add a `prev` field.

I'll add `int prev;` to the cell.

In set_cell_value:
1. Set input value.
2. Mark all compute cells dirty.
3. For each compute cell (in order), set prev = current value.
4. Propagate.
5. For each compute cell, if value != prev and has callbacks, fire.

Wait, but I need prev to be the value BEFORE this propagation. Let me set prev = value for all compute cells right after marking dirty, before propagation.

```c
void set_cell_value(struct cell *c, int new_value) {
    if (c->type != CELL_INPUT) return;
    c->value = new_value;

    struct reactor *r = c->reactor;

    int max_level = 0;
    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->type != CELL_INPUT) {
            cell->dirty = 1;
            cell->prev = cell->value;
            if (cell->level > max_level) max_level = cell->level;
        }
    }

    for (int lvl = 1; lvl <= max_level; lvl++) {
        for (int i = 0; i < r->num_cells; i++) {
            struct cell *cell = r->cells[i];
            if (cell->type == CELL_INPUT || cell->level != lvl || !cell->dirty) continue;
            compute_cell(cell);
            for (int j = 0; j < cell->num_dependents; j++)
                cell->dependents[j]->dirty = 1;
        }
    }

    for (int i = 0; i < r->num_cells; i++) {
        struct cell *cell = r->cells[i];
        if (cell->type == CELL_INPUT || cell->value == cell->prev) continue;
        struct callback *cb = cell->callbacks;
        while (cb) {
            struct callback *next = cb->next;
            cb->cb(cb->owner, cell->value);
            cb = next;
        }
    }
}
```

Wait, there's an issue with `prev = value` for all cells including those that don't change. That's fine since we compare.

But there's a subtle issue: cells that don't change have prev == value, so no callback. Cells that change have prev != value. 

But wait — I need to make sure `prev` is initialized for compute cells at creation too, so that initial state is consistent. Actually prev is only used in set_cell_value. But for safety, initialize prev = value at creation.

Actually, there's a concern: what if a compute cell's value doesn't change even though it's dirty? Then prev == value, no callback. Good.

Let me also double check the "callbacks_not_called_if_dependencies_change_but_output_value_doesnt_change" test. This is the classic case where e.g. a cell computes something that ends up the same (like a min/max that cancels out, or `(x - x)`). My logic handles this since I compare final value to prev.

Now let me also verify the "callbacks_only_fire_on_change" test - Expected 0 Was 1. This was failing because my previous logic fired callbacks incorrectly. The new logic compares prev vs final.

Let me also handle the initial computation. I'll call initialize after each create.

Let me rewrite the whole file.

One thing to verify: the `test_compute_cells_calculate_initial_value` expects 2. Input is probably 1, compute1 is double or something. Let me just make sure initial compute works.

Let me also verify `test_compute_cells_take_inputs_in_the_right_order`: Expected 21. Probably (a - b*something) or (a*something + b). The order matters: inputs[0], inputs[1].

`test_compute_cells_can_depend_on_other_compute_cells`: Expected 32.

These should work with my level-based approach.

Let me write the final code.

Actually, let me reconsider the level computation and ensure it's robust.

For create_compute_cell, level = 1 + max(input levels). Good.

Let me finalize.

I need to make sure `prev` is a field. Let me add it.

Let me write everything out.