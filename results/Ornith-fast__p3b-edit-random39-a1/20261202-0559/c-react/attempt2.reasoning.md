The error is in `cmp_topo`. The `qsort` comparator receives `const void *a`, and I'm dereferencing as `const struct cell *const *`. The issue is casting away const. Let me fix the comparison function to properly handle the const qualifiers.

The standard pattern for qsort on array of pointers:

```c
static int cmp_topo(const void *a, const void *b) {
    struct cell *ca = *(const struct cell *const *)a;
    struct cell *cb = *(const struct cell *const *)b;
    return ca->topo - cb->topo;
}
```

The problem is that `*(const struct cell *const *)a` gives a `const struct cell *` which is `struct cell *ca` assignment discards const. Let me use:

```c
static int cmp_topo(const void *a, const void *b) {
    const struct cell *ca = *(const struct cell *const *)a;
    const struct cell *cb = *(const struct cell *const *)b;
    return ca->topo - cb->topo;
}
```

This way `ca` and `cb` are `const struct cell *`, matching the dereference type. The subtraction `ca->topo - cb->topo` returns an int. Since these are ints, the subtraction is fine.

Let me fix just the `cmp_topo` function.