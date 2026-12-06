# Priority queue

Implement `Heap<T, F>`, a binary heap stored in a `Vec<T>` (no `std::collections::BinaryHeap`) whose order is given by a
comparison closure `F: Fn(&T, &T) -> std::cmp::Ordering`: the element that compares *greatest* comes out first.

- `Heap::with_cmp(f)`; `Heap::max()` and `Heap::min()` for `T: Ord` (largest first / smallest first). The type of `max()` and
  `min()` is `Heap<T, fn(&T, &T) -> Ordering>`.
- `.push(x)`, `.pop() -> Option<T>`, `.peek() -> Option<&T>`, `.len()`, `.is_empty()`, both in O(log n) / O(1).
- Elements that compare equal come out in the order they were pushed (first pushed, first out).
- `.into_sorted_vec()` returns all elements in the order `pop` would give them.
- `.peek_mut() -> Option<PeekMut<'_, T, F>>`: a guard that derefs to the top element (`*guard` reads it, `*guard = x` or
  `guard.field = …` changes it); when the guard is dropped the heap is fixed so that the order is right again.
- `Heap::max()` can be filled with `extend(iter)`, and `Heap<T, fn…>` built with `.collect()` is a max-heap.
