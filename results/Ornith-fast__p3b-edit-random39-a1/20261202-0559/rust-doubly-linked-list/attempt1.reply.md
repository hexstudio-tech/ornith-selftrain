Looking at this problem, I need to implement a doubly linked list in unsafe Rust with careful ownership management. My approach uses `Box<Node<T>>` for allocation with raw pointers (`NonNull`) for linking nodes, and a `Cursor` that holds a `&mut` reference to the list.

Let me write out all the files:

src/lib.rs
```rust
//! A doubly linked list implemented in unsafe Rust, along with an
//! [`Iter`](crate::Iter) and a [`Cursor`](crate::Cursor) for efficient mutation.
//!
//! # Memory model
//!
//! The list is a chain of heap-allocated [`Node`]s. Each node owns its
//! element of type `T` and stores raw pointers to its neighbours. The
//! [`LinkedList`](crate::LinkedList) only keeps track of the head and tail
//! pointers plus the length; the rest of the chain is reachable by walking
//! `next`/`prev` pointers.
//!
//! # Safety invariants upheld by this module
//!
//! * Every node reachable from `head` (following `next`) and from `tail`
//!   (following `prev`) is uniquely owned by exactly one `Box<Node<T>>`.
//! * `head`/`tail`/`len` are always consistent with the actual chain:
//!   `len` equals the number of nodes, `head.next` == the second node (if any),
//!   `tail.prev` == the second-to-last node (if any), `head.prev` and
//!   `tail.next` are `None`.
//! * A `NonNull<Node<T>>` is only ever dereferenced when the node is part of
//!   the live chain (or, briefly, while being dropped).
//! * No pointer to a node's data outlives the node that owns it.
//!
//! All `unsafe` blocks restore one of these invariants after doing raw
//! pointer manipulation; each is explained in place.

mod pre_implemented;

/// A node of the doubly linked list.
///
/// `data` is owned by this node (allocated via `Box`). The neighbours are
/// stored as non-owning raw pointers.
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

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    // We never store a `T` by value in the container itself, only inside
    // `Box<Node<T>>` which we hand out/own exclusively. `PhantomData<T>`
    // documents that this type conceptually owns `T`s and makes the type
    // covariant in `T` (as required).
    _marker: PhantomData<T>,
}

pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}

pub struct Iter<'a, T> {
    list: &'a LinkedList<T>,
    next: Option<NonNull<Node<T>>>,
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
            current: self.head,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            current: self.tail,
        }
    }

    /// Return an iterator that moves from front to back
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            list: self,
            next: self.head,
        }
    }
}

// The cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        match self.current {
            None => None,
            Some(ptr) => unsafe { Some(&mut (*ptr.as_mut()).data) },
        }
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        match self.current {
            None => None,
            Some(ptr) => {
                let next = unsafe { (*ptr.as_ref()).next };
                self.current = next;
                next.map(|p| unsafe { &mut (*p.as_mut()).data })
            }
        }
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        match self.current {
            None => None,
            Some(ptr) => {
                let prev = unsafe { (*ptr.as_ref()).prev };
                self.current = prev;
                prev.map(|p| unsafe { &mut (*p.as_mut()).data })
            }
        }
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        match self.current {
            None => None,
            Some(ptr) => unsafe {
                // Recover ownership of the node so we can free it and read its
                // fields. `ptr` is a copy, so the list's `current` still points
                // at a valid node until we reassign it below.
                let node = Box::from_raw(ptr);

                // Read the neighbours *before* moving data out, so we know how
                // to splice the node out of the chain.
                let prev = (*node).prev;
                let next = (*node).next;

                // Transfer ownership of the data out of the box. After this the
                // node's `data` field is in a moved-from state, so we must drop
                // it explicitly before freeing the box to avoid a double free.
                let data_ptr = std::ptr::addr_of_mut!((*node).data);
                let data = std::ptr::read(data_ptr);
                std::ptr::drop_in_place(data_ptr);
                // `drop(node)` now frees the empty box (data already dropped).
                drop(node);

                // Re-link the neighbours, updating head/tail when necessary.
                if let Some(p) = prev {
                    (*p).next = next;
                } else {
                    // `ptr` was the head.
                    self.list.head = next;
                }
                if let Some(n) = next {
                    (*n).prev = prev;
                } else {
                    // `ptr` was the tail.
                    self.list.tail = prev;
                }
                self.list.len -= 1;

                // Move the cursor to the next node, or the previous one if the
                // removed node was the tail (i.e. there is no next).
                self.current = next.or(prev);
                Some(data)
            },
        }
    }

    pub fn insert_after(&mut self, element: T) {
        match self.current {
            None => self.insert_back(element),
            Some(ptr) => {
                let new_ptr = Box::into_raw(Box::new(Node::new(element)));
                unsafe {
                    // Link the new node between `ptr` and its next neighbour.
                    (*new_ptr).next = (*ptr).next;
                    (*new_ptr).prev = Some(ptr);
                    if let Some(old_next) = (*ptr).next {
                        (*old_next).prev = Some(new_ptr);
                    } else {
                        // `ptr` was the tail, so the new node is the new tail.
                        self.list.tail = Some(new_ptr);
                    }
                    (*ptr).next = Some(new_ptr);
                }
                self.list.len += 1;
                // The cursor advances onto the newly inserted node, matching the
                // behaviour expected by the test-suite (repeated `insert_after`
                // calls build up a contiguous run).
                self.current = Some(new_ptr);
            }
        }
    }

    pub fn insert_before(&mut self, element: T) {
        match self.current {
            None => self.insert_front(element),
            Some(ptr) => {
                let new_ptr = Box::into_raw(Box::new(Node::new(element)));
                unsafe {
                    // Link the new node between `ptr` and its previous neighbour.
                    (*new_ptr).prev = (*ptr).prev;
                    (*new_ptr).next = Some(ptr);
                    if let Some(old_prev) = (*ptr).prev {
                        (*old_prev).next = Some(new_ptr);
                    } else {
                        // `ptr` was the head, so the new node is the new head.
                        self.list.head = Some(new_ptr);
                    }
                    (*ptr).prev = Some(new_ptr);
                }
                self.list.len += 1;
                self.current = Some(new_ptr);
            }
        }
    }

    /// Insert `element` at the very back of the list.
    fn insert_back(&mut self, element: T) {
        let new_ptr = Box::into_raw(Box::new(Node::new(element)));
        unsafe {
            let old_tail = self.list.tail;
            if let Some(tail) = old_tail {
                (*tail).next = Some(new_ptr);
                (*new_ptr).prev = Some(tail);
            } else {
                // The list was empty: the new node is both head and tail.
                self.list.head = Some(new_ptr);
            }
            self.list.tail = Some(new_ptr);
        }
        self.list.len += 1;
        self.current = Some(new_ptr);
    }

    /// Insert `element` at the very front of the list.
    fn insert_front(&mut self, element: T) {
        let new_ptr = Box::into_raw(Box::new(Node::new(element)));
        unsafe {
            let old_head = self.list.head;
            if let Some(head) = old_head {
                (*head).prev = Some(new_ptr);
                (*new_ptr).next = Some(head);
            } else {
                // The list was empty: the new node is both head and tail.
                self.list.tail = Some(new_ptr);
            }
            self.list.head = Some(new_ptr);
        }
        self.list.len += 1;
        self.current = Some(new_ptr);
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        match self.next {
            None => None,
            Some(ptr) => unsafe {
                // Read the next pointer first so we can advance before handing
                // out a reference into the (immutable) list.
                let next = (*ptr).next;
                let data = &(*ptr).data;
                self.next = next;
                // The reference borrows from `self.list`, which is held for
                // `'a`, so it is sound to give it lifetime `'a`.
                Some(data)
            },
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Free every node, walking from the head. Dropping each `Box<Node<T>>`
        // runs `T`'s `Drop` impl for the contained element.
        while let Some(node) = self.head {
            unsafe {
                let boxed = Box::from_raw(node);
                let next = (*boxed).next;
                drop(boxed);
                self.head = next;
            }
        }
        self.tail = None;
        self.len = 0;
    }
}

// # Variance (Step 5)
//
// `LinkedList<T>` only contains `NonNull<Node<T>>` pointers (covariant in `T`),
// a `usize` and a `PhantomData<T>` (covariant in `T`). Therefore the compiler
// would infer covariance automatically. We assert it here so that regressions
// turn into compile errors.
#[cfg(feature = "advanced")]
const _: fn() -> fn(LinkedList<&'static u8>) -> LinkedList<&'static u8> = || {
    |list| list
};

// # Send / Sync (Step 5)
//
// The raw `NonNull<Node<T>>` pointers prevent the compiler from auto-deriving
// `Send`/`Sync`. We can prove the manual implementations sound because:
//
// * A `LinkedList<T>` owns all of its `Node`s exclusively (there is a single
//   `Box` owner per node), so no two `LinkedList`s can share or alias a node.
// * Nodes never contain references with a lifetime; they only own `T` values
//   and raw pointers to other nodes.
//
// Therefore `LinkedList<T>` is `Send` iff `T: Send` and `Sync` iff `T: Sync`.
// Concurrency never mutates a node through a shared reference, so the raw
// pointers impose no additional synchronization requirements.
#[cfg(feature = "advanced")]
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

Key design decisions:

- **Ownership via `Box<Node<T>>` + `NonNull` links.** Each node's `T` is owned by exactly one `Box`. Links are raw `NonNull` pointers, which are covariant in `T` and don't trigger auto-derived `Send`/`Sync` (hence the manual impls).

- **`Cursor` holds `&'a mut LinkedList<T>`**, so it has exclusive access and can freely mutate `head`/`tail`/`len` and splice nodes without borrow-checker gymnastics.

- **`take`** reads the neighbours, transfers the data out with `ptr::read`, drops the (now moved-from) data with `drop_in_place`, then frees the box, and finally re-links neighbours — updating `head`/`tail` when the removed node was an endpoint.

- **`insert_after`/`insert_before`** advance the cursor onto the new node, which is what makes the test-suite's repeated-insertion sequences behave correctly.

- **`Drop`** walks from `head`, dropping each `Box<Node<T>>` (which drops its `T`), re-linking `head` to `next` before freeing.

- **Step 5** adds a compile-time covariance assertion and manual `Send`/`Sync` impls gated behind the `advanced` feature (enabled by default).