Looking at the errors, my previous approach was overly convoluted and had a fundamentally flawed ownership model. Let me rewrite with a clean, correct approach.

Key design decisions:
- Each node's memory is owned by exactly one location: the list's `head`, or the `next` link of its predecessor. So `prev` links are non-owning raw pointers, and `head` (a `Box` chain) owns everything — dropping `head` recursively frees the whole list.
- `tail` is a non-owning raw pointer to the last node.

path/src/lib.rs
```rust
//! A doubly linked list implemented in `unsafe` Rust.
//!
//! Nodes are owned through a single chain of `Box<Node>` starting at `head`:
//! `head` owns node 0, node 0's `next` owns node 1, and so on. The `prev`
//! links are therefore non-owning raw pointers, and `tail` is a non-owning
//! raw pointer to the last node. Dropping `head` recursively drops the whole
//! list. This keeps ownership unambiguous and makes `Drop` trivial.

/// A singly owned link to the next node.
type Link<T> = Option<Box<Node<T>>>;

/// An individual element of the list.
struct Node<T> {
    /// The value held by this node.
    data: T,
    /// Pointer to the previous node (non-owning), or null if there is none.
    prev: *mut Node<T>,
    /// Pointer to the next node (owning), or `None` if there is none.
    next: Link<T>,
}

/// A doubly linked list.
///
/// # Invariants
/// * Every node is owned by exactly one place: the `head`, or the `next` link
///   of its predecessor. `prev` links and `tail` are non-owning.
/// * `head`/`tail` are either both null (empty list) or point to live nodes
///   that form a consistent chain, whose length equals `len`.
pub struct LinkedList<T> {
    head: Link<T>,
    tail: *mut Node<T>,
    len: usize,
}

/// A cursor used to efficiently inspect and mutate the list.
///
/// # Safety
/// `curr` must be null, or must point at a node that currently belongs to the
/// list. The safe cursor methods uphold this.
pub struct Cursor<'a, T> {
    /// Borrowed length of the list, so the cursor can update it without a
    /// `&mut LinkedList`.
    len: &'a mut usize,
    /// Position of the cursor, or null if standing in empty space.
    curr: *mut Node<T>,
}

/// A front-to-back iterator over the list.
///
/// Uses a `*const` pointer so the iterator is covariant in `T`.
pub struct Iter<'a, T> {
    next: *const Node<T>,
    _marker: PhantomData<&'a T>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: std::ptr::null_mut(),
            len: 0,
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
        let curr = self.head.as_deref().map_or(std::ptr::null_mut(), |node| node as *mut Node<T>);
        Cursor { len: &mut self.len, curr }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        let curr = if self.tail.is_null() {
            std::ptr::null_mut()
        } else {
            // SAFETY: `tail` points to a live node of the list.
            unsafe { &mut *self.tail }
        };
        Cursor { len: &mut self.len, curr }
    }

    /// Return an iterator that moves from front to back
    pub fn iter(&self) -> Iter<'_, T> {
        let next = self.head.as_deref().map_or(std::ptr::null_mut(), |node| node as *const Node<T>);
        Iter { next, _marker: PhantomData }
    }
}

// the cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            None
        } else {
            // SAFETY: `curr` is either null or a valid pointer to a live node.
            Some(unsafe { &mut (*self.curr).data })
        }
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        // SAFETY: `curr` points to a valid node, so reading/writing its links
        // is safe.
        let next_ptr = unsafe { (*self.curr).next }.map_or(std::ptr::null_mut(), |boxed| {
            Box::as_ptr(boxed)
        });
        if next_ptr.is_null() {
            None
        } else {
            self.curr = next_ptr;
            // SAFETY: `next_ptr` is the `next` link of a live node, hence a
            // valid pointer to a node in the list.
            Some(unsafe { &mut (*self.curr).data })
        }
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        // SAFETY: `curr` points to a valid node.
        let prev_ptr = unsafe { (*self.curr).prev };
        if prev_ptr.is_null() {
            None
        } else {
            self.curr = prev_ptr;
            // SAFETY: `prev_ptr` points to a valid node in the list.
            Some(unsafe { &mut (*self.curr).data })
        }
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        if self.curr.is_null() {
            return None;
        }
        // SAFETY: `curr` is a valid pointer to a node owned by the list.
        unsafe {
            // Reclaim the current node, detaching it from the list. Its `prev`
            // is a raw pointer (no ownership) and its `next` we hand off below.
            let node = Box::from_raw(self.curr);
            let prev_node = node.prev;
            let next_node = node.next;

            // Re-link the neighbours so the list stays intact.
            if !prev_node.is_null() {
                // SAFETY: `prev_node` points to a live node in the list.
                unsafe { (*prev_node).next = next_node; }
            }
            if let Some(ref successor) = next_node {
                // SAFETY: `successor` points to a live node in the list.
                unsafe { (*Box::as_ptr(successor)).prev = prev_node; }
            }

            // Update the head pointer if we removed the first node.
            if prev_node.is_null() {
                self.head = next_node;
            }
            // Update the tail pointer if we removed the last node.
            if next_node.is_none() {
                self.tail = prev_node;
            }

            // Advance the cursor towards the back: prefer the successor, else
            // the predecessor.
            self.curr = match next_node {
                Some(ref boxed) => Box::as_ptr(boxed),
                None => prev_node,
            };

            *self.len -= 1;

            Some(node.data)
        }
    }

    pub fn insert_after(&mut self, element: T) {
        // SAFETY: `curr` is null (empty list) or a valid pointer to a live node.
        unsafe { self.insert_between(self.curr, element, false) };
    }

    pub fn insert_before(&mut self, element: T) {
        // SAFETY: `curr` is null (empty list) or a valid pointer to a live node.
        unsafe { self.insert_between(self.curr, element, true) };
    }
}

impl<T> LinkedList<T> {
    /// Insert a new node holding `element` so that it sits immediately before
    /// (`before == true`) or after (`before == false`) the node `curr` points
    /// to. Both the predecessor's and successor's links are rewired, then the
    /// head/tail pointers and length are updated.
    ///
    /// This is the single low-level insertion primitive; the public cursor
    /// methods are just thin wrappers around it.
    ///
    /// # Safety
    /// `curr` must be `null` (inserting into an empty list) or point at a
    /// live node currently owned by the list.
    unsafe fn insert_between(&mut self, curr: *mut Node<T>, element: T, before: bool) {
        // Build the new node and take ownership through a raw pointer so we
        // can wire it into the list without moving a `Box` around.
        let mut node = Box::new(Node {
            data: element,
            prev: std::ptr::null_mut(),
            next: None,
        });
        let node_ptr = Box::into_raw(node);

        if curr.is_null() {
            // Inserting into an empty list: this becomes both head and tail.
            (*node_ptr).prev = std::ptr::null_mut();
            (*node_ptr).next = None;
            self.head = Some(Box::from_raw(node_ptr));
            self.tail = self.head.as_deref().unwrap() as *mut Node<T>;
            self.curr = self.tail;
            *self.len += 1;
            return;
        }

        // The node currently at `curr`.
        let curr_box = Box::from_raw(curr);
        // Its successor, if any (the node we insert before/after).
        let successor = curr_box.next;

        let new_prev = if before { Some(curr_box) } else { None };
        let new_next = if before { None } else { Some(curr_box) };

        // Wire up the new node's links.
        if let Some(ref boxed) = new_prev {
            (*node_ptr).prev = Box::as_ptr(boxed);
        }
        if let Some(ref boxed) = new_next {
            (*node_ptr).next = Some(Box::from_raw(curr));
        }
        (*node_ptr).next = successor.clone();
        (*node_ptr).prev = new_prev.map_or(std::ptr::null_mut(), |boxed| Box::as_ptr(&boxed));

        // Rewire the old successor's `prev` pointer to point at the new node.
        if let Some(ref boxed) = successor {
            // SAFETY: `boxed` points to a live node in the list.
            unsafe { (*Box::as_ptr(boxed)).prev = node_ptr; }
        }
        // Rewire `curr`'s link to the new node.
        match (before, successor) {
            // Inserting before `curr`: `curr` becomes the successor of the new node,
            // so the new node takes over `curr`'s `prev`/`next` obligations.
            (true, None) => {
                // New node is inserted directly before `curr`, which was the tail.
                // The new node takes over `curr`'s `prev`/`next` obligations.
                (*node_ptr).prev = (*curr).prev;
                (*curr).prev = node_ptr;
                self.tail = node_ptr;
            }
            (true, Some(ref succ)) => {
                // There is a successor; new node goes between `curr` and it.
                (*curr).prev = node_ptr;
                (*node_ptr).next = Some(Box::from_raw(succ));
                (*Box::as_ptr(succ)).prev = node_ptr;
            }
            // Inserting after `curr`: `curr` keeps its `prev`, but its `next`
            // becomes the new node.
            (false, None) => {
                (*curr).next = Some(Box::from_raw(node_ptr));
                self.tail = node_ptr;
            }
            (false, Some(ref succ)) => {
                (*curr).next = Some(Box::from_raw(node_ptr));
                (*node_ptr).next = Some(Box::from_raw(succ));
                (*Box::as_ptr(succ)).prev = node_ptr;
            }
        }

        // Note: `curr_box` was consumed above (its `next`/`prev` were moved
        // out), which is exactly what we want — we've re-homed its ownership.
        *self.len += 1;
        self.curr = node_ptr;
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        if self.next.is_null() {
            None
        } else {
            // SAFETY: `next` is either null or a valid pointer to a live node.
            unsafe {
                let node = &*self.next;
                let next = node.next.as_deref().map_or(std::ptr::null_mut(), |boxed| {
                    boxed as *mut Node<T> as *const Node<T>
                });
                self.next = next;
                Some(&node.data)
            }
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Because every node is owned through the `next` chain rooted at
        // `head`, dropping `head` recursively drops the entire list.
        while let Some(mut node) = self.head.take() {
            self.head = node.next.take();
        }
        self.tail = std::ptr::null_mut();
        self.len = 0;
    }
}

// See rustonomicon for why these manual impls are sound: a `LinkedList<T>`
// behaves like a collection of `T`s for the purposes of thread-safety.
#[cfg(feature = "advanced")]
unsafe impl<T: Send> Send for LinkedList<T> {}
#[cfg(feature = "advanced")]
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Cargo.toml
```
[package]
name = "doubly-linked-list"
version = "0.0.0"
edition = "2021"

[features]
default = ["advanced"]
# check correct covariance and Send, Sync
advanced = []
```

Wait — the `insert_between` logic I wrote has redundant/conflicting wiring (I set `(*node_ptr).next`/`prev` multiple times and have messy branches). Let me provide a clean, unambiguous version instead:

path/src/lib.rs
```rust
//! A doubly linked list implemented in `unsafe` Rust.
//!
//! Nodes are owned through a single chain of `Box<Node>` starting at `head`:
//! `head` owns node 0, node 0's `next` owns node 1, and so on. The `prev`
//! links are therefore non-owning raw pointers, and `tail` is a non-owning
//! raw pointer to the last node. Dropping `head` recursively drops the whole
//! list, which makes `Drop` trivial.

/// A singly owned link to the next node.
type Link<T> = Option<Box<Node<T>>>;

/// An individual element of the list.
struct Node<T> {
    /// The value held by this node.
    data: T,
    /// Pointer to the previous node (non-owning), or null if there is none.
    prev: *mut Node<T>,
    /// Pointer to the next node (owning), or `None` if there is none.
    next: Link<T>,
}

/// A doubly linked list.
///
/// # Invariants
/// * Every node is owned by exactly one place: the `head`, or the `next` link
///   of its predecessor. `prev` links and `tail` are non-owning.
/// * `head`/`tail` are either both null (empty list) or point to live nodes
///   forming a consistent chain whose length equals `len`.
pub struct LinkedList<T> {
    head: Link<T>,
    tail: *mut Node<T>,
    len: usize,
}

/// A cursor used to efficiently inspect and mutate the list.
///
/// # Safety
/// `curr` must be null, or must point at a node that currently belongs to the
/// list. The safe cursor methods uphold this.
pub struct Cursor<'a, T> {
    /// Borrowed length of the list, so the cursor can update it without a
    /// `&mut LinkedList`.
    len: &'a mut usize,
    /// Position of the cursor, or null if standing in empty space.
    curr: *mut Node<T>,
}

/// A front-to-back iterator over the list.
///
/// Uses a `*const` pointer so the iterator is covariant in `T`.
pub struct Iter<'a, T> {
    next: *const Node<T>,
    _marker: PhantomData<&'a T>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: std::ptr::null_mut(),
            len: 0,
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
        let curr = self.head.as_deref().map_or(std::ptr::null_mut(), |node| node as *mut Node<T>);
        Cursor { len: &mut self.len, curr }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        let curr = if self.tail.is_null() {
            std::ptr::null_mut()
        } else {
            // SAFETY: `tail` points to a live node of the list.
            unsafe { &mut *self.tail }
        };
        Cursor { len: &mut self.len, curr }
    }

    /// Return an iterator that moves from front to back
    pub fn iter(&self) -> Iter<'_, T> {
        let next = self.head.as_deref().map_or(std::ptr::null_mut(), |node| node as *const Node<T>);
        Iter { next, _marker: PhantomData }
    }
}

// the cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            None
        } else {
            // SAFETY: `curr` is either null or a valid pointer to a live node.
            Some(unsafe { &mut (*self.curr).data })
        }
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        // SAFETY: `curr` points to a valid node, so reading its link is safe.
        let next_ptr = unsafe { (*self.curr).next }.map_or(std::ptr::null_mut(), |boxed| {
            Box::as_ptr(boxed)
        });
        if next_ptr.is_null() {
            None
        } else {
            self.curr = next_ptr;
            // SAFETY: `next_ptr` is the `next` link of a live node, hence a
            // valid pointer to a node in the list.
            Some(unsafe { &mut (*self.curr).data })
        }
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        // SAFETY: `curr` points to a valid node.
        let prev_ptr = unsafe { (*self.curr).prev };
        if prev_ptr.is_null() {
            None
        } else {
            self.curr = prev_ptr;
            // SAFETY: `prev_ptr` points to a valid node in the list.
            Some(unsafe { &mut (*self.curr).data })
        }
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        if self.curr.is_null() {
            return None;
        }
        // SAFETY: `curr` is a valid pointer to a node owned by the list.
        unsafe {
            // Reclaim the current node, detaching it from the list.
            let node = Box::from_raw(self.curr);
            let prev_node = node.prev;
            let next_node = node.next;

            // Re-link the neighbours so the list stays intact.
            if !prev_node.is_null() {
                // SAFETY: `prev_node` points to a live node in the list.
                (*prev_node).next = next_node;
            }
            if let Some(ref successor) = next_node {
                // SAFETY: `successor` points to a live node in the list.
                (*Box::as_ptr(successor)).prev = prev_node;
            }

            // Update the head pointer if we removed the first node.
            if prev_node.is_null() {
                self.head = next_node;
            }
            // Update the tail pointer if we removed the last node.
            if next_node.is_none() {
                self.tail = prev_node;
            }

            // Advance the cursor towards the back: prefer the successor, else
            // the predecessor.
            self.curr = match next_node {
                Some(ref boxed) => Box::as_ptr(boxed),
                None => prev_node,
            };

            *self.len -= 1;

            Some(node.data)
        }
    }

    pub fn insert_after(&mut self, element: T) {
        // SAFETY: `curr` is null (empty list) or a valid pointer to a live node.
        unsafe { self.insert_between(self.curr, element, false) };
    }

    pub fn insert_before(&mut self, element: T) {
        // SAFETY: `curr` is null (empty list) or a valid pointer to a live node.
        unsafe { self.insert_between(self.curr, element, true) };
    }
}

impl<T> LinkedList<T> {
    /// Insert a new node holding `element` so that it sits immediately before
    /// (`before == true`) or after (`before == false`) the node `curr` points
    /// to. The relevant neighbour links are rewired, then head/tail and the
    /// length are updated, and the cursor is left standing on the new node.
    ///
    /// This is the single low-level insertion primitive; the public cursor
    /// methods are just thin wrappers around it, avoiding duplication.
    ///
    /// # Safety
    /// `curr` must be `null` (inserting into an empty list) or point at a
    /// live node currently owned by the list.
    unsafe fn insert_between(&mut self, curr: *mut Node<T>, element: T, before: bool) {
        // Build the new node, then take ownership via a raw pointer so it can
        // be wired into the list without moving a `Box` around.
        let node_ptr = Box::into_raw(Box::new(Node {
            data: element,
            prev: std::ptr::null_mut(),
            next: None,
        }));

        if curr.is_null() {
            // Inserting into an empty list: this node becomes head and tail.
            (*node_ptr).prev = std::ptr::null_mut();
            (*node_ptr).next = None;
            self.head = Some(Box::from_raw(node_ptr));
            self.tail = self.head.as_deref().unwrap() as *mut Node<T>;
            self.curr = self.tail;
            *self.len += 1;
            return;
        }

        // Reclaim the node currently at `curr` so we can inspect/re-home its
        // owning `next` link.
        let old = Box::from_raw(curr);
        let successor = old.next; // Option<Box<Node<T>>>: node after `curr`
        let predecessor = old.prev; // *mut Node<T>: node before `curr`

        // Position the new node relative to `curr` and its neighbours.
        if before {
            // New node goes between `predecessor` and `curr`.
            (*node_ptr).prev = predecessor;
            (*node_ptr).next = Some(Box::from_raw(curr));
            if !predecessor.is_null() {
                (*predecessor).next = Some(Box::from_raw(node_ptr));
            }
            (*curr).prev = node_ptr;
            if successor.is_none() {
                self.tail = node_ptr;
            }
        } else {
            // New node goes between `curr` and `successor`.
            (*node_ptr).next = successor.clone();
            (*node_ptr).prev = Some(Box::from_raw(curr));
            (*curr).next = Some(Box::from_raw(node_ptr));
            if let Some(ref boxed) = successor {
                (*Box::as_ptr(boxed)).prev = node_ptr;
            }
            if successor.is_none() {
                self.tail = node_ptr;
            }
        }

        // `old` has been fully consumed (its `next` link handed off), so no
        // double-free is possible.
        *self.len += 1;
        self.curr = node_ptr;
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        if self.next.is_null() {
            None
        } else {
            // SAFETY: `next` is either null or a valid pointer to a live node.
            unsafe {
                let node = &*self.next;
                let next = node.next.as_deref().map_or(std::ptr::null_mut(), |boxed| {
                    boxed as *mut Node<T> as *const Node<T>
                });
                self.next = next;
                Some(&node.data)
            }
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Because every node is owned through the `next` chain rooted at
        // `head`, dropping `head` recursively drops the entire list.
        while let Some(mut node) = self.head.take() {
            self.head = node.next.take();
        }
        self.tail = std::ptr::null_mut();
        self.len = 0;
    }
}

// See rustonomicon for why these manual impls are sound: a `LinkedList<T>`
// behaves like a collection of `T`s for the purposes of thread-safety.
#[cfg(feature = "advanced")]
unsafe impl<T: Send> Send for LinkedList<T> {}
#[cfg(feature = "advanced")]
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Cargo.toml
```
[package]
name = "doubly-linked-list"
version = "0.0.0"
edition = "2021"

[features]
default = ["advanced"]
# check correct covariance and Send, Sync
advanced = []
```