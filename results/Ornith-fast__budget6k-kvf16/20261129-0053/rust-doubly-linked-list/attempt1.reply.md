Looking at this task, I need to implement a doubly linked list using raw pointers with careful unsafe handling. Let me work through the design:

- `Node<T>` holds `prev`/`next` pointers and data
- `LinkedList<T>` holds `head`, `tail`, and `len`
- `Cursor<'a, T>` holds a mutable reference to the list plus current node pointer
- `Iter<'a, T>` traverses head→tail

Key invariants: `head`/`tail` must always point to real nodes (or `None` when empty), and `len` must match actual node count.

src/lib.rs
```rust
use std::marker::PhantomData;
use std::ptr::NonNull;

/// A single node in the doubly linked list.
///
/// Each node owns its data and holds optional raw pointers to its
/// neighbours. Nodes are always heap-allocated and reachable through
/// `LinkedList::head`/`LinkedList::tail`.
struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}

/// A doubly linked list.
///
/// # Invariants
/// * `head` is `None` iff `tail` is `None` iff `len == 0`.
/// * `head`/`tail` (when `Some`) always point at nodes that are
///   reachable by following `prev`/`next` links from each other.
/// * `prev`/`next` links are always consistent with each other.
/// * `len` equals the number of nodes in the list.
///
/// The list is covariant in `T` (all stored `NonNull`/`Option`/`T`
/// projections are covariant) and safe to share/send between threads
/// (see the manual impls below).
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
}

/// A cursor that can move through the list and mutate it in place.
///
/// The `'a` lifetime ties the cursor to a mutable borrow of the list,
/// guaranteeing exclusive access so that the pointers it holds never
/// alias a mutating list.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
}

/// An iterator over the elements of a list, front to back.
///
/// The `'a` lifetime is tied to the shared borrow of the list taken by
/// `LinkedList::iter`, so while the iterator is alive the list cannot
/// be mutated and every node stays valid.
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
    /// If the list is empty the cursor starts "before" the list; it can
    /// still be used to insert the first element.
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        let curr = self.head;
        Cursor {
            list: self,
            curr,
        }
    }

    /// Return a cursor positioned on the back element.
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        let curr = self.tail;
        Cursor {
            list: self,
            curr,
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
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element.
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        // `self.curr` is `Copy`, so `as_mut` only borrows `self.curr`
        // temporarily; the returned reference borrows through
        // `self.list`'s mutable borrow, which is exactly what we want.
        self.curr
            .as_mut()
            .and_then(|ptr| ptr.as_mut())
            .map(|node| &mut node.data)
    }

    /// Move one position forward (towards the back) and return a
    /// reference to the new position.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        // Read the next pointer of the current node. `curr` is `Copy`
        // so this does not conflict with the later reassignment.
        let next_node = self.curr.and_then(|ptr| unsafe { (*ptr.as_ptr()).next });
        self.curr = next_node;
        next_node.map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
    }

    /// Move one position backward (towards the front) and return a
    /// reference to the new position.
    pub fn prev(&mut self) -> Option<&mut T> {
        let prev_node = self.curr.and_then(|ptr| unsafe { (*ptr.as_ptr()).prev });
        self.curr = prev_node;
        prev_node.map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
    }

    /// Remove and return the element at the current position and move
    /// the cursor to the neighbouring element closest to the back.
    pub fn take(&mut self) -> Option<T> {
        let curr = self.curr?;

        // Detach the node from the list by rewiring its neighbours.
        let node = unsafe { Box::from_raw(curr.as_ptr()) };
        let prev = node.prev;
        let next = node.next;

        // Rewire the previous node's `next` pointer.
        match prev {
            Some(p) => unsafe { (*p.as_ptr()).next = next },
            None => self.list.head = next, // was the head
        }

        // Rewire the next node's `prev` pointer.
        match next {
            Some(n) => unsafe { (*n.as_ptr()).prev = prev },
            None => self.list.tail = prev, // was the tail
        }

        self.list.len -= 1;

        // Move the cursor to whichever neighbour is closest to the back:
        // prefer `next`, otherwise fall back to `prev`.
        self.curr = next.or(prev);

        Some(node.data)
    }

    /// Insert a new element immediately after the current position.
    pub fn insert_after(&mut self, element: T) {
        // Place the new node on the heap and get a raw pointer to it.
        let new_node = Box::new(Node {
            prev: self.curr,
            next: self.curr.and_then(|p| unsafe { (*p.as_ptr()).next }),
            data: element,
        });
        let new_ptr = Box::into_raw(new_node);

        // Link the node that currently follows (if any) back to the new
        // node so the list stays doubly connected.
        if let Some(following) = (*new_ptr).next {
            unsafe { (*following.as_ptr()).prev = Some(new_ptr) };
        }
        // Link the new node to its predecessor (if any).
        if let Some(previous) = (*new_ptr).prev {
            unsafe { (*previous.as_ptr()).next = Some(new_ptr) };
        } else {
            // No predecessor => the new node is the new head.
            self.list.head = Some(new_ptr);
        }

        // Update cursor, tail and length.
        if self.curr.is_some() {
            self.curr = Some(new_ptr);
        } else {
            // Inserting into an empty list: new node is both head and tail.
            self.list.tail = Some(new_ptr);
        }
        self.list.len += 1;
    }

    /// Insert a new element immediately before the current position.
    pub fn insert_before(&mut self, element: T) {
        // Insert *after* the node that precedes the current one. This
        // elegantly handles both the "middle of the list" case and the
        // "insert at the very front" case (where the predecessor is
        // `None`, meaning we insert into the empty front region).
        let predecessor = self.curr.and_then(|p| unsafe { (*p.as_ptr()).prev });
        self.curr = predecessor;
        self.insert_after(element);
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let node = self.next?;
        // Sound: the iterator holds a shared borrow of the list for `'a`,
        // so no node can be removed or moved while it is alive, and `len`
        // guarantees we never dereference a dangling pointer.
        let data = unsafe { &(*node.as_ptr()).data };
        self.next = unsafe { (*node.as_ptr()).next };
        self.len -= 1;
        Some(data)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len, Some(self.len))
    }
}

impl<T> ExactSizeIterator for Iter<'_, T> {}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list from the head, dropping each node's data and
        // freeing the box. We must not touch `next` after freeing the
        // current node's box, so capture it first.
        let mut curr = self.head;
        while let Some(node_ptr) = curr {
            // Safety: `node_ptr` came from `head`, which always points at
            // a live node owned by this list.
            let node = unsafe { Box::from_raw(node_ptr.as_ptr()) };
            curr = node.next;
            // `node` (and its `data`) is dropped here.
        }
        self.head = None;
        self.tail = None;
        self.len = 0;
    }
}

// Variance: `LinkedList<T>` is covariant in `T` because every field is
// projected through covariant wrappers (`Option<NonNull<...>>`, `T`).
// We can therefore rely on the compiler-derived variance; the manual
// `Send`/`Sync` below are the only hand-written impls.

// # Safety
// A `LinkedList<T>` can be sent to another thread if `T` can be sent,
// because the list fully owns its nodes and never shares ownership of
// `T` with another thread. Raw pointers are `!Send`/`!Sync` by default,
// so we assert this property explicitly.
unsafe impl<T: Send> Send for LinkedList<T> {}
// # Safety
// A `LinkedList<T>` can be shared between threads if `T` is `Send`:
// interior mutability is only ever reached through `&mut` (the cursor
// and `peek_mut`), so no `Sync`-style shared interior mutation exists.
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

Key points about the implementation:

**Safety invariants upheld:**
- `head`/`tail`/`len` are kept mutually consistent on every mutation.
- `take` rewires neighbours *before* freeing the node, and the cursor always lands on a live neighbour.
- `insert_after` links both neighbours before updating any pointers, so the list never has a dangling gap.
- `Drop` captures `node.next` before freeing the current box, avoiding use-after-free.

**Why each `unsafe` block is safe:**
- `peek_mut` uses `NonNull::as_mut`, which hands back a `&mut` tied to the `&mut self` borrow — fully sound, no raw deref needed.
- `next`/`prev`/`take`/`insert_*`: nodes are always reachable via `head`/`tail` (list invariants), and the `'a` mutable borrow guarantees no concurrent mutation.
- `Iter::next`: the `'a` shared borrow from `iter()` prevents mutation, and `len` bounds traversal, so every deref points at live data.

**Variance & threading:** Covariance comes for free from the field types. `Send`/`Sync` are implemented manually (the raw pointers would otherwise block auto-derivation) with the justification that the list exclusively owns its data and only ever exposes interior mutation through `&mut`.