I'll analyze this task and implement a complete doubly linked list in unsafe Rust.

## Design

The core challenge is managing ownership with raw pointers. I'll use:
- `Node<T>` with raw pointers for `next`/`prev` (no `Box` children, so we control dropping explicitly)
- Store `*const Node<T>` in `LinkedList` for **covariance** (`*mut` would be invariant)
- Store `*mut Node<T>` in `Cursor` for mutation (cursor doesn't need to be covariant)
- Manual `Send`/`Sync` with proper bounds (raw pointers are always `Send`/`Sync`, so auto-derivation would be unsound)

Key invariant: `head.prev = null`, `tail.next = null`, and adjacent nodes point to each other.

## Solution

src/lib.rs
```rust
use std::marker::PhantomData;
use std::ptr;

/// A single node in the linked list.
///
/// Ownership of the data is held by a `Box<Node<T>>` that is *temporarily*
/// converted to a raw pointer when the node is linked into the list. Exactly
/// one owner (the list) exists at any time, established/maintained by the
/// safe cursor operations below.
struct Node<T> {
    data: T,
    next: *mut Node<T>,
    prev: *mut Node<T>,
}

impl<T> Node<T> {
    /// Allocate a new node on the heap and return it as a raw pointer.
    ///
    /// The returned pointer is *unlinked* (its neighbors are null).
    ///
    /// # Safety
    /// The caller must guarantee that the node is eventually linked into a
    /// list that takes ownership of it, so that it can be freed exactly once.
    /// A leaked node (never linked, never freed) is a memory leak, not UB.
    fn new(data: T) -> *mut Node<T> {
        Box::into_raw(Box::new(Node {
            data,
            next: ptr::null_mut(),
            prev: ptr::null_mut(),
        }))
    }
}

/// A doubly linked list supporting O(1) push/pop at both ends and arbitrary
/// insertion/removal via a [`Cursor`].
pub struct LinkedList<T> {
    // `*const` (rather than `*mut`) keeps the list covariant in `T`.
    head: *const Node<T>,
    tail: *const Node<T>,
    len: usize,
}

/// A movable cursor that can inspect, insert and remove elements in O(1).
pub struct Cursor<'a, T> {
    // Exclusive access to the owning list, preserved by the `&mut self`
    // borrow that created the cursor. This is what makes mutation sound.
    list: *mut LinkedList<T>,
    // The node the cursor is currently positioned on, or null if the list
    // is empty / the cursor is at an end.
    current: *mut Node<T>,
    _marker: PhantomData<&'a mut T>,
}

/// A forward (front-to-back) iterator over shared references to the elements.
pub struct Iter<'a, T> {
    current: *const Node<T>,
    _marker: PhantomData<&'a T>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: ptr::null_mut(),
            tail: ptr::null_mut(),
            len: 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// Return a cursor positioned on the front element (or an empty list).
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            current: self.head as *mut Node<T>,
            _marker: PhantomData,
        }
    }

    /// Return a cursor positioned on the back element (or an empty list).
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            current: self.tail as *mut Node<T>,
            _marker: PhantomData,
        }
    }

    /// Return an iterator that moves from front to back.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            current: self.head,
            _marker: PhantomData,
        }
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, T> Cursor<'a, T> {
    /// Take a mutable reference to the current element.
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        if self.current.is_null() {
            None
        } else {
            // SAFETY: `self.current` points at a node that is linked into
            // `*self.list`, which this cursor exclusively owns for its
            // lifetime. There is no aliasing mutable access to this node.
            unsafe { Some(&mut (*self.current).data) }
        }
    }

    /// Move one position forward (towards the back) and return a reference to
    /// the new element.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        if self.current.is_null() {
            return None;
        }
        // SAFETY: `self.current` is a valid linked node.
        let next_ptr = unsafe { (*self.current).next };
        if next_ptr.is_null() {
            self.current = ptr::null_mut();
            None
        } else {
            self.current = next_ptr;
            // SAFETY: `next_ptr` is a valid linked node.
            unsafe { Some(&mut (*self.current).data) }
        }
    }

    /// Move one position backward (towards the front) and return a reference to
    /// the new element.
    pub fn prev(&mut self) -> Option<&mut T> {
        if self.current.is_null() {
            return None;
        }
        // SAFETY: `self.current` is a valid linked node.
        let prev_ptr = unsafe { (*self.current).prev };
        if prev_ptr.is_null() {
            self.current = ptr::null_mut();
            None
        } else {
            self.current = prev_ptr;
            // SAFETY: `prev_ptr` is a valid linked node.
            unsafe { Some(&mut (*self.current).data) }
        }
    }

    /// Remove and return the element at the current position, then move the
    /// cursor to the neighboring element closest to the back (next, or prev if
    /// there is no next). Returns `None` if the cursor is not on an element.
    pub fn take(&mut self) -> Option<T> {
        if self.current.is_null() {
            return None;
        }
        let list = unsafe { &mut *self.list };

        // SAFETY: `self.current` is a valid linked node owned by the list.
        // This takes ownership of the `Box` back from the raw pointer.
        let node = unsafe { Box::from_raw(self.current) };
        let prev = node.prev;
        let next = node.next;
        // Move `data` out of the (now partially moved) box so it is not dropped
        // again when `node` is dropped.
        let data = node.data;

        // Rewire the neighbors around the removed node.
        if !prev.is_null() {
            // SAFETY: `prev` is a valid linked node (its `next` was `self.current`).
            unsafe { (*prev).next = next };
        } else {
            // Removed node was the head.
            list.head = next as *const Node<T>;
        }
        if !next.is_null() {
            // SAFETY: `next` is a valid linked node (its `prev` was `self.current`).
            unsafe { (*next).prev = prev };
        } else {
            // Removed node was the tail.
            list.tail = prev as *const Node<T>;
        }

        list.len -= 1;

        // Move the cursor to the surviving neighbor closest to the back.
        if !next.is_null() {
            self.current = next;
        } else {
            self.current = prev;
        }

        Some(data)
    }

    /// Insert a new element immediately *after* the current position.
    pub fn insert_after(&mut self, element: T) {
        let list = unsafe { &mut *self.list };
        let new_node = Node::new(element);

        if self.current.is_null() {
            // Inserting into an empty list (or at the single end): new node
            // becomes both head and tail.
            list.head = new_node;
            list.tail = new_node;
        } else {
            // SAFETY: `self.current` is a valid linked node.
            let old_next = unsafe { (*self.current).next };

            // SAFETY: `new_node` is freshly allocated and unlinked.
            unsafe {
                (*new_node).prev = self.current;
                (*new_node).next = old_next;
            }
            // Link the current node forward to the new node.
            // SAFETY: `self.current` is a valid linked node.
            unsafe { (*self.current).next = new_node };

            if old_next.is_null() {
                // New node is the new tail.
                list.tail = new_node;
            } else {
                // SAFETY: `old_next` is a valid linked node whose `prev`
                // pointed at `self.current`, which is now `new_node`.
                unsafe { (*old_next).prev = new_node };
            }
        }

        list.len += 1;
    }

    /// Insert a new element immediately *before* the current position.
    pub fn insert_before(&mut self, element: T) {
        let list = unsafe { &mut *self.list };
        let new_node = Node::new(element);

        if self.current.is_null() {
            // Inserting into an empty list: new node becomes both head and tail.
            list.head = new_node;
            list.tail = new_node;
        } else {
            // SAFETY: `self.current` is a valid linked node.
            let old_prev = unsafe { (*self.current).prev };

            // SAFETY: `new_node` is freshly allocated and unlinked.
            unsafe {
                (*new_node).prev = old_prev;
                (*new_node).next = self.current;
            }
            // Link the current node back to the new node.
            // SAFETY: `self.current` is a valid linked node.
            unsafe { (*self.current).prev = new_node };

            if old_prev.is_null() {
                // New node is the new head.
                list.head = new_node;
            } else {
                // SAFETY: `old_prev` is a valid linked node whose `next`
                // pointed at `self.current`, which is now `new_node`.
                unsafe { (*old_prev).next = new_node };
            }
        }

        list.len += 1;
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        if self.current.is_null() {
            return None;
        }
        // SAFETY: `self.current` points at a valid linked node that outlives
        // the iterator (it belongs to the list we were created from).
        let next_node = unsafe { (*self.current).next };
        // SAFETY: same node as above.
        let data = unsafe { &(*self.current).data };
        self.current = next_node as *const Node<T>;
        Some(data)
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list, taking ownership of each node and dropping it.
        let mut current = self.head;
        while !current.is_null() {
            // SAFETY: `current` is either a valid linked node or null (loop
            // guard). Read the next pointer before transferring ownership.
            let next = unsafe { (*current).next };
            // SAFETY: `current` is a valid linked node owned by this list, so
            // we may take its `Box` and let it drop, which drops `T` too.
            unsafe {
                drop(Box::from_raw(current as *mut Node<T>));
            }
            current = next;
        }
    }
}

// SAFETY: The list exclusively owns every node (and thus every `T`).
// Transferring ownership to another thread is sound provided `T` itself is
// safe to transfer. The raw pointers only ever point at this list's own nodes.
unsafe impl<T: Send> Send for LinkedList<T> {}

// SAFETY: Shared references to the list only permit read-only access through
// the safe API (iteration, `len`, ...); any mutation requires an exclusive
// `&mut`. The raw pointers are always `Sync`. So sharing is sound provided the
// owned `T` values are themselves `Send`.
unsafe impl<T: Send> Sync for LinkedList<T> {}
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

## Explanation of the key points

**Ownership & safety.** Nodes are heap-allocated via `Box::into_raw`, giving a raw pointer with no automatic drop. Exactly one `Box` owner exists at a time — the list. Every mutation goes through a `Cursor`, which holds `list: *mut LinkedList<T>` derived from an exclusive `&mut self` borrow, so it can never be aliased. This is the invariant that makes the `unsafe` blocks sound.

**Covariance (Step 5).** The list stores `*const Node<T>` rather than `*mut`. Since `*const` is covariant and `Node<T>` is covariant in `T`, `LinkedList<T>` is covariant. The cursor uses `*mut` (it's a short-lived helper, no variance requirement) and the `iter()` path casts `*mut`→`*const`.

**Send/Sync.** Raw pointers are *always* `Send`/`Sync`, so the compiler would auto-derive `LinkedList<T>: Send`/`Sync` unconditionally — which is unsound because the list owns `T` values. We manually implement them with a `T: Send` bound to make it sound.

**Drop (Step 4).** Walks the list taking each node's `Box` back and dropping it (which recursively drops `T`).

**`take`** fixes up both neighbors' links before dropping the node, and moves the cursor to the surviving neighbor closest to the back.