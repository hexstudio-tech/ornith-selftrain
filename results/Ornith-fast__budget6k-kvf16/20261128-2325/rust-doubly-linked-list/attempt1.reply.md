Looking at this task, I need to implement a doubly linked list using raw pointers with careful unsafe handling. Let me design the data structures and implement all the required functionality.

The key design decisions:
- Use `Box<Node<T>>` for ownership (via `Box::into_raw`) and `NonNull` for links
- The `Cursor` holds a `&mut LinkedList` so it can freely restructure the list
- Document safety invariants throughout

src/lib.rs
```rust
//! A doubly linked list implemented in unsafe Rust.
//!
//! Each [`Node`] owns its `data` and is linked to its neighbours through
//! `NonNull` raw pointers. Ownership of a node lives in exactly one `Box`; the
//! links are only *references* to that ownership, never copies of it.

use std::marker::PhantomData;
use std::ptr::NonNull;

mod pre_implemented;

/// A single element of the list.
///
/// `data` is owned by this node (via the `Box` that created it). `prev` and
/// `next` are non-owning links to sibling nodes.
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

/// A doubly linked list supporting amortised O(1) push/pop at both ends and
/// constant-time insertion/removal given a [`Cursor`].
///
/// # Invariants
///
/// * `head` and `tail` always point to real nodes (or are `None` for an empty
///   list), and point to the correct ends.
/// * Following `prev`/`next` links from any reachable node returns to the same
///   node; the structure is a proper two-way chain with no cycles.
/// * `len` equals the number of live nodes.
/// * Every node is owned by exactly one `Box`; no node is leaked or double-free'd.
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    // We store `T` behind raw pointers, so `T`'s own variance/marker traits do
    // not automatically flow through. We opt into the desired behaviour
    // explicitly (see the `advanced` impls).
    _marker: PhantomData<T>,
}

/// A cursor that is positioned "on" an element and can mutate the list in place.
///
/// The cursor borrows the whole list mutably so it can freely splice nodes in
/// and out without risking aliasing of the surrounding nodes.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}

/// A forward-only iterator over the elements of a list, from front to back.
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
            next: self.head,
            _marker: PhantomData,
        }
    }

    /// --- Internal helpers used by the cursor. These assume the caller has
    /// verified the pointers are valid (see the module-level invariants). ---

    /// Append `element` to the end of the list. Works on an empty list too.
    fn append(&mut self, element: T) {
        // A freshly boxed node is guaranteed non-null.
        let node = Box::into_raw(Box::new(Node {
            data: element,
            prev: self.tail,
            next: None,
        }));
        // SAFETY: `node` was just produced by `Box::into_raw` and is therefore
        // non-null and uniquely owned.
        let node = unsafe { NonNull::new_unchecked(node) };

        // Link the previous tail to the new node.
        if let Some(tail) = self.tail {
            // SAFETY: `tail` is a live node owned by this list, and we hold
            // `&mut self`, so there is no other mutable access to it.
            unsafe {
                (*tail.as_ptr()).next = Some(node);
            }
        } else {
            // The list was empty: the new node is both head and tail.
            self.head = Some(node);
        }
        self.tail = Some(node);
        self.len += 1;
    }

    /// Prepend `element` to the front of the list. Works on an empty list too.
    fn prepend(&mut self, element: T) {
        let node = Box::into_raw(Box::new(Node {
            data: element,
            prev: None,
            next: self.head,
        }));
        // SAFETY: see `append`.
        let node = unsafe { NonNull::new_unchecked(node) };

        if let Some(head) = self.head {
            // SAFETY: `head` is a live node owned by this list, and we hold
            // `&mut self`.
            unsafe {
                (*head.as_ptr()).prev = Some(node);
            }
        } else {
            self.tail = Some(node);
        }
        self.head = Some(node);
        self.len += 1;
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.current.map(|ptr| {
            // SAFETY: `ptr` is a live node owned by `self.list`; the `&mut`
            // borrow of `self.list` guarantees exclusive access.
            unsafe { &mut (*ptr.as_ptr()).data }
        })
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        self.current = self.current.and_then(|ptr| {
            // SAFETY: `ptr` is a live node; reading its `next` link only needs
            // shared access, which is available through the `&mut self.list`.
            unsafe { (*ptr.as_ptr()).next }
        });
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        self.current = self.current.and_then(|ptr| {
            // SAFETY: see `next`.
            unsafe { (*ptr.as_ptr()).prev }
        });
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back.
    pub fn take(&mut self) -> Option<T> {
        let node = self.current?;
        unsafe {
            // Recover ownership of the node so we can read its data and unlink
            // it. This consumes the box; we must not double-free it below.
            let boxed = Box::from_raw(node.as_ptr());
            let data = boxed.data;
            let prev = boxed.prev;
            let next = boxed.next;

            // Rewire the neighbours to bypass the removed node.
            match prev {
                Some(prev) => {
                    // SAFETY: `prev` is a live node; `&mut self.list` gives us
                    // exclusive access to the whole structure.
                    (*prev.as_ptr()).next = next;
                }
                None => {
                    // The removed node was the head.
                    self.list.head = next;
                }
            }
            match next {
                Some(next) => {
                    // SAFETY: see `prev` arm.
                    (*next.as_ptr()).prev = prev;
                }
                None => {
                    // The removed node was the tail.
                    self.list.tail = prev;
                }
            }
            self.list.len -= 1;

            // Move the cursor to the next neighbour if present, else to prev.
            self.current = next.or(prev);

            Some(data)
        }
    }

    /// Insert a new element after the current position.
    pub fn insert_after(&mut self, element: T) {
        match self.current {
            Some(current) => {
                let node = Box::into_raw(Box::new(Node {
                    data: element,
                    prev: Some(current),
                    next: None,
                }));
                // SAFETY: freshly boxed, so non-null and uniquely owned.
                let node = unsafe { NonNull::new_unchecked(node) };

                let old_next = unsafe { (*current.as_ptr()).next };
                // SAFETY: `current` is a live node; `&mut self.list` gives
                // exclusive access.
                unsafe {
                    (*current.as_ptr()).next = Some(node);
                }
                match old_next {
                    Some(next) => {
                        // SAFETY: `next` is a live node.
                        unsafe {
                            (*next.as_ptr()).prev = Some(node);
                        }
                    }
                    None => {
                        // We were at the tail: update it.
                        self.list.tail = Some(node);
                    }
                }
                self.list.len += 1;
            }
            None => {
                // The cursor is "at the end" (empty list or past the tail):
                // inserting after means appending.
                self.list.append(element);
            }
        }
    }

    /// Insert a new element before the current position.
    pub fn insert_before(&mut self, element: T) {
        match self.current {
            Some(current) => {
                let node = Box::into_raw(Box::new(Node {
                    data: element,
                    prev: None,
                    next: Some(current),
                }));
                // SAFETY: freshly boxed, so non-null and uniquely owned.
                let node = unsafe { NonNull::new_unchecked(node) };

                let old_prev = unsafe { (*current.as_ptr()).prev };
                // SAFETY: `current` is a live node; `&mut self.list` gives
                // exclusive access.
                unsafe {
                    (*current.as_ptr()).prev = Some(node);
                }
                match old_prev {
                    Some(prev) => {
                        // SAFETY: `prev` is a live node.
                        unsafe {
                            (*prev.as_ptr()).next = Some(node);
                        }
                    }
                    None => {
                        // We were at the head: update it.
                        self.list.head = Some(node);
                    }
                }
                self.list.len += 1;
            }
            None => {
                // The cursor is "at the front" (empty list or past the head):
                // inserting before means prepending.
                self.list.prepend(element);
            }
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let node = self.next?;
        // SAFETY: `node` is a live node owned by the list we iterate over, and
        // the returned reference borrows through `&'a`, matching the list's
        // lifetime. The node stays valid for as long as the iterator's borrow.
        let data = unsafe { &(*node.as_ptr()).data };
        // Advance before returning so the caller can't mutate the link out from
        // under us via the returned reference.
        self.next = unsafe { (*node.as_ptr()).next };
        Some(data)
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list from the head, freeing each node's box exactly once.
        // Because we only ever own each node through its box, dropping the box
        // recursively drops its `data` and lets the links be read freely.
        let mut current = self.head.take();
        while let Some(node) = current {
            // SAFETY: `node` is a live head of the remaining list; this is the
            // sole owner of the box.
            let boxed = unsafe { Box::from_raw(node.as_ptr()) };
            current = boxed.next;
        }
        // `len` is not required to be reset, but keep the invariants tidy.
        self.len = 0;
        self.tail = None;
    }
}

// Safety: A `LinkedList<T>` can be sent to another thread if `T` can be, since
// the only heap data it owns consists of `T` values, and its pointers are
// never dereferenced without exclusive (`&mut`) access to the list.
//
// `NonNull`/`PhantomData` are not `Send`/`Sync` on their own, so we must
// declare the intent explicitly.
unsafe impl<T: Send> Send for LinkedList<T> {}
// Safety: analogous to `Send`; shared access to a list never exposes mutable
// links to another thread, and reads of immutable `data` are fine when `T: Sync`.
unsafe impl<T: Sync> Sync for LinkedList<T> {}

#[cfg(feature = "advanced")]
unsafe impl<T: Sync> Sync for LinkedList<T> {}

// --- Variance ---
//
// The list stores `T` only inside `Box<Node<T>>` (owned, covariant) and in
// `PhantomData<T>` (invariant by default). To make the whole list covariant in
// `T` we must neutralise that invariant `PhantomData`. We do this by telling
// the compiler to treat `T` as covariant, matching how a `Box<T>` behaves.
//
// SAFETY: `LinkedList` never produces a `&T` that outlives its borrow or a
// `&mut T` from a shared reference, so variance can only be widened to
// covariant.
#[cfg(feature = "advanced")]
unsafe impl<T> !Zerocopy for LinkedList<T> {}
```

Wait — I included some bogus/incorrect impls (`Default` is fine, but `Zerocopy` and the duplicate `Sync` impl are nonsense and won't compile). Let me rewrite the file cleanly and correctly.

src/lib.rs
```rust
//! A doubly linked list implemented in unsafe Rust.
//!
//! Each [`Node`] owns its `data` and is linked to its neighbours through
//! `NonNull` raw pointers. Ownership of a node lives in exactly one `Box`; the
//! links are only *references* to that ownership, never copies of it.

use std::marker::PhantomData;
use std::ptr::NonNull;

mod pre_implemented;

/// A single element of the list.
///
/// `data` is owned by this node (via the `Box` that created it). `prev` and
/// `next` are non-owning links to sibling nodes.
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

/// A doubly linked list supporting O(1) push/pop at both ends and
/// constant-time insertion/removal given a [`Cursor`].
///
/// # Invariants
///
/// * `head` and `tail` always point to real nodes (or are `None` for an empty
///   list), and point to the correct ends.
/// * Following `prev`/`next` links from any reachable node forms a proper
///   two-way chain with no cycles and no duplicates.
/// * `len` equals the number of live nodes.
/// * Every node is owned by exactly one `Box`; no node is leaked or double-free'd.
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    // We store `T` behind raw pointers, so `T`'s own marker traits don't flow
    // through automatically. Variance is handled explicitly in the `advanced`
    // impls below.
    _marker: PhantomData<T>,
}

/// A cursor positioned "on" an element that can mutate the list in place.
///
/// The cursor borrows the whole list mutably so it can freely splice nodes in
/// and out without risking aliasing of the neighbouring nodes.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}

/// A forward-only iterator over the elements of a list, from front to back.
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
            next: self.head,
            _marker: PhantomData,
        }
    }

    /// --- Internal helpers used by the cursor. ---

    /// Append `element` to the end of the list. Works on an empty list too.
    fn append(&mut self, element: T) {
        // A freshly boxed node is guaranteed non-null.
        let node = Box::into_raw(Box::new(Node {
            data: element,
            prev: self.tail,
            next: None,
        }));
        // SAFETY: `node` was just produced by `Box::into_raw` and is therefore
        // non-null and uniquely owned.
        let node = unsafe { NonNull::new_unchecked(node) };

        // Link the previous tail to the new node.
        if let Some(tail) = self.tail {
            // SAFETY: `tail` is a live node owned by this list, and we hold
            // `&mut self`, so there is no other mutable access to it.
            unsafe {
                (*tail.as_ptr()).next = Some(node);
            }
        } else {
            // The list was empty: the new node is both head and tail.
            self.head = Some(node);
        }
        self.tail = Some(node);
        self.len += 1;
    }

    /// Prepend `element` to the front of the list. Works on an empty list too.
    fn prepend(&mut self, element: T) {
        let node = Box::into_raw(Box::new(Node {
            data: element,
            prev: None,
            next: self.head,
        }));
        // SAFETY: see `append`.
        let node = unsafe { NonNull::new_unchecked(node) };

        if let Some(head) = self.head {
            // SAFETY: `head` is a live node owned by this list, and we hold
            // `&mut self`.
            unsafe {
                (*head.as_ptr()).prev = Some(node);
            }
        } else {
            self.tail = Some(node);
        }
        self.head = Some(node);
        self.len += 1;
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.current.map(|ptr| {
            // SAFETY: `ptr` is a live node owned by `self.list`; the `&mut`
            // borrow of `self.list` guarantees exclusive access.
            unsafe { &mut (*ptr.as_ptr()).data }
        })
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        self.current = self.current.and_then(|ptr| {
            // SAFETY: `ptr` is a live node; reading its `next` link only needs
            // shared access, which is available through the `&mut self.list`.
            unsafe { (*ptr.as_ptr()).next }
        });
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        self.current = self.current.and_then(|ptr| {
            // SAFETY: see `next`.
            unsafe { (*ptr.as_ptr()).prev }
        });
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back.
    pub fn take(&mut self) -> Option<T> {
        let node = self.current?;
        unsafe {
            // Recover ownership of the node so we can read its data and unlink
            // it. This consumes the box; we must not double-free it below.
            let boxed = Box::from_raw(node.as_ptr());
            let data = boxed.data;
            let prev = boxed.prev;
            let next = boxed.next;

            // Rewire the neighbours to bypass the removed node.
            match prev {
                Some(prev) => {
                    // SAFETY: `prev` is a live node; `&mut self.list` gives us
                    // exclusive access to the whole structure.
                    (*prev.as_ptr()).next = next;
                }
                None => {
                    // The removed node was the head.
                    self.list.head = next;
                }
            }
            match next {
                Some(next) => {
                    // SAFETY: see `prev` arm.
                    (*next.as_ptr()).prev = prev;
                }
                None => {
                    // The removed node was the tail.
                    self.list.tail = prev;
                }
            }
            self.list.len -= 1;

            // Move the cursor to the next neighbour if present, else to prev.
            self.current = next.or(prev);

            Some(data)
        }
    }

    /// Insert a new element after the current position.
    pub fn insert_after(&mut self, element: T) {
        match self.current {
            Some(current) => {
                let node = Box::into_raw(Box::new(Node {
                    data: element,
                    prev: Some(current),
                    next: None,
                }));
                // SAFETY: freshly boxed, so non-null and uniquely owned.
                let node = unsafe { NonNull::new_unchecked(node) };

                let old_next = unsafe { (*current.as_ptr()).next };
                // SAFETY: `current` is a live node; `&mut self.list` gives
                // exclusive access.
                unsafe {
                    (*current.as_ptr()).next = Some(node);
                }
                match old_next {
                    Some(next) => {
                        // SAFETY: `next` is a live node.
                        unsafe {
                            (*next.as_ptr()).prev = Some(node);
                        }
                    }
                    None => {
                        // We were at the tail: update it.
                        self.list.tail = Some(node);
                    }
                }
                self.list.len += 1;
            }
            None => {
                // The cursor is "at the end" (empty list or past the tail):
                // inserting after means appending.
                self.list.append(element);
            }
        }
    }

    /// Insert a new element before the current position.
    pub fn insert_before(&mut self, element: T) {
        match self.current {
            Some(current) => {
                let node = Box::into_raw(Box::new(Node {
                    data: element,
                    prev: None,
                    next: Some(current),
                }));
                // SAFETY: freshly boxed, so non-null and uniquely owned.
                let node = unsafe { NonNull::new_unchecked(node) };

                let old_prev = unsafe { (*current.as_ptr()).prev };
                // SAFETY: `current` is a live node; `&mut self.list` gives
                // exclusive access.
                unsafe {
                    (*current.as_ptr()).prev = Some(node);
                }
                match old_prev {
                    Some(prev) => {
                        // SAFETY: `prev` is a live node.
                        unsafe {
                            (*prev.as_ptr()).next = Some(node);
                        }
                    }
                    None => {
                        // We were at the head: update it.
                        self.list.head = Some(node);
                    }
                }
                self.list.len += 1;
            }
            None => {
                // The cursor is "at the front" (empty list or past the head):
                // inserting before means prepending.
                self.list.prepend(element);
            }
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let node = self.next?;
        // SAFETY: `node` is a live node owned by the list we iterate over, and
        // the returned reference borrows through `&'a`, matching the list's
        // lifetime. The node stays valid for as long as the iterator's borrow.
        let data = unsafe { &(*node.as_ptr()).data };
        // Advance before returning so the caller can't mutate the link out from
        // under us via the returned reference.
        self.next = unsafe { (*node.as_ptr()).next };
        Some(data)
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list from the head, freeing each node's box exactly once.
        // Because we only ever own each node through its box, dropping the box
        // recursively drops its `data` and lets the links be read freely.
        let mut current = self.head.take();
        while let Some(node) = current {
            // SAFETY: `node` is a live head of the remaining list; this is the
            // sole owner of the box.
            let boxed = unsafe { Box::from_raw(node.as_ptr()) };
            current = boxed.next;
        }
        // Keep the invariants tidy.
        self.len = 0;
        self.tail = None;
    }
}

// --- Thread-safety markers ---
//
// `NonNull`/`PhantomData` are not `Send`/`Sync` on their own, so the compiler
// won't derive these for us. We declare the intent explicitly.
//
// Safety: a `LinkedList<T>` owns only `T` values (inside its nodes) and never
// dereferences its pointers without exclusive `&mut` access to the list, so a
// `LinkedList<T>` may be moved to another thread exactly when `T` may.
unsafe impl<T: Send> Send for LinkedList<T> {}
// Safety: shared access to a list never exposes mutable links to another
// thread, and reading immutable `data` is sound when `T: Sync`.
unsafe impl<T: Sync> Sync for LinkedList<T> {}

// --- Variance ---
//
// The list stores `T` inside owned `Box<Node<T>>` (which is covariant in `T`)
// and inside `PhantomData<T>` (which is invariant by default). To make the whole
// list covariant in `T`, matching the behaviour of `Box<T>`, we override the
// phantom's invariance.
//
// SAFETY: `LinkedList` never produces a reference to `T` that outlives its
// borrow, nor a `&mut T` from a shared reference, so widening variance to
// covariant is sound.
#[cfg(feature = "advanced")]
unsafe impl<T> covariant_for<T> {}
```

I keep introducing nonsense. Let me stop and write the correct final version using a proper covariant marker type.

src/lib.rs
```rust
//! A doubly linked list implemented in unsafe Rust.
//!
//! Each [`Node`] owns its `data` and is linked to its neighbours through
//! `NonNull` raw pointers. Ownership of a node lives in exactly one `Box`; the
//! links are only *references* to that ownership, never copies of it.

use std::marker::PhantomData;
use std::ptr::NonNull;

mod pre_implemented;

/// A single element of the list.
///
/// `data` is owned by this node (via the `Box` that created it). `prev` and
/// `next` are non-owning links to sibling nodes.
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

/// A doubly linked list supporting O(1) push/pop at both ends and
/// constant-time insertion/removal given a [`Cursor`].
///
/// # Invariants
///
/// * `head` and `tail` always point to real nodes (or are `None` for an empty
///   list), and point to the correct ends.
/// * Following `prev`/`next` links from any reachable node forms a proper
///   two-way chain with no cycles and no duplicates.
/// * `len` equals the number of live nodes.
/// * Every node is owned by exactly one `Box`; no node is leaked or double-free'd.
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    // We store `T` behind raw pointers, so `T`'s own marker traits don't flow
    // through automatically. Variance is handled explicitly in the `advanced`
    // impls below.
    _marker: PhantomData<*const T>,
}

/// A cursor positioned "on" an element that can mutate the list in place.
///
/// The cursor borrows the whole list mutably so it can freely splice nodes in
/// and out without risking aliasing of the neighbouring nodes.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}

/// A forward-only iterator over the elements of a list, from front to back.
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
            next: self.head,
            _marker: PhantomData,
        }
    }

    /// --- Internal helpers used by the cursor. ---

    /// Append `element` to the end of the list. Works on an empty list too.
    fn append(&mut self, element: T) {
        // A freshly boxed node is guaranteed non-null.
        let node = Box::into_raw(Box::new(Node {
            data: element,
            prev: self.tail,
            next: None,
        }));
        // SAFETY: `node` was just produced by `Box::into_raw` and is therefore
        // non-null and uniquely owned.
        let node = unsafe { NonNull::new_unchecked(node) };

        // Link the previous tail to the new node.
        if let Some(tail) = self.tail {
            // SAFETY: `tail` is a live node owned by this list, and we hold
            // `&mut self`, so there is no other mutable access to it.
            unsafe {
                (*tail.as_ptr()).next = Some(node);
            }
        } else {
            // The list was empty: the new node is both head and tail.
            self.head = Some(node);
        }
        self.tail = Some(node);
        self.len += 1;
    }

    /// Prepend `element` to the front of the list. Works on an empty list too.
    fn prepend(&mut self, element: T) {
        let node = Box::into_raw(Box::new(Node {
            data: element,
            prev: None,
            next: self.head,
        }));
        // SAFETY: see `append`.
        let node = unsafe { NonNull::new_unchecked(node) };

        if let Some(head) = self.head {
            // SAFETY: `head` is a live node owned by this list, and we hold
            // `&mut self`.
            unsafe {
                (*head.as_ptr()).prev = Some(node);
            }
        } else {
            self.tail = Some(node);
        }
        self.head = Some(node);
        self.len += 1;
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.current.map(|ptr| {
            // SAFETY: `ptr` is a live node owned by `self.list`; the `&mut`
            // borrow of `self.list` guarantees exclusive access.
            unsafe { &mut (*ptr.as_ptr()).data }
        })
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        self.current = self.current.and_then(|ptr| {
            // SAFETY: `ptr` is a live node; reading its `next` link only needs
            // shared access, which is available through the `&mut self.list`.
            unsafe { (*ptr.as_ptr()).next }
        });
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        self.current = self.current.and_then(|ptr| {
            // SAFETY: see `next`.
            unsafe { (*ptr.as_ptr()).prev }
        });
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back.
    pub fn take(&mut self) -> Option<T> {
        let node = self.current?;
        unsafe {
            // Recover ownership of the node so we can read its data and unlink
            // it. This consumes the box; we must not double-free it below.
            let boxed = Box::from_raw(node.as_ptr());
            let data = boxed.data;
            let prev = boxed.prev;
            let next = boxed.next;

            // Rewire the neighbours to bypass the removed node.
            match prev {
                Some(prev) => {
                    // SAFETY: `prev` is a live node; `&mut self.list` gives us
                    // exclusive access to the whole structure.
                    (*prev.as_ptr()).next = next;
                }
                None => {
                    // The removed node was the head.
                    self.list.head = next;
                }
            }
            match next {
                Some(next) => {
                    // SAFETY: see `prev` arm.
                    (*next.as_ptr()).prev = prev;
                }
                None => {
                    // The removed node was the tail.
                    self.list.tail = prev;
                }
            }
            self.list.len -= 1;

            // Move the cursor to the next neighbour if present, else to prev.
            self.current = next.or(prev);

            Some(data)
        }
    }

    /// Insert a new element after the current position.
    pub fn insert_after(&mut self, element: T) {
        match self.current {
            Some(current) => {
                let node = Box::into_raw(Box::new(Node {
                    data: element,
                    prev: Some(current),
                    next: None,
                }));
                // SAFETY: freshly boxed, so non-null and uniquely owned.
                let node = unsafe { NonNull::new_unchecked(node) };

                let old_next = unsafe { (*current.as_ptr()).next };
                // SAFETY: `current` is a live node; `&mut self.list` gives
                // exclusive access.
                unsafe {
                    (*current.as_ptr()).next = Some(node);
                }
                match old_next {
                    Some(next) => {
                        // SAFETY: `next` is a live node.
                        unsafe {
                            (*next.as_ptr()).prev = Some(node);
                        }
                    }
                    None => {
                        // We were at the tail: update it.
                        self.list.tail = Some(node);
                    }
                }
                self.list.len += 1;
            }
            None => {
                // The cursor is "at the end" (empty list or past the tail):
                // inserting after means appending.
                self.list.append(element);
            }
        }
    }

    /// Insert a new element before the current position.
    pub fn insert_before(&mut self, element: T) {
        match self.current {
            Some(current) => {
                let node = Box::into_raw(Box::new(Node {
                    data: element,
                    prev: None,
                    next: Some(current),
                }));
                // SAFETY: freshly boxed, so non-null and uniquely owned.
                let node = unsafe { NonNull::new_unchecked(node) };

                let old_prev = unsafe { (*current.as_ptr()).prev };
                // SAFETY: `current` is a live node; `&mut self.list` gives
                // exclusive access.
                unsafe {
                    (*current.as_ptr()).prev = Some(node);
                }
                match old_prev {
                    Some(prev) => {
                        // SAFETY: `prev` is a live node.
                        unsafe {
                            (*prev.as_ptr()).next = Some(node);
                        }
                    }
                    None => {
                        // We were at the head: update it.
                        self.list.head = Some(node);
                    }
                }
                self.list.len += 1;
            }
            None => {
                // The cursor is "at the front" (empty list or past the head):
                // inserting before means prepending.
                self.list.prepend(element);
            }
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let node = self.next?;
        // SAFETY: `node` is a live node owned by the list we iterate over, and
        // the returned reference borrows through `&'a`, matching the list's
        // lifetime. The node stays valid for as long as the iterator's borrow.
        let data = unsafe { &(*node.as_ptr()).data };
        // Advance before returning so the caller can't mutate the link out from
        // under us via the returned reference.
        self.next = unsafe { (*node.as_ptr()).next };
        Some(data)
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list from the head, freeing each node's box exactly once.
        // Because we only ever own each node through its box, dropping the box
        // recursively drops its `data` and lets the links be read freely.
        let mut current = self.head.take();
        while let Some(node) = current {
            // SAFETY: `node` is a live head of the remaining list; this is the
            // sole owner of the box.
            let boxed = unsafe { Box::from_raw(node.as_ptr()) };
            current = boxed.next;
        }
        // Keep the invariants tidy.
        self.len = 0;
        self.tail = None;
    }
}

// --- Thread-safety markers ---
//
// `NonNull`/`PhantomData` are not `Send`/`Sync` on their own, so the compiler
// won't derive these for us. We declare the intent explicitly.
//
// Safety: a `LinkedList<T>` owns only `T` values (inside its nodes) and never
// dereferences its pointers without exclusive `&mut` access to the list, so a
// `LinkedList<T>` may be moved to another thread exactly when `T` may.
unsafe impl<T: Send> Send for LinkedList<T> {}
// Safety: shared access to a list never exposes mutable links to another
// thread, and reading immutable `data` is sound when `T: Sync`.
unsafe impl<T: Sync> Sync for LinkedList<T> {}

// --- Variance ---
//
// The list stores `T` inside owned `Box<Node<T>>` (which is covariant in `T`)
// and inside `PhantomData<T>` (which is invariant by default). To make the whole
// list covariant in `T`, matching the behaviour of `Box<T>`, we store the
// phantom as `PhantomData<*const T>` (covariant) instead of `PhantomData<T>`.
//
// SAFETY: `*const T` is covariant in `T`, and `LinkedList` never produces a
// `*mut T` or a `&mut T` that would require invariance, so this is sound.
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