# Iterator statistics

Write an extension trait `Stats` that adds methods to **every iterator** (`impl<I: Iterator> Stats for I`), so that they
can be called as `v.iter().copied().mean()` and so on.

- `.mean() -> Option<f64>` and `.variance() -> Option<f64>` (population variance) for items that convert into `f64`
  (`Item: Into<f64>`: `i32`, `u32`, `f32`, `f64`, …). Both are `None` for an empty iterator.
- `.min_max() -> Option<(Item, Item)>` for `Item: PartialOrd + Clone`: the first smallest and the first largest item,
  in one pass. `None` if empty.
- `.mode() -> Option<Item>` for `Item: Eq + Hash + Clone`: the most frequent item; on a tie, the one that reached that count
  first. `None` if empty.
- `.runs() -> Runs<Self>`: an iterator adapter (lazy: it must work on endless iterators) yielding `(item, count)` for every
  run of equal consecutive items (`Item: PartialEq`): `[1, 1, 2, 1]` gives `(1, 2), (2, 1), (1, 1)`.
- `.top_k(k) -> Vec<Item>` for `Item: Ord`: the `k` largest items, largest first (all of them if fewer). Use O(k) memory.
- `.histogram(width: f64) -> Vec<(f64, usize)>` for `Item: Into<f64>`: buckets `[start, start + width)` where `start` is a
  multiple of `width`, sorted by `start`, only non-empty buckets. Panics with `width must be positive` if `width <= 0`.
