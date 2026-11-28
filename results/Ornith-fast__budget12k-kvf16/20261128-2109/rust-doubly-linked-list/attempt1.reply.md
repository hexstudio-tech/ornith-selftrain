Looking at this task, I need to implement a doubly linked list using unsafe Rust with proper safety invariants, an iterator, and a cursor. Let me work through the design carefully.

Key design decisions:
- Store nodes with `*mut` links internally, but use `PhantomData<*const T>` to achieve **covariance** (raw `*mut` is invariant).
- Use a `Sentinel` node (doubly-linked ring) for clean empty-list handling.
- All mutation goes through `&mut` access, making pointer casts sound.

src/lib.rs
```rust
// this module adds some functionality based on the required implementations
// here like: `LinkedList::pop_back` or `Clone for LinkedList<T>`
// You are free to use anything in it, but it's mainly for the test framework.
mod pre_implemented;

use std::marker::PhantomData;

/// A single element of the list.
///
/// The `prev`/`next` pointers are raw because a node owns references to its
/// neighbours, which would create a cycle that Rust's borrow checker cannot
/// express with borrowed pointers.
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

impl<T> Node<T> {
    fn new(data: T) -> Box<Node<T>> {
        Box::new(Node {
            data,
            prev: std::ptr::null_mut(),
            next: std::ptr::null_mut(),
        })
    }
}

/// A sentinel (dummy) node that makes the list a closed ring.
///
/// When the list is empty `head == tail == sentinel` and its `prev`/`next`
/// both point at itself. This removes many special cases: inserting/removing
/// never has to touch `head`/`tail` directly, and "before the first" /
/// "after the last" are just normal insertions next to the sentinel.
struct Sentinel<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
    len: usize,
    /// `PhantomData<*const T>` makes `LinkedList<T>` covariant in `T`
    /// (a `*mut`-based layout would be invariant) without weakening the
    /// exclusivity guarantees the API relies on.
    _marker: PhantomData<*const T>,
}

/// A doubly linked list supporting O(1) push/pop at both ends, iteration, and
/// O(1) mutation at an arbitrary position via [`Cursor`].
pub struct LinkedList<T>(Sentinel<T>);

/// A mutable cursor that points at (or between) elements and can insert or
/// remove them in place.
///
/// The cursor borrows the list mutably so that every pointer it derives is
/// guaranteed unique — there can be no other reference into the list while a
/// `&mut LinkedList` is alive, which is what makes the raw-pointer surgery
/// below sound.
pub struct Cursor<'a, T> {
    list: &'a mut Sentinel<T>,
    /// Pointer to the current node, or `null` when positioned on the empty
    /// list (which only happens right after construction of an empty list).
    current: *mut Node<T>,
    _marker: PhantomData<&'a mut T>,
}

/// A front-to-back iterator over the elements of a list.
pub struct Iter<'a, T> {
    next: Option<*const Node<T>>,
    _marker: PhantomData<&'a T>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        let boxed = Node::new(());
        // SAFETY: `boxed` is freshly allocated and not aliased anywhere.
        let sentinel = unsafe {
            let s = Box::into_raw(boxed) as *mut Sentinel<T>;
            (*s).head = s;
            (*s).tail = s;
            (*s).len = 0;
            *s
        };
        LinkedList(sentinel)
    }

    pub fn is_empty(&self) -> bool {
        self.0.len == 0
    }

    pub fn len(&self) -> usize {
        self.0.len
    }

    /// Return a cursor positioned on the front element
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: &mut self.0,
            current: self.0.head,
            _marker: PhantomData,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: &mut self.0,
            current: self.0.tail,
            _marker: PhantomData,
        }
    }

    /// Return an iterator that moves from front to back
    pub fn iter(&self) -> Iter<'_, T> {
        let next = if self.0.len == 0 {
            None
        } else {
            // SAFETY: while `&self` is alive the list is not mutated, so the
            // node pointed to by `head` stays valid for the whole iteration.
            Some(unsafe { &*(self.0.head as *const Node<T>) })
        };
        Iter {
            next,
            _marker: PhantomData,
        }
    }
}

// the cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        if self.current.is_null() {
            None
        } else {
            // SAFETY: `current` points at a live node owned by the list, and we
            // hold `&mut` to that list, so this is the unique reference to it.
            Some(unsafe { &mut (*self.current).data })
        }
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        if self.current.is_null() {
            // On an empty list there is nowhere to go.
            return None;
        }
        // SAFETY: `current` is a non-null, valid node (checked above).
        let next_ptr = unsafe { (*self.current).next };
        if next_ptr == self.list.head {
            // We reached the sentinel => end of the list.
            self.current = std::ptr::null_mut();
            None
        } else {
            self.current = next_ptr;
            // SAFETY: `next_ptr` points at a live node.
            Some(unsafe { &mut (*self.current).data })
        }
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        if self.current.is_null() {
            return None;
        }
        // SAFETY: `current` is a non-null, valid node (checked above).
        let prev_ptr = unsafe { (*self.current).prev };
        if prev_ptr == self.list.tail {
            self.current = std::ptr::null_mut();
            None
        } else {
            self.current = prev_ptr;
            // SAFETY: `prev_ptr` points at a live node.
            Some(unsafe { &mut (*self.current).data })
        }
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back.
    pub fn take(&mut self) -> Option<T> {
        if self.current.is_null() {
            return None;
        }
        let node_ptr = self.current;
        // SAFETY: `node_ptr` is non-null and points at a live node.
        unsafe {
            let node = &mut *node_ptr;
            let prev = node.prev;
            let next = node.next;

            // Rewire the neighbours so `node` is unlinked from the ring.
            // SAFETY: `prev`/`next` are either null or point at live nodes.
            if prev.is_null() {
                self.list.head = next;
            } else {
                (*prev).next = next;
            }
            if next.is_null() {
                self.list.tail = prev;
            } else {
                (*next).prev = prev;
            }
            self.list.len -= 1;

            // Detach the box and move `data` out without running the node's
            // `Drop` (which would drop `data` a second time).
            let owned = Box::from_raw(node_ptr);
            let data = std::ptr::read(&owned.data);
            std::mem::forget(owned);
            Some(data)
        }
    }

    pub fn insert_after(&mut self, element: T) {
        self.insert_before_of(self.list.head, element);
    }

    pub fn insert_before(&mut self, element: T) {
        if self.current.is_null() {
            // Append to the back of an (possibly empty) list.
            self.insert_before_of(self.list.head, element);
        } else {
            // SAFETY: `current` is non-null and valid.
            let prev = unsafe { (*self.current).prev };
            self.insert_before_of(prev, element);
        }
    }

    /// Insert `element` into the ring immediately *before* the node pointed to
    /// by `anchor` (which may be the sentinel).
    ///
    /// # Safety
    /// `anchor` must be either the sentinel or a pointer to a live node owned
    /// by `self.list`.
    fn insert_before_of(&mut self, anchor: *mut Node<T>, element: T) {
        // SAFETY: caller guarantees `anchor` is valid (sentinel or live node).
        let anchor = unsafe { &mut *anchor };
        let new_node = Node::new(element);
        // SAFETY: `new_node` is freshly allocated and not yet linked anywhere.
        let new_ptr = unsafe { Box::into_raw(new_node) };

        // SAFETY: `anchor.prev` is either null or a live node.
        let left = unsafe { (*anchor).prev };

        // Wire up the new node.
        unsafe {
            (*new_ptr).prev = left;
            (*new_ptr).next = anchor;
        }
        // Wire up the left neighbour (if any).
        if !left.is_null() {
            // SAFETY: `left` is a live node.
            unsafe { (*left).next = new_ptr };
        } else {
            self.list.head = new_ptr;
        }
        // Wire up the anchor.
        anchor.prev = new_ptr;

        self.list.len += 1;
        // Keep the cursor on the newly inserted node.
        self.current = new_ptr;
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        match self.next {
            None => None,
            Some(ptr) => {
                // SAFETY: `ptr` points at a live node that stays valid because
                // iteration only borrows the list immutably.
                let node = unsafe { &*ptr };
                self.next = if node.next == std::ptr::null_mut() {
                    // Reached the tail's `next == null` marker.
                    None
                } else {
                    Some(node.next as *const Node<T>)
                };
                Some(&node.data)
            }
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the ring from the head, dropping every real node. The sentinel
        // is simply leaked (its memory is the list's own).
        while self.0.len > 0 {
            let head = self.0.head;
            // SAFETY: while `len > 0` the head points at a real, live node.
            unsafe {
                let next = (*head).next;
                let owned = Box::from_raw(head);
                // Extract data before forgetting the box so the node's Drop does
                // not run (its `data` has already been consumed here).
                drop(std::ptr::read(&owned.data));
                std::mem::forget(owned);
                self.0.head = next;
            }
            self.0.len -= 1;
        }
        // SAFETY: all real nodes have been freed; only the sentinel remains.
        unsafe {
            let sentinel = Box::from_raw(self.0.head as *mut Sentinel<T>);
            drop(sentinel);
        }
    }
}

// Safety: All mutation requires `&mut LinkedList`, so at most one thread ever
// has mutable access; immutable access only reads. If `T: Send` the owned
// values can be moved to another thread without data races.
unsafe impl<T: Send> Send for LinkedList<T> {}

// Safety: `&LinkedList` only exposes read-only operations, and if `T: Sync` the
// elements can be safely shared between threads.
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