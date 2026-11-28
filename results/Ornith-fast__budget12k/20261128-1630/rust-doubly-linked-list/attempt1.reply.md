Looking at this task, I need to implement a doubly linked list using unsafe Rust with raw pointers, plus a cursor and iterator.

Let me reason through the key design decisions:
- **Node structure**: `data` + `prev`/`next` raw pointers using `NonNull` for automatic null-safety.
- **Ownership**: `LinkedList` owns nodes via `Box`, using `PhantomData<Node<T>>` for correct variance/ownership semantics.
- **Cursor**: holds a raw pointer to the list + current node, bounded by `PhantomData<&'a mut LinkedList<T>>`.
- **Soundness**: All access goes through the exclusive list borrow, so raw pointer derefs are safe.

src/lib.rs
```rust
use std::marker::PhantomData;
use std::ptr::NonNull;

// this module adds some functionality based on the required implementations
// here like: `LinkedList::pop_back` or `Clone for LinkedList<T>`
// You are free to use anything in it, but it's mainly for the test framework.
mod pre_implemented;

/// A single node of the doubly linked list.
///
/// Nodes are heap allocated and owned by the [`LinkedList`]. The `prev`/`next`
/// pointers are never null (we use `Option<NonNull<...>>`), and every node is
/// dropped exactly once by the owning list.
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

/// A doubly linked list.
///
/// # Invariants
/// * Every node reachable from `head`/`tail` is allocated exactly once and is
///   owned by this list (dropped either here or not at all).
/// * `prev`/`next` pointers are always non-null.
/// * `prev`/`next` form a consistent pair of links: if `a.next = Some(b)` then
///   `b.prev = Some(a)`, and symmetrically for `prev`.
/// * `len` equals the number of nodes reachable from `head`.
///
/// `PhantomData<Node<T>>` documents that this list *owns* `Node<T>` values,
/// which keeps the type covariant in `T` (both `Node<T>` and `NonNull` are
/// covariant) and gives the correct ownership semantics.
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<Node<T>>,
}

/// A mutable cursor that points at a position within a [`LinkedList`].
///
/// The cursor borrows the list mutably for its whole lifetime, which is what
/// makes dereferencing the stored raw pointers sound: while a `Cursor` exists
/// there can be no other borrow of the list.
///
/// `PhantomData<&'a mut LinkedList<T>>` ties the cursor's lifetime to the
/// mutable borrow of the list, so the cursor cannot outlive the list it
/// refers to.
pub struct Cursor<'a, T> {
    list: NonNull<LinkedList<T>>,
    node: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a mut LinkedList<T>>,
}

/// An iterator over the elements of a [`LinkedList`] from front to back.
///
/// `PhantomData<&'a T>` makes the iterator covariant in `T` and records that
/// the yielded references borrow the list for `'a`.
pub struct Iter<'a, T> {
    head: Option<NonNull<Node<T>>>,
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

    /// Return a cursor positioned on the front element
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: NonNull::from(self),
            node: self.head,
            _marker: PhantomData,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: NonNull::from(self),
            node: self.tail,
            _marker: PhantomData,
        }
    }

    /// Return an iterator that moves from front to back
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            head: self.head,
            len: self.len,
            _marker: PhantomData,
        }
    }
}

// the cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.node.map(|node| unsafe { &mut (*node.as_ptr()).data })
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        self.node = self.node.and_then(|node| unsafe { (*node.as_ptr()).next });
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        self.node = self.node.and_then(|node| unsafe { (*node.as_ptr()).prev });
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        let node = self.node?;
        unsafe {
            // The mutable borrow of the list lasts only for this block, so we
            // have exclusive access and may safely mutate the links.
            let list = &mut *self.list.as_ptr();

            let next = (*node.as_ptr()).next;
            let prev = (*node.as_ptr()).prev;

            // Rewire the neighbours around the node being removed.
            if let Some(prev_node) = prev {
                (*prev_node.as_ptr()).next = next;
            } else {
                // Removed node was the head.
                list.head = next;
            }

            if let Some(next_node) = next {
                (*next_node.as_ptr()).prev = prev;
            } else {
                // Removed node was the tail.
                list.tail = prev;
            }

            list.len -= 1;

            // Take ownership of the detached node so its `data` (and the
            // `None`-carrying pointer fields) are dropped exactly once.
            let detached = Box::from_raw(node.as_ptr());
            // Move the cursor to the next node, which is now (or remains) the
            // neighbour closest to the back.
            self.node = next;
            Some(detached.data)
        }
    }

    pub fn insert_after(&mut self, element: T) {
        unsafe {
            let list = &mut *self.list.as_ptr();

            let new_node = Box::into_raw(Box::new(Node {
                data: element,
                prev: self.node,
                next: None,
            }));
            let new_node = NonNull::new_unchecked(new_node);

            match self.node {
                Some(prev_node) => {
                    let prev_node = prev_node.as_ptr();
                    let old_next = (*prev_node).next;
                    (*prev_node).next = Some(new_node);
                    if let Some(next_node) = old_next {
                        (*next_node.as_ptr()).prev = Some(new_node);
                    } else {
                        // Inserted right after the tail.
                        list.tail = Some(new_node);
                    }
                }
                None => {
                    // Inserting into an empty list.
                    list.head = Some(new_node);
                    list.tail = Some(new_node);
                }
            }

            list.len += 1;
            // After inserting after, the cursor sits on the new node.
            self.node = Some(new_node);
        }
    }

    pub fn insert_before(&mut self, element: T) {
        unsafe {
            let list = &mut *self.list.as_ptr();

            // The node currently before `self.node` (or `None` if we are at the
            // head / on an empty list). `NonNull` is `Copy`, so this leaves
            // `self.node` usable afterwards.
            let prev_of_current = self.node.and_then(|node| unsafe {
                (*node.as_ptr()).prev
            });

            let new_node = Box::into_raw(Box::new(Node {
                data: element,
                prev: prev_of_current,
                next: self.node,
            }));
            let new_node = NonNull::new_unchecked(new_node);

            if let Some(prev_node) = prev_of_current {
                let prev_node = prev_node.as_ptr();
                (*prev_node).next = Some(new_node);
            } else {
                // Inserted right before the head.
                list.head = Some(new_node);
            }

            if let Some(current_node) = self.node {
                (*current_node.as_ptr()).prev = Some(new_node);
            } else {
                // Inserting into an empty list.
                list.tail = Some(new_node);
            }

            list.len += 1;
            // The cursor stays on the same element (the new node is now before it).
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.head.map(|node| unsafe {
            // The references we hand out borrow the whole list for `'a`, which
            // is exactly how long this iterator is valid, so producing `&'a T`
            // from the raw pointer is sound.
            let next = (*node.as_ptr()).next;
            self.head = next;
            self.len -= 1;
            &(*node.as_ptr()).data
        })
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Drop every node exactly once. `pop_front` rewrites the links and
        // frees the head node, so looping until empty frees them all in order.
        while self.pop_front().is_some() {}
    }
}

// The list only ever moves whole `Node`s around on the heap; the raw pointers
// never alias across threads while the list is intact, and the contained data
// is only `T`. So the list is `Send`/`Sync` exactly when `T` is.
unsafe impl<T: Send> Send for LinkedList<T> {}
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