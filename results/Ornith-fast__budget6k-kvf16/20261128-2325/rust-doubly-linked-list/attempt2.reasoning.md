The error is because I'm trying to use `self.head` while `self` is mutably borrowed. I need to read `self.head` first, then create the cursor.

Let me fix `cursor_front` and `cursor_back`:

```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    let current = self.head;
    Cursor {
        list: self,
        current,
    }
}
```

Same for `cursor_back`.

Let me rewrite the full file.