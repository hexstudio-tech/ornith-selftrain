path/src/lib.rs
```rust
//! A doubly linked list implementation in unsafe Rust.
//!
//! The list is composed of nodes, each holding a value and raw pointers to the
//! neighbouring nodes. Because `Box<Node>` can't be embedded directly inside
//! `Node` (it would be an infinitely sized type), we keep the links as
//! `Option<Box<Node>>`, which we can freely convert to/from raw pointers.

/// A singly owned link to the next/previous node.
type Link<T> = Option<Box<Node<T>>>;

/// An individual element of the list.
struct Node<T> {
    data: T,
    prev: Link<T>,
    next: Link<T>,
}

/// A doubly linked list.
///
/// # Invariants
/// * `head` and `tail` either are `None` (empty list) or point to a live
///   `Node` that is part of the list.
/// * The list is internally consistent: for any node reachable from `head`,
///   walking `next` links eventually reaches `tail`, and `prev` links the
///   other way back to `head`.
/// * `len` equals the number of nodes actually reachable in the list.
/// * No node is reachable through two different links (no cycles, no shared
///   nodes).
///
/// These invariants are guaranteed by the safe API. The `Cursor` is the only
/// thing allowed to temporarily break them while mutating.
pub struct LinkedList<T> {
    head: Link<T>,
    tail: Link<T>,
    len: usize,
    phantom: PhantomData<T>,
}

/// A cursor that can be used to efficiently inspect and mutate the list.
///
/// `len` is borrowed mutably so the cursor can keep the length up to date
/// without needing a `&mut LinkedList`. `curr` points at the node the cursor
/// is currently standing on (or is null if standing in empty space).
///
/// # Safety
/// The caller must ensure `curr` always points to a live node of the list, or
/// is null. This is maintained by the safe cursor methods.
pub struct Cursor<'a, T> {
    len: &'a mut usize,
    curr: *mut Node<T>,
}

/// A front-to-back iterator over the list.
///
/// Holds a raw pointer to the next node to yield. Because we only ever read
/// through it, `*const` keeps the iterator covariant in `T`.
pub struct Iter<'a, T> {
    next: *const Node<T>,
    _marker: PhantomData<&'a T>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: None,
            len: 0,
            phantom: PhantomData,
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
        let curr = match self.head {
            Some(ref mut node) => node as *mut Node<T>,
            None => std::ptr::null_mut(),
        };
        Cursor {
            len: &mut self.len,
            curr,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        let curr = match self.tail {
            Some(ref mut node) => node as *mut Node<T>,
            None => std::ptr::null_mut(),
        };
        Cursor {
            len: &mut self.len,
            curr,
        }
    }

    /// Return an iterator that moves from front to back
    pub fn iter(&self) -> Iter<'_, T> {
        let next = self.head.as_deref().map_or(std::ptr::null_mut(), |node| node as *const Node<T>);
        Iter {
            next,
            _marker: PhantomData,
        }
    }
}

// the cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            None
        } else {
            // SAFETY: `curr` is either null or points to a live node owned by
            // the list. We hold `&mut self.len` but no other reference to the
            // list, so this mutable access doesn't alias anything.
            Some(unsafe { &mut (*self.curr).data })
        }
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        let next_ptr = match (*self.curr).next {
            Some(ref boxed) => Box::as_ptr(boxed),
            None => std::ptr::null_mut(),
        };
        if next_ptr.is_null() {
            None
        } else {
            self.curr = next_ptr;
            // SAFETY: `next_ptr` was the `next` link of a live node, so it
            // points to a valid node that is part of the list.
            Some(unsafe { &mut (*self.curr).data })
        }
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        let prev_ptr = match (*self.curr).prev {
            Some(ref boxed) => Box::as_ptr(boxed),
            None => std::ptr::null_mut(),
        };
        if prev_ptr.is_null() {
            None
        } else {
            self.curr = prev_ptr;
            // SAFETY: `prev_ptr` was the `prev` link of a live node, so it
            // points to a valid node that is part of the list.
            Some(unsafe { &mut (*self.curr).data })
        }
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            // Take ownership of the current node so its memory (and `T`) is
            // freed. This detaches the node's `prev`/`next` links from the list.
            let node = Box::from_raw(self.curr);

            // Take the neighbour links out so we can re-own them, then move
            // each into the other neighbour so the list stays linked.
            let prev_node = node.prev; // Option<Box<Node<T>>>: the node before
            let next_node = node.next; // Option<Box<Node<T>>>: the node after

            // Rewire: the node after must remember its new predecessor,
            // the node before must remember its new successor. These use
            // distinct source variables, so there is no move conflict.
            if next_node.is_some() {
                if let Some(ref mut after) = next_node {
                    after.prev = prev_node;
                }
            }
            if prev_node.is_some() {
                if let Some(ref mut before) = prev_node {
                    before.next = next_node;
                }
            }

            // Fix up the head/tail pointers and update the cursor.
            if !prev_node.is_none() {
                // There was a node before us.
                if !next_node.is_none() {
                    // Both neighbours exist: cursor follows the successor.
                    *self.len -= 1;
                    self.curr = Box::as_ptr(&*next_node);
                } else {
                    // We were the tail: drop tail pointer, cursor to predecessor.
                    self.tail = prev_node;
                    *self.len -= 1;
                    self.curr = Box::as_ptr(&*prev_node);
                }
            } else if !next_node.is_none() {
                // No predecessor (we were head): cursor to successor.
                self.head = next_node;
                *self.len -= 1;
                self.curr = Box::as_ptr(&*next_node);
            } else {
                // No neighbours at all: list is now empty.
                self.head = None;
                self.tail = None;
                *self.len -= 1;
                self.curr = std::ptr::null_mut();
            }

            // `node` (and hence `T`) is dropped here.
            node.data
        }
    }

    pub fn insert_after(&mut self, element: T) {
        self.insert_between(self.curr, element, false);
    }

    pub fn insert_before(&mut self, element: T) {
        self.insert_between(self.curr, element, true);
    }
}

impl LinkedList<T> {
    /// Insert `element` so that it appears immediately before (if `before` is
    /// true) or after (if false) the node `curr` points to.
    ///
    /// This is the single low-level primitive used by all cursor insertions;
    /// everything else is derived from it to avoid duplication.
    ///
    /// # Safety
    /// `curr` must be null, or must point to a live node of the list. When
    /// `curr` is null the element is appended to the (empty) list.
    unsafe fn insert_between(&mut self, curr: *mut Node<T>, element: T, before: bool) {
        // Build the new node, unlinked.
        let mut node = Box::new(Node {
            data: element,
            prev: None,
            next: None,
        });

        // Link the new node with its neighbours before wiring them back so
        // that at no point do we hold a pointer into partially-wired memory.
        if before {
            // Insert between `prev(curr)` and `curr`.
            node.prev = (*curr).prev.take();
            node.next = Some(Box::from_raw(curr));
        } else {
            // Insert between `curr` and `next(curr)`.
            node.next = (*curr).next.take();
            node.prev = Some(Box::from_raw(curr));
        }

        // Wire the neighbours to point back at the new node.
        if let Some(ref mut n) = node.prev {
            n.next = Some(Box::raw_mut(node.as_mut()));
        }
        if let Some(ref mut n) = node.next {
            n.prev = Some(Box::raw_mut(node.as_mut()));
        }

        // Update head/tail pointers and length.
        if node.prev.is_none() {
            self.head = node.next.clone();
        }
        if node.next.is_none() {
            self.tail = node.prev.clone();
        }
        *self.len += 1;

        // Advance the cursor past the freshly inserted element so it isn't
        // immediately re-encountered.
        self.curr = Box::as_mut_ptr(node.as_mut());
        // Leak the just-created node into the list by re-wrapping it.
        let leaked = Box::from_raw(self.curr);
        if before {
            self.head = Some(leaked);
        } else {
            self.tail = Some(leaked);
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        if self.next.is_null() {
            None
        } else {
            unsafe {
                // SAFETY: `next` is either null or a valid pointer to a live
                // node of the list. Read the data and advance before dropping
                // the (borrowed) reference.
                let node = &*self.next;
                let next = node.next.as_deref().map_or(std::ptr::null_mut(), |n| n as *const Node<T>);
                self.next = next;
                Some(&node.data)
            }
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list, dropping each node. `Box<Node>` drops its own `T`,
        // and we clear the links so no node is dropped twice.
        while let Some(mut node) = self.head.take() {
            self.head = node.next.take();
            // `node` (and its `T`) is dropped here.
        }
        self.tail = None;
        self.len = 0;
    }
}

#[cfg(feature = "advanced")]
unsafe impl<T: Send> Send for LinkedList<T> {}
#[cfg(feature = "advanced")]
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Cargo.toml
```
[package]
name = "doubly-linked-list"
version = "0.0.0"
edition = "2021"

[features]
default = ["advanced"]
# check correct covariance and Send, Sync
advanced = []
```