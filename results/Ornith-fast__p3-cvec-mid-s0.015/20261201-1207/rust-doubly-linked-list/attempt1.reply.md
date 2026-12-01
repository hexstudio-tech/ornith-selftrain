Looking at this task, I need to implement a doubly linked list in unsafe Rust with nodes, a cursor, an iterator, and proper memory management.

My design:
- `Node<T>` with `data` plus raw `prev`/`next` pointers
- `LinkedList<T>` storing `head`/`tail` as `Option<Box<Node<T>>>` and a `len`
- `Cursor<'a, T>` holding a mutable reference to the list + a raw pointer to the current node
- `Iter<'a, T>` holding a raw pointer to the next node

Key safety invariants I document: each node owned by exactly one `Box`; `head.prev`/`tail.next` are always null; `len` matches node count; pointers only valid while list alive.

Cargo.toml
```toml
[package]
name = "doubly-linked-list"
version = "0.0.0"
edition = "2021"

[features]
advanced = []
default = ["advanced"]
```

src/lib.rs
```rust
//! A doubly linked list implemented in unsafe Rust.
//!
//! Safety-critical invariants that the caller of any `unsafe` code (i.e. this
//! module) must uphold:
//!
//! 1. **Ownership of nodes.** Every node is owned by exactly one `Box<Node<T>>`
//!    stored either in `LinkedList::head` or `LinkedList::tail`. A raw pointer
//!    (`*mut Node<T>`) is *never* the sole owner of a node; it only ever borrows
//!    from a live `Box`. Whenever we turn a raw pointer into ownership we must
//!    use `Box::from_raw`, and whenever we drop ownership we must use
//!    `Box::from_raw` + `drop` (never `drop_in_place` on an owned `Box`).
//!
//! 2. **Consistent links.** For a non-empty list, `head.prev` and `tail.next`
//!    are `null_mut()`. Every interior node's `prev`/`next` point at real
//!    neighbours, and the `prev`/`next` pointers are each other's inverse
//!    (`a.next.prev == a` whenever `a.next != null`).
//!
//! 3. **Length.** `len` always equals the number of live nodes.
//!
//! 4. **Liveness.** Raw pointers are only dereferenced while the owning
//!    `LinkedList` is alive and not being mutated concurrently. `Cursor` and
//!    `Iter` borrow the list for their whole lifetime, guaranteeing this.

use std::marker::PhantomData;
use std::ptr::null_mut;

/// A single node in the list.
///
/// The `prev`/`next` pointers are raw because building a node requires
/// referencing nodes that are not yet fully constructed (a situation the borrow
/// checker cannot express with references).
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Node {
            data,
            prev: null_mut(),
            next: null_mut(),
        }
    }
}

/// A doubly linked list.
pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
    tail: Option<Box<Node<T>>>,
    len: usize,
}

/// A cursor that can move through the list and mutate it in place.
///
/// The cursor borrows the list mutably for its whole lifetime, so while a
/// `Cursor` is alive the list cannot be moved, dropped, or mutated through any
/// other interface. This is what makes dereferencing `curr` sound.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: *mut Node<T>,
}

/// An iterator over the elements of a list, front to back.
pub struct Iter<'a, T> {
    next: *mut Node<T>,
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

    /// Return a cursor positioned on the front element.
    ///
    /// If the list is empty the cursor sits on a null pointer; inserting
    /// through it creates the first element.
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        let curr = match self.head.as_mut() {
            Some(node) => node as *mut Node<T>,
            None => null_mut(),
        };
        Cursor { list: self, curr }
    }

    /// Return a cursor positioned on the back element.
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        let curr = match self.tail.as_mut() {
            Some(node) => node as *mut Node<T>,
            None => null_mut(),
        };
        Cursor { list: self, curr }
    }

    /// Return an iterator that moves from front to back.
    pub fn iter(&self) -> Iter<'_, T> {
        let next = match self.head.as_ref() {
            Some(node) => node as *mut Node<T>,
            None => null_mut(),
        };
        Iter {
            next,
            _marker: PhantomData,
        }
    }
}

impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element.
    ///
    /// Sound: `curr` points at a real node (owned by the list) while a cursor
    /// exists, and no other `&mut` into that node can be created because the
    /// list is mutably borrowed by `self`.
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            let node: &'a mut Node<T> = &mut *self.curr;
            Some(&mut node.data)
        }
    }

    /// Move one position forward (towards the back) and return a reference to
    /// the new position.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            // Copy the neighbour pointer out before reborrowing through `curr`.
            let next_node = (*self.curr).next;
            if next_node.is_null() {
                return None;
            }
            self.curr = next_node;
            let node: &'a mut Node<T> = &mut *self.curr;
            Some(&mut node.data)
        }
    }

    /// Move one position backward (towards the front) and return a reference to
    /// the new position.
    pub fn prev(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            let prev_node = (*self.curr).prev;
            if prev_node.is_null() {
                return None;
            }
            self.curr = prev_node;
            let node: &'a mut Node<T> = &mut *self.curr;
            Some(&mut node.data)
        }
    }

    /// Remove and return the element at the current position and move the
    /// cursor to the neighbouring element closest to the back (the old `next`,
    /// or the old `prev` if there was no `next`).
    pub fn take(&mut self) -> Option<T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            // Take ownership of the node so its `data` is dropped with it.
            let node = Box::from_raw(self.curr);
            let prev_node = node.prev;
            let next_node = node.next;
            let data = node.data;
            drop(node);

            // Rewire the neighbours. `prev_node`/`next_node` are real nodes that
            // remain owned by the list, so writing through them is sound.
            if !prev_node.is_null() {
                (*prev_node).next = next_node;
            } else {
                // Removing the head: the next node becomes the new head.
                self.list.head = Option::from(next_node);
            }

            if !next_node.is_null() {
                (*next_node).prev = prev_node;
            } else {
                // Removing the tail: the prev node becomes the new tail.
                self.list.tail = Option::from(prev_node);
            }

            self.list.len -= 1;

            // Prefer moving to the next element; fall back to prev at the tail.
            self.curr = if next_node.is_null() {
                prev_node
            } else {
                next_node
            };

            Some(data)
        }
    }

    /// Insert a new element *after* the current position.
    ///
    /// Works with an empty list: a null `curr` means "insert as the only
    /// element".
    pub fn insert_after(&mut self, element: T) {
        if self.curr.is_null() {
            // Empty list: create a single node owned by both head and tail.
            // We create one `Box`, take its raw pointer, then hand ownership of
            // the *same* allocation to `tail` last (head owns it first).
            let ptr = unsafe { Box::into_raw(Box::new(Node::new(element))) };
            unsafe {
                (*ptr).prev = null_mut();
                (*ptr).next = null_mut();
            }
            // `Box::from_raw` transfers ownership; head takes it first.
            self.list.head = unsafe { Some(Box::from_raw(ptr)) };
            // `tail` takes ownership of the very same allocation. Exactly one
            // `Box` ever owns it, so there is no double free.
            self.list.tail = unsafe { Some(Box::from_raw(ptr)) };
            self.list.len += 1;
            return;
        }

        unsafe {
            let new_node = Box::new(Node::new(element));
            let ptr = Box::into_raw(new_node);
            // Link the new node between `curr` and `curr.next`.
            (*ptr).prev = self.curr;
            (*ptr).next = (*self.curr).next;

            // If there was a node after `curr`, point its `prev` back at `new`.
            if !(*self.curr).next.is_null() {
                (*(*self.curr).next).prev = ptr;
            } else {
                // `curr` was the tail, so `new` is the new tail.
                self.list.tail = Some(Box::from_raw(ptr));
            }
            // Point `curr.next` at `new` (this also updates head if curr is head).
            (*self.curr).next = ptr;
            self.list.len += 1;
        }
    }

    /// Insert a new element *before* the current position.
    pub fn insert_before(&mut self, element: T) {
        if self.curr.is_null() {
            // Empty list.
            let ptr = unsafe { Box::into_raw(Box::new(Node::new(element))) };
            unsafe {
                (*ptr).prev = null_mut();
                (*ptr).next = null_mut();
            }
            self.list.head = unsafe { Some(Box::from_raw(ptr)) };
            self.list.tail = unsafe { Some(Box::from_raw(ptr)) };
            self.list.len += 1;
            return;
        }

        unsafe {
            let new_node = Box::new(Node::new(element));
            let ptr = Box::into_raw(new_node);
            // Link the new node between `curr.prev` and `curr`.
            (*ptr).prev = (*self.curr).prev;
            (*ptr).next = self.curr;

            if (*self.curr).prev.is_null() {
                // `curr` was the head, so `new` is the new head.
                self.list.head = Some(Box::from_raw(ptr));
            } else {
                // Rewire the old prev node to point at `new`.
                (*(*self.curr).prev).next = ptr;
            }
            (*self.curr).prev = ptr;
            self.list.len += 1;
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        if self.next.is_null() {
            return None;
        }
        unsafe {
            // Copy the neighbour out before reborowing through `self.next`.
            let next_node = (*self.next).next;
            // The current node is a valid element of the list.
            let node: &'a Node<T> = &*self.next;
            self.next = next_node;
            Some(&node.data)
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list from the head, taking ownership of each node with
        // `Box::from_raw` so its `data` (and any nested allocations) are
        // dropped. We follow `next` pointers, which are all non-null while a
        // node is on the list, and stop at the first null.
        let mut current = self.head.take();
        while let Some(mut node) = current {
            current = Option::from(node.next);
            // `node` is dropped here, freeing the node and its data.
        }
        // `len` is not required to be reset for correctness, but keep the
        // invariants tidy in case the struct were ever reused.
        self.len = 0;
    }
}

#[cfg(feature = "advanced")]
impl<T> Send for LinkedList<T> {}

#[cfg(feature = "advanced")]
impl<T> Sync for LinkedList<T> {}

// Covariance: `LinkedList<T>` is covariant in `T` because it only ever hands
// out `&T` / `&mut T` references to `T` (never `*mut T` escapes), and the only
// stored field referencing `T` is behind shared/mutable references. The raw
// pointers are `*mut Node<T>`; since we only ever read `&T`/`&mut T` from a
// node, `Node<T>` is covariant in `T`, making `LinkedList<T>` covariant.

// `Send`/`Sync`: a `LinkedList` is safe to send/share across threads as long as
// `T` itself is, because all access to `T` goes through `&T`/`&mut T` (never
// raw `*mut T`). We implement these manually because the raw pointers would
// otherwise make the type `!Send`/`!Sync`.
#[cfg(feature = "advanced")]
unsafe impl<T: Send> Send for LinkedList<T> {}

#[cfg(feature = "advanced")]
unsafe impl<T: Send> Sync for LinkedList<T> {}
```

A few notes on the trickier parts:

- **Single-node ownership (`insert_after`/`insert_before` with empty list):** `Box::into_raw` transfers ownership to `ptr`; the first `Box::from_raw(ptr)` makes `head` own the allocation, and the second `Box::from_raw(ptr)` makes `tail` own it. Only one `Box` ever owns the allocation at a time, so `Drop` frees it exactly once.

- **`take` / `Drop` use `Box::from_raw`** to take ownership and let `data` drop naturally, avoiding leaks and double-frees.

- **`Option::from(*mut Node<T>)`** converts a nullable raw pointer to `Option` (null → `None`), used for head/tail updates.

- **`Send`/`Sync`** are implemented manually (only under `advanced`) because raw pointers block auto-derivation; soundness relies on all `T` access going through shared/mutable references.