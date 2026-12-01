The errors are clear. The issues:

1. `new_node` is `*mut Node<T>`, but I'm using it in `Some(...)` where it needs `NonNull<Node<T>>`. I need to wrap with `NonNull::from(new_node)`.

2. In `Iter::next`, `cur.as_ptr()` returns `*mut Node<T>`, and I need to dereference with `(*...)`.

Let me fix these.

For `insert_after` and `insert_before`, `new_node` is `*mut Node<T>`. I need:
- `(*new_node).prev = Some(curr);` — `curr` is `NonNull`, fine.
- `(*new_node).next = next;` — `next` is `Option<NonNull>`, fine.
- `(*curr_ptr).next = Some(new_node);` — needs `Some(NonNull::from(new_node))`.
- `(*next_ptr.as_ptr()).prev = Some(new_node);` — needs `Some(NonNull::from(new_node))`.
- `list.tail = Some(new_node);` — needs `Some(NonNull::from(new_node))`.
- `list.head = Some(new_node);` — needs `Some(NonNull::from(new_node))`.

For the `Iter::next`:
```rust
self.next = (*unsafe { cur.as_ptr() }).next;
```

Let me rewrite the whole file.