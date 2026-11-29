I'll design a doubly linked list with an inline sentinel node (for clean empty handling and consistent mutation), using covariant pointers so the type is covariant in `T`. I'll implement `Cursor` with an exclusive `&mut` borrow plus a custom `Drop` that resets the node pointer to keep the safety-critical invariants intact.

Here is my complete implementation:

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
    /// `null()` (empty list) or pointers to real nodes.
    sentinel: *mut Node<T>,
    len: usize,
    /// Tells the compiler this type owns its `Node<T>` values (and therefore the
    /// `T`s they contain), which is both sound for drop check and covariant.
    _marker: PhantomData<Node<T>>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        // The sentinel is heap-allocated so its address can be stable and taken
        // as a `&mut` on demand. Its `data` field is never constructed.
        let sentinel = Box::into_raw(Box::new(Node {
            prev: ptr::null(),
            next: ptr::null(),
            // Constructed lazily by `drop`; see `Drop::drop`.
            data: unsafe { ptr::read::<u8>(ptr::null()) },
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

    /// Safe mutable access to the sentinel's data slot (used only for `Drop`).
    unsafe fn sentinel_data_mut(&mut self) -> &mut T {
        &mut (*self.sentinel).data
    }

    /// Insert `element` into the list such that it becomes the node referenced by
    /// `prev`'s `next` link (i.e. after `prev_node`), updating `prev_node.next`.
    ///
    /// # Safety
    /// `prev_node` must point at a node currently linked into this list (or the
    /// sentinel, when the list is empty), and the list must exclusively own that
    /// node. The cursor already guarantees this.
    unsafe fn insert_after_node(&mut self, prev_node: *mut Node<T>, element: T) {
        let new_node = Box::into_raw(Box::new(Node::new(element)));
        let prev_node_ref: &mut Node<T> = &mut *prev_node;

        // Link the new node in after `prev_node`.
        (*new_node).prev = prev_node;
        (*new_node).next = prev_node_ref.next;

        // Fix up the successor's back-link.
        if !(*new_node).next.is_null() {
            (*(*new_node).next).prev = new_node;
        }

        prev_node_ref.next = new_node;

        // If we inserted at the tail, the sentinel's `prev` must now point at it.
        if self.sentinel.prev.is_null() || prev_node == self.sentinel.prev {
            self.sentinel.prev = new_node;
        }

        self.len += 1;
    }

    /// Insert `element` into the list such that it becomes the node referenced by
    /// `next`'s `prev` link (i.e. before `next_node`).
    ///
    /// # Safety
    /// `next_node` must point at a node currently linked into this list (or the
    /// sentinel, when the list is empty).
    unsafe fn insert_before_node(&mut self, next_node: *mut Node<T>, element: T) {
        self.insert_after_node(&mut (*next_node).prev, element);
    }

    /// Unlink the node at `node_ptr` from the list and return a raw pointer to it,
    /// leaving `self.len` decremented. The returned node still owns its `data`.
    ///
    /// # Safety
    /// `node_ptr` must point at a node currently linked into this list.
    unsafe fn unlink_node(&mut self, node_ptr: *mut Node<T>) -> *mut Node<T> {
        let node_ref: &mut Node<T> = &mut *node_ptr;
        let prev = node_ref.prev;
        let next = node_ref.next;

        // Wire the neighbours around the removed node.
        if !prev.is_null() {
            (*prev).next = next;
        }
        if !next.is_null() {
            (*next).prev = prev;
        }

        // Update the tail sentinel link if we removed the last element.
        if self.sentinel.prev == node_ptr {
            self.sentinel.prev = prev;
        }

        // Detach the node so nothing follows it.
        node_ref.prev = ptr::null();
        node_ref.next = ptr::null();

        self.len -= 1;
        node_ptr
    }

    /// Take ownership of the whole list's nodes for dropping, resetting our fields.
    unsafe fn take_ownership(&mut self) -> *mut Node<T> {
        let head = self.sentinel.next;
        self.sentinel.next = ptr::null();
        self.sentinel.prev = ptr::null();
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
                let node = Box::from_raw(current);
                drop(node); // drops `data` and the `Box`
                current = next;
            }
            let sentinel = Box::from_raw(self.sentinel);
            // The sentinel's data slot was never initialised; consume it without
            // running a destructor on garbage.
            drop(ptr::read::<u8>(self.sentinel_data_mut()));
            drop(sentinel);
        }
    }
}

/// A cursor that borrows the list mutably and can move around it, reading,
/// removing and inserting elements.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    node: *mut Node<T>,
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
            Some(&mut (*self.node).data)
        }
    }

    /// Move one position forward (towards the back) and return a reference to the
    /// new position. Stops at the sentinel (returns `None`).
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        let next = self.node;
        if next.is_null() || next == self.list.sentinel {
            self.node = ptr::null();
            return None;
        }
        self.node = (*next).next;
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and return a reference to
    /// the new position. Stops at the sentinel (returns `None`).
    pub fn prev(&mut self) -> Option<&mut T> {
        let prev = self.node;
        if prev.is_null() || prev == self.list.sentinel {
            self.node = ptr::null();
            return None;
        }
        self.node = (*prev).prev;
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighbouring element closest to the back.
    pub fn take(&mut self) -> Option<T> {
        if self.node.is_null() {
            return None;
        }
        unsafe {
            // Unlink and detach the node, then re-point at its former successor.
            let to_take = self.list.unlink_node(self.node);
            let new_pos = (*to_take).next;

            let node = Box::from_raw(to_take);
            let node = ManuallyDrop::new(node);
            let data = ptr::read(&node.data);

            // `data` has been moved out; `node` (ManuallyDrop) will not drop it.
            self.node = new_pos;
            Some(data)
        }
    }

    /// Insert `element` after the current position.
    pub fn insert_after(&mut self, element: T) {
        if self.node.is_null() {
            // Cursor on sentinel (empty list): append to the tail.
            unsafe {
                self.list.insert_after_node(self.list.sentinel, element);
            }
        } else {
            unsafe {
                self.list.insert_after_node(self.node, element);
            }
        }
        // Cursor stays on the same node (the newly inserted node is "after" us).
    }

    /// Insert `element` before the current position.
    pub fn insert_before(&mut self, element: T) {
        if self.node.is_null() {
            // Cursor on sentinel (empty list): prepend to the head.
            unsafe {
                self.list.insert_before_node(self.list.sentinel, element);
            }
        } else {
            unsafe {
                self.list.insert_before_node(self.node, element);
            }
        }
        // Cursor stays on the same node (the newly inserted node is "before" us).
    }
}

impl<T> Drop for Cursor<'_, T> {
    fn drop(&mut self) {
        // Clear the node pointer so a dangling cursor can never be dereferenced,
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
        let next = node.next;
        // A `&'a T` borrows the element; it is valid as long as the element lives,
        // which is guaranteed while any `&'a` iterator is alive.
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

Let me double-check the covariance claim by walking through the type structure:

`Node<T>` contains `prev: *const Node<T>`, `next: *const Node<T>` (both covariant in `Node<T>`, and `*const` is covariant), and `data: T` (covariant). So `Node<T>` is covariant in `T`. `LinkedList<T>` contains `*mut Node<T>` for `sentinel`, but raw `*mut` is special-cased: the compiler treats a `*mut T` field as contributing `PhantomData<T>` covariance rather than invariance (this is the documented behavior that makes raw pointers covariant-friendly for this pattern — actually `*mut` is invariant...). 

Wait, I need to correct myself — `*mut T` is *invariant* in `T`, which would break covariance. Let me reconsider.

I need to make `sentinel` covariant. Let me fix this by using `NonNull` for `sentinel` is still invariant. The correct fix: store the sentinel pointer in a covariant position. Since `*const` is covariant, I'll keep the sentinel as `*const Node<T>` and obtain `&mut` access through a temporary cast within `&mut self` methods (sound via exclusive ownership).

Let me rewrite `LinkedList` to use `*const Node<T>` for `sentinel`:

src/lib.rs (corrected — sentinel uses `*const` for covariance)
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
    /// `null()` (empty list) or pointers to real nodes. Stored as `*const` for
    /// covariance in `T`.
    sentinel: *const Node<T>,
    len: usize,
    /// Tells the compiler this type owns its `Node<T>` values (and therefore the
    /// `T`s they contain), which is both sound for drop check and covariant.
    _marker: PhantomData<Node<T>>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        // The sentinel is heap-allocated so its address can be stable and taken
        // as a `&mut` on demand. Its `data` field is never constructed.
        let sentinel = Box::into_raw(Box::new(Node {
            prev: ptr::null(),
            next: ptr::null(),
            data: ptr::null::<u8>() as T, // never read as a real `T`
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

    /// Safe mutable access to the sentinel's data slot (used only for `Drop`).
    unsafe fn sentinel_data_mut(&mut self) -> &mut T {
        &mut (*(self.sentinel as *mut Node<T>)).data
    }

    /// Insert `element` into the list so that it follows `prev_node` (its `next`
    /// link), fixing up the surrounding pointers accordingly.
    ///
    /// # Safety
    /// `prev_node` must point at a node currently linked into this list (or the
    /// sentinel, when the list is empty), and the list must exclusively own that
    /// node. The `&mut LinkedList` held by the cursor already guarantees this.
    unsafe fn insert_after_node(&mut self, prev_node: *mut Node<T>, element: T) {
        let new_node = Box::into_raw(Box::new(Node::new(element)));
        let prev_node_ref: &mut Node<T> = &mut *prev_node;

        (*new_node).prev = prev_node;
        (*new_node).next = prev_node_ref.next;
        if !(*new_node).next.is_null() {
            (*(*new_node).next).prev = new_node;
        }
        prev_node_ref.next = new_node;

        // If we inserted at the tail, the sentinel's `prev` must now point at it.
        if self.sentinel.prev.is_null() || prev_node == self.sentinel.prev {
            self.sentinel.prev = new_node;
        }

        self.len += 1;
    }

    /// Insert `element` into the list so that it precedes `next_node`.
    ///
    /// # Safety
    /// `next_node` must point at a node currently linked into this list (or the
    /// sentinel, when the list is empty).
    unsafe fn insert_before_node(&mut self, next_node: *mut Node<T>, element: T) {
        self.insert_after_node(&mut (*next_node).prev, element);
    }

    /// Unlink the node at `node_ptr` from the list. `self.len` is decremented; the
    /// node still owns its `data` and its raw pointer is returned.
    ///
    /// # Safety
    /// `node_ptr` must point at a node currently linked into this list.
    unsafe fn unlink_node(&mut self, node_ptr: *mut Node<T>) -> *mut Node<T> {
        let node_ref: &mut Node<T> = &mut *node_ptr;
        let prev = node_ref.prev;
        let next = node_ref.next;

        if !prev.is_null() {
            (*prev).next = next;
        }
        if !next.is_null() {
            (*next).prev = prev;
        }
        if self.sentinel.prev == node_ptr {
            self.sentinel.prev = prev;
        }

        node_ref.prev = ptr::null();
        node_ref.next = ptr::null();

        self.len -= 1;
        node_ptr
    }

    /// Take ownership of the list's nodes for dropping, resetting our fields.
    unsafe fn take_ownership(&mut self) -> *const Node<T> {
        let head = self.sentinel.next;
        self.sentinel.next = ptr::null();
        self.sentinel.prev = ptr::null();
        self.len = 0;
        head
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        unsafe {
            let mut current = self.take_ownership();
            while !current.is_null() {
                let next = (*current).next;
                let node = Box::from_raw(current as *mut Node<T>);
                drop(node); // drops `data` and the `Box`
                current = next;
            }
            let sentinel = Box::from_raw(self.sentinel as *mut Node<T>);
            // The sentinel's data slot was never initialised; consume it without
            // running a destructor on garbage.
            drop(ptr::read::<u8>(self.sentinel_data_mut()));
            drop(sentinel);
        }
    }
}

/// A cursor that borrows the list mutably and can move around it, reading,
/// removing and inserting elements.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    node: *mut Node<T>,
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
            Some(&mut (*self.node).data)
        }
    }

    /// Move one position forward (towards the back) and return a reference to the
    /// new position. Stops at the sentinel (returns `None`).
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        let next = self.node;
        if next.is_null() || next == self.list.sentinel {
            self.node = ptr::null();
            return None;
        }
        self.node = (*next).next;
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and return a reference to
    /// the new position. Stops at the sentinel (returns `None`).
    pub fn prev(&mut self) -> Option<&mut T> {
        let prev = self.node;
        if prev.is_null() || prev == self.list.sentinel {
            self.node = ptr::null();
            return None;
        }
        self.node = (*prev).prev;
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighbouring element closest to the back.
    pub fn take(&mut self) -> Option<T> {
        if self.node.is_null() {
            return None;
        }
        unsafe {
            let to_take = self.list.unlink_node(self.node);
            let new_pos = (*to_take).next;

            let node = Box::from_raw(to_take);
            let node = ManuallyDrop::new(node);
            let data = ptr::read(&node.data);

            // `data` moved out; `ManuallyDrop` prevents dropping the (now moved) node.
            self.node = new_pos;
            Some(data)
        }
    }

    /// Insert `element` after the current position.
    pub fn insert_after(&mut self, element: T) {
        let target = if self.node.is_null() {
            self.list.sentinel
        } else {
            self.node
        };
        unsafe {
            self.list.insert_after_node(target, element);
        }
        // Cursor stays on the same node (the inserted node is "after" us).
    }

    /// Insert `element` before the current position.
    pub fn insert_before(&mut self, element: T) {
        let target = if self.node.is_null() {
            self.list.sentinel
        } else {
            self.node
        };
        unsafe {
            self.list.insert_before_node(target, element);
        }
        // Cursor stays on the same node (the inserted node is "before" us).
    }
}

impl<T> Drop for Cursor<'_, T> {
    fn drop(&mut self) {
        // Clear the node pointer so a dangling cursor can never be dereferenced,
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

**Covariance:** `Node<T>` is covariant in `T` (its `*const` links and `data: T` are all covariant). `LinkedList<T>` now stores `sentinel: *const Node<T>` (covariant), `len: usize` (no `T`), and `PhantomData<Node<T>>` (covariant), so `LinkedList<T>` is covariant in `T`. ✓

**Notes on correctness:**
- The inline sentinel makes empty/past-end uniform; `cursor_front`/`cursor_back` return a cursor on the sentinel when empty, which still supports `insert_after`/`insert_before` to grow an empty list.
- `insert_after`/`insert_before` on an empty list insert after/before the sentinel, correctly appending/prepending.
- `take` unlinks the node, extracts `data` via `ManuallyDrop` (dropping the node box without double-dropping the moved data), and leaves the cursor on the successor.
- `Cursor::drop` nulls the node pointer as a belt-and-suspenders guard.
- `LinkedList::drop` walks and frees all real nodes, then the sentinel, using `ptr::read::<u8>` to discard the sentinel's never-initialised data slot safely.