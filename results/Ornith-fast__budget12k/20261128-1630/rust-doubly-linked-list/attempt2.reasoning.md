The errors are clear:

1. In `cursor_front` and `cursor_back`, `NonNull::from(self)` moves `self`, so I can't use `self.head` afterward. Fix: use `NonNull::from(&mut *self)`.

2. The unnecessary `unsafe` block in `insert_before` - the closure inside `and_then` doesn't need `unsafe` since it's already under an `unsafe` block. Actually, `NonNull` is `Copy`, so `self.node.and_then(...)` works fine. I can just remove the `unsafe` inside the closure.

Let me fix these issues.

For the `NonNull::from` issue: `NonNull::from(&mut *self)` creates a fresh reborrow. Since `NonNull<T>` implements `From<&mut T>`, this works.

Let me rewrite the affected parts.

For `cursor_front`:
```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    Cursor {
        list: NonNull::from(&mut *self),
        node: self.head,
        _marker: PhantomData,
    }
}
```

For `cursor_back`:
```rust
pub fn cursor_back(&mut self) -> Cursor<'_, T> {
    Cursor {
        list: NonNull::from(&mut *self),
        node: self.tail,
        _marker: PhantomData,
    }
}
```

For `insert_before`, remove the inner `unsafe`:
```rust
let prev_of_current = self.node.and_then(|node| unsafe {
    (*node.as_ptr()).prev
});
```
becomes
```rust
let prev_of_current = self.node.and_then(|node| (*node.as_ptr()).prev);
```

Since `NonNull` is `Copy`, `self.node.and_then(...)` doesn't move `self.node`.

Let me output the complete file with these fixes.