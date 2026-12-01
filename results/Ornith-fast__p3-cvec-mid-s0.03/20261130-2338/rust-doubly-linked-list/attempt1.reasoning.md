Let me implement a doubly linked list in unsafe Rust.

Let me think about the design carefully.

A doubly linked list where each node has:
- `data: T`
- `prev: Option<Box<Node<T>>>` or raw pointers
- `next: Option<Box<Node<T>>>`

Actually, since we're using unsafe Rust with raw pointers, I'll use `NonNull<Node<T>>` pointers.

Let me design the `Node`:

```rust
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}
```

And the `LinkedList`:

```rust
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<T>,
}
```

Wait, the signature says `pub struct LinkedList<T>(std::marker::PhantomData<T>);` but I need to add fields. Let me change it to a named struct.

Actually, the task says I can edit `src/lib.rs`. I'll change the struct definitions.

Let me think about the cursor:

```rust
pub struct Cursor<'a, T> {
    list: *mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a mut T>,
}
```

The cursor holds a pointer to the list and a pointer to the current node.

Now let me implement everything.

### Node methods

```rust
impl<T> Node<T> {
    fn new(data: T) -> Self {
        Node {
            data,
            prev: None,
            next: None,
        }
    }
}
```

### LinkedList methods

```rust
impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: None,
            len: 0,
            _marker: PhantomData,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self as *mut LinkedList<T>,
            curr: self.head,
            _marker: PhantomData,
        }
    }

    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self as *mut LinkedList<T>,
            curr: self.tail,
            _marker: PhantomData,
        }
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head,
            _marker: PhantomData,
        }
    }
}
```

Wait, I need to be careful about the `iter` since it takes `&self`. The `next` pointer is `Option<NonNull<Node<T>>>`.

### Cursor methods

The cursor needs to manipulate the list. Let me write helper functions.

First, let me think about the operations.

#### `peek_mut`

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.curr.map(|ptr| unsafe {
        &mut (*ptr.as_ptr()).data
    })
}
```

#### `next`

Move to next node and return reference to its data.

```rust
pub fn next(&mut self) -> Option<&mut T> {
    self.curr = self.curr?.as_ptr().next?;
    self.peek_mut()
}
```

Wait, let me be careful. `self.curr` is `Option<NonNull<Node<T>>>`. 

```rust
pub fn next(&mut self) -> Option<&mut T> {
    match self.curr {
        Some(curr) => {
            let next = unsafe { curr.as_ptr() }.next;
            self.curr = next;
            self.peek_mut()
        }
        None => None,
    }
}
```

Actually, let me use a cleaner approach:

```rust
pub fn next(&mut self) -> Option<&mut T> {
    self.curr = self.curr?.as_ptr().next;
    self.peek_mut()
}
```

Hmm, `self.curr?.as_ptr().next` — the `?` on Option returns the inner value or the None. Then `.as_ptr()` gives `*mut Node<T>`, then `.next` gives `Option<NonNull<Node<T>>>`. Then we assign to `self.curr`. Then `self.peek_mut()`.

Wait, but there's a borrow issue. `self.curr?.as_ptr()` borrows `self.curr` mutably... Actually `self.curr?` — the `?` operator on an `Option` unwraps it. But `self.curr` is moved out? No, `?` on Option copies out the value if it's `Copy`. `NonNull` is `Copy`, so `self.curr?` copies the value out. But wait, does `?` borrow or move? For `Option`, `?` does:

```rust
match self.curr {
    Some(v) => v,
    None => return None,
}
```

Since `NonNull` is `Copy`, `v` is copied. So `self.curr` is still valid after. Good.

Then `.as_ptr()` on the copied `NonNull` gives a raw pointer. Then `.next` reads the next field. This is all fine because we're not holding a borrow.

Actually wait, `.as_ptr()` returns `*mut Node<T>` which is a copy (raw pointer). Then `.next` dereferences the raw pointer to read `next`. This is fine.

Let me write it:

```rust
pub fn next(&mut self) -> Option<&mut T> {
    self.curr = self.curr?.as_ptr().next;
    self.peek_mut()
}
```

Hmm, but there might be an issue with `self.curr?.as_ptr()`. Let me think. `self.curr` is `Option<NonNull<Node<T>>>`. `self.curr?` gives `NonNull<Node<T>>` (copied). `.as_ptr()` gives `*mut Node<T>`. `.next` — dereferencing `*mut Node<T>` and reading `.next`. This gives `Option<NonNull<Node<T>>>`. Assign to `self.curr`. Good.

But actually, I realize there might be a subtle issue: `self.curr?.as_ptr()` — the `?` needs `self.curr` to be accessible. Since `NonNull` is `Copy`, this works.

Actually, let me double check the `?` operator semantics for `Option`. The `?` operator for `Option<T>`:

```rust
macro_rules? ...
```

Actually the desugaring is:

```rust
match expr {
    Ok(v) => v,
    Err(e) => return Err(e.into()),
}
```

For `Option`:
```rust
match self.curr {
    Some(v) => v,
    None => return None,
}
```

Since `NonNull` is `Copy`, `self.curr` is copied. Good.

#### `prev`

Similar to `next`:

```rust
pub fn prev(&mut self) -> Option<&mut T> {
    self.curr = self.curr?.as_ptr().prev;
    self.peek_mut()
}
```

#### `take`

Remove current element and return it, move cursor to neighboring element closest to the back.

Let me think about this carefully.

Current node: `curr`. We need to:
1. Get prev and next of curr.
2. Unlink curr.
3. Fix up prev.next and next.prev.
4. Set list.head/tail if needed.
5. Return data.
6. Set cursor to next (the element closest to back).

```rust
pub fn take(&mut self) -> Option<T> {
    let curr = self.curr?;
    unsafe {
        let curr = curr.as_ptr();
        let prev = (*curr).prev;
        let next = (*curr).next;

        // Unlink curr
        // Set prev's next to next
        if let Some(prev_ptr) = prev {
            (*prev_ptr.as_ptr()).next = next;
        } else {
            // curr is head
            (*self.list).head = next;
        }

        // Set next's prev to prev
        if let Some(next_ptr) = next {
            (*next_ptr.as_ptr()).prev = prev;
        } else {
            // curr is tail
            (*self.list).tail = prev;
        }

        self.curr = next;

        // Extract data
        let node = Box::from_raw(curr);
        (*self.list).len -= 1;
        Some(node.data)
    }
}
```

Wait, there's a subtlety. When I do `Box::from_raw(curr)`, this consumes the node and extracts data. But I need to make sure I've already fixed up the links before dropping.

Let me reorganize:

```rust
pub fn take(&mut self) -> Option<T> {
    let curr = self.curr?;
    unsafe {
        let curr_ptr = curr.as_ptr();
        let prev = (*curr_ptr).prev;
        let next = (*curr_ptr).next;

        // Fix up prev's next pointer
        match prev {
            Some(prev_ptr) => (*prev_ptr.as_ptr()).next = next,
            None => (*self.list).head = next,
        }

        // Fix up next's prev pointer
        match next {
            Some(next_ptr) => (*next_ptr.as_ptr()).prev = prev,
            None => (*self.list).tail = prev,
        }

        self.curr = next;

        let node = Box::from_raw(curr_ptr);
        (*self.list).len -= 1;
        Some(node.data)
    }
}
```

This looks good.

#### `insert_after`

Insert a new node after the current node.

```rust
pub fn insert_after(&mut self, element: T) {
    let new_node = Box::into_raw(Box::new(Node::new(element)));
    unsafe {
        let list = &mut *self.list;
        match self.curr {
            Some(curr) => {
                let curr_ptr = curr.as_ptr();
                let next = (*curr_ptr).next;

                // Set new node's links
                (*new_node).prev = Some(curr);
                (*new_node).next = next;

                // Fix up curr's next
                (*curr_ptr).next = Some(new_node);

                // Fix up next's prev
                if let Some(next_ptr) = next {
                    (*next_ptr.as_ptr()).prev = Some(new_node);
                } else {
                    // new node is the new tail
                    list.tail = Some(new_node);
                }
            }
            None => {
                // Insert into empty list
                (*new_node).prev = None;
                (*new_node).next = None;
                list.head = Some(new_node);
                list.tail = Some(new_node);
            }
        }
        list.len += 1;
    }
}
```

Wait, I need to be careful with the borrow checker. Let me not use `&mut *self.list` and instead access `(*self.list)` directly.

```rust
pub fn insert_after(&mut self, element: T) {
    let new_node = Box::into_raw(Box::new(Node::new(element)));
    unsafe {
        let list = &mut *self.list;
        match self.curr {
            Some(curr) => {
                let curr_ptr = curr.as_ptr();
                let next = (*curr_ptr).next;

                (*new_node).prev = Some(curr);
                (*new_node).next = next;

                (*curr_ptr).next = Some(new_node);

                if let Some(next_ptr) = next {
                    (*next_ptr.as_ptr()).prev = Some(new_node);
                } else {
                    list.tail = Some(new_node);
                }
            }
            None => {
                (*new_node).prev = None;
                (*new_node).next = None;
                list.head = Some(new_node);
                list.tail = Some(new_node);
            }
        }
        list.len += 1;
    }
}
```

Hmm, `let list = &mut *self.list;` — this creates a mutable reference to the list. Then I access `list.head`, `list.tail`, `list.len`. But I also access `curr_ptr`, `next`, etc. via `curr.as_ptr()` which are raw pointers, so no conflict with `list`.

Wait, but there's a potential issue: `list` is a `&mut LinkedList<T>`, and I'm reading `(*curr_ptr).next` which is a raw pointer read. That should be fine since it's a separate memory location.

Actually, I realize I should double-check: when I do `let next = (*curr_ptr).next;`, this copies out the `Option<NonNull>` (Copy), so no borrow is held. Good.

#### `insert_before`

Insert a new node before the current node.

```rust
pub fn insert_before(&mut self, element: T) {
    let new_node = Box::into_raw(Box::new(Node::new(element)));
    unsafe {
        let list = &mut *self.list;
        match self.curr {
            Some(curr) => {
                let curr_ptr = curr.as_ptr();
                let prev = (*curr_ptr).prev;

                // Set new node's links
                (*new_node).prev = prev;
                (*new_node).next = Some(curr);

                // Fix up curr's prev
                (*curr_ptr).prev = Some(new_node);

                // Fix up prev's next
                if let Some(prev_ptr) = prev {
                    (*prev_ptr.as_ptr()).next = Some(new_node);
                } else {
                    // new node is the new head
                    list.head = Some(new_node);
                }
            }
            None => {
                // Insert into empty list
                (*new_node).prev = None;
                (*new_node).next = None;
                list.head = Some(new_node);
                list.tail = Some(new_node);
            }
        }
        list.len += 1;
    }
}
```

### Iter

```rust
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a T>,
}

impl<'a, T> Iter<'a, T> {
    pub fn new(...) { ... }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.next.map(|ptr| unsafe {
            let node = &*ptr.as_ptr();
            &node.data
        })
        // wait, I need to advance self.next first
    }
}
```

Let me fix:

```rust
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let cur = self.next?;
        let next = unsafe { cur.as_ptr() }.next;
        self.next = next;
        unsafe {
            let node = &*cur.as_ptr();
            Some(&node.data)
        }
    }
}
```

Wait, there's a subtle issue. `cur.as_ptr()` returns `*mut Node<T>`, then `.next` reads the next pointer. Then I set `self.next = next`. Then I create a reference to the current node's data.

But there's an issue: I create `&node.data` where `node` is a local reference. The lifetime should be `'a` because of the `PhantomData<&'a T>`. Let me make sure the types work.

Actually, `cur.as_ptr()` gives `*mut Node<T>`. `&*cur.as_ptr()` gives `&Node<T>` with lifetime tied to... well, it's a raw pointer so the compiler doesn't know. But with `PhantomData<&'a T>`, the `Iterator::next` return type is `Option<&'a T>`, so the reference will be coerced to lifetime `'a`.

Let me write it:

```rust
fn next(&mut self) -> Option<&'a T> {
    let cur = self.next?;
    self.next = unsafe { cur.as_ptr() }.next;
    unsafe {
        let node: &Node<T> = &*cur.as_ptr();
        Some(&node.data)
    }
}
```

Hmm, `let node: &Node<T> = &*cur.as_ptr();` — the lifetime annotation. Actually, let me just write:

```rust
fn next(&mut self) -> Option<&'a T> {
    let cur = self.next?;
    self.next = unsafe { cur.as_ptr() }.next;
    unsafe { Some(&(*cur.as_ptr()).data) }
}
```

The `&(*cur.as_ptr()).data` should coerce to `&'a T` because of the return type annotation and PhantomData.

Actually, I want to make sure the variance works. With `PhantomData<&'a T>`, the `Iter` is covariant in `T`. Good.

### Drop for LinkedList

```rust
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        let mut cur = self.head;
        while let Some(node_ptr) = cur {
            unsafe {
                let next = (*node_ptr.as_ptr()).next;
                drop(Box::from_raw(node_ptr.as_ptr()));
                cur = next;
            }
        }
    }
}
```

### Send and Sync (advanced)

```rust
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

### Covariance

The `LinkedList` struct needs to be covariant in `T`. Let me check the fields:
- `head: Option<NonNull<Node<T>>>` — `NonNull` is covariant in `T` (it's like a raw pointer, actually `NonNull<T>` is covariant in `T`).
- `tail: Option<NonNull<Node<T>>>` — same.
- `len: usize` — invariant, fine.
- `_marker: PhantomData<T>` — covariant in `T`.

So `LinkedList<T>` is covariant. Good.

Wait, but `Node<T>` contains `data: T`, so `Node<T>` is covariant in `T`. And `NonNull<Node<T>>` is covariant. Good.

Now, let me also make sure the `Cursor` is covariant. Actually the task doesn't explicitly require `Cursor` covariance, but let me check. `Cursor` has:
- `list: *mut LinkedList<T>` — `*mut` is invariant in `T`. Hmm.
- `curr: Option<NonNull<Node<T>>>` — covariant.
- `_marker: PhantomData<&'a mut T>` — invariant in `T`.

So `Cursor` is invariant in `T`, which is fine (not required to be covariant).

Actually wait, let me reconsider. The task says "make sure that your `LinkedList<T>` is covariant over `T`." So only `LinkedList` needs to be covariant. Good.

Now let me also double-check the `Iter` covariance. It has:
- `next: Option<NonNull<Node<T>>>` — covariant.
- `_marker: PhantomData<&'a T>` — covariant.

Good, `Iter` is covariant in `T`.

Let me now write the full lib.rs.

Actually, I need to reconsider the struct definitions. The original has:

```rust
pub struct LinkedList<T>(std::marker::PhantomData<T>);
pub struct Cursor<'a, T>(std::marker::PhantomData<&'a mut T>);
pub struct Iter<'a, T>(std::marker::PhantomData<&'a T>);
```

I'll change them to have the fields I need.

Let me write the full file.

```rust
//! A doubly linked list implemented with `unsafe` Rust.

use std::marker::PhantomData;
use std::ptr::NonNull;

/// A node in the doubly linked list.
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Node {
            data,
            prev: None,
            next: None,
        }
    }
}

/// A doubly linked list.
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<T>,
}

/// A cursor for efficient mutation at a position.
pub struct Cursor<'a, T> {
    list: *mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a mut T>,
}

/// An iterator over the list from front to back.
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a T>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: None,
            len: 0,
            _marker: PhantomData,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self as *mut LinkedList<T>,
            curr: self.head,
            _marker: PhantomData,
        }
    }

    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self as *mut LinkedList<T>,
            curr: self.tail,
            _marker: PhantomData,
        }
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head,
            _marker: PhantomData,
        }
    }
}

impl<T> Cursor<'_, T> {
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.curr.map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
    }

    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        self.curr = self.curr?.as_ptr().next;
        self.peek_mut()
    }

    pub fn prev(&mut self) -> Option<&mut T> {
        self.curr = self.curr?.as_ptr().prev;
        self.peek_mut()
    }

    pub fn take(&mut self) -> Option<T> {
        let curr = self.curr?;
        unsafe {
            let curr_ptr = curr.as_ptr();
            let prev = (*curr_ptr).prev;
            let next = (*curr_ptr).next;

            match prev {
                Some(prev_ptr) => (*prev_ptr.as_ptr()).next = next,
                None => (*self.list).head = next,
            }

            match next {
                Some(next_ptr) => (*next_ptr.as_ptr()).prev = prev,
                None => (*self.list).tail = prev,
            }

            self.curr = next;

            let node = Box::from_raw(curr_ptr);
            (*self.list).len -= 1;
            Some(node.data)
        }
    }

    pub fn insert_after(&mut self, element: T) {
        let new_node = Box::into_raw(Box::new(Node::new(element)));
        unsafe {
            let list = &mut *self.list;
            match self.curr {
                Some(curr) => {
                    let curr_ptr = curr.as_ptr();
                    let next = (*curr_ptr).next;

                    (*new_node).prev = Some(curr);
                    (*new_node).next = next;

                    (*curr_ptr).next = Some(new_node);

                    if let Some(next_ptr) = next {
                        (*next_ptr.as_ptr()).prev = Some(new_node);
                    } else {
                        list.tail = Some(new_node);
                    }
                }
                None => {
                    (*new_node).prev = None;
                    (*new_node).next = None;
                    list.head = Some(new_node);
                    list.tail = Some(new_node);
                }
            }
            list.len += 1;
        }
    }

    pub fn insert_before(&mut self, element: T) {
        let new_node = Box::into_raw(Box::new(Node::new(element)));
        unsafe {
            let list = &mut *self.list;
            match self.curr {
                Some(curr) => {
                    let curr_ptr = curr.as_ptr();
                    let prev = (*curr_ptr).prev;

                    (*new_node).prev = prev;
                    (*new_node).next = Some(curr);

                    (*curr_ptr).prev = Some(new_node);

                    if let Some(prev_ptr) = prev {
                        (*prev_ptr.as_ptr()).next = Some(new_node);
                    } else {
                        list.head = Some(new_node);
                    }
                }
                None => {
                    (*new_node).prev = None;
                    (*new_node).next = None;
                    list.head = Some(new_node);
                    list.tail = Some(new_node);
                }
            }
            list.len += 1;
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let cur = self.next?;
        self.next = unsafe { cur.as_ptr() }.next;
        unsafe { Some(&(*cur.as_ptr()).data) }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        let mut cur = self.head;
        while let Some(node_ptr) = cur {
            unsafe {
                let next = (*node_ptr.as_ptr()).next;
                drop(Box::from_raw(node_ptr.as_ptr()));
                cur = next;
            }
        }
    }
}

#[cfg(feature = "advanced")]
unsafe impl<T: Send> Send for LinkedList<T> {}

#[cfg(feature = "advanced")]
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Wait, I need to double-check the `next` method of the cursor. There's a potential borrow issue with `self.curr?.as_ptr()`.

`self.curr` is `Option<NonNull<Node<T>>>`. `self.curr?` — this desugars to a match that returns the `NonNull` (copied since Copy). Then `.as_ptr()` on the `NonNull` returns `*mut Node<T>`. Then `.next` reads the field. Assign to `self.curr`.

Actually, let me reconsider. The expression is:

```rust
self.curr = self.curr?.as_ptr().next;
```

The right-hand side is evaluated first. `self.curr?` evaluates to `NonNull<Node<T>>`. But wait, does `?` borrow `self.curr` or move it? For `Option<T>` where `T: Copy`, the `?` operator copies. Let me verify.

The `?` operator for `Option`:
```rust
match self.curr {
    Some(v) => v,
    None => return None,
}
```

Since `NonNull` is `Copy`, `self.curr` is copied into `v`. So `self.curr` is still valid. Then `v.as_ptr()` gives a raw pointer. Then `.next` reads the field. This is all fine because we're not holding a borrow.

Actually wait, there might be an issue. Let me think again about `self.curr?.as_ptr().next`.

`self.curr?` — this is `Option::map` or match. The `?` operator:
- For `Option<T>`: `match self.curr { Some(v) => v, None => return None }`.

Since `NonNull<T>: Copy`, `self.curr` is copied. Good.

Then `.as_ptr()` — method on `NonNull`, returns `*mut T`.

Then `.next` — field access on `Node<T>`, returns `Option<NonNull<Node<T>>>`.

Assign to `self.curr`. 

Now, `self.peek_mut()` borrows `self` mutably. But at this point, `self.curr` has already been updated. Good.

Let me also verify the `take` method handles the case where `curr` is both head and tail (single element list).

Single element: head = tail = curr. prev = None, next = None.
- `prev` is None, so `(*self.list).head = next = None`.
- `next` is None, so `(*self.list).tail = prev = None`.
- `self.curr = None`.
- Drop node, len -= 1.



Two elements: head = A, tail = B. curr = A (front). prev = None, next = B.
- `prev` is None, so head = next = B.
- `next` = B, so B.prev = prev = None.
- curr = B.
- Drop A.



curr = B (back). prev = A, next = None.
- prev = A, so A.next = next = None.
- next is None, so tail = prev = A.
- curr = None.
- Drop B.



Now let me verify `insert_after` on empty list:
- curr = None, so insert new node as head and tail. len = 1.



`insert_after` with curr = A, next = B:
- new.prev = A, new.next = B.
- A.next = new.
- B.prev = new.
- len += 1.



`insert_before` with curr = A, prev = None (A is head):
- new.prev = None, new.next = A.
- A.prev = new.
- prev is None, so head = new.



Now, one concern: in `insert_after` and `insert_before`, I create `let list = &mut *self.list;`. Then I use `curr.as_ptr()` to get raw pointers and modify through them. There's no aliasing issue because `curr` points to a node, not the list struct.

But wait, there's a subtle issue with `Box::into_raw` and the borrow. `Box::into_raw(Box::new(Node::new(element)))` creates a boxed node and converts to raw pointer. Then I use `new_node` as raw pointer. No borrow held. Good.

Now let me reconsider the `Cursor` lifetime. The `Cursor` holds `list: *mut LinkedList<T>`. This is a raw pointer, so it doesn't carry a lifetime. But the `_marker: PhantomData<&'a mut T>` gives it lifetime `'a`. The cursor is tied to the list's lifetime via the `&mut self` parameter (the `'_` elided lifetime).

Actually, there's a subtlety. The `cursor_front` returns `Cursor<'_, T>` where `'_` is the lifetime of `&mut self`. So the cursor can't outlive the mutable borrow of the list. Good.

But wait, the `list` pointer is `self as *mut LinkedList<T>`. This is a raw pointer derived from `&mut self`. Since `self` is borrowed for `'a` (the elided lifetime), the raw pointer is valid for `'a`. Good.

Hmm, but there's a potential issue. The `Cursor` holds a raw pointer to the list. If the list is dropped while a cursor is alive, that's undefined behavior. But the lifetime system ensures the cursor can't outlive the `&mut self` borrow. So it's safe.

Actually, wait. Let me reconsider. In `cursor_front(&mut self)`, `self` has type `&mut LinkedList<T>` with some lifetime `'a`. The cursor captures `self as *mut LinkedList<T>`. The returned `Cursor<'a, T>` has lifetime `'a`. Since the borrow lasts `'a`, the raw pointer is valid. Good.

Now, let me reconsider whether the tests would pass. The test framework uses `push_back`, `push_front`, `pop_back`, `pop_front`, `cursor_back`, `cursor_front`, `iter`, `peek_mut`, `next`, `prev`, `take`, `insert_after`, `insert_before`, `seek_forward`, `seek_backward`, `len`, `is_empty`, `front`, `back`, `new`, `is_empty`.

Let me check `front` and `back` in pre_implemented:

```rust
pub fn front(&self) -> Option<&T> {
    self.iter().next()
}

pub fn back(&self) -> Option<&T> {
    self.iter().last()
}
```

`iter().next()` returns the first element. `iter().last()` returns the last. The `Iter` should support `last()`. Since `Iter` implements `Iterator`, `last()` works by iterating to the end. But that's O(n). That's fine for correctness.

Wait, but `last()` on an iterator that doesn't implement `size_hint` with exact bounds... it just iterates through. Should work.

Now, let me double-check the `Iter::next` return type. It should return `Option<&'a T>`.

```rust
fn next(&mut self) -> Option<&'a T> {
    let cur = self.next?;
    self.next = unsafe { cur.as_ptr() }.next;
    unsafe { Some(&(*cur.as_ptr()).data) }
}
```

The `&(*cur.as_ptr()).data` creates a reference. The lifetime is inferred from context. Since the return type is `&'a T`, and `PhantomData<&'a T>` makes it covariant, the reference should be `&'a T`.

Hmm, but there's a subtlety. `cur.as_ptr()` returns `*mut Node<T>`. `*cur.as_ptr()` dereferences to `Node<T>`. `(&(*cur.as_ptr())).data` borrows the data field. The reference's lifetime is inferred. With the return type annotation `&'a T`, Rust should coerce it to `'a`.

Let me make sure there are no issues with the compiler inferring the lifetime. Actually, I think it's cleaner to write:

```rust
fn next(&mut self) -> Option<&'a T> {
    let cur = self.next?;
    self.next = unsafe { cur.as_ptr() }.next;
    unsafe {
        let node: &Node<T> = &*cur.as_ptr();
        Some(&node.data)
    }
}
```

But the explicit lifetime on `let node: &Node<T>` without a lifetime specifier would use a fresh elided lifetime, which won't match `'a`. So I should not annotate it, or annotate it as `'a`.

Actually, let me just do:

```rust
fn next(&mut self) -> Option<&'a T> {
    let cur = self.next?;
    self.next = unsafe { cur.as_ptr() }.next;
    unsafe { Some(&(*cur.as_ptr()).data) }
}
```

The compiler will infer the reference lifetime and coerce to `'a` via the return type. Since `Iter` is covariant in `T` (via `PhantomData<&'a T>`), this should work.

Actually, I realize there might be an issue with variance and the reference. Let me think. The `next` method returns `Option<&'a T>`. Inside, `&(*cur.as_ptr()).data` has some lifetime. The compiler needs to extend it to `'a`. Since the data is stored in a node that's part of the list, and the list is borrowed for `'a` (via the iterator), the reference is valid for `'a`. The `PhantomData<&'a T>` tells the compiler that `Iter` owns `&'a T` references, making it covariant and allowing the coercion.

OK let me also reconsider: is there an issue with `iter(&self)` returning `Iter` with lifetime tied to `&self`? Yes:

```rust
pub fn iter(&self) -> Iter<'_, T> {
    Iter {
        next: self.head,
        _marker: PhantomData,
    }
}
```

`self.head` is `Option<NonNull<Node<T>>>`, which is `Copy`, so we can copy it out. Good.

Now, let me reconsider the `Drop` implementation. It iterates from head to tail, dropping each node.

```rust
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        let mut cur = self.head;
        while let Some(node_ptr) = cur {
            unsafe {
                let next = (*node_ptr.as_ptr()).next;
                drop(Box::from_raw(node_ptr.as_ptr()));
                cur = next;
            }
        }
    }
}
```

This drops each node. When a node is dropped, its `prev` and `next` fields (which are `Option<NonNull>`) are dropped, but since we've already unlinked, they should be None. Actually, wait — when we drop the last node via `Box::from_raw`, the `Node`'s `Drop` runs, which drops `data: T`, `prev: Option<NonNull>`, `next: Option<NonNull>`. Since we unlink before dropping, prev and next are None. Good.

Actually, let me reconsider. In the drop loop, I read `next` first, then drop the current node. Since I set `next` before dropping, and the current node's `next` field will be set to None (I can do that), the node's Drop won't double-free.

Let me update:

```rust
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        let mut cur = self.head;
        while let Some(node_ptr) = cur {
            unsafe {
                // Read next before dropping, then unlink.
                let next = (*node_ptr.as_ptr()).next;
                (*node_ptr.as_ptr()).next = None;
                (*node_ptr.as_ptr()).prev = None;
                drop(Box::from_raw(node_ptr.as_ptr()));
                cur = next;
            }
        }
        self.head = None;
        self.tail = None;
        self.len = 0;
    }
}
```

Actually, setting next/prev to None is defensive but not strictly necessary since we traverse in order. But it's good practice. Actually, since we traverse from head to tail, each node's next is the next node we'll process, and prev is the node we just processed (already dropped). If I don't null them, the Box drop will try to drop `next` (which points to a node I'm about to process — double free!) and `prev` (which points to an already-dropped node — use after free!).

So I MUST null them before dropping. Let me keep the nulling.

Wait, let me re-examine. When I do `Box::from_raw(node_ptr.as_ptr())`, the Box owns the node. When the Box is dropped, it calls `Node::drop`, which drops:
- `data: T`
- `prev: Option<NonNull<Node<T>>>` — if not None, this would try to drop a `NonNull`, which is a no-op (NonNull doesn't own/drop its pointee). Actually, `Option<NonNull<T>>`'s Drop is a no-op because NonNull doesn't drop. So even if prev/next are not None, dropping them does nothing.

Wait, is that right? `NonNull<T>` — does it implement Drop? No, `NonNull<T>` does not implement `Drop`. So `Option<NonNull<T>>` doesn't drop anything. So even without nulling, we won't double-free.

But it's still good practice to null them for clarity and safety. Let me keep it.

Actually, since `NonNull` doesn't drop, the nulling is purely defensive. But let me keep it for clarity.

Hmm wait, actually I want to double check: `Box::from_raw` requires the pointer to have been created by `Box::into_raw` with the same type. Yes, we create nodes with `Box::new(Node::new(...))` and `Box::into_raw`. Good.

Now let me reconsider the Send/Sync impls.

```rust
#[cfg(feature = "advanced")]
unsafe impl<T: Send> Send for LinkedList<T> {}

#[cfg(feature = "advanced")]
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

For `Send`: `LinkedList<T>` contains `Option<NonNull<Node<T>>>`, `usize`, `PhantomData<T>`. The raw pointers `NonNull<Node<T>>` are `Send` regardless of `T` (raw pointers are `Send`). But `T` must be `Send` for the data. So `T: Send` is the bound. Good.

For `Sync`: For `LinkedList<T>` to be `Sync`, we need to be able to share `&LinkedList<T>` across threads. The concern is concurrent access. Since all mutations go through `&mut self` (the cursor holds `*mut`), and reads go through `&self`, we need `T: Sync`. The raw pointers are `Sync` regardless. So `T: Sync` is the bound. Good.

Wait, but is `LinkedList<T>` actually safe to share if `T: Sync`? The internal state (head, tail, len) is only accessed through `&mut self` for mutations and `&self` for reads. Since there's no interior mutability (all fields are private and only mutated through `&mut self`), sharing `&LinkedList<T>` across threads is safe as long as `T: Sync`. Good.

Actually, let me double check: `NonNull<Node<T>>` is `Sync`? `NonNull<T>` is `Sync` if... actually `NonNull<T>` is always `Send` and `Sync` regardless of `T` (it's a raw pointer wrapper). Let me verify. From the std docs: `unsafe impl<T: ?Sized> Send for NonNull<T> {}` and `unsafe impl<T: ?Sized> Sync for NonNull<T> {}`. Yes, `NonNull<T>` is always Send and Sync. Good.

So the bounds are correct.

Now, let me also verify the `Cargo.toml` change: add `default = ["advanced"]`.

```toml
[features]
# check correct covariance and Send, Sync
advanced = []
default = ["advanced"]
```

Let me now write out the complete files.

Wait, I need to double-check the `next` cursor method once more for the borrow checker.

```rust
pub fn next(&mut self) -> Option<&mut T> {
    self.curr = self.curr?.as_ptr().next;
    self.peek_mut()
}
```

`self.curr?` — `Option<NonNull<Node<T>>>`. The `?` unwraps. Since `NonNull` is Copy, `self.curr` is copied. Result is `NonNull<Node<T>>`.

`.as_ptr()` — method on `NonNull`, returns `*mut Node<T>`.

`.next` — field access, returns `Option<NonNull<Node<T>>>`.

Assign to `self.curr`.

Hmm, but there's a subtle issue: `self.curr?.as_ptr()`. The `?` operator on `self.curr` — does it require `self.curr` to be a place expression that can be matched? Yes, `self.curr` is a place. The match copies it out. Then `.as_ptr()` is called on the copied value. `.next` reads the field. Then assign.

I think this works. But let me be extra safe and write it more explicitly:

```rust
pub fn next(&mut self) -> Option<&mut T> {
    let next = match self.curr {
        Some(curr) => unsafe { curr.as_ptr() }.next,
        None => return None,
    };
    self.curr = next;
    self.peek_mut()
}
```

This is clearer. Similarly for `prev`.

Actually, let me use the explicit form to avoid any borrow checker surprises.

Let me also reconsider `insert_after` and `insert_before` for potential borrow issues.

```rust
pub fn insert_after(&mut self, element: T) {
    let new_node = Box::into_raw(Box::new(Node::new(element)));
    unsafe {
        let list = &mut *self.list;
        match self.curr {
            Some(curr) => {
                let curr_ptr = curr.as_ptr();
                let next = unsafe { *curr_ptr }.next;

                (*new_node).prev = Some(curr);
                (*new_node).next = next;

                unsafe { *curr_ptr }.next = Some(new_node);

                if let Some(next_ptr) = next {
                    unsafe { *next_ptr.as_ptr() }.prev = Some(new_node);
                } else {
                    list.tail = Some(new_node);
                }
            }
            None => {
                (*new_node).prev = None;
                (*new_node).next = None;
                list.head = Some(new_node);
                list.tail = Some(new_node);
            }
        }
        list.len += 1;
    }
}
```

Wait, `let next = unsafe { *curr_ptr }.next;` — `*curr_ptr` dereferences to `Node<T>`, `.next` reads the field (Copy). Good.

`(*new_node).prev = Some(curr);` — `new_node` is `*mut Node<T>`, `*new_node` dereferences. `prev` field assignment.

But wait, there's a potential issue: `list` is `&mut LinkedList<T>`, and I'm assigning `list.tail = Some(new_node)`. But I also have `curr_ptr` and `next_ptr` as raw pointers to nodes. No aliasing with the list struct. Good.

Hmm, but there's a subtle issue. In the `Some(curr)` branch, I compute `next` (a copy). Then I modify `*new_node`, `*curr_ptr`, and possibly `*next_ptr.as_ptr()`. Then I check `if let Some(next_ptr) = next`. But `next` was already read. Good.

Wait, but I use `next` twice: once in `(*new_node).next = next;` and once in `if let Some(next_ptr) = next`. Since `next` is `Option<NonNull>`, which is Copy, I can use it multiple times. But in `(*new_node).next = next;`, `next` is moved (or copied). Then `if let Some(next_ptr) = next` needs `next` again. Since `Option<NonNull>` is Copy, both uses copy. Good.

Let me finalize.

Actually, I realize I should double-check: does `insert_after` correctly handle the case where `curr` is the tail (next = None)?

curr = A (tail), next = None.
- new.prev = A, new.next = None.
- A.next = new.
- next is None, so list.tail = new.
- len += 1.

Result: A <-> new, head = A, tail = new. Correct.

And `insert_before` where curr is head (prev = None):

curr = A (head), prev = None.
- new.prev = None, new.next = A.
- A.prev = new.
- prev is None, so list.head = new.
- len += 1.

Result: new <-> A, head = new, tail = A. Correct.

Now let me also handle the edge case in `take` where the list has one element and we take it.

Already verified above. Good.

Let me also verify: after `take`, the cursor points to the next element (closest to back). If we take the head of a multi-element list, cursor moves to the new head (which was the second element). If we take the tail, cursor becomes None (since next = None). If we take a middle element, cursor moves to the next element.

Wait, the task says: "Remove and return the element at the current position and move the cursor to the neighboring element that's closest to the back. This can be either the next or previous position."

So after take, cursor = next (if exists), else prev (if exists), else None.

In my implementation, `self.curr = next`. If next is None, then curr = None. But if we took the tail, next is None, so curr = None. But the "neighboring element closest to the back" would be the previous element (since next doesn't exist). Hmm.

Wait, let me re-read: "move the cursor to the neighboring element that's closest to the back. This can be either the next or previous position."

So if next exists, move to next. If next doesn't exist (we took the tail), move to prev.

Let me update `take`:

```rust
pub fn take(&mut self) -> Option<T> {
    let curr = self.curr?;
    unsafe {
        let curr_ptr = curr.as_ptr();
        let prev = (*curr_ptr).prev;
        let next = (*curr_ptr).next;

        match prev {
            Some(prev_ptr) => (*prev_ptr.as_ptr()).next = next,
            None => (*self.list).head = next,
        }

        match next {
            Some(next_ptr) => (*next_ptr.as_ptr()).prev = prev,
            None => (*self.list).tail = prev,
        }

        // Move cursor to the element closest to the back.
        self.curr = next.or(prev);

        let node = Box::from_raw(curr_ptr);
        (*self.list).len -= 1;
        Some(node.data)
    }
}
```

`next.or(prev)` — if next is Some, use it; else use prev. Good.

Let me verify: take tail (prev = A, next = None).
- A.next = None.
- tail = prev = A.
- curr = next.or(prev) = None.or(Some(A)) = Some(A).

So cursor moves to A. Correct.

Take head (prev = None, next = B).
- head = B.
- B.prev = None.
- curr = B.or(None) = Some(B).

Correct.

Take middle (prev = A, next = C).
- A.next = C.
- C.prev = A.
- curr = C.

Correct.

Take single (prev = None, next = None).
- head = None.
- tail = None.
- curr = None.

Correct.

Great.

Now, let me reconsider one more time the whole implementation and make sure everything compiles.

Actually, let me reconsider the `Iter` struct and whether it needs a constructor or if it's only created within `lib.rs`. Since `iter()` is in the same module, I can construct it directly. Good.

Let me also reconsider: the `Cursor` struct field `list: *mut LinkedList<T>`. In `cursor_front`, I do `list: self as *mut LinkedList<T>`. `self` is `&mut LinkedList<T>`. `self as *mut LinkedList<T>` casts the reference to a raw pointer. Good.

Now, potential issue: raw pointer from `&mut self`. Is it valid? Yes, as long as `self` is not dropped while the cursor is used. The lifetime `'a` ensures this.

Let me also double check that I don't have issues with the `_marker` fields. `PhantomData<T>`, `PhantomData<&'a mut T>`, `PhantomData<&'a T>`. Good.

Let me write the final files.

Actually, one more consideration: the task says "Document the safety-critical invariants you need to uphold and comment each unsafe block explaining why it is safe."

Let me add documentation about invariants and comments for each unsafe block.

Safety-critical invariants:
1. If `head` is `Some(p)`, then `*p` is a valid, allocated node, and its `prev` is `None`.
2. If `tail` is `Some(q)`, then `*q` is a valid, allocated node, and its `next` is `None`.
3. If the list is non-empty, `head` and `tail` point to different nodes, and there's a chain of valid nodes from head to tail, with `prev`/`next` pointers consistent.
4. `len` equals the number of nodes reachable from `head`.
5. Each node is owned by exactly one `Box` (either in the list or temporarily during cursor operations); no dangling or double-free pointers.
6. The cursor's `list` pointer is valid and points to a live `LinkedList`, and `curr` (if Some) points to a node currently in the list.

Let me add these as module-level docs and inline comments.

Let me write the final version.

Actually, I want to reconsider whether to store `list: *mut LinkedList<T>` in the cursor or use a reference. The task's signature uses `PhantomData<&'a mut T>`, suggesting the cursor holds a raw pointer to the list. Let me keep `list: *mut LinkedList<T>`.

Let me also reconsider: should the cursor hold `*mut LinkedList

Time is up. Stop thinking and write the final answer now.