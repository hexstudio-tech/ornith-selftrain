The error is because I'm trying to use `self.head` after borrowing `self` mutably. I need to read `self.head` before creating the cursor, or restructure.

Let me fix `cursor_front` and `cursor_back`:

```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    let curr = self.head;
    Cursor {
        list: self,
        curr,
    }
}
```

This reads `self.head` into a local first, then borrows `self` mutably. That should work.

Similarly for `cursor_back`.

Let me update the file.