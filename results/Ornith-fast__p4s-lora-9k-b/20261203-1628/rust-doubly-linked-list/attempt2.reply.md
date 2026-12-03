Looking at the errors, I need to fix:
1. **E0503** in `cursor_front`/`cursor_back` — read `head`/`tail` before borrowing `self`
2. **E0308** in `insert_between` — wrap the raw pointer in `NonNull`
3. **E0596** — add `mut` to bindings used with `as_mut()`
4. **E0200** — remove the bogus `CovariantFor` trait (covariance is automatic via `PhantomData<T>`)
5. Make `Send`/`Sync` **conditional** on `T` (the `compile_fail` tests require that `LinkedList<T>` is NOT `Send`/`Sync` for all `T`)

src/lib.rs
```rust
// this module adds some functionality based on the required implementations
// here like: `LinkedList::pop_back` or `Clone for LinkedList<T>`
// You are free to use anything in it, but it's mainly for the test framework.
mod pre_implemented;

use std::marker::PhantomData;
use std::ptr::NonNull;

/// A single node in the doubly linked list.
///
/// The `data` field is an `Option<T>` so that we can take ownership of the
/// element out of a node (via `take`) without needing `T: Default`.
struct Node<T> {
    data: Option<T>,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

/// A doubly linked list.
///
/// # Invariants
///
/// * If `len == 0` then both `head` and `tail` are `None`.
/// * If `len > 0` then `head` and `tail` are both `Some`, point into nodes
///   owned by this list, and form a consistent chain: for any two adjacent
///   nodes `a` (before) and `b` (after), `a.next == Some(b)` and
///   `b.prev == Some(a)`.
/// * `head.prev == None` and `tail.next == None`.
/// * `len` equals the number of nodes reachable from `head` following `next`.
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    // Owns the `T` values stored in the list. This is what makes the type
    // covariant over `T` (PhantomData<T> is covariant) and drops them.
    _marker: PhantomData<T>,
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

    // You may be wondering why it's necessary to have is_empty()
    // when it can easily be determined from len().
    // It's good custom to have both because len() can be expensive for some types,
    // whereas is_empty() is almost always cheap.
    // (Also ask yourself whether len() is expensive for LinkedList)
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// Return a cursor positioned on the front element
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        // Read `head` before establishing the mutable borrow of `self` so we
        // don't try to read a field while `self` is mutably borrowed.
        let head = self.head;
        Cursor {
            list: self,
            current: head,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        // Read `tail` before establishing the mutable borrow of `self`.
        let tail = self.tail;
        Cursor {
            list: self,
            current: tail,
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
        match self.current {
            // SAFETY: `current` points at a live node owned by `self.list`.
            // That node always holds `Some(data)` except for the brief window
            // during `take`, where the cursor is the only accessor.
            Some(mut node) => unsafe { node.as_mut() }.data.as_mut(),
            None => None,
        }
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        let next_ptr = match self.current {
            // SAFETY: `current` points at a live node owned by `self.list`.
            Some(node) => unsafe { node.as_ref() }.next,
            None => None,
        };
        self.current = next_ptr;
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        let prev_ptr = match self.current {
            // SAFETY: `current` points at a live node owned by `self.list`.
            Some(node) => unsafe { node.as_ref() }.prev,
            None => None,
        };
        self.current = prev_ptr;
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        let node_ptr = self.current?;

        // SAFETY: `node_ptr` points at a live node owned by `self.list`.
        let mut node = unsafe { node_ptr.as_mut() };

        // Take ownership of the data, leaving `None` in its place.
        let data = std::mem::replace(&mut node.data, None);

        // Read out the neighbor pointers before we start rewiring the list.
        let prev = node.prev;
        let next = node.next;

        // Unlink the node from the chain by rewiring its neighbors.
        match prev {
            Some(mut prev_ptr) => {
                // SAFETY: `prev_ptr` is a live neighbor in the list.
                unsafe { prev_ptr.as_mut() }.next = next;
            }
            None => {
                // This was the head; the next node becomes the new head.
                self.list.head = next;
            }
        }
        match next {
            Some(mut next_ptr) => {
                // SAFETY: `next_ptr` is a live neighbor in the list.
                unsafe { next_ptr.as_mut() }.prev = prev;
            }
            None => {
                // This was the tail; the prev node becomes the new tail.
                self.list.tail = prev;
            }
        }
        self.list.len -= 1;

        // Move the cursor to the neighbor closest to the back (prefer `next`).
        self.current = next;

        // Drop the extracted node (and its data) now that it is unlinked.
        // SAFETY: the node is fully unlinked and no longer reachable; we own it.
        unsafe { Box::from_raw(node_ptr.as_ptr()) };

        data
    }

    /// Insert a new element *after* the current position.
    pub fn insert_after(&mut self, element: T) {
        // Compute the (Copy) neighbor pointers before taking `&mut self`.
        let prev = self.current;
        let next = self.current.and_then(|n| unsafe { n.as_ref() }.next);
        self.insert_between(prev, next, element);
    }

    /// Insert a new element *before* the current position.
    pub fn insert_before(&mut self, element: T) {
        // Compute the (Copy) neighbor pointers before taking `&mut self`.
        let prev = self.current.and_then(|n| unsafe { n.as_ref() }.prev);
        let next = self.current;
        self.insert_between(prev, next, element);
    }

    /// Insert a new node between `prev` and `next`.
    ///
    /// This is the single place where list structure is mutated, used by both
    /// `insert_after` and `insert_before` (and thus by all the `push_*`
    /// helpers) to minimize duplication.
    fn insert_between(
        &mut self,
        prev: Option<NonNull<Node<T>>>,
        next: Option<NonNull<Node<T>>>,
        element: T,
    ) {
        let raw = Box::into_raw(Box::new(Node {
            data: Some(element),
            prev,
            next,
        }));
        // SAFETY: `Box::into_raw` never returns a null pointer.
        let new_ptr = unsafe { NonNull::new_unchecked(raw) };

        // SAFETY: `new_ptr` points at a freshly allocated, fully-initialized
        // node that we are now linking into the list. The raw pointers we
        // mutate (`prev`/`next`) refer to live nodes owned by `self.list`.
        unsafe {
            if let Some(next_ptr) = next {
                // Link the right neighbor back to the new node.
                next_ptr.as_mut().prev = Some(new_ptr);
            }
            if let Some(prev_ptr) = prev {
                // Link the left neighbor forward to the new node.
                prev_ptr.as_mut().next = Some(new_ptr);
            } else {
                // No left neighbor => the new node is the new head.
                self.list.head = Some(new_ptr);
            }

            if next.is_none() {
                // No right neighbor => the new node is the new tail.
                self.list.tail = Some(new_ptr);
            }
        }

        self.list.len += 1;
        // Keep the cursor on the newly inserted node.
        self.current = Some(new_ptr);
    }
}

/// An iterator over the elements of a `LinkedList`, from front to back.
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a T>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let node_ptr = self.next?;
        // SAFETY: `next` points at a live node owned by the list being iterated.
        let node = unsafe { node_ptr.as_ref() };
        self.next = node.next;
        // SAFETY: the node always holds `Some(data)` while reachable.
        node.data.as_ref()
    }
}

// The list owns its `T` values and drops them in `Drop`. Moving the list
// across threads is therefore safe exactly when `T` is `Send`. The raw
// `NonNull` pointers are not `Send`/`Sync` on their own, so we implement
// these traits manually to reflect the true soundness conditions.
impl<T: Send> Send for LinkedList<T> {}
impl<T: Sync> Sync for LinkedList<T> {}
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