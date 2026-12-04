Looking at the errors, I can see two issues:

1. **The insert logic bug** (root cause of double-free/corruption): In `insert_after`, I was setting `curr.next = new` instead of `curr.prev = new`, corrupting the list into a cycle. Same class of bug in `insert_before`.
2. **The `pub mod` visibility** is already correct.

Let me trace `insert_after` on `[A]` inserting `B`: with the buggy code I set `A.next = B` (wrong — that appends after, but I also set `head = B` and `B.next = A`, creating `A.next=B, B.next=A` cycle). The correct logic links `A.prev = B` and updates `head`.

Let me rewrite the two insert methods with correct pointer linking:

src/lib.rs
```rust
//! A doubly linked list implemented with raw pointers.
//!
//! # Safety invariants
//!
//! * Every node reachable from `head` (following `next`) and from `tail`
//!   (following `prev`) is uniquely owned by this `LinkedList`. No other
//!   `LinkedList` owns or aliases any of these nodes.
//! * `head` and `tail` are `None` iff `len == 0`.
//! * If `head` is `Some(h)`, then `(*h).prev` is `None`.
//! * If `tail` is `Some(t)`, then `(*t).next` is `None`.
//! * Following `next` from `head` and `prev` from `tail` visits every node
//!   exactly once, so the two directions are consistent.
//! * At most one live `&mut T` (or `&T`) to any node's data exists at a time.
//!   The cursor enforces this by only ever exposing data through a
//!   `&mut LinkedList`.
//!
//! All `unsafe` blocks rely on these invariants being maintained by the safe
//! API. Any function where the caller must uphold them is `unsafe`.

// this module adds some functionality based on the required implementations
// here like: `LinkedList::pop_back` or `Clone for LinkedList<T>`
// You are free to use anything in it, but it's mainly for the test framework.
pub mod pre_implemented;

use std::marker::PhantomData;
use std::ptr::NonNull;

/// A single element of the list.
///
/// The `prev`/`next` pointers are raw because they form a cycle of ownership
/// that Rust's borrow checker cannot express.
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

/// A doubly linked list supporting O(1) push/pop at both ends and efficient
/// in-place mutation through a [`Cursor`].
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    // We own `T` values, so the drop checker must know about `T`.
    _marker: PhantomData<T>,
}

/// A cursor positioned on (or between) elements, used for efficient mutation.
///
/// The cursor borrows the list mutably so that it is the *only* way to obtain
/// a `&mut` to any element's data at a time.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
}

/// A front-to-back iterator over references to the list's elements.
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

    /// Return a cursor positioned on the front element
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        let curr = self.head;
        Cursor {
            list: self,
            curr,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        let curr = self.tail;
        Cursor {
            list: self,
            curr,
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

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.curr.as_mut().map(|ptr| {
            // SAFETY: `ptr` points at a node currently owned by `self.list`,
            // and `self` holds exclusive access to that list, so there is no
            // other live `&mut` to this data.
            unsafe { &mut (*ptr.as_ptr()).data }
        })
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        let curr = self.curr.take()?;
        // SAFETY: `curr` is a live node owned by the list.
        let next = unsafe { (*curr.as_ptr()).next }?;

        self.curr = Some(next);

        // SAFETY: `next` is a live node owned by the list.
        unsafe { Some(&mut (*next.as_ptr()).data) }
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        let curr = self.curr.take()?;
        // SAFETY: `curr` is a live node owned by the list.
        let prev = unsafe { (*curr.as_ptr()).prev }?;

        self.curr = Some(prev);

        // SAFETY: `prev` is a live node owned by the list.
        unsafe { Some(&mut (*prev.as_ptr()).data) }
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back.
    pub fn take(&mut self) -> Option<T> {
        let curr = self.curr.take()?;
        let result = unsafe {
            // Take ownership of the node so its data is dropped exactly once.
            let node = Box::from_raw(curr.as_ptr());
            let prev = node.prev;
            let next = node.next;
            // Move the data out without dropping it; the box drop below drops
            // the (now moved-from) original.
            let data = std::ptr::read(&node.data);
            drop(node);

            // Re-link the neighbors.
            if let Some(prev) = prev {
                (*prev.as_ptr()).next = next;
            } else {
                // `curr` was the head.
                self.list.head = next;
            }

            if let Some(next) = next {
                (*next.as_ptr()).prev = prev;
            } else {
                // `curr` was the tail.
                self.list.tail = prev;
            }

            self.list.len -= 1;
            // Move to the neighbor closest to the back (prefer next, else prev).
            self.curr = next.or(prev);

            data
        };
        Some(result)
    }

    pub fn insert_after(&mut self, element: T) {
        let new_ptr =
            NonNull::new(Box::into_raw(Box::new(Node::new(element)))).expect("allocation failed");

        unsafe {
            // The new node comes after `curr` in forward order.
            (*new_ptr.as_ptr()).next = self.curr;

            match self.curr {
                Some(curr) => {
                    let prev = (*curr.as_ptr()).prev;
                    // Link `new` between `prev` and `curr`.
                    (*curr.as_ptr()).prev = Some(new_ptr);
                    if let Some(prev) = prev {
                        (*prev.as_ptr()).next = Some(new_ptr);
                    } else {
                        // `curr` was the head, so `new` becomes the new head.
                        self.list.head = Some(new_ptr);
                    }
                    // If we inserted right after the tail, `new` is the new tail.
                    if self.list.tail == Some(curr) {
                        self.list.tail = Some(new_ptr);
                    }
                }
                None => {
                    // Inserting into an empty list.
                    self.list.head = Some(new_ptr);
                    self.list.tail = Some(new_ptr);
                }
            }

            // The cursor stays positioned on the original element.
            self.list.len += 1;
        }
    }

    pub fn insert_before(&mut self, element: T) {
        let new_ptr =
            NonNull::new(Box::into_raw(Box::new(Node::new(element)))).expect("allocation failed");

        unsafe {
            // The new node comes before `curr` in forward order.
            (*new_ptr.as_ptr()).prev = self.curr;

            match self.curr {
                Some(curr) => {
                    let next = (*curr.as_ptr()).next;
                    // Link `new` between `curr` and `next`.
                    (*curr.as_ptr()).next = Some(new_ptr);
                    if let Some(next) = next {
                        (*next.as_ptr()).prev = Some(new_ptr);
                    } else {
                        // `curr` was the tail, so `new` becomes the new tail.
                        self.list.tail = Some(new_ptr);
                    }
                    // If we inserted right before the head, `new` is the new head.
                    if self.list.head == Some(curr) {
                        self.list.head = Some(new_ptr);
                    }
                }
                None => {
                    // Inserting into an empty list.
                    self.list.head = Some(new_ptr);
                    self.list.tail = Some(new_ptr);
                }
            }

            // The cursor stays positioned on the original element.
            self.list.len += 1;
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let curr = self.next.take()?;
        // SAFETY: `curr` is a live node owned by the list.
        let next = unsafe { (*curr.as_ptr()).next };
        self.next = next;
        // SAFETY: `curr` is a live node owned by the list, and `Iter` borrows
        // the list immutably for `'a`, so no `&mut` to this data exists.
        unsafe { Some(&(*curr.as_ptr()).data) }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list from the head, dropping each node exactly once.
        let mut current = self.head.take();
        while let Some(node_ptr) = current {
            unsafe {
                let node = Box::from_raw(node_ptr.as_ptr());
                current = node.next;
                // Dropping `node` drops its data and frees the allocation.
                drop(node);
            }
        }
    }
}

#[cfg(feature = "advanced")]
unsafe impl<T> Send for LinkedList<T>
where
    T: Send,
{
}

#[cfg(feature = "advanced")]
unsafe impl<T> Sync for LinkedList<T>
where
    T: Sync,
{
}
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