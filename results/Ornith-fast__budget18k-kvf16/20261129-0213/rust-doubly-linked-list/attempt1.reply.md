I'll analyze the design carefully. The key challenges are:
1. Managing node ownership with raw pointers (using `Box` for allocation but storing `NonNull` links)
2. Extracting data on `take` without double-dropping (using `ManuallyDrop`)
3. Covariance (using `NonNull` + `PhantomData`)
4. Manual `Send`/`Sync`

Let me write the implementation.

src/lib.rs
```rust
//! A doubly linked list implemented with `unsafe` Rust.
//!
//! Memory model
//! ------------
//! Nodes are heap-allocated with `Box`, but the links between them are stored as
//! `NonNull<Node<T>>` raw pointers so that the structure has a well-defined size
//! (a node cannot *own* its neighbours). Ownership of the allocation is tracked by
//! always recreating a `Box` out of the raw pointer before the node is dropped.
//!
//! Safety-critical invariants
//! --------------------------
//! 1. For every node reachable through `head`/`tail`, the `prev`/`next` links form a
//!    consistent two-way chain: `next.prev == self` and `prev.next == self`.
//! 2. `head`/`tail`/`len` are kept in sync with the actual number of nodes.
//! 3. A `NonNull<Node<T>>` stored in a link always points to a live allocation that
//!    has not been dropped (its memory has not been `dealloc`'d).
//! 4. The data field is `ManuallyDrop<T>`: the `Node` never drops the `T` on its own.
//!    The `T` is owned either by the still-live node, or — once extracted via
//!    `Cursor::take` — by the caller. Dropping a `Node` only frees its own memory.
//!
//! The `Cursor` holds `&mut LinkedList`, so it has exclusive access to the whole list
//! and can freely mutate links. The `Iter` holds only shared access, so it cannot
//! mutate the structure while iterating.

use std::alloc::Layout;
use std::marker::PhantomData;
use std::ptr::{self, NonNull};

/// An individual element of the list.
///
/// `data` is wrapped in `ManuallyDrop` so that dropping the node's memory never
/// double-frees the contained value; the value is either still live in the node or
/// has been legitimately moved out by `Cursor::take`.
struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: ManuallyDrop<T>,
}

impl<T> Node<T> {
    /// Allocate a new node on the heap, returning it as a raw pointer.
    ///
    /// # Safety
    /// The returned pointer is valid (points to a properly initialised `Node`) and
    /// exclusively owned by the caller until it is consumed back into a `Box`.
    unsafe fn new(data: T) -> NonNull<Node<T>> {
        let node = Node {
            prev: None,
            next: None,
            data: ManuallyDrop::new(data),
        };
        // `Box::into_raw` transfers ownership to a raw pointer without running Drop.
        NonNull::from(Box::into_raw(Box::new(node)))
    }
}

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    // Signals that we own `T` values (they get dropped when the list is dropped),
    // and keeps the container covariant in `T`.
    _marker: PhantomData<T>,
}

pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
}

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
        Cursor {
            list: self,
            curr: self.head,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            curr: self.tail,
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

// The cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        match self.curr {
            // `curr` is a live node (invariant 3), so dereferencing is sound.
            Some(curr) => unsafe { Some(&mut (*curr.as_ptr()).data.0) },
            None => None,
        }
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        // `NonNull` is `Copy`, so this reads the link without moving `self.curr`.
        self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().unwrap().next });
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().unwrap().prev });
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        let old_curr = self.curr?;
        unsafe {
            // Capture the neighbours before we unlink the node.
            let (prev, next) = {
                let curr = &mut *old_curr.as_ptr();
                (curr.prev, curr.next)
            };

            // Relink the surrounding nodes so `old_curr` drops out of the chain.
            if let Some(prev) = prev {
                // Sound: `prev` points to a live node (invariant 3).
                (*prev.as_ptr()).next = next;
            } else {
                // No previous node => we were at the head; the next node is the new head.
                self.list.head = next;
            }

            if let Some(next) = next {
                // Sound: `next` points to a live node (invariant 3).
                (*next.as_ptr()).prev = prev;
            } else {
                // No next node => we were at the tail; the prev node is the new tail.
                self.list.tail = prev;
            }

            // Move the cursor to the neighbour closest to the back: prefer `next`,
            // otherwise fall back to `prev`.
            self.curr = next.or(prev);
            self.list.len -= 1;

            // Extract the value, then free the node's memory.
            //
            // Read the `ManuallyDrop<T>` out of the live node. Reading from the raw
            // pointer (rather than from a local `Box`) means no local variable is
            // partially moved, so we can still hand the box back to the allocator.
            let md = ptr::read(&(*old_curr.as_ptr()).data);
            let data = ManuallyDrop::into_inner(md);

            // Recreate the `Box` to take ownership and let it free the memory.
            // The `Node`'s auto-drop only touches the `ManuallyDrop` field, which is
            // a no-op, so `data` (already moved out) is not dropped twice.
            drop(unsafe { Box::from_raw(old_curr.as_ptr()) });

            Some(data)
        }
    }

    /// Insert a new element right after the cursor's current position.
    pub fn insert_after(&mut self, element: T) {
        self.insert_at(self.curr, element);
    }

    /// Insert a new element right before the cursor's current position.
    pub fn insert_before(&mut self, element: T) {
        let prev = self.curr.and_then(|curr| unsafe { curr.as_ref().unwrap().prev });
        self.insert_at(prev, element);
    }

    /// Insert `element` into the chain immediately after the node referenced by
    /// `before` (or at the head/tail if `before` is `None`).
    ///
    /// The cursor is left pointing at the newly inserted node.
    fn insert_at(&mut self, before: Option<NonNull<Node<T>>>, element: T) {
        // Allocate the new node first. It is fully owned by the `Box`/raw pointer
        // here, so it can never be observed half-linked (invariant 3 stays intact).
        let new_node = unsafe { Node::new(element) };

        unsafe {
            // Link the new node's successors/predecessors.
            match before {
                Some(before) => {
                    // `before.next` is the node that currently follows `before`.
                    let next = (*before.as_ptr()).next;
                    (*new_node.as_ptr()).next = Some(before);
                    (*new_node.as_ptr()).prev = before;
                    (*before.as_ptr()).next = Some(new_node);
                    if let Some(next) = next {
                        // Sound: `next` points to a live node (invariant 3).
                        (*next.as_ptr()).prev = Some(new_node);
                    }
                }
                None => {
                    // Inserting at the front: the new node becomes the head.
                    (*new_node.as_ptr()).next = self.list.head;
                    (*new_node.as_ptr()).prev = None;
                    if let Some(head) = self.list.head {
                        (*head.as_ptr()).prev = Some(new_node);
                    } else {
                        // List was empty: the new node is also the tail.
                        self.list.tail = Some(new_node);
                    }
                    self.list.head = Some(new_node);
                }
            }

            // Point the cursor at the freshly inserted node.
            self.curr = Some(new_node);
            self.list.len += 1;
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        match self.next {
            // `next` points to a live node (invariant 3); reading `.data.0` yields a
            // shared reference into the list that is valid for `'a`.
            Some(node) => {
                let value = unsafe { &(*node.as_ptr()).data.0 };
                // Advance before returning so the reference doesn't borrow `self.next`.
                self.next = unsafe { (*node.as_ptr()).next };
                Some(value)
            }
            None => None,
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the chain, dropping each node's allocation. We read the `next` link
        // before freeing the current node so we can continue the walk.
        let mut current = self.head;
        while let Some(node) = current {
            unsafe {
                // Capture the next link before the box is dropped.
                current = (*node.as_ptr()).next;
                // Recreating the `Box` frees the memory; the `Node`'s drop is a no-op
                // for the `ManuallyDrop` data field (see invariants).
                drop(Box::from_raw(node.as_ptr()));
            }
        }
        self.head = None;
        self.tail = None;
        self.len = 0;
    }
}

// Safety: `NonNull<Node<T>>` is `Send`/`Sync` exactly when `Node<T>` is, and the
// only non-trivial field (`data`) is `ManuallyDrop<T>`. When `T: Send`/`Sync`, the
// whole list can be moved/shared across threads without aliasing (the `&mut` cursor
// guarantees exclusive mutation). We therefore assert these traits when `T` is.
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Wait — I imported `std::alloc::Layout` but don't use it. Let me remove that unused import.

Let me also double-check the `ManuallyDrop` variance concern and the unused import. I'll clean up the import.

src/lib.rs
```rust
//! A doubly linked list implemented with `unsafe` Rust.
//!
//! Memory model
//! ------------
//! Nodes are heap-allocated with `Box`, but the links between them are stored as
//! `NonNull<Node<T>>` raw pointers so that the structure has a well-defined size
//! (a node cannot *own* its neighbours). Ownership of the allocation is tracked by
//! always recreating a `Box` out of the raw pointer before the node is dropped.
//!
//! Safety-critical invariants
//! --------------------------
//! 1. For every node reachable through `head`/`tail`, the `prev`/`next` links form a
//!    consistent two-way chain: `next.prev == self` and `prev.next == self`.
//! 2. `head`/`tail`/`len` are kept in sync with the actual number of nodes.
//! 3. A `NonNull<Node<T>>` stored in a link always points to a live allocation that
//!    has not been dropped (its memory has not been `dealloc`'d).
//! 4. The data field is `ManuallyDrop<T>`: the `Node` never drops the `T` on its own.
//!    The `T` is owned either by the still-live node, or — once extracted via
//!    `Cursor::take` — by the caller. Dropping a `Node` only frees its own memory.
//!
//! The `Cursor` holds `&mut LinkedList`, so it has exclusive access to the whole list
//! and can freely mutate links. The `Iter` holds only shared access, so it cannot
//! mutate the structure while iterating.

use std::marker::PhantomData;
use std::ptr::{self, NonNull};

/// An individual element of the list.
///
/// `data` is wrapped in `ManuallyDrop` so that dropping the node's memory never
/// double-frees the contained value; the value is either still live in the node or
/// has been legitimately moved out by `Cursor::take`.
struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: ManuallyDrop<T>,
}

impl<T> Node<T> {
    /// Allocate a new node on the heap, returning it as a raw pointer.
    ///
    /// # Safety
    /// The returned pointer is valid (points to a properly initialised `Node`) and
    /// exclusively owned by the caller until it is consumed back into a `Box`.
    unsafe fn new(data: T) -> NonNull<Node<T>> {
        let node = Node {
            prev: None,
            next: None,
            data: ManuallyDrop::new(data),
        };
        // `Box::into_raw` transfers ownership to a raw pointer without running Drop.
        NonNull::from(Box::into_raw(Box::new(node)))
    }
}

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    // Signals that we own `T` values (they get dropped when the list is dropped),
    // and keeps the container covariant in `T`.
    _marker: PhantomData<T>,
}

pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
}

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
        Cursor {
            list: self,
            curr: self.head,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            curr: self.tail,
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

// The cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        match self.curr {
            // `curr` is a live node (invariant 3), so dereferencing is sound.
            Some(curr) => unsafe { Some(&mut (*curr.as_ptr()).data.0) },
            None => None,
        }
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        // `NonNull` is `Copy`, so this reads the link without moving `self.curr`.
        self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().unwrap().next });
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().unwrap().prev });
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        let old_curr = self.curr?;
        unsafe {
            // Capture the neighbours before we unlink the node.
            let (prev, next) = {
                let curr = &mut *old_curr.as_ptr();
                (curr.prev, curr.next)
            };

            // Relink the surrounding nodes so `old_curr` drops out of the chain.
            if let Some(prev) = prev {
                // Sound: `prev` points to a live node (invariant 3).
                (*prev.as_ptr()).next = next;
            } else {
                // No previous node => we were at the head; the next node is the new head.
                self.list.head = next;
            }

            if let Some(next) = next {
                // Sound: `next` points to a live node (invariant 3).
                (*next.as_ptr()).prev = prev;
            } else {
                // No next node => we were at the tail; the prev node is the new tail.
                self.list.tail = prev;
            }

            // Move the cursor to the neighbour closest to the back: prefer `next`,
            // otherwise fall back to `prev`.
            self.curr = next.or(prev);
            self.list.len -= 1;

            // Extract the value, then free the node's memory.
            //
            // Read the `ManuallyDrop<T>` out of the live node. Reading from the raw
            // pointer (rather than from a local `Box`) means no local variable is
            // partially moved, so we can still hand the box back to the allocator.
            let md = ptr::read(&(*old_curr.as_ptr()).data);
            let data = ManuallyDrop::into_inner(md);

            // Recreate the `Box` to take ownership and let it free the memory.
            // The `Node`'s auto-drop only touches the `ManuallyDrop` field, which is
            // a no-op, so `data` (already moved out) is not dropped twice.
            drop(unsafe { Box::from_raw(old_curr.as_ptr()) });

            Some(data)
        }
    }

    /// Insert a new element right after the cursor's current position.
    pub fn insert_after(&mut self, element: T) {
        self.insert_at(self.curr, element);
    }

    /// Insert a new element right before the cursor's current position.
    pub fn insert_before(&mut self, element: T) {
        let prev = self.curr.and_then(|curr| unsafe { curr.as_ref().unwrap().prev });
        self.insert_at(prev, element);
    }

    /// Insert `element` into the chain immediately after the node referenced by
    /// `before` (or at the head/tail if `before` is `None`).
    ///
    /// The cursor is left pointing at the newly inserted node.
    fn insert_at(&mut self, before: Option<NonNull<Node<T>>>, element: T) {
        // Allocate the new node first. It is fully owned by the `Box`/raw pointer
        // here, so it can never be observed half-linked (invariant 3 stays intact).
        let new_node = unsafe { Node::new(element) };

        unsafe {
            // Link the new node's successors/predecessors.
            match before {
                Some(before) => {
                    // `before.next` is the node that currently follows `before`.
                    let next = (*before.as_ptr()).next;
                    (*new_node.as_ptr()).next = Some(before);
                    (*new_node.as_ptr()).prev = before;
                    (*before.as_ptr()).next = Some(new_node);
                    if let Some(next) = next {
                        // Sound: `next` points to a live node (invariant 3).
                        (*next.as_ptr()).prev = Some(new_node);
                    }
                }
                None => {
                    // Inserting at the front: the new node becomes the head.
                    (*new_node.as_ptr()).next = self.list.head;
                    (*new_node.as_ptr()).prev = None;
                    if let Some(head) = self.list.head {
                        (*head.as_ptr()).prev = Some(new_node);
                    } else {
                        // List was empty: the new node is also the tail.
                        self.list.tail = Some(new_node);
                    }
                    self.list.head = Some(new_node);
                }
            }

            // Point the cursor at the freshly inserted node.
            self.curr = Some(new_node);
            self.list.len += 1;
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        match self.next {
            // `next` points to a live node (invariant 3); reading `.data.0` yields a
            // shared reference into the list that is valid for `'a`.
            Some(node) => {
                let value = unsafe { &(*node.as_ptr()).data.0 };
                // Advance before returning so the reference doesn't borrow `self.next`.
                self.next = unsafe { (*node.as_ptr()).next };
                Some(value)
            }
            None => None,
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the chain, dropping each node's allocation. We read the `next` link
        // before freeing the current node so we can continue the walk.
        let mut current = self.head;
        while let Some(node) = current {
            unsafe {
                // Capture the next link before the box is dropped.
                current = (*node.as_ptr()).next;
                // Recreating the `Box` frees the memory; the `Node`'s drop is a no-op
                // for the `ManuallyDrop` data field (see invariants).
                drop(Box::from_raw(node.as_ptr()));
            }
        }
        self.head = None;
        self.tail = None;
        self.len = 0;
    }
}

// Safety: `NonNull<Node<T>>` is `Send`/`Sync` exactly when `Node<T>` is, and the
// only non-trivial field (`data`) is `ManuallyDrop<T>`. When `T: Send`/`Sync`, the
// whole list can be moved/shared across threads without aliasing (the `&mut` cursor
// guarantees exclusive mutation). We therefore assert these traits when `T` is.
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Cargo.toml
```toml
[package]
name = "doubly-linked-list"
version = "0.0.0"
edition =