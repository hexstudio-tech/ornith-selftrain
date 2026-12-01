Looking at this task, I'll implement a doubly linked list in unsafe Rust with careful attention to safety invariants.

## Design

I'll use `NonNull<Node<T>>` pointers for `head`/`tail`, a `len` counter, and a `Cursor` holding a raw pointer back to the list plus its current position.

Key invariants I uphold:
- `head`/`tail` correctly point to the first/last node (or `None` when empty)
- Each node's `prev`/`next` form a consistent, acyclic doubly linked structure
- `len` matches the number of live nodes
- Every allocated node is reachable from `head` (dropped exactly once)

src/lib.rs
```rust
//! A doubly linked list implemented in unsafe Rust.
//!
//! # Invariants
//!
//! `LinkedList` maintains the following invariants, which every `unsafe`
//! block must preserve:
//!
//! - `head` is `Some` iff the list is non-empty, pointing to the first node.
//! - `tail` is `Some` iff the list is non-empty, pointing to the last node.
//! - `head`/`tail` and every node's `prev`/`next` form a consistent,
//!   acyclic doubly linked structure.
//! - `len` equals the number of live nodes.
//! - Every node produced by `Box::into_raw` is reachable from `head`
//!   (and therefore dropped exactly once by `Drop`).
//!
//! The `Cursor` borrows the list mutably, so no other references to the list
//! (including `Iter`) can exist while a `Cursor` is alive.

mod pre_implemented;

use std::ptr::NonNull;

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: std::marker::PhantomData<T>,
}

struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

pub struct Cursor<'a, T> {
    // Non-null because a `Cursor` always refers to a live `LinkedList`.
    list: *mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
    _marker: std::marker::PhantomData<&'a mut T>,
}

pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: std::marker::PhantomData<&'a T>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: None,
            len: 0,
            _marker: std::marker::PhantomData,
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
            current: self.head,
            _marker: std::marker::PhantomData,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            current: self.tail,
            _marker: std::marker::PhantomData,
        }
    }

    /// Return an iterator that moves from front to back
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head,
            _marker: std::marker::PhantomData,
        }
    }
}

impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        // `current` is one of the list's live nodes, owned by `*self.list`.
        self.current.map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        // Move to `next`, then return a reference to the (still valid) node.
        // No allocation or structural change, so no list invariants are touched.
        let cur = self.current;
        self.current = cur.and_then(|ptr| {
            let node = unsafe { ptr.as_ptr() };
            unsafe { (*node).next }
        });
        cur.map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        let cur = self.current;
        self.current = cur.and_then(|ptr| {
            let node = unsafe { ptr.as_ptr() };
            unsafe { (*node).prev }
        });
        cur.map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back.
    pub fn take(&mut self) -> Option<T> {
        unsafe {
            let cur = self.current;
            if let Some(node) = cur {
                let node_ptr = node.as_ptr();
                let prev = (*node_ptr).prev;
                let next = (*node_ptr).next;

                let list = &mut *self.list;

                // Splice the node out by rewiring neighbours.
                match (prev, next) {
                    // Middle node: link prev and next together.
                    (Some(p), Some(n)) => {
                        (*p.as_ptr()).next = Some(n);
                        (*n.as_ptr()).prev = Some(p);
                    }
                    // Last node: drop tail link.
                    (Some(p), None) => {
                        (*p.as_ptr()).next = None;
                        list.tail = Some(p);
                    }
                    // First node: drop head link.
                    (None, Some(n)) => {
                        (*n.as_ptr()).prev = None;
                        list.head = Some(n);
                    }
                    // Only node: empty the list.
                    (None, None) => {
                        list.head = None;
                        list.tail = None;
                    }
                }

                list.len -= 1;

                // Move to the next node if present, otherwise the previous one,
                // so the cursor always lands on the neighbour closest to the back.
                self.current = next.or(prev);

                // Take ownership of the node and return its data.
                let boxed = Box::from_raw(node_ptr);
                Some(boxed.data)
            } else {
                None
            }
        }
    }

    /// Insert a new node after the current position and move the cursor onto it.
    pub fn insert_after(&mut self, element: T) {
        unsafe {
            let list = &mut *self.list;

            // Create the new node; it will be spliced in below.
            let new_node = Box::new(Node {
                data: element,
                prev: self.current,
                next: None,
            });
            let new_ptr = Box::into_raw(new_node);

            match self.current {
                Some(cur) => {
                    let cur_ptr = cur.as_ptr();
                    // Link new node after current.
                    (*cur_ptr).next = Some(new_ptr);
                    match (*new_ptr).next {
                        Some(next_ptr) => {
                            // Update the old next node's back pointer.
                            (*next_ptr.as_ptr()).prev = Some(new_ptr);
                        }
                        None => {
                            // Inserting at the end: update tail.
                            list.tail = Some(new_ptr);
                        }
                    }
                }
                None => {
                    // Inserting into an empty list.
                    list.head = Some(new_ptr);
                    list.tail = Some(new_ptr);
                }
            }

            list.len += 1;
            self.current = Some(new_ptr);
        }
    }

    /// Insert a new node before the current position and move the cursor onto it.
    pub fn insert_before(&mut self, element: T) {
        unsafe {
            let list = &mut *self.list;

            let new_node = Box::new(Node {
                data: element,
                prev: None,
                next: self.current,
            });
            let new_ptr = Box::into_raw(new_node);

            match self.current {
                Some(cur) => {
                    let cur_ptr = cur.as_ptr();
                    (*cur_ptr).prev = Some(new_ptr);
                    match (*new_ptr).prev {
                        Some(prev_ptr) => {
                            // Update the old prev node's forward pointer.
                            (*prev_ptr.as_ptr()).next = Some(new_ptr);
                        }
                        None => {
                            // Inserting at the front: update head.
                            list.head = Some(new_ptr);
                        }
                    }
                }
                None => {
                    list.head = Some(new_ptr);
                    list.tail = Some(new_ptr);
                }
            }

            list.len += 1;
            self.current = Some(new_ptr);
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk from head, dropping each node exactly once.
        // Because the structure is acyclic and every node is reachable from
        // `head`, this frees all allocated memory without double-frees or leaks.
        unsafe {
            let mut cur = self.head.take();
            while let Some(node) = cur {
                let next = (*node.as_ptr()).next;
                drop(Box::from_raw(node.as_ptr()));
                cur = next;
            }
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.next.map(|ptr| unsafe {
            let node = ptr.as_ptr();
            // Advance before reading so the returned reference doesn't alias
            // the field we mutate.
            self.next = (*node).next;
            &(*node).data
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.next.is_some(), Some(self.next.is_some() as usize))
    }
}

// Safety:
// - Covariance: `Node<T>` and `LinkedList<T>` only contain `T` inside
//   `NonNull<Node<T>>` (covariant) and `PhantomData<T>`, so `LinkedList<T>`
//   is automatically covariant in `T`.
// - Send: only one owner holds the raw pointers at a time; no interior
//   mutability or shared references, so a `LinkedList<T>` can be moved
//   between threads when `T: Send`.
unsafe impl<T: Send> Send for LinkedList<T> {}

// Safety:
// - Sync: the list is only mutated through exclusive `&mut` access, and all
//   pointers are managed without interior mutability, so shared references
//   are safe when `T: Sync`.
unsafe impl<T: Sync> Sync for LinkedList<T> {}

// Safety:
// - The cursor borrows the list exclusively (`*mut`), so it is `Send` when
//   `T: Send`. It is intentionally not `Sync` because it mutates shared state.
unsafe impl<T: Send> Send for Cursor<'_, T> {}
```

Cargo.toml
```toml
[package]
name = "doubly-linked-list"
version = "0.0.0"
edition = 2021

[features]
# check correct covariance and Send, Sync
advanced = []
default = ["advanced"]
```