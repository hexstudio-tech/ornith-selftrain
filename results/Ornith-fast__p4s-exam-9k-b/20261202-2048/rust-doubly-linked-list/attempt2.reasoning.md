Let me analyze the errors:

1. **E0425**: `PhantomData` not found in scope. I need to add `use std::marker::PhantomData;` at the top.

2. **E0309**: `impl<'a, T> Iterator for Iter<'a, T>` needs `T: 'a` bound so that `&'a T` is valid.

3. **E0503**: `cannot use self.head because it was mutably borrowed` in `cursor_front` and `cursor_back`. The issue is that I'm borrowing `self` mutably (for the cursor) and also reading `self.head` in the same struct construction. 

Let me fix the `cursor_front` and `cursor_back` to read the pointers first, then construct the cursor:

```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    let curr = self.head;
    Cursor {
        list: self,
        curr,
    }
}
```

This reads `self.head` into a local first (immutable borrow that ends immediately), then borrows `self` mutably for the cursor.

Let me fix all these issues.

For the PhantomData import, I'll add `use std::marker::PhantomData;`.

For the Iterator impl, add `T: 'a`.

Let me rewrite the whole file.