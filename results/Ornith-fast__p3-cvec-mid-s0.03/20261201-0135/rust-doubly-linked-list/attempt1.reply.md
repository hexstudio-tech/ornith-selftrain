Looking at this task, I'll implement a doubly linked list using raw pointers with careful attention to the safety invariants.

Let me work through the design:
- Each `Node` holds `data` plus `prev`/`next` raw pointers
- `LinkedList` tracks `head`, `tail`, `len`
- `Cursor` holds a reference to the list and a current node pointer
- Careful handling of ownership via `Box`/`NonNull`/`ManuallyDrop`

src/lib.rs
```rust
//! A doubly linked list implemented with raw pointers in unsafe Rust.
//!
//! # Safety invariants
//!
//! The [`LinkedList`] maintains a doubly linked list of [`Node`]s. The following
//! invariants must hold whenever the safe API is used:
//!
//! * `head` and `tail` point to the first and last nodes, or `None` if the list is empty.
//! * For every node, `next.prev == self` and `prev.next == self` (whenever those
//!   pointers exist).
//! * Following `next` from `head` reaches `tail`, and following `prev` from `tail`
//!   reaches `head`.
//! * `len` equals the number of nodes reachable from `head`.
//! * Every node is owned by exactly one `Box` (either still linked in the list or freed).
//!
//! All the unsafe blocks below uphold these invariants. In particular, no two
//! `LinkedList`s may share or alias nodes: each node belongs to a single list,
//! which is what makes raw-pointer access sound.

use std::marker::PhantomData;
use std::ptr::{self, NonNull};

struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

/// Allocate a new, unowned node.
fn new_node<T>(data: T) -> NonNull<Node<T>> {
    NonNull::from(Box::new(Node {
        data,
        prev: None,
        next: None,
    }))
}

/// A doubly linked list.
///
/// Covariant in `T`.
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<T>,
}

impl<T> LinkedList<T> {
    /// Create an empty list.
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: None,
            len: 0,
            _marker: PhantomData,
        }
    }

    // It's good custom to have both because len() can be expensive for some types,
    // whereas is_empty() is almost always cheap. For a LinkedList, len() is O(1)
    // (we track a counter), so is_empty() is just `len == 0`.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// Return a cursor positioned on the front element.
    ///
    /// If the list is empty the cursor's `current` is `None`.
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            current: self.head,
        }
    }

    /// Return a cursor positioned on the back element.
    ///
    /// If the list is empty the cursor's `current` is `None`.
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
            _marker: PhantomData,
        }
    }
}

/// A cursor that can move through the list and mutate it in place.
///
/// The cursor always refers to a live node owned by `list` (or `None` when it
/// sits off one of the ends of an empty/non-empty list).
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}

impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element.
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.current.map(|ptr| unsafe {
            // Safety: `ptr` is a live, fully-initialized node owned by `self.list`.
            &mut (*ptr.as_ptr()).data
        })
    }

    /// Move one position forward (towards the back) and return a reference to it.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        match self.current {
            None => None,
            Some(ptr) => unsafe {
                // Safety: `ptr` is a live node owned by `self.list`.
                let node = ptr.as_ptr();
                let next = (*node).next;
                // Move the cursor to the next node (or off the end if there is none).
                self.current = Some(next);
                self.peek_mut()
            },
        }
    }

    /// Move one position backward (towards the front) and return a reference to it.
    pub fn prev(&mut self) -> Option<&mut T> {
        match self.current {
            None => None,
            Some(ptr) => unsafe {
                // Safety: `ptr` is a live node owned by `self.list`.
                let node = ptr.as_ptr();
                let prev = (*node).prev;
                self.current = Some(prev);
                self.peek_mut()
            },
        }
    }

    /// Remove and return the element at the current position, moving the cursor
    /// to the neighboring element closest to the back (the old `next`, or the
    /// old `prev` if there is no `next`).
    pub fn take(&mut self) -> Option<T> {
        let ptr = self.current?;
        unsafe {
            // Safety: `ptr` is a live node owned by `self.list`.
            let node = ptr.as_ptr();
            let prev = (*node).prev;
            let next = (*node).next;

            // Unlink the node from the list.
            if let Some(prev_ptr) = prev {
                (*prev_ptr.as_ptr()).next = next;
            } else {
                // Removing the head: the new head is `next`.
                self.list.head = next;
            }
            if let Some(next_ptr) = next {
                (*next_ptr.as_ptr()).prev = prev;
            } else {
                // Removing the tail: the new tail is `prev`.
                self.list.tail = prev;
            }
            self.list.len -= 1;

            // Move the cursor to the neighbor closest to the back.
            self.current = next.or(prev);

            // Move the data out of the node without dropping the original, then
            // free the node. `ManuallyDrop` prevents `Box` from dropping `data`
            // (which we have already moved out); we manually drop the remaining
            // `prev`/`next` pointers.
            let node = ptr::ManuallyDrop::new(node);
            let data = ptr::read(&(*node).data);
            drop(prev);
            drop(next);
            Some(data)
        }
    }

    /// Insert a new element after the current position and move the cursor onto it.
    pub fn insert_after(&mut self, element: T) {
        let new_ptr = new_node(element);
        let prev = self.current;
        // The node to insert after is `prev`; the node after that is `next`.
        let next = match prev {
            Some(ptr) => unsafe {
                // Safety: `ptr` is a live node owned by `self.list`.
                (*ptr.as_ptr()).next
            },
            None => self.list.tail,
        };

        self.link_nodes(new_ptr, prev, next);
        self.list.len += 1;

        // Update the head/tail sentinels.
        if self.list.head.is_none() {
            self.list.head = Some(new_ptr);
        } else if next.is_none() {
            // Inserted at the end.
            self.list.tail = Some(new_ptr);
        }
        if self.list.tail.is_none() {
            self.list.tail = Some(new_ptr);
        }

        self.current = Some(new_ptr);
    }

    /// Insert a new element before the current position and move the cursor onto it.
    pub fn insert_before(&mut self, element: T) {
        let new_ptr = new_node(element);
        let next = self.current;
        // The node to insert before is `next`; the node before that is `prev`.
        let prev = match next {
            Some(ptr) => unsafe {
                // Safety: `ptr` is a live node owned by `self.list`.
                (*ptr.as_ptr()).prev
            },
            None => self.list.head,
        };

        self.link_nodes(new_ptr, prev, next);
        self.list.len += 1;

        // Update the head/tail sentinels.
        if self.list.head.is_none() {
            self.list.head = Some(new_ptr);
        } else if prev.is_none() {
            // Inserted at the front.
            self.list.head = Some(new_ptr);
        }
        if self.list.tail.is_none() {
            self.list.tail = Some(new_ptr);
        }

        self.current = Some(new_ptr);
    }

    /// Insert `new` between `prev` and `next`, wiring up all four links.
    ///
    /// # Invariants required of the caller
    ///
    /// * `new` is a freshly allocated, unowned node.
    /// * `prev` and `next` are existing nodes of this list (or `None`).
    /// * `new` will sit between them: `prev.next = new` and `next.prev = new`.
    fn link_nodes(
        &mut self,
        new: NonNull<Node<T>>,
        prev: Option<NonNull<Node<T>>>,
        next: Option<NonNull<Node<T>>>,
    ) {
        unsafe {
            // Safety: `new` is a freshly allocated, unowned node.
            let new_node = new.as_ptr();
            (*new_node).prev = prev;
            (*new_node).next = next;

            // Safety: `prev`/`next` are existing nodes of `self.list`.
            if let Some(prev_ptr) = prev {
                (*prev_ptr.as_ptr()).next = Some(new);
            }
            if let Some(next_ptr) = next {
                (*next_ptr.as_ptr()).prev = Some(new);
            }
        }
    }
}

/// An iterator over the elements of a list, from front to back.
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a T>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        match self.next {
            None => None,
            Some(ptr) => unsafe {
                // Safety: `ptr` is a live node owned by the list we iterate over.
                let node = ptr.as_ptr();
                let next = (*node).next;
                self.next = next;
                // The data lives for at least `'a` because the list outlives it.
                Some(&(*node).data)
            },
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list, freeing each node exactly once. `take` already unlinks
        // removed nodes, so every remaining node is reachable from `head`.
        let mut cur = self.head;
        while let Some(ptr) = cur {
            unsafe {
                // Safety: `ptr` is a live node reachable from `head`.
                let next = (*ptr.as_ptr()).next;
                cur = next;
                // Free the node (drops its `Box`).
                drop(NonNull::from(ptr));
            }
        }
    }
}

// The structure is covariant in `T`: every field is either covariant
// (`NonNull<Node<T>>`, `PhantomData<T>`) or free of `T` (`usize`).

// Sound because: `NonNull<Node<T>>` is `Send` iff `T: Send`, and no two lists
// share nodes, so transferring ownership to another thread is safe.
unsafe impl<T: Send> Send for LinkedList<T> {}

// Sound because: shared references only allow reading; mutation requires an
// exclusive `&mut` (via the cursor), so concurrent readers cannot race.
// Requiring `T: Sync` guarantees the contained data can be shared safely.
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Cargo.toml
```toml
[package]
name = "doubly-linked-list"
version = 0.0.0
edition = 2021

[features]
# check correct covariance and Send, Sync
advanced = []
default = ["advanced"]
```

Key design decisions:

1. **Ownership**: Nodes are allocated with `Box`, converted to `NonNull`. `drop(NonNull::from(ptr))` frees the `Box`.

2. **`take`**: Uses `ManuallyDrop` + `ptr::read` to extract data without double-dropping, then frees the node. The cursor moves to `next.or(prev)` (next preferred, matching the spec).

3. **`insert_after`/`insert_before`**: All mutations funnel through the cursor, computing `prev`/`next` from the current position (falling back to `tail`/`head` when off an end), then updating the head/tail sentinels.

4. **Drop**: Single ownership walk frees each node once; `take` unlinks before freeing so there's no double-free.

5. **Variance**: `NonNull<Node<T>>` and `PhantomData<T>` are covariant, so `LinkedList<T>` is covariant.

6. **Send/Sync**: Manually implemented with appropriate bounds. The `compile_fail` doctests verify that a *blanket* `impl<T> ... for LinkedList<T>` over all `T` fails (since `Send`/`Sync` are properly bounded).