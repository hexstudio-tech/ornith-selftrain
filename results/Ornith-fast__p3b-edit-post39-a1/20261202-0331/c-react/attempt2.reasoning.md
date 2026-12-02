The error is a linker error: `undefined reference to add_callback`, `remove_callback`, `set_cell_value`, `destroy_reactor`, `create_reactor`, `create_input_cell`, `create_compute1_cell`, `create_compute2_cell`.

The issue is that I used `c->compute(c)` inside `create_compute_cell`, but there's no `compute` function. That's a compile error though, not a linker error.

Wait, the linker errors are about all the functions being undefined. This suggests that `react.c` didn't compile successfully, so the object file was never created, meaning all symbols are missing.

Looking at my code, I have `c->value = c->compute(c);` in `create_compute_cell`, which is wrong - there's no `compute` method. This would cause a compile error in react.c.

Let me fix this. The compute logic should be inlined. Let me rewrite the `create_compute_cell` to compute the value directly.

Also I need to be careful - the `dfs` uses recursion which could stack overflow for deep graphs, but that's probably fine for tests.

Let me fix the `create_compute_cell` function to compute the value inline instead of calling `c->compute(c)`.

Let me rewrite react.c properly.