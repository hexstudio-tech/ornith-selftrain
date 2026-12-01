The errors are: (1) `Some(new_ptr)` needs a `NonNull`, not a raw pointer, and (2) `self.head`/`self.tail` can't be read while `self` is mutably borrowed for the cursor's `list` field. I'll read head/tail first and use `NonNull::from` to build the pointer directly.

src/lib.rs
```rust
use std::marker::PhantomData;
use std::ptr::NonNull;

mod pre_implemented;

/// A single node in the doubly linked list.
///
/// Nodes own their `data` and are heap-allocated. They are linked together
/// exclusively through raw pointers, which is what allows the list to be
/// self-referential without violating Rust's borrow rules.
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

/// A doubly linked list supporting O(1) push/pop at both ends and O(1)
/// insertion/removal at an arbitrary position reached through a [`Cursor`].
///
/// # Invariants
///
/// * If `len == 0` then both `head` and `tail` are `None`; otherwise both are
///   `Some`.
/// * Every node reachable from `head` follows its `next` pointers to `tail`,
///   and every node reachable from `tail` follows its `prev` pointers to
///   `head`. The `prev`/`next` links of neighbouring nodes are mutually
///   consistent.
/// * `len` equals the number of nodes in the list.
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    // Makes the type covariant over `T` (raw pointers are already covariant,
    // but this documents intent and keeps variance correct).
    _marker: PhantomData<T>,
}

/// A mutable cursor that points at a position within a `LinkedList`.
///
/// The cursor always has access to the whole list through `list`, which is
/// what guarantees unique access to any node it dereferences.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
    _marker: PhantomData<T>,
}

/// An iterator that yields references to the elements of a list from front to
/// back.
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    // Signals that the iterator produces `&'a T` and covariantly borrows the
    // list's contents.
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

    /// Return a cursor positioned on the front element
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        // Read `head` before borrowing `self` for the returned cursor.
        let head = self.head;
        Cursor {
            list: self,
            curr: head,
            _marker: PhantomData,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        // Read `tail` before borrowing `self` for the returned cursor.
        let tail = self.tail;
        Cursor {
            list: self,
            curr: tail,
            _marker: PhantomData,
        }
    }

    /// Return an iterator that moves from front to back
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head,
            _marker: PhantomData,
        }
    }
}

// the cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.curr.as_ref().map(|ptr| {
            // SAFETY: `ptr` points at a node owned by our list, and we hold a
            // `&mut LinkedList<T>`, so no other reference to this data exists.
            unsafe { &mut (*ptr.as_ptr()).data }
        })
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        if let Some(curr) = self.curr {
            // SAFETY: `curr` points at a valid node in our list.
            let next = unsafe { (*curr.as_ptr()).next };
            self.curr = next;
        }
        self.curr.as_ref().map(|ptr| {
            // SAFETY: `ptr` points at a node owned by our list.
            unsafe { &mut (*ptr.as_ptr()).data }
        })
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        if let Some(curr) = self.curr {
            // SAFETY: `curr` points at a valid node in our list.
            let prev = unsafe { (*curr.as_ptr()).prev };
            self.curr = prev;
        }
        self.curr.as_ref().map(|ptr| {
            // SAFETY: `ptr` points at a node owned by our list.
            unsafe { &mut (*ptr.as_ptr()).data }
        })
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        let curr = self.curr?;

        // Snapshot the neighbours before unlinking.
        // SAFETY: `curr` points at a valid node in our list.
        let (prev, next) = unsafe {
            let node = &mut *curr.as_ptr();
            (node.prev, node.next)
        };

        // Rewire the neighbours, updating head/tail as needed.
        match prev {
            Some(prev) => {
                // SAFETY: `prev` points at a valid node in our list.
                unsafe { (*prev.as_ptr()).next = next };
            }
            None => {
                // `curr` was the head; the new head is `next`.
                self.list.head = next;
            }
        }
        match next {
            Some(next) => {
                // SAFETY: `next` points at a valid node in our list.
                unsafe { (*next.as_ptr()).prev = prev };
            }
            None => {
                // `curr` was the tail; the new tail is `prev`.
                self.list.tail = prev;
            }
        }

        self.list.len -= 1;

        // Keep the cursor on the neighbour closest to the back.
        self.curr = next.or(prev);

        // Extract and free the node.
        // SAFETY: `curr` has been fully unlinked from the list, so we now own
        // its data exclusively and can reconstruct and drop the `Box`.
        let data = unsafe { Box::from_raw(curr.as_ptr()).data };
        Some(data)
    }

    pub fn insert_after(&mut self, element: T) {
        let curr = self.curr;
        // SAFETY: the node is freshly allocated and not yet reachable from the
        // list, so it is safe to create a `NonNull` for it.
        let new_ptr = NonNull::from(Box::new(Node {
            data: element,
            prev: curr,
            next: None,
        }));

        match curr {
            Some(curr) => {
                // SAFETY: `curr` points at a valid node in our list.
                unsafe {
                    let curr_node = &mut *curr.as_ptr();
                    let old_next = curr_node.next;
                    curr_node.next = Some(new_ptr);
                    if let Some(old_next) = old_next {
                        // SAFETY: `old_next` points at a valid node in our list.
                        unsafe { (*old_next.as_ptr()).prev = Some(new_ptr) };
                    }
                }
            }
            None => {
                // No current node: we are at the end, so append to the back.
                if let Some(tail) = self.list.tail {
                    // SAFETY: `tail` points at a valid node in our list.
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

    pub fn insert_before(&mut self, element: T) {
        let curr = self.curr;
        // SAFETY: the node is freshly allocated and not yet reachable from the
        // list, so it is safe to create a `NonNull` for it.
        let new_ptr = NonNull::from(Box::new(Node {
            data: element,
            prev: None,
            next: curr,
        }));

        match curr {
            Some(curr) => {
                // SAFETY: `curr` points at a valid node in our list.
                unsafe {
                    let curr_node = &mut *curr.as_ptr();
                    let old_prev = curr_node.prev;
                    curr_node.prev = Some(new_ptr);
                    if let Some(old_prev) = old_prev {
                        // SAFETY: `old_prev` points at a valid node in our list.
                        unsafe { (*old_prev.as_ptr()).next = Some(new_ptr) };
                    }
                }
            }
            None => {
                // No current node: we are at the front, so prepend to the front.
                if let Some(head) = self.list.head {
                    // SAFETY: `head` points at a valid node in our list.
                    unsafe { (*head.as_ptr()).prev = Some(new_ptr) };
                } else {
                    self.list.tail = Some(new_ptr);
                }
                self.list.head = Some(new_ptr);
            }
        }

        self.list.len += 1;
        self.curr = Some(new_ptr);
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let curr = self.next?;
        // SAFETY: `curr` points at a node in the list borrowed for `'a`.
        let next = unsafe { (*curr.as_ptr()).next };
        self.next = next;
        // SAFETY: the node lives as long as the list, i.e. for `'a`.
        Some(unsafe { &(*curr.as_ptr()).data })
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list dropping each node (and its data) one at a time.
        let mut current = self.head.take();
        while let Some(node_ptr) = current {
            // SAFETY: `node_ptr` points at a valid node in our list.
            let next = unsafe { (*node_ptr.as_ptr()).next };
            drop(unsafe { Box::from_raw(node_ptr.as_ptr()) });
            current = next;
        }
    }
}

// The list owns its nodes exclusively, so if each `T` can be owned by a thread
// the whole list can be moved across threads.
// SAFETY: `NonNull` pointers are just addresses; when `T: Send` every node's
// data is safely transferable, and dropping on the destination thread is valid.
unsafe impl<T: Send> Send for LinkedList<T> {}

// The list has no interior mutability; all mutations require `&mut self`, so
// shared references never allow concurrent mutation.
// SAFETY: with `T: Sync`, concurrent reads (iter/len/front/back) are sound and
// the node data can be shared across threads.
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Cargo.toml
```toml
[package]
name = "doubly-linked-list"
version = "0.0.0"
edition = "2021"

[features]
# check correct covariance and Send, Sync
advanced = []
default = ["advanced"]
```