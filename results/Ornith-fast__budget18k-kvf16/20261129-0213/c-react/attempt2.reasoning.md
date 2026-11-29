The errors are due to `-Werror=pedantic` which forbids converting between object pointers (`void *`) and function pointers. I need to store the function pointers without going through `void *`.

The cleanest solution: store the compute function as a union of the two function pointer types, or store them as separate fields. Since we have two types (compute1 and compute2), I can use a union of `compute1` and `compute2`.

Let me restructure the cell to store the function pointer directly as a union.

```c
struct cell {
    int value;
    struct reactor *reactor;
    int type;

    struct cell *in1;
    struct cell *in2;
    union {
        compute1 compute1_fn;
        compute2 compute2_fn;
    } compute;

    ...
};
```

Then:
```c
c->compute.compute1_fn = compute;
...
new_val = c->compute.compute1_fn(c->in1->value);
```

This avoids the void* conversion entirely.

Let me rewrite react.c with this fix.