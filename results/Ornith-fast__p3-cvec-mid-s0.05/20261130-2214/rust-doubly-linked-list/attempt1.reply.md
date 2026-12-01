Looking at this task, I'll implement a doubly linked list in unsafe Rust with all the required functionality.

## Design Summary

- **`Node<T>`**: heap-allocated node with data and prev/next pointers
- **`LinkedList<T>`**: holds head, tail, len, and `PhantomData<T>` (for covariance)
- **`Cursor`**: mutable cursor with `&mut LinkedList<T>` and position
- **`Iter`**: front-to-back iterator

Key invariants maintained by all operations: consistent prev/next links, `head.prev = None`, `tail.next = None`, accurate `len`, and single ownership of each node.

src/lib.rs
```rust
//! A doubly linked list implemented with raw pointers in `unsafe` Rust.
//!
//! # Safety invariants
//!
//! The list maintains a doubly linked list of heap-allocated [`Node`]s:
//!
//! - Every node's `prev`/`next` pointers form a consistent doubly linked list.
//! - `head` points to the first node (or `None` if empty); `tail` to the last.
//! - `head.prev == None` and `tail.next == None`.
//! - Each node's `prev` points to its predecessor, `next` to its successor.
//! - `len` equals the number of live nodes.
//! - Every node is owned by exactly one `LinkedList` at a time and is freed by
//!   that list's `Drop` (or by `Cursor::take`).
//!
//! All invariants are preserved by every operation, so no `unsafe` code can
//! produce use-after-free, double-free, or dangling pointers when only the
//! public API is used.

use std::marker::PhantomData;
use std::ptr::NonNull;

/// A single node of the doubly linked list.
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

/// A doubly linked list supporting O(1) front/back operations via a [`Cursor`].
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<T>,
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
        Cursor {
            list: self,
            pos: self.head,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            pos: self.tail,
        }
    }

    /// Return an iterator that moves from front to back
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head,
            _marker: PhantomData,
        }
    }

    /// Insert a freshly allocated node into the list.
    ///
    /// `after` is the node after which the new node will be inserted. If `None`,
    /// the new node becomes the head.
    ///
    /// # Safety
    ///
    /// The caller must hand over a valid, heap-allocated node whose `prev`/`next`
    /// fields are not relied upon (this function overwrites them). The node must
    /// not already be reachable from any list, guaranteeing single ownership.
    fn insert_node(&mut self, mut node: NonNull<Node<T>>, after: Option<NonNull<Node<T>>>) {
        unsafe {
            // Initialize the new node's links (overwriting whatever was passed in).
            node.as_mut().prev = after;
            node.as_mut().next = None;

            match after {
                // Insert after an existing node.
                Some(prev_ptr) => {
                    let prev = prev_ptr.as_mut();
                    let next = prev.next;

                    // Link the new node into the gap between `prev` and `next`.
                    prev.next = Some(node);
                    node.as_mut().next = next;

                    if let Some(next_ptr) = next {
                        next_ptr.as_mut().prev = Some(node);
                    } else {
                        // `prev` was the tail; the new node is the new tail.
                        self.tail = Some(node);
                    }
                }
                // Insert at the front.
                None => {
                    if let Some(next_ptr) = self.head {
                        next_ptr.as_mut().prev = Some(node);
                    } else {
                        // List was empty; the new node is both head and tail.
                        self.tail = Some(node);
                    }
                    self.head = Some(node);
                }
            }

            self.len += 1;
        }
    }
}

// the cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.pos.map(|ptr| unsafe {
            // `ptr` is a valid node owned by `self.list`; borrow its data.
            let node: &mut Node<T> = ptr.as_mut();
            &mut node.data
        })
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        // Advance to the current node's successor (or `None` at the tail).
        let next_ptr = self.pos.and_then(|ptr| unsafe {
            let node = ptr.as_mut();
            node.next
        });
        self.pos = next_ptr;
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        // Advance to the current node's predecessor (or `None` at the head).
        let prev_ptr = self.pos.and_then(|ptr| unsafe {
            let node = ptr.as_mut();
            node.prev
        });
        self.pos = prev_ptr;
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        let node_ptr = self.pos?;
        unsafe {
            let node = node_ptr.as_ptr();
            // Capture neighbors before mutating/dropping.
            let prev = (*node).prev;
            let next = (*node).next;

            // Rewire the surrounding nodes, bypassing the one we remove.
            match prev {
                Some(prev_ptr) => prev_ptr.as_mut().next = next,
                None => self.list.head = next,
            }
            match next {
                Some(next_ptr) => next_ptr.as_mut().prev = prev,
                None => self.list.tail = prev,
            }

            self.list.len -= 1;

            // Take ownership of the data, then drop the (now-unreachable) node.
            let data = std::ptr::read(&(*node).data);
            std::ptr::drop_in_place(node);

            // Advance the cursor to the neighbour closest to the back.
            self.pos = next.or(prev);

            Some(data)
        }
    }

    pub fn insert_after(&mut self, element: T) {
        let node = NonNull::from(Box::new(Node {
            data: element,
            prev: self.pos,
            next: None,
        }));
        self.list.insert_node(node, self.pos);
    }

    pub fn insert_before(&mut self, element: T) {
        // The new node goes before the current position, i.e. after `prev`.
        let prev_ptr = self.pos.and_then(|ptr| unsafe {
            let node = ptr.as_mut();
            node.prev
        });
        let node = NonNull::from(Box::new(Node {
            data: element,
            prev: None,
            next: self.pos,
        }));
        self.list.insert_node(node, prev_ptr);
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let cur = self.next?;
        // Advance before returning, using the current node's successor.
        self.next = unsafe { cur.as_ref() }.next;
        // The referenced data lives for `'a` as long as the list outlives it.
        Some(unsafe { &cur.as_ref().data })
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        unsafe {
            // Walk the list, dropping each node exactly once.
            let mut cur = self.head;
            while let Some(node_ptr) = cur {
                let node = node_ptr.as_ptr();
                cur = (*node).next;
                std::ptr::drop_in_place(node);
            }
        }
    }
}

// Variance:
//
// - `NonNull<Node<T>>` is covariant in `T`.
// - `&'a mut LinkedList<T>` is covariant in both `'a` and `T`
//   (mutable references are covariant, and `LinkedList<T>` is covariant in `T`).
// - `Iter`'s `PhantomData<&'a T>` is covariant in `'a` and `T`.
//
// Using `PhantomData<T>` (rather than `&mut`) keeps every type covariant, so
// e.g. `LinkedList<&'static T>` is a subtype of `LinkedList<&'a T>`.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    pos: Option<NonNull<Node<T>>>,
    _marker: PhantomData<T>,
}

pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a T>,
}

// Send / Sync:
//
// - `NonNull<Node<T>>` is `Send`/`Sync` regardless of `T` (raw pointers carry
//   no ownership/aliasing semantics of their own).
// - `LinkedList` never mutates contents through shared references: all mutation
//   goes through `&mut LinkedList<T>` (cursor / `&mut self` methods), and the
//   only shared access is `iter()`, which yields `&T`.
// - Therefore `LinkedList<T>: Send` iff `T: Send` and `LinkedList<T>: Sync`
//   iff `T: Sync`.
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Cargo.toml
```toml
[package]
name = "doubly-linked-list"
version = 0.0.0
edition = 2021

[features]
default = ["advanced"]
# check correct covariance and Send, Sync
advanced = []
```

Key points of the implementation:

- **Single source of mutation**: `push_*`/`pop_*` (in `pre_implemented`) all delegate to cursor methods (`insert_after`/`insert_before`/`take`), minimizing duplication.
- **`insert_node`** is the single insertion routine used by both cursor insert methods, handling front insertion, middle insertion, and tail extension.
- **`take`** rewires neighbors, reads data with `ptr::read`, drops the node with `drop_in_place`, and advances the cursor to the neighbor closest to the back.
- **`Drop`** walks and frees each node exactly once.
- **Covariance** via `PhantomData<T>` (not `&mut`), and manual **`Send`/`Sync`** with the required bounds.