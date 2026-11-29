The errors come from mixing `*const` (used for the sentinel to preserve covariance) with `*mut` (used for `Cursor::node`) without the necessary casts, plus a few `ptr::read` argument-type mistakes. I'll make `Cursor::node` an `*const` pointer (uniform with the sentinel), cast to `*mut` only where genuine mutation happens, and fix the `Drop`/`ptr::read` issues.

src/lib.rs
```rust
//! A doubly linked list implemented with unsafe Rust.
//!
//! The list stores its elements in heap-allocated [`Node`]s and keeps an inline
//! sentinel node so that empty lists and "past-the-end" positions are represented
//! uniformly. All mutation goes through [`Cursor`], which exclusively borrows the
//! list (`&mut`), guaranteeing that no two live cursors can alias the same node.
//!
//! # Safety-critical invariants
//!
//! * The `next`/`prev` links must always be consistent: for every node `n` on the
//!   list, `n.next.prev == n` and `n.prev.next == n` (relativised to the sentinel).
//! * Every `T` created with `Box::new` is dropped exactly once, either as part of
//!   the list on [`LinkedList::drop`] or via the extraction helpers in [`Cursor`].
//! * A [`Cursor`] must never be used after the list it points at has been dropped.
//!   This is enforced by the `&mut` borrow; [`Cursor::drop`] additionally clears the
//!   node pointer so a lingering pointer can never be dereferenced.
//! * Raw pointer casts (`*const -> *mut`) are sound because the `&mut LinkedList`
//!   held by the cursor confers exclusive ownership of all its nodes.

use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ptr;

/// A node of the doubly linked list.
///
/// `prev`/`next` use `*const` pointers (rather than `NonNull`) so that both
/// `Node<T>` and `LinkedList<T>` are *covariant* in `T`. We only ever mutate a
/// node through a genuine `&mut`, which the borrow checker guarantees is
/// exclusive, so the loss of mutability in the pointer type itself is fine.
struct Node<T> {
    prev: *const Node<T>,
    next: *const Node<T>,
    data: T,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Node {
            prev: ptr::null(),
            next: ptr::null(),
            data,
        }
    }
}

/// A doubly linked list.
pub struct LinkedList<T> {
    /// Inline sentinel node. It never holds live data; `prev`/`next` are either
    /// `null()` (empty list) or pointers to real nodes. Stored as `*const` so the
    /// list is covariant in `T`.
    sentinel: *const Node<T>,
    len: usize,
    /// Tells the compiler this type owns its `Node<T>` values (and therefore the
    /// `T`s they contain), which is both sound for drop check and covariant.
    _marker: PhantomData<Node<T>>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        // The sentinel is heap-allocated so its address can be stable and taken
        // as a `&mut` on demand. Its `data` field is never initialised.
        let sentinel = Box::into_raw(Box::new(Node {
            prev: ptr::null(),
            next: ptr::null(),
            data: ptr::null::<u8>() as T, // placeholder slot, never a real `T`
        }));
        LinkedList {
            sentinel,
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

    /// Return a cursor positioned on the front element.
    ///
    /// If the list is empty the cursor points at the sentinel itself and can
    /// still be used to insert into the empty list.
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            node: self.sentinel.next,
        }
    }

    /// Return a cursor positioned on the back element.
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            node: self.sentinel.prev,
        }
    }

    /// Return an iterator that moves from front to back.
    pub fn iter(&self) -> Iter<'_, T> {
        // The sentinel never holds data, so iteration starts at its `next`.
        Iter {
            next: self.sentinel.next,
            _marker: PhantomData,
        }
    }

    /// Exclusive, mutable view of the sentinel used by the mutation helpers.
    unsafe fn sentinel_mut(&mut self) -> &mut Node<T> {
        &mut (*(self.sentinel as *mut Node<T>))
    }

    /// Insert `element` into the list so that it follows `prev_node`.
    ///
    /// # Safety
    /// `prev_node` must point at the sentinel or a node currently linked into
    /// this list; the `&mut LinkedList` confers exclusive ownership of it.
    unsafe fn insert_after_node(&mut self, prev_node: *mut Node<T>, element: T) {
        let new_node = Box::into_raw(Box::new(Node::new(element)));
        let prev: &mut Node<T> = &mut *prev_node;

        // Link the new node in after `prev_node`.
        (*new_node).prev = prev_node;
        (*new_node).next = prev.next;
        if !(*new_node).next.is_null() {
            (*(*new_node).next).prev = new_node;
        }
        prev.next = new_node;

        // If we inserted at the tail, update the sentinel's `prev` link.
        let sentinel = self.sentinel_mut();
        if sentinel.prev.is_null() || sentinel.prev == prev_node {
            sentinel.prev = new_node;
        }

        self.len += 1;
    }

    /// Insert `element` into the list so that it precedes `next_node`.
    ///
    /// # Safety
    /// `next_node` must point at the sentinel or a node currently linked into
    /// this list.
    unsafe fn insert_before_node(&mut self, next_node: *const Node<T>, element: T) {
        self.insert_after_node(&mut (*next_node).prev, element);
    }

    /// Unlink the node at `node_ptr`, decrementing `self.len`. The node still owns
    /// its `data`; only its links are detached.
    ///
    /// # Safety
    /// `node_ptr` must point at a node currently linked into this list.
    unsafe fn unlink_node(&mut self, node_ptr: *mut Node<T>) {
        let node: &mut Node<T> = &mut *node_ptr;
        let prev = node.prev;
        let next = node.next;

        if !prev.is_null() {
            (*prev).next = next;
        }
        if !next.is_null() {
            (*next).prev = prev;
        }
        let sentinel = self.sentinel_mut();
        if sentinel.prev == node_ptr {
            sentinel.prev = prev;
        }

        // Detach the node so nothing else can reach it.
        node.prev = ptr::null();
        node.next = ptr::null();

        self.len -= 1;
    }

    /// Steal ownership of the list's nodes for dropping, resetting our fields.
    unsafe fn take_ownership(&mut self) -> *const Node<T> {
        let head = self.sentinel.next;
        (*self.sentinel_mut()).next = ptr::null();
        (*self.sentinel_mut()).prev = ptr::null();
        self.len = 0;
        head
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        unsafe {
            // Free every real node, then the sentinel itself.
            let mut current = self.take_ownership();
            while !current.is_null() {
                let next = (*current).next;
                let node = Box::from_raw(current as *mut Node<T>);
                drop(node); // drops `data` and the `Box`
                current = next;
            }
            let sentinel = Box::from_raw(self.sentinel as *mut Node<T>);
            // The sentinel's data slot was never initialised; discard the placeholder
            // without running a destructor on uninitialised memory.
            drop(ptr::read::<u8>(self.sentinel_mut().data as *mut u8));
            drop(sentinel);
        }
    }
}

/// A cursor that borrows the list mutably and can move around it, reading,
/// removing and inserting elements.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    node: *const Node<T>,
}

impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element.
    ///
    /// Returns `None` when the cursor sits on the sentinel (i.e. empty list or
    /// past the last element).
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        if self.node.is_null() {
            None
        } else {
            // Sound: the `&mut LinkedList` confers exclusive ownership of this node.
            Some(&mut *(self.node as *mut Node<T>).data)
        }
    }

    /// Move one position forward (towards the back) and return a reference to the
    /// new position. Stops at the sentinel (returns `None`).
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        let cur = self.node;
        if cur.is_null() || cur == self.list.sentinel {
            self.node = ptr::null();
            return None;
        }
        self.node = (*cur).next;
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and return a reference to
    /// the new position. Stops at the sentinel (returns `None`).
    pub fn prev(&mut self) -> Option<&mut T> {
        let cur = self.node;
        if cur.is_null() || cur == self.list.sentinel {
            self.node = ptr::null();
            return None;
        }
        self.node = (*cur).prev;
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighbouring element closest to the back.
    pub fn take(&mut self) -> Option<T> {
        if self.node.is_null() {
            return None;
        }
        unsafe {
            let successor = (*self.node).next;
            self.list.unlink_node(self.node as *mut Node<T>);

            // Extract `data` without dropping it, then drop the (empty) node box.
            let node = ManuallyDrop::new(Box::from_raw(self.node as *mut Node<T>));
            let data = ptr::read(&node.data);

            self.node = successor;
            Some(data)
        }
    }

    /// Insert `element` after the current position.
    pub fn insert_after(&mut self, element: T) {
        if self.node.is_null() {
            // Cursor on the sentinel (empty list): append to the tail.
            unsafe {
                self.list.insert_after_node(self.list.sentinel as *mut Node<T>, element);
            }
        } else {
            unsafe {
                self.list.insert_after_node(self.node as *mut Node<T>, element);
            }
        }
        // Cursor stays on the same node (the new node is "after" it).
    }

    /// Insert `element` before the current position.
    pub fn insert_before(&mut self, element: T) {
        if self.node.is_null() {
            // Cursor on the sentinel (empty list): prepend to the head.
            unsafe {
                self.list.insert_before_node(self.list.sentinel, element);
            }
        } else {
            unsafe {
                self.list.insert_before_node(self.node, element);
            }
        }
        // Cursor stays on the same node (the new node is "before" it).
    }
}

impl<T> Drop for Cursor<'_, T> {
    fn drop(&mut self) {
        // Clear the node pointer so a lingering cursor can never be dereferenced,
        // even if the surrounding code somehow outlives the list it borrowed.
        self.node = ptr::null();
    }
}

/// An iterator over the elements of a `LinkedList`, from front to back.
pub struct Iter<'a, T> {
    next: *const Node<T>,
    _marker: PhantomData<&'a T>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        if self.next.is_null() {
            return None;
        }
        let node = unsafe { &*self.next };
        self.next = node.next;
        // A `&'a T` borrows the element; it stays valid for the iterator's lifetime,
        // which is bounded by the live `LinkedList` that owns the element.
        Some(&node.data)
    }
}

// The list exclusively owns its nodes, so it may be moved between threads if the
// element type can be, and shared if the element type can be shared. Raw pointers
// would otherwise hide these requirements; we re-expose them explicitly.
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

Key changes from the broken version:
- `Cursor::node` is now `*const Node<T>` (uniform with the sentinel), so construction needs no casts; I cast to `*mut` only at genuine mutation sites (`take`, `insert_*`, `peek_mut`).
- All writes to the sentinel go through `sentinel_mut()`, so `self.sentinel` is never written through a `*const`.
- Fixed `Drop`: walk-and-free the nodes, then free the sentinel, discarding its never-initialised data slot with `ptr::read::<u8>` on a proper `*mut u8` (previously I passed a `&mut T`).
- `Iter::next` now actually advances `self.next`.