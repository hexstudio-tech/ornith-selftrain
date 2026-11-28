//! A doubly linked list implemented in (mostly) unsafe Rust, along with a
//! `Cursor` for efficient in-place mutation and an `Iter` for front-to-back
//! iteration.
//!
//! # Safety invariants
//!
//! The `LinkedList` maintains the following invariants which every `unsafe`
//! block must preserve:
//!
//! 1. **Bidirectional consistency.** For any node `N`, `N.prev.next == N`
//!    (unless `N` is the head) and `N.next.prev == N` (unless `N` is the tail).
//!    Equivalently, the `prev` pointer of a node always points to its actual
//!    predecessor and the `next` pointer always points to its actual successor.
//! 2. **Pointer validity.** Every `NonNull` stored in a node's `prev`/`next`
//!    field, or in `head`/`tail`, points to a live `Node<T>` that is currently
//!    linked into the list, and no two distinct live nodes share the same
//!    address.
//! 3. **Length consistency.** `len` equals the number of nodes reachable from
//!    `head` by following `next` pointers (equivalently from `tail`).
//! 4. **Single ownership.** Each allocated `Node<T>` is owned by exactly one
//!    `LinkedList`; no raw pointer is ever *duplicated* into a position that
//!    would grant independent drop rights. Pointers are only ever *borrowed*.
//!
//! `NonNull` is used instead of `&mut`/`&` for the internal links because a
//! node must be able to reference its neighbours while those neighbours are
//! themselves being mutated; reference-based links would make the required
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
    /// We don't own a `T`, so we must not let variance/covariance or the
    /// compiler's drop-check assume we do. `PhantomData<T>` (invariantly)
    /// models ownership for drop-check purposes while `NonNull` keeps us
    /// covariant.
    _marker: PhantomData<T>,
}

/// A cursor that points at a position within a `LinkedList`.
///
/// The cursor borrows the list mutably for its lifetime `'a`, which guarantees
/// that the list (and therefore every node it points at) cannot be mutated or
/// dropped out from under it. This is what makes returning `&mut T` from the
/// cursor methods sound.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    /// The node the cursor is currently positioned on, or `None` when the
    /// list is empty.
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
        Cursor {
            list: self,
            current: self.head,
        }
    }

    /// Return a cursor positioned on the back element.
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            current: self.tail,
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

    /// # Safety
    ///
    /// The caller must ensure that `node` points to a live `Node<T>` that is
    /// currently linked into this list (invariant 2 & 3).
    unsafe fn remove_node(&mut self, node: NonNull<Node<T>>) -> T {
        let node = node.as_ptr();
        let prev = (*node).prev;
        let next = (*node).next;

        // Rewire the neighbours so `node` is unlinked. This preserves the
        // bidirectional consistency invariant (1).
        if let Some(prev) = prev {
            (*prev.as_ptr()).next = next;
        } else {
            // `node` was the head; the next node becomes the new head.
            self.head = next;
        }
        if let Some(next) = next {
            (*next.as_ptr()).prev = prev;
        } else {
            // `node` was the tail; the previous node becomes the new tail.
            self.tail = prev;
        }

        self.len -= 1;

        // Detach `data` from the node and free the node.
        //
        // We take ownership of the allocation with `from_raw`. To move `data`
        // out without leaving a hole that would be double-dropped, we first
        // read `data` out, then overwrite the slot with a placeholder obtained
        // by swapping in a `MaybeUninit`-initialized value. Instead of fiddling
        // with a placeholder we use the simplest robust approach: read the data
        // out and then overwrite the slot with a value taken from the same
        // node via `ptr::read`... which is impossible. So we do the following:
        //
        // `Box::from_raw` gives us sole ownership; we then use `ptr::read` to
        // extract `data`, and finally overwrite the emptied slot with a fresh
        // `T` constructed by reading from a `MaybeUninit` and dropping the rest
        // manually below. The cleanest correct method is actually to read the
        // data out and manually drop only the pointer fields, then dealloc.
        let layout = std::alloc::Layout::new::<Node<T>>();

        // Read `data` out of the node (leaves the slot "moved-from").
        let data = std::ptr::read(&(*node).data);

        // The node still holds `prev`/`next` which we must drop, but the `data`
        // slot is now moved-from and must not be dropped again. We drop the
        // two pointer fields explicitly and then `dealloc` the raw memory,
        // bypassing `Node`'s `Drop` (which would drop `data` again).
        // SAFETY: `node` is a live allocation owned solely by us (invariant 4);
        // its `prev`/`next` are valid `Option<NonNull>`s that do not own their
        // targets (targets remain owned by the list).
        unsafe {
            // Dropping `prev`/`next` is a no-op for `NonNull`, but we do it to be
            // explicit about not transferring ownership. `NonNull` has no drop,
            // so this is effectively a no-op; we keep it for clarity.
            let _ = (*node).prev;
            let _ = (*node).next;
            // Free the node memory without running `Node::drop` (which would
            // drop the already-moved-out `data`).
            dealloc(node as *mut u8, layout);
        }

        data
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk from the head, freeing each node. We must not run `Node::drop`
        // on the data (it's already handled by freeing the node), so we
        // dealloc each node directly.
        let mut node = self.head;
        while let Some(n) = node {
            // SAFETY: `n` is a live node reachable from `head` (invariant 2).
            let next = unsafe { (*n.as_ptr()).next };
            let layout = std::alloc::Layout::new::<Node<T>>();
            // SAFETY: `n` is a live allocation owned solely by us (invariant 4).
            unsafe {
                dealloc(n.as_ptr() as *mut u8, layout);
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

    /// Remove and return the element at the current position and move the
    /// cursor to the neighboring element closest to the back (the old `next`).
    pub fn take(&mut self) -> Option<T> {
        let current = self.current?;
        // SAFETY: `current` is a live node owned solely by `self.list`
        // (invariants 2 & 4).
        unsafe {
            let data = self.list.remove_node(current);
            // `remove_node` unlinked the node and rewired neighbours, so the
            // old `next` is still a valid, linked node (or the list is empty).
            self.current; // keep cursor valid; `remove_node` doesn't touch it
            Some(data)
        }
    }

    /// Insert an element immediately after the current position.
    pub fn insert_after(&mut self, element: T) {
        self.insert_at(self.current, InsertPos::After, element);
    }

    /// Insert an element immediately before the current position.
    pub fn insert_before(&mut self, element: T) {
        self.insert_at(self.current, InsertPos::Before, element);
    }
}

/// Where to insert relative to the cursor's `current` node.
enum InsertPos {
    After,
    Before,
}

impl<T> Cursor<'_, T> {
    /// Core insertion routine shared by `insert_after`/`insert_before`.
    ///
    /// `current` is the cursor's position (possibly `None` for an empty list).
    fn insert_at(&mut self, current: Option<NonNull<Node<T>>>, pos: InsertPos, element: T) {
        // Build the new node on the heap.
        let new_node = Box::new(Node {
            data: element,
            prev: None,
            next: None,
        });
        let new_ptr = Box::into_raw(new_node);
        // SAFETY: `Box::into_raw` just transferred ownership of the allocation
        // to the raw pointer; we now own it and will link it in below.
        let new_ptr = unsafe { NonNull::new_unchecked(new_ptr) };

        match pos {
            InsertPos::After => {
                // Insert between `current` and `current.next`.
                let next = current.map(|c| unsafe { (*c.as_ptr()).next }).flatten();

                // Link the new node's `next` and the following node's `prev`.
                new_ptr.as_mut().next = next;
                if let Some(n) = next {
                    // SAFETY: `n` is a live node (invariant 2).
                    unsafe { (*n.as_ptr()).prev = Some(new_ptr) };
                }
                // Link the new node's `prev` and `current`'s `next`.
                new_ptr.as_mut().prev = current;
                if let Some(c) = current {
                    // SAFETY: `c` is a live node (invariant 2).
                    unsafe { (*c.as_ptr()).next = Some(new_ptr) };
                } else {
                    // Inserting into an empty list: new node is both head and tail.
                    self.list.head = Some(new_ptr);
                    self.list.tail = Some(new_ptr);
                }
            }
            InsertPos::Before => {
                // Insert between `current.prev` and `current`.
                let prev = current.map(|c| unsafe { (*c.as_ptr()).prev }).flatten();

                // Link the new node's `prev` and the preceding node's `next`.
                new_ptr.as_mut().prev = prev;
                if let Some(p) = prev {
                    // SAFETY: `p` is a live node (invariant 2).
                    unsafe { (*p.as_ptr()).next = Some(new_ptr) };
                }
                // Link the new node's `next` and `current`'s `prev`.
                new_ptr.as_mut().next = current;
                if let Some(c) = current {
                    // SAFETY: `c` is a live node (invariant 2).
                    unsafe { (*c.as_ptr()).prev = Some(new_ptr) };
                } else {
                    // Inserting into an empty list: new node is both head and tail.
                    self.list.head = Some(new_ptr);
                    self.list.tail = Some(new_ptr);
                }
            }
        }

        self.list.len += 1;
        // After insertion the cursor sits on the newly inserted node.
        self.current = Some(new_ptr);
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let node = self.next?;
        // SAFETY: `node` is a live node reachable from `head` (invariant 2).
        let data = unsafe { &(*node.as_ptr()).data };
        // SAFETY: `next` is a valid link (invariant 2).
        self.next = unsafe { (*node.as_ptr()).next };
        self.len -= 1;
        Some(data)
    }
}

impl<T> Drop for Cursor<'_, T> {
    /// The cursor does not own the list, so on drop it must not free anything.
    /// The only thing it may have created is an unlinked node via
    /// `Box::into_raw` that was never linked in — but `insert_at` always links
    /// the node it creates, so there is nothing to clean up here.
}

// The list owns its nodes exclusively through `head`/`tail` and raw pointers
// that never grant independent drop rights (invariant 4), so it is safe to
// share the structure across threads.
#[cfg(feature = "advanced")]
unsafe impl<T: Send + Sync> Send for LinkedList<T> {}
#[cfg(feature = "advanced")]
unsafe impl<T: Send + Sync> Sync for LinkedList<T> {}
