Let me implement a doubly linked list in unsafe Rust. I'll design it carefully.

Let me think about the structure:

```rust
// this module adds some functionality based on the required implementations
// here like: `LinkedList::pop_back` or `Clone for LinkedList<T>`
// You are free to use anything in it, but it's mainly for the test framework.
mod pre_implemented;

use std::ptr::NonNull;

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: std::marker::PhantomData<T>,
}

struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

pub struct Cursor<'a, T> {
    list: *mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
    _marker: std::marker::PhantomData<&'a mut T>,
}

pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    list_len: usize,
    _marker: std::marker::PhantomData<&'a T>,
}
```

Now let me write the implementation.

For `LinkedList`:

```rust
impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: None,
            len: 0,
            _marker: std::marker::PhantomData,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// Return a cursor positioned on the front element
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            current: self.head,
            _marker: std::marker::PhantomData,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            current: self.tail,
            _marker: std::marker::PhantomData,
        }
    }

    /// Return an iterator that moves from front to back
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head,
            list_len: self.len,
            _marker: std::marker::PhantomData,
        }
    }
}
```

Now the Node helpers. I'll add helper methods on Node.

Actually, let me think about the cursor operations carefully.

The cursor has a reference to the list (raw pointer) and current position.

Helper functions to access the list:

```rust
impl<T> Cursor<'_, T> {
    unsafe fn list_mut(&mut self) -> &mut LinkedList<T> {
        &mut *self.list
    }
    
    unsafe fn node(&self) -> Option<&Node<T>> {
        self.current.map(|ptr| &*ptr.as_ptr())
    }
    
    ...
}
```

Let me think about `peek_mut`:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    unsafe {
        self.current.map(|ptr| &mut (*ptr.as_ptr()).data)
    }
}
```

`next` - move forward:

```rust
pub fn next(&mut self) -> Option<&mut T> {
    unsafe {
        let node = self.current.take();
        match node {
            Some(ptr) => {
                let mut list = &mut *self.list;
                let cur = ptr.as_ptr();
                self.current = (*cur).next;
                if self.current.is_some() {
                    list.len += 1; // wait, no, len doesn't change
                }
                Some(&mut (*cur).data)
            }
            None => None,
        }
    }
}
```

Wait, `next` doesn't change len. Let me be careful.

Actually, let me reconsider. The `next` method moves the cursor to the next element and returns a mutable reference to it. It doesn't modify the list (len unchanged).

```rust
#[allow(clippy::should_implement_trait)]
pub fn next(&mut self) -> Option<&mut T> {
    unsafe {
        let cur = self.current;
        self.current = cur.and_then(|ptr| {
            let node = ptr.as_ptr();
            (*node).next
        });
        cur.map(|ptr| &mut (*ptr.as_ptr()).data)
    }
}
```

`prev`:

```rust
pub fn prev(&mut self) -> Option<&mut T> {
    unsafe {
        let cur = self.current;
        self.current = cur.and_then(|ptr| {
            let node = ptr.as_ptr();
            (*node).prev
        });
        cur.map(|ptr| &mut (*ptr.as_ptr()).data)
    }
}
```

Now the tricky part: `insert_after` and `insert_before`.

For `insert_after(element)`:
- Create a new node with data = element.
- The new node's next = current node's next.
- The new node's prev = current.
- Update current's next to point to new node.
- Update new node's next.prev to point to new node.
- Update tail if inserting at the end.

Let me write:

```rust
pub fn insert_after(&mut self, element: T) {
    unsafe {
        let mut list = &mut *self.list;
        let new_node = Box::new(Node {
            data: element,
            prev: self.current,
            next: None,
        });
        let new_ptr = Box::into_raw(new_node);
        
        if let Some(cur) = self.current {
            let cur_ptr = cur.as_ptr();
            (*cur_ptr).next = Some(new_ptr);
            // update next's prev
            if let Some(next_ptr) = (*new_ptr).next {
                (*next_ptr.as_ptr()).prev = Some(new_ptr);
            } else {
                // inserting at the end
                list.tail = Some(new_ptr);
            }
        } else {
            // empty list
            list.head = Some(new_ptr);
            list.tail = Some(new_ptr);
        }
        list.len += 1;
        self.current = Some(new_ptr);
    }
}
```

Wait, I need to be careful with the Box::into_raw and the pointer types. `new_ptr` is `*mut Node<T>`.

Let me refine:

```rust
pub fn insert_after(&mut self, element: T) {
    unsafe {
        let list = &mut *self.list;
        let new_node = Box::new(Node {
            data: element,
            prev: self.current,
            next: None,
        });
        let new_ptr = Box::into_raw(new_node);
        
        match self.current {
            Some(cur) => {
                let cur_ptr = cur.as_ptr();
                (*cur_ptr).next = Some(new_ptr);
                match (*new_ptr).next {
                    Some(next_ptr) => {
                        (*next_ptr.as_ptr()).prev = Some(new_ptr);
                    }
                    None => {
                        list.tail = Some(new_ptr);
                    }
                }
            }
            None => {
                list.head = Some(new_ptr);
                list.tail = Some(new_ptr);
            }
        }
        list.len += 1;
        self.current = Some(new_ptr);
    }
}
```

`insert_before(element)`:
- Create new node with data = element.
- new node's prev = current's prev.
- new node's next = current.
- Update current's prev to point to new node.
- Update new node's prev.next to point to new node.
- Update head if inserting at the front.

```rust
pub fn insert_before(&mut self, element: T) {
    unsafe {
        let list = &mut *self.list;
        let new_node = Box::new(Node {
            data: element,
            prev: None,
            next: self.current,
        });
        let new_ptr = Box::into_raw(new_node);
        
        match self.current {
            Some(cur) => {
                let cur_ptr = cur.as_ptr();
                (*cur_ptr).prev = Some(new_ptr);
                match (*new_ptr).prev {
                    Some(prev_ptr) => {
                        (*prev_ptr.as_ptr()).next = Some(new_ptr);
                    }
                    None => {
                        list.head = Some(new_ptr);
                    }
                }
            }
            None => {
                list.head = Some(new_ptr);
                list.tail = Some(new_ptr);
            }
        }
        list.len += 1;
        self.current = Some(new_ptr);
    }
}
```

Now `take`:

Remove the current element and move the cursor to the neighboring element closest to the back (i.e., the next element if it exists, otherwise the previous element).

```rust
pub fn take(&mut self) -> Option<T> {
    unsafe {
        let cur = self.current;
        match cur {
            Some(node) => {
                let node_ptr = node.as_ptr();
                let prev = (*node_ptr).prev;
                let next = (*node_ptr).next;
                
                // splice out
                match (prev, next) {
                    (Some(p), Some(n)) => {
                        (*p.as_ptr()).next = Some(n);
                        (*n.as_ptr()).prev = Some(p);
                    }
                    (Some(p), None) => {
                        (*p.as_ptr()).next = None;
                        // tail = p
                        (*self.list).tail = Some(p);
                    }
                    (None, Some(n)) => {
                        (*n.as_ptr()).prev = None;
                        // head = n
                        (*self.list).head = Some(n);
                    }
                    (None, None) => {
                        // single element
                        (*self.list).head = None;
                        (*self.list).tail = None;
                    }
                }
                
                list.len -= 1;
                
                // set current to next if exists, else prev
                self.current = next.or(prev);
                
                // extract data
                let boxed = Box::from_raw(node_ptr);
                Some(boxed.data)
            }
            None => None,
        }
    }
}
```

Wait, there's a subtle issue. When I do `(*self.list).tail = Some(p)`, I need to make sure `self.list` is valid. But I also need to be careful about borrow checker issues with the raw pointer.

Actually, let me restructure to avoid borrow issues. I'll get a mutable reference to the list once.

Actually, let me be careful. Let me write it cleanly.

```rust
pub fn take(&mut self) -> Option<T> {
    unsafe {
        let cur = self.current;
        let result = match cur {
            Some(node) => {
                let node_ptr = node.as_ptr();
                let prev = (*node_ptr).prev;
                let next = (*node_ptr).next;
                
                let list = &mut *self.list;
                
                match (prev, next) {
                    (Some(p), Some(n)) => {
                        (*p.as_ptr()).next = Some(n);
                        (*n.as_ptr()).prev = Some(p);
                    }
                    (Some(p), None) => {
                        (*p.as_ptr()).next = None;
                        list.tail = Some(p);
                    }
                    (None, Some(n)) => {
                        (*n.as_ptr()).prev = None;
                        list.head = Some(n);
                    }
                    (None, None) => {
                        list.head = None;
                        list.tail = None;
                    }
                }
                
                list.len -= 1;
                
                self.current = next.or(prev);
                
                let boxed = Box::from_raw(node_ptr);
                boxed.data
            }
            None => return None,
        };
        Some(result)
    }
}
```

Hmm, but there's a borrow issue: I use `(*node_ptr)` before creating `list`. But `list` borrows `*self.list` mutably, and then I use `(*node_ptr)`. Since `node_ptr` is a raw pointer (not derived from the borrow), it should be fine. But I need to make sure the order doesn't cause issues.

Actually, I'll compute prev and first, then create the mutable reference.

Let me now think about the `Drop` implementation.

```rust
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        unsafe {
            let mut cur = self.head.take();
            while let Some(node) = cur {
                let mut node = Box::from_raw(node.as_ptr());
                cur = node.next.take();
                // data is dropped with the box
            }
        }
    }
}
```

Wait, `self.head.take()` gives `Option<NonNull<Node<T>>>`. Then iterate.

Actually, let me be careful:

```rust
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        unsafe {
            let mut cur = self.head.take();
            while let Some(node) = cur {
                let next = (*node.as_ptr()).next;
                drop(Box::from_raw(node.as_ptr()));
                cur = next;
            }
        }
    }
}
```

Now variance. The struct `LinkedList<T>` contains `Option<NonNull<Node<T>>>`, `usize`, and `PhantomData<T>`. 

`NonNull<Node<T>>` is covariant in T (NonNull is covariant). `Node<T>` contains `T`, `Option<NonNull<Node<T>>>`, `Option<NonNull<Node<T>>>` — covariant. So `LinkedList<T>` is covariant automatically. Good, no need for PhantomData<UnsafeCell<T>> or similar.

Wait, but `NonNull` — is it covariant? Yes, `NonNull<T>` is covariant in T.

For `Send` and `Sync`:

Since we use raw pointers, `LinkedList<T>` won't auto-impl Send/Sync. We need to do it manually.

```rust
// Safety: LinkedList<T> is Send if T is Send.
// The raw pointers are managed safely; only one owner.
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

For the Cursor, it contains `*mut LinkedList<T>` and `Option<NonNull<Node<T>>>`. 

Cursor needs to be Send/Sync too? The task says make `LinkedList<T>` Send and Sync. Let me also consider Cursor.

Actually the test only checks LinkedList. But let me make Cursor Send/Sync appropriately.

`Cursor<'a, T>` contains `*mut LinkedList<T>`, `Option<NonNull<Node<T>>>`, `PhantomData<&'a mut T>`.

For Send: `*mut LinkedList<T>` is Send if `LinkedList<T>` is Send. `NonNull<Node<T>>` is Send if Node<T> is Send, i.e., T is Send. `&'a mut T` requires T: Send for the reference to be Send (mutable reference is Send if T: Send).

Actually, `&mut T` is Send if T: Send. So Cursor: Send requires T: Send.

For Sync: `*mut LinkedList<T>` is NOT Sync (raw mutable pointers are not Sync). So Cursor is not Sync. That's fine.

Let me write:

```rust
unsafe impl<T: Send> Send for Cursor<'_, T> {}
```

Actually, I'll skip Sync for Cursor since it has *mut.

Now the Iter:

```rust
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.next.map(|ptr| {
            let node = unsafe { ptr.as_ptr() };
            self.next = (*node).next;
            &mut (*node).data  // wait, need &T
        })
    }
}
```

Let me fix:

```rust
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.next.map(|ptr| {
            unsafe {
                let node = ptr.as_ptr();
                self.next = (*node).next;
                &(*node).data
            }
        })
    }
}

fn stop(&mut self) {
    self.next = None;
}
```

Now let me put it all together.

Let me reconsider the full lib.rs.

Actually, let me reconsider the variance more carefully. 

`Node<T>`:
```rust
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}
```

`NonNull<Node<T>>` is covariant in T. `Option<NonNull<Node<T>>>` is covariant. `T` is covariant. So `Node<T>` is covariant.

`LinkedList<T>`:
```rust
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: std::marker::PhantomData<T>,
}
```
All covariant. Good.

Now let me also double check the `Cursor` struct field ordering and the PhantomData.

Now let me write the final code.

Let me reconsider `cursor_front` and `cursor_back`. They return `Cursor<'_, T>` with lifetime tied to `&mut self`.

One concern: in `cursor_front`, `self` is `&mut self`, and we take `self.head` (copy the Option<NonNull>, which is Copy). Then `Cursor { list: self, ... }`. The lifetime of `list` is `'_` tied to the input.

Now, let me double-check the `take` method for correctness with an example.

Example: list [A, B, C], cursor on B.
- cur = B
- node_ptr = B
- prev = A, next = C
- (Some(A), Some(C)): A.next = C, C.prev = A
- len -= 1
- current = C
- drop B

Result: [A, C], cursor on C. Correct.

Example: list [A, B, C], cursor on C (last).
- cur = C
- prev = B, next = None
- (Some(B), None): B.next = None, tail = B
- current = B (prev)

Result: [A, B], cursor on B. Correct.

Example: list [A, B, C], cursor on A (first).
- cur = A
- prev = None, next = B
- (None, Some(B)): B.prev = None, head = B
- current = B

Result: [B, C], cursor on B. Correct.

Example: single list [A], cursor on A.
- cur = A
- prev = None, next = None
- (None, None): head = None, tail = None
- current = None

Result: [], cursor on None. Correct.

Now `insert_after` on empty list:
- current = None
- new node
- None branch: head = new, tail = new
- len = 1
- current = new

Correct.

`insert_after` on [A], cursor on A:
- new node N
- current = A
- Some(A): A.next = N, N.next = None → tail = N
- len = 2
- current = N

Result: [A, N]. Correct.

`insert_before` on [A], cursor on A:
- new node N
- current = A
- Some(A): A.prev = N, N.prev = None → head = N
- len = 2
- current = N

Result: [N, A]. Correct.

`insert_before` on empty list:
- None branch: head = new, tail = new. Correct.

Now, let me also think about whether there could be any issue with the `list` mutable reference in `insert_after`/`insert_before` while also using `self.current`.

In `insert_after`:
```rust
pub fn insert_after(&mut self, element: T) {
    unsafe {
        let list = &mut *self.list;
        let new_node = Box::new(Node {
            data: element,
            prev: self.current,
            next: None,
        });
        let new_ptr = Box::into_raw(new_node);
        
        match self.current {
            ...
        }
        list.len += 1;
        self.current = Some(new_ptr);
    }
}
```

Here `list` borrows `*self.list` mutably. `self.current` is read (Copy). `self.current` is assigned at the end after `list` is no longer used. Good.

Wait, `list` is used in the match and `list.len += 1`. Then `self.current = ...`. The borrow of `list` ends before `self.current` assignment. Good.

Now let me also think about whether there could be any issue with the `Cursor` struct field ordering and the PhantomData.

Now let me write the final code.

Actually, I realize I should double-check: the `pre_implemented` uses `self.cursor_back().insert_after(element)`, etc. These should work.

Let me also verify `front()` and `back()` in pre_implemented work with my `iter()`.

`front()` = `self.iter().next()` → first element. Good.
`back()` = `self.iter().last()` → last element. Good.

Now, let me also make sure the `Iter` handles empty list: `next = None`, returns None. Good.

Let me also think about whether the cursor's `list` pointer is safe. Since `Cursor` holds `&mut self`-like reference, no other references to the list can exist concurrently. Good.

Let me finalize.

Actually, I want to reconsider one thing about `take` and the borrow. Let me write it very carefully:

```rust
pub fn take(&mut self) -> Option<T> {
    unsafe {
        let cur = self.current;
        if let Some(node) = cur {
            let node_ptr = node.as_ptr();
            let prev = (*node_ptr).prev;
            let next = (*node_ptr).next;
            
            let list = &mut *self.list;
            
            match (prev, next) {
                (Some(p), Some(n)) => {
                    (*p.as_ptr()).next = Some(n);
                    (*n.as_ptr()).prev = Some(p);
                }
                (Some(p), None) => {
                    (*p.as_ptr()).next = None;
                    list.tail = Some(p);
                }
                (None, Some(n)) => {
                    (*n.as_ptr()).prev = None;
                    list.head = Some(n);
                }
                (None, None) => {
                    list.head = None;
                    list.tail = None;
                }
            }
            
            list.len -= 1;
            
            self.current = next.or(prev);
            
            let boxed = Box::from_raw(node_ptr);
            Some(boxed.data)
        } else {
            None
        }
    }
}
```

This looks good.

Now let me also double check the variance comments and Send/Sync.

Let me write the final files.

Let me reconsider the doc comments and safety invariants.

Safety-critical invariants:
1. `head` and `tail` correctly point to the first and last nodes (or None if empty).
2. Each node's `prev`/`next` pointers are consistent.
3. `len` matches the number of nodes.
4. No dangling pointers; all allocated nodes are tracked.
5. The doubly linked list forms a valid doubly linked structure with no cycles (except through the list).

Now let me write everything.

For the Cargo.toml, I add `default = ["advanced"]`.

Let me write the final lib.rs.

Actually, I realize I should double-check the `Iter` type more carefully regarding variance. The `Iter` has `PhantomData<&'a T>` which makes it covariant in both 'a and T. Good.

Let me also verify the `Cursor` doesn't accidentally become invariant in a bad way. It has `PhantomData<&'a mut T>`. `&mut T` is covariant in T (references are covariant). So Cursor is covariant in T. Good.

Now let me finalize.

Let me reconsider the `new()` — it doesn't need unsafe since it just constructs with None values.

Let me write the complete lib.rs.

Actually, I want to reconsider whether I need `#![forbid(unsafe_code)]` — no, because we use unsafe.

Let me also add a module-level doc comment explaining the design.

Let me write it all out.

One more consideration: clippy `should_implement_trait` is already allowed on `next`.

Let me also make sure I handle the `#[allow(clippy::should_implement_trait)]` on next.

Final code:

```rust
//! A doubly linked list implemented in unsafe Rust.
//!
//! # Invariants
//!
//! The `LinkedList` maintains the following invariants, which every `unsafe`
//! block must preserve:
//!
//! - `head` is `Some` iff the list is non-empty, pointing to the first node.
//! - `tail` is `Some` iff the list is non-empty, pointing to the last node.
//! - `head`/`tail` and every node's `prev`/`next` form a consistent,
//!   acyclic doubly linked structure.
//! - `len` equals the number of live nodes.
//! - Every node that has been `Box::into_raw`'d is reachable from `head`
//!   (and therefore dropped exactly once by `Drop`).

mod pre_implemented;

use std::ptr::NonNull;

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: std::marker::PhantomData<T>,
}

struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

pub struct Cursor<'a, T> {
    list: *mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
    _marker: std::marker::PhantomData<&'a mut T>,
}

pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: std::marker::PhantomData<&'a T>,
}
```

Wait, I removed `list_len` from Iter. Let me keep it simple.

Now the impls.

Let me write it all out completely.

For the Cursor methods, I'll add helper unsafe methods too.

Let me write the complete file now.

Let me reconsider the `next` and `prev` to make sure they don't need `list` borrow. They only manipulate `self.current`, which is fine with just `self`.

```rust
pub fn next(&mut self) -> Option<&mut T> {
    unsafe {
        let cur = self.current;
        self.current = cur.and_then(|ptr| {
            let node = ptr.as_ptr();
            (*node).next
        });
        cur.map(|ptr| &mut (*ptr.as_ptr()).data)
    }
}
```

Good.

Now, let me also double-check that `peek_mut` works:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.current.map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
}
```

Now let me assemble the full file.

I need to be careful about the `unsafe` blocks and comments.

Let me write it.

Actually, I realize there might be an issue with how I write `list.tail = Some(p)` etc. Since `list` is `&mut LinkedList<T>`, and `p` is `NonNull<Node<T>>`. Good.

Let me finalize everything.

For Cargo.toml:

```toml
[package]
name = "doubly-linked-list"
version = "0.0.0"
edition = 2021

[features]
# check correct covariance and Send, Sync
advanced = []
default = ["advanced"]
```

Now let me write out the complete lib.rs with all methods.

Let me carefully write each piece with proper unsafe documentation.

I'll write the final answer.

Let me reconsider the safety comments for each unsafe block:

1. `cursor_front` / `cursor_back`: no unsafe needed (just constructing with copied pointers). Actually these don't need unsafe.

2. `peek_mut`: dereferences a raw pointer that is guaranteed valid (part of the list, owned by `self`).

3. `next`/`prev`: read `next`/`prev` from a valid node, update `self.current`. No allocation/dereference of data mutably beyond the reference.

4. `insert_after`/`insert_before`: allocate a node, splice into the list, update head/tail/len.

5. `take`: splice out a node, update links, deallocate.

6. `Drop`: walk and drop all nodes.

Let me write with detailed comments.

Let me write the final complete lib.rs.