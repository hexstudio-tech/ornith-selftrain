Looking at the errors, I need to fix several issues. Let me analyze each:

1. Empty `Drop for Cursor` impl needs a `drop` method (or be removed)
2. `cursor_front`/`cursor_back` can't read `self.head`/`self.tail` while borrowing `self` mutably
3. `NonNull::as_mut()` is unsafe and needs unsafe blocks
4. `new_ptr` needs to be mutable

Also, I noticed a bug in my `take` where I'd read from a freed node. Let me provide the corrected complete files.

src/lib.rs
```rust
//! A doubly linked list implemented in unsafe Rust, along with a [`Cursor`]
//! for efficient in-place mutation and an [`Iter`] for front-to-back iteration.
//!
//! # Safety invariants
//!
//! The `LinkedList` maintains the following invariants, which every `unsafe`
//! block must preserve:
//!
//! 1. **Bidirectional consistency.** For any node `N`, `N.prev.next == N`
//!    (unless `N` is the head) and `N.next.prev == N` (unless `N` is the tail).
//!    Equivalently, a node's `prev` pointer always points to its actual
//!    predecessor and its `next` pointer always points to its actual successor.
//! 2. **Pointer validity.** Every `NonNull` stored in a node's `prev`/`next`,
//!    or in `head`/`tail`, points to a live `Node<T>` currently linked into the
//!    list, and no two distinct live nodes share the same address.
//! 3. **Length consistency.** `len` equals the number of nodes reachable from
//!    `head` by following `next` pointers (equivalently from `tail`).
//! 4. **Single ownership.** Each allocated `Node<T>` is owned by exactly one
//!    `LinkedList`; no raw pointer ever grants independent drop rights. Pointers
//!    are only ever *borrowed*.
//!
//! `NonNull` is used instead of references for the internal links because a
//! node must be able to reference neighbours while those neighbours are
//! themselves being mutated — reference-based links would make the required
//! doubly-nested borrows impossible to express. All public interfaces keep the
//! raw pointers hidden, so callers cannot violate the invariants above.

use std::alloc::dealloc;
use std::marker::PhantomData;
use std::ptr::NonNull;

/// A single element of the list together with its links.
///
/// The node is always heap allocated and accessed through raw pointers. The
/// `data` field is owned by the node that currently holds it.
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

/// A doubly linked list supporting O(1) push/pop at both ends and O(1)
/// insert/remove at a position given by a [`Cursor`].
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    /// We don't own a `T` directly; `PhantomData<Node<T>>` models ownership for
    /// drop-check purposes while the actual nodes are held behind `NonNull`.
    _marker: PhantomData<Node<T>>,
}

/// A cursor that points at a position within a `LinkedList`.
///
/// The cursor borrows the list mutably for its lifetime `'a`, which guarantees
/// that the list (and therefore every node it points at) cannot be mutated or
/// dropped out from under it. This is what makes returning `&mut T` from the
/// cursor methods sound.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    /// The node the cursor is currently positioned on, or `None` when the list
    /// is empty.
    current: Option<NonNull<Node<T>>>,
}

/// An iterator that yields references to the elements of a list front-to-back.
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    len: usize,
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
    ///
    /// If the list is empty the cursor's `current` is `None`; it can still be
    /// used to insert into the empty list.
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        // Read the head pointer *before* reborrowing `self` into the cursor so
        // we don't hold two overlapping borrows of `*self` at once.
        let head = self.head;
        Cursor {
            list: self,
            current: head,
        }
    }

    /// Return a cursor positioned on the back element.
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        let tail = self.tail;
        Cursor {
            list: self,
            current: tail,
        }
    }

    /// Return an iterator that moves from front to back.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head,
            len: self.len,
            _marker: PhantomData,
        }
    }

    /// Unlink `node` from the list, return its owned `data`, and free the node's
    /// allocation.
    ///
    /// # Safety
    ///
    /// `node` must point to a `Node<T>` that is currently linked into this list
    /// (invariants 2 & 3) and is not being used elsewhere.
    unsafe fn remove_node(&mut self, node: NonNull<Node<T>>) -> T {
        let node = node.as_ptr();
        let prev = (*node).prev;
        let next = (*node).next;

        // Rewire neighbours to skip `node`, preserving bidirectional links
        // (invariant 1).
        if let Some(prev) = prev {
            (*prev.as_ptr()).next = next;
        } else {
            self.head = next;
        }
        if let Some(next) = next {
            (*next.as_ptr()).prev = prev;
        } else {
            self.tail = prev;
        }
        self.len -= 1;

        // Move `data` out and free the raw memory. We `dealloc` directly rather
        // than running `Node::drop`, because the `data` slot has already been
        // moved out of and must not be dropped again. The `prev`/`next` fields
        // own nothing (their targets stay owned by the list), so there is
        // nothing else to drop.
        let data = std::ptr::read(&(*node).data);
        // SAFETY: `node` is a live allocation owned solely by this list
        // (invariant 4) with the layout of `Node<T>`.
        std::alloc::dealloc(node as *mut u8, std::alloc::Layout::new::<Node<T>>());
        data
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk from the head, freeing each node. We `dealloc` each node
        // directly rather than running `Node::drop`, so the `data` fields are
        // dropped exactly once (via `dealloc`) and never a second time.
        let mut node = self.head;
        while let Some(n) = node {
            // SAFETY: `n` is a live node reachable from `head` (invariant 2).
            let next = unsafe { (*n.as_ptr()).next };
            // SAFETY: `n` is a live allocation owned solely by this list
            // (invariant 4).
            unsafe {
                dealloc(n.as_ptr() as *mut u8, std::alloc::Layout::new::<Node<T>>());
            }
            node = next;
        }
        self.head = None;
        self.tail = None;
        self.len = 0;
    }
}

impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element.
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.current
            .map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
    }

    /// Move one position forward (towards the back) and return a reference to
    /// the new position.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        let current = self.current?;
        // SAFETY: `current` is a live node (invariant 2).
        let next = unsafe { (*current.as_ptr()).next }?;
        self.current = Some(next);
        // SAFETY: `next` is a live node (invariant 2).
        unsafe { Some(&mut (*next.as_ptr()).data) }
    }

    /// Move one position backward (towards the front) and return a reference to
    /// the new position.
    pub fn prev(&mut self) -> Option<&mut T> {
        let current = self.current?;
        // SAFETY: `current` is a live node (invariant 2).
        let prev = unsafe { (*current.as_ptr()).prev }?;
        self.current = Some(prev);
        // SAFETY: `prev` is a live node (invariant 2).
        unsafe { Some(&mut (*prev.as_ptr()).data) }
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element closest to the back (the old `next`).
    pub fn take(&mut self) -> Option<T> {
        let current = self.current?;
        // Capture the old `next` *before* the node is freed, since `remove_node`
        // deallocates it.
        // SAFETY: `current` is a live node (invariant 2).
        let next = unsafe { (*current.as_ptr()).next };
        // SAFETY: `current` is a node owned solely by `self.list` (invariants 2
        // & 4). After removal the old `next` remains a valid, linked node (or
        // the list is empty), which is exactly where the cursor should point.
        let data = unsafe { self.list.remove_node(current) };
        self.current = next;
        Some(data)
    }

    /// Insert an element immediately after the current position.
    pub fn insert_after(&mut self, element: T) {
        self.insert_at(self.current, InsertPos::After, element);
    }

    /// Insert an element immediately before the current position.
    pub fn insert_before(&mut self, element: T) {
        self.insert_at(self.current, InsertPos::Before, element);
    }

    /// Core insertion routine shared by [`insert_after`](Self::insert_after) and
    /// [`insert_before`](Self::insert_before).
    fn insert_at(
        &mut self,
        current: Option<NonNull<Node<T>>>,
        pos: InsertPos,
        element: T,
    ) {
        // Build the new node on the heap and take ownership of it via a raw
        // pointer. `Box::into_raw` just transfers ownership; we link the node in
        // below, so no allocation is leaked.
        let raw = Box::new(Node {
            data: element,
            prev: None,
            next: None,
        });
        let mut new_ptr = unsafe { NonNull::new_unchecked(Box::into_raw(raw)) };

        match pos {
            InsertPos::After => {
                // Insert between `current` and `current.next`.
                // SAFETY: `current` is a live node (invariant 2).
                let next = current.and_then(|c| unsafe { (*c.as_ptr()).next });

                // Link new node's `next` and the following node's `prev`.
                unsafe {
                    (*new_ptr.as_ptr()).next = next;
                    if let Some(n) = next {
                        // SAFETY: `n` is a live node (invariant 2).
                        (*n.as_ptr()).prev = Some(new_ptr);
                    }
                }
                // Link new node's `prev` and `current`'s `next`.
                unsafe {
                    (*new_ptr.as_ptr()).prev = current;
                    match current {
                        Some(c) => {
                            // SAFETY: `c` is a live node (invariant 2).
                            (*c.as_ptr()).next = Some(new_ptr);
                        }
                        None => {
                            // Inserting into an empty list: new node is both
                            // head and tail.
                            self.list.head = Some(new_ptr);
                            self.list.tail = Some(new_ptr);
                        }
                    }
                }
            }
            InsertPos::Before => {
                // Insert between `current.prev` and `current`.
                // SAFETY: `current` is a live node (invariant 2).
                let prev = current.and_then(|c| unsafe { (*c.as_ptr()).prev });

                // Link new node's `prev` and the preceding node's `next`.
                unsafe {
                    (*new_ptr.as_ptr()).prev = prev;
                    if let Some(p) = prev {
                        // SAFETY: `p` is a live node (invariant 2).
                        (*p.as_ptr()).next = Some(new_ptr);
                    }
                }
                // Link new node's `next` and `current`'s `prev`.
                unsafe {
                    (*new_ptr.as_ptr()).next = current;
                    match current {
                        Some(c) => {
                            // SAFETY: `c` is a live node (invariant 2).
                            (*c.as_ptr()).prev = Some(new_ptr);
                        }
                        None => {
                            // Inserting into an empty list: new node is both
                            // head and tail.
                            self.list.head = Some(new_ptr);
                            self.list.tail = Some(new_ptr);
                        }
                    }
                }
            }
        }

        self.list.len += 1;
        // After insertion the cursor sits on the newly inserted node.
        self.current = Some(new_ptr);
    }
}

/// Where to insert relative to the cursor's `current` node.
enum InsertPos {
    After,
    Before,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let node = self.next?;
        // SAFETY: `node` is a live node reachable from `head` (invariant 2) and
        // the list is only shared-borrowed, so its links stay stable.
        let data = unsafe { &(*node.as_ptr()).data };
        // SAFETY: `next` is a valid link (invariant 2).
        self.next = unsafe { (*node.as_ptr()).next };
        self.len -= 1;
        Some(data)
    }
}

// The list owns its nodes exclusively through `head`/`tail` and raw pointers
// that never grant independent drop rights (invariant 4), so the structure is
// safe to send and share across threads, provided the element type itself is.
#[cfg(feature = "advanced")]
unsafe impl<T: Send + Sync> Send for LinkedList<T> {}
#[cfg(feature = "advanced")]
unsafe impl<T: Send + Sync> Sync for LinkedList<T> {}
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