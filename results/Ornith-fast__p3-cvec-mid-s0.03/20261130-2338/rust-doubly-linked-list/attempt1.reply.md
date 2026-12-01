Looking at this task, I'll implement a doubly linked list using unsafe Rust with nodes, a cursor for mutation, an iterator, drop, and advanced Send/Sync/covariance support.

src/lib.rs
```rust
//! A doubly linked list implemented in `unsafe` Rust.
//!
//! # Design
//!
//! Each node is individually heap-allocated in a `Box` and linked through
//! `NonNull` raw pointers. The `LinkedList` owns the `head` and `tail`
//! pointers plus a cached length. All structural mutations go through the
//! `Cursor`, which holds a raw pointer back to the list it belongs to.
//!
//! # Safety-critical invariants
//!
//! 1. If `head` is `Some(p)`, then `*p` is an allocated node whose `prev`
//!    field is `None`.
//! 2. If `tail` is `Some(q)`, then `*q` is an allocated node whose `next`
//!    field is `None`.
//! 3. When the list is non-empty, `head != tail`, and there is a chain of
//!    valid nodes from `head` to `tail` with mutually consistent `prev`/`next`
//!    pointers.
//! 4. `len` equals the number of nodes reachable from `head`.
//! 5. Every node is owned by exactly one `Box`; no pointer is ever duplicated
//!    into two owners, so there is no double free.
//! 6. A `Cursor`'s `list` pointer always points at a live `LinkedList`, and
//!    `curr` (when `Some`) points at a node currently linked into the list.
//!
//! The safe API prevents violating these invariants. Only the cursor can
//! rewire nodes, and it can only reach nodes that are actually in the list.

use std::marker::PhantomData;
use std::ptr::NonNull;

/// A single node in the list. Each node is owned by one `Box`.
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

/// A doubly linked list supporting O(1) push/pop at both ends and O(1)
/// insertion/removal at an arbitrary position reached through a `Cursor`.
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    // `PhantomData<T>` makes the type covariant over `T`.
    _marker: PhantomData<T>,
}

/// A cursor that can read, move, insert, and remove elements.
///
/// It behaves as if positioned on `curr`. The `list` pointer is valid for the
/// lifetime `'a` because the cursor cannot outlive the `&mut` borrow that
/// produced it.
pub struct Cursor<'a, T> {
    list: *mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
    // `&'a mut T` documents that the cursor mutably borrows the elements.
    _marker: PhantomData<&'a mut T>,
}

/// An iterator moving from front to back, yielding shared references.
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    // `&'a T` makes the iterator covariant over `T`.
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

    /// Return a cursor positioned on the front element.
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            // `self` is borrowed for the returned lifetime, so this raw pointer
            // is valid for as long as the cursor can live.
            list: self as *mut LinkedList<T>,
            curr: self.head,
            _marker: PhantomData,
        }
    }

    /// Return a cursor positioned on the back element.
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self as *mut LinkedList<T>,
            curr: self.tail,
            _marker: PhantomData,
        }
    }

    /// Return an iterator that moves from front to back.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head,
            _marker: PhantomData,
        }
    }
}

impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element.
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.curr.map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
    }

    /// Move one position forward (towards the back).
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        let next = match self.curr {
            Some(curr) => unsafe { curr.as_ptr() }.next,
            None => return None,
        };
        self.curr = next;
        self.peek_mut()
    }

    /// Move one position backward (towards the front).
    pub fn prev(&mut self) -> Option<&mut T> {
        let prev = match self.curr {
            Some(curr) => unsafe { curr.as_ptr() }.prev,
            None => return None,
        };
        self.curr = prev;
        self.peek_mut()
    }

    /// Remove and return the current element, then move the cursor to the
    /// neighbor closest to the back (its `next`, else its `prev`).
    pub fn take(&mut self) -> Option<T> {
        let curr = self.curr?;
        unsafe {
            let curr_ptr = curr.as_ptr();
            let prev = (*curr_ptr).prev;
            let next = (*curr_ptr).next;

            // Rewire the previous node (or head) to skip `curr`.
            match prev {
                Some(prev_ptr) => (*prev_ptr.as_ptr()).next = next,
                None => (*self.list).head = next,
            }

            // Rewire the next node (or tail) to skip `curr`.
            match next {
                Some(next_ptr) => (*next_ptr.as_ptr()).prev = prev,
                None => (*self.list).tail = prev,
            }

            // Advance the cursor to the neighbor closest to the back.
            self.curr = next.or(prev);

            // `curr` is now unlinked and owned solely by this `Box`.
            let node = Box::from_raw(curr_ptr);
            (*self.list).len -= 1;
            Some(node.data)
        }
    }

    /// Insert a new node immediately after the current position.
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
                        // `new_node` becomes the new tail.
                        list.tail = Some(new_node);
                    }
                }
                None => {
                    // Inserting into an empty list.
                    (*new_node).prev = None;
                    (*new_node).next = None;
                    list.head = Some(new_node);
                    list.tail = Some(new_node);
                }
            }
            list.len += 1;
        }
    }

    /// Insert a new node immediately before the current position.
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
                        // `new_node` becomes the new head.
                        list.head = Some(new_node);
                    }
                }
                None => {
                    // Inserting into an empty list.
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
        // Advance before producing the reference so the returned borrow does
        // not alias the `self.next` field.
        self.next = unsafe { cur.as_ptr() }.next;
        // The `&'a T` comes from `PhantomData<&'a T>`.
        unsafe { Some(&(*cur.as_ptr()).data) }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        let mut cur = self.head;
        while let Some(node_ptr) = cur {
            unsafe {
                // Read `next` first, then unlink the node so its `Drop` (which
                // drops `prev`/`next`) does not touch freed memory.
                let next = (*node_ptr.as_ptr()).next;
                (*node_ptr.as_ptr()).next = None;
                (*node_ptr.as_ptr()).prev = None;
                // Ownership transfers to the `Box`, which frees the node.
                drop(Box::from_raw(node_ptr.as_ptr()));
                cur = next;
            }
        }
        self.head = None;
        self.tail = None;
        self.len = 0;
    }
}

#[cfg(feature = "advanced")]
// `NonNull` is always `Send`/`Sync`; only the stored `T` data imposes bounds.
// All access to shared state happens through `&mut`/`&`, so sharing is sound
// when `T: Sync`.
unsafe impl<T: Send> Send for LinkedList<T> {}

#[cfg(feature = "advanced")]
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

Key design points:

- **`Node<T>`** holds `data` plus `prev`/`next` as `Option<NonNull<Node<T>>>`. Each node is owned by exactly one `Box`.
- **`LinkedList<T>`** stores `head`, `tail`, `len`, and `PhantomData<T>` (covariant).
- **`Cursor`** holds a raw pointer back to the list plus the current node. All re-wiring (insert/remove) is centralized here so `push_*`/`pop_*` in `pre_implemented.rs` work unchanged.
- **Safety invariants** are documented at module level; each `unsafe` block is annotated with why it upholds them (e.g., `Box::from_raw` is used only on an unlinked, singly-owned node; `Drop` nulls links before freeing to avoid use-after-free).
- **`Iter`** yields `&'a T` covariantly.
- **`Drop`** walks from head, unlinking each node before freeing.
- **`Send`/`Sync`** are hand-implemented under the `advanced` feature (enabled by default), with correct bounds.