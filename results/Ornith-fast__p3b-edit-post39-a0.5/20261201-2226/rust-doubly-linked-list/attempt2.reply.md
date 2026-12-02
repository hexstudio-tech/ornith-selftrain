Looking at the errors, I need to fix:
1. `NonNull::from(*mut T)` doesn't exist — use `NonNull::new_unchecked` (safe since `Box::into_raw` is never null).
2. The `Drop` loop — `current` is a single `NonNull`, but I need to walk an `Option<NonNull>` chain.
3. `E0503` — capture `self.head`/`self.tail` *before* the `&mut self` borrow in the cursor struct literal.
4. The `Iter::next` out-of-scope `ptr` reference.

src/lib.rs
```rust
//! A doubly linked list implemented using raw pointers.
//!
//! Safety invariants upheld by this module:
//!
//! * Each node is heap-allocated via [`Box`] and identified by a
//!   [`NonNull<Node<T>>`] pointer. At any moment a node is owned by exactly
//!   one of: a live `Box`, or is temporarily detached from the list while a
//!   cursor is manipulating it. It is never aliased by two live `Box`es.
//! * The `head`/`tail`/`len` fields of [`LinkedList`] always reflect the
//!   actual chain of nodes. Between operations the chain is a valid, acyclic,
//!   doubly-linked sequence: for every node `n`, `n.prev.next == n` and
//!   `n.next.prev == n` (with the appropriate head/tail handling at the ends).
//! * A raw pointer is only ever dereferenced when it is known to point at a
//!   currently live, fully-initialized `Node<T>`.
//!
//! All `unsafe` blocks re-establish one of these facts locally.

use std::marker::PhantomData;
use std::ptr::NonNull;

/// A single element of the list together with its links.
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

impl<T> Node<T> {
    /// Allocate a node on the heap, returning a raw pointer to it.
    ///
    /// The node is fully initialized, so the returned pointer is safe to
    /// dereference (as long as ownership is respected).
    fn new(data: T) -> *mut Self {
        Box::into_raw(Box::new(Node {
            data,
            prev: None,
            next: None,
        }))
    }
}

/// A doubly linked list supporting O(1) insertion/removal given a cursor.
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
}

/// A cursor that points at a position within a [`LinkedList`].
///
/// The cursor borrows the list mutably so that no other reference into the
/// list can exist while it is alive; this is what makes dereferencing the
/// stored raw pointer sound.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
}

/// An iterator over the elements of a [`LinkedList`], from front to back.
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
        // Capture the current head *before* building the cursor, since the
        // cursor borrows `self` mutably and `self.head` is a `Copy` value.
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

// the cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        // SAFETY: `curr` points at a live, initialized node owned by the list.
        // We hold `&mut LinkedList`, so no other reference can exist.
        self.curr.as_ref().map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        // Read the next pointer (a `Copy`) before reassigning `curr`.
        self.curr = self.curr.as_ref().and_then(|ptr| unsafe { (*ptr.as_ptr()).next });
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        self.curr = self.curr.as_ref().and_then(|ptr| unsafe { (*ptr.as_ptr()).prev });
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        // Take the current pointer out so it can't dangle while we rebuild the
        // links, and so we can take ownership of the node's memory.
        let curr = self.curr.take();
        curr.map(|curr| unsafe {
            // SAFETY: `curr` points at a live node owned by the list, and we
            // hold `&mut LinkedList`, so we own it exclusively. We take
            // ownership of the node's `Box`.
            let node = Box::from_raw(curr.as_ptr());

            // Copy out the (Copy) link pointers before moving `data` out.
            let old_prev = node.prev;
            let old_next = node.next;

            // Re-link the surrounding nodes, bypassing the removed node.
            match old_prev {
                Some(prev) => (*prev.as_ptr()).next = old_next,
                // Removed node was the head.
                None => self.list.head = old_next,
            }
            match old_next {
                Some(next) => (*next.as_ptr()).prev = old_prev,
                // Removed node was the tail.
                None => self.list.tail = old_prev,
            }

            // The cursor follows the element closest to the back.
            self.curr = old_next.or(old_prev);
            self.list.len -= 1;

            // Move `data` out of the node. The remaining fields are moved out
            // too, so dropping the `Box` frees the node without double-dropping
            // any contents.
            let Node { data, .. } = *node;
            data
        })
    }

    pub fn insert_after(&mut self, element: T) {
        let new_node = Node::new(element);
        unsafe {
            // SAFETY: `Node::new` allocates a fresh, non-null heap node, so the
            // pointer is guaranteed non-null.
            let new_nonnull = NonNull::new_unchecked(new_node);

            // The node currently after us (or the head if we're at the end).
            let old_next = match self.curr {
                Some(curr) => (*curr.as_ptr()).next,
                None => self.list.head,
            };

            // Wire the new node's links.
            (*new_nonnull.as_ptr()).prev = self.curr;
            (*new_nonnull.as_ptr()).next = old_next;

            // Connect whatever came after us to the new node.
            match old_next {
                Some(next) => (*next.as_ptr()).prev = Some(new_nonnull),
                // New node becomes the tail.
                None => self.list.tail = Some(new_nonnull),
            }

            // Connect us to the new node.
            match self.curr {
                Some(curr) => (*curr.as_ptr()).next = Some(new_nonnull),
                // New node becomes the head.
                None => self.list.head = Some(new_nonnull),
            }

            self.curr = Some(new_nonnull);
            self.list.len += 1;
        }
    }

    pub fn insert_before(&mut self, element: T) {
        let new_node = Node::new(element);
        unsafe {
            // SAFETY: `Node::new` allocates a fresh, non-null heap node, so the
            // pointer is guaranteed non-null.
            let new_nonnull = NonNull::new_unchecked(new_node);

            // The node currently before us (or the tail if we're at the start).
            let old_prev = match self.curr {
                Some(curr) => (*curr.as_ptr()).prev,
                None => self.list.tail,
            };

            // Wire the new node's links: before = old_prev, after = us.
            (*new_nonnull.as_ptr()).prev = old_prev;
            (*new_nonnull.as_ptr()).next = self.curr;

            // Connect whatever came before us to the new node.
            match old_prev {
                Some(prev) => (*prev.as_ptr()).next = Some(new_nonnull),
                // New node becomes the head.
                None => self.list.head = Some(new_nonnull),
            }

            // Connect us to the new node.
            match self.curr {
                Some(curr) => (*curr.as_ptr()).prev = Some(new_nonnull),
                // New node becomes the tail.
                None => self.list.tail = Some(new_nonnull),
            }

            self.curr = Some(new_nonnull);
            self.list.len += 1;
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        // Capture the current node (a `Copy` pointer) before producing a
        // reference from it or advancing.
        let current = self.next;
        let result = current.map(|ptr| unsafe { &(*ptr.as_ptr()).data });
        // Advance the iterator only after the reference to the current element
        // has been produced.
        self.next = current.and_then(|ptr| unsafe { (*ptr.as_ptr()).next });
        result
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Drop every element by walking the chain and consuming each node's
        // `Box`. We take the head out first so we don't hold a `&mut` to the
        // list while freeing individual nodes.
        let mut current = self.head.take();
        while let Some(node) = current {
            // SAFETY: `node` is a live node we own exclusively while dropping
            // the list. We read its (Copy) next link before freeing it.
            unsafe {
                let next = (*node.as_ptr()).next;
                drop(Box::from_raw(node.as_ptr()));
                current = next;
            }
        }
    }
}

#[cfg(feature = "advanced")]
// Safety: `LinkedList<T>`'s safety depends only on the nodes it contains. If
// `T: Send + Sync`, then the list as a whole can be safely transferred
// (`Send`) and shared (`Sync`) between threads, because interior mutations are
// always performed through exclusive `&mut` access via the cursor, and no raw
// pointer escapes the safe API.
unsafe impl<T: Send + Sync> Send for LinkedList<T> {}

#[cfg(feature = "advanced")]
// Safety: see the comment on the `Send` impl above.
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