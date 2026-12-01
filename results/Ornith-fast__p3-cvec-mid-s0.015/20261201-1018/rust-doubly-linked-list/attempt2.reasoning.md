The errors are:

1. `Some(new_ptr)` where `new_ptr` is `*mut Node<T>` but `Some` expects `NonNull<Node<T>>`. I need to wrap with `NonNull::new(new_ptr).unwrap()`.

2. `self.head` and `self.tail` being mutably borrowed in `cursor_front`/`cursor_back` because I read `self.head` while `self` is borrowed as `&mut self` for the `list` field. I need to read the head/tail first, then construct the cursor.

Let me fix these.

For `cursor_front`:
```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    let head = self.head;
    Cursor {
        list: self,
        curr: head,
        _marker: PhantomData,
    }
}
```

For `cursor_back`:
```rust
pub fn cursor_back(&mut self) -> Cursor<'_, T> {
    let tail = self.tail;
    Cursor {
        list: self,
        curr: tail,
        _marker: PhantomData,
    }
}
```

For the `Some(new_ptr)` calls, I need to convert `new_ptr` to `NonNull`. Let me create a helper or just use `NonNull::new(new_ptr).unwrap()`.

Actually, I can make `new_ptr` already a `NonNull`. Let me change:
```rust
let new_ptr = Box::into_raw(Box::new(Node { ... }));
```
to
```rust
let new_ptr = NonNull::from(Box::new(Node { ... }));
```

`NonNull::from(Box::new(...))` returns a `NonNull<Node<T>>` directly. That's cleaner. Then all the `Some(new_ptr)` work.

Let me rewrite the whole file.

For `insert_after`:
```rust
pub fn insert_after(&mut self, element: T) {
    let curr = self.curr;
    let new_ptr = NonNull::from(Box::new(Node {
        data: element,
        prev: curr,
        next: None,
    }));

    match curr {
        Some(curr) => {
            unsafe {
                let curr_node = &mut *curr.as_ptr();
                let old_next = curr_node.next;
                curr_node.next = Some(new_ptr);
                if let Some(old_next) = old_next {
                    unsafe { (*old_next.as_ptr()).prev = Some(new_ptr) };
                }
            }
        }
        None => {
            if let Some(tail) = self.list.tail {
                unsafe { (*tail.as_ptr()).next = Some(new_ptr) };
            } else {
                self.list.head = Some(new_ptr);
            }
            self.list.tail = Some(new_ptr);
        }
    }

    self.list.len += 1;
    self.curr = Some(new_ptr);
}
```

Similarly for `insert_before`.

Let me rewrite the complete file.