# Iterator runs

Add three methods to **every** iterator, through the trait `IterRuns`. Each method returns a lazy iterator: nothing is
read before the first `next()`, and then no more than needed, so they also work on infinite iterators.

- `runs()` groups equal consecutive items and yields `(item, length)`, where `item` is the first one of the run.
  `1 1 2 1` gives `(1, 2) (2, 1) (1, 1)`. Items only need `PartialEq`. To end a run the iterator may read one item
  beyond it, and no more.
- `split_when(f)` yields `Vec`s of consecutive items. A new `Vec` starts between two neighbours `a` and `b` when
  `f(&a, &b)` is true. Items have no trait bounds, `f` is any `FnMut`, and it is called exactly once for each pair of
  neighbours, in order. Here too, at most one item is read beyond the group.
- `moving_sum(width)` yields the sum of each window of `width` consecutive items, moving by one: `1 2 3 4` with width 2
  gives `3 5 7`. With fewer than `width` items it yields nothing. Items are `Copy` and support `+` and `-`; there is no
  zero value to start from. Every sum is computed by adding items and subtracting items, and yielding a window reads
  nothing beyond its last item. `moving_sum(0)` panics at once with the message `width must be positive`.

After the first `None`, all three keep returning `None` if the original iterator does.
An empty iterator gives an empty result.
