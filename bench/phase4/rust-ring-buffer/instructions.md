# Ring buffer

Implement `Ring<T>`, a fixed-capacity queue that overwrites its oldest element when full.

- `Ring::with_capacity(n)` (panics with `capacity must be positive` if `n` is 0), `.capacity()`, `.len()`, `.is_empty()`,
  `.is_full()`.
- `.push(x) -> Option<T>`: adds `x` at the back; if the ring was full, the oldest element is removed and returned.
- `.pop() -> Option<T>` removes and returns the oldest element; `.peek() -> Option<&T>` looks at it;
  `.peek_back() -> Option<&T>` looks at the newest.
- `ring[i]` reads the `i`-th element counting from the oldest (`ring[0]` is the oldest) and `ring[i] = x` changes it; an index
  `>= len()` panics. `.get(i) -> Option<&T>` does not panic.
- `.iter()` and `for x in &ring` go from oldest to newest; `for x in &mut ring` can change the elements; `for x in ring`
  takes them by value. `.iter()` works backwards too (`.iter().rev()`) and knows its length (`.iter().len()`).
- `.clear()`, and `Ring<T>` is `Clone`, `Debug` (prints like a list: `[1, 2, 3]`, oldest first) and `==` when two rings have
  the same elements in the same order (capacity included).
- No method may clone elements or require `T: Clone` or `T: Default`; only the `Clone`, `Debug` and `==` features need the
  matching trait on `T`.
