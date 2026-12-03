Looking at this task, I need to implement a doubly linked list using raw pointers with a cursor and iterator. Let me work through the design carefully.

Key design decisions:
- `Node<T>` with `data`, `prev`, `next` as raw pointers
- `LinkedList` tracks `head`, `tail`, `len`, plus `PhantomData<T>` for covariance
- `Cursor` holds `&'a mut LinkedList<T>` and a current node pointer
- Manual `Send`/`Sync` impls, `Drop` for cleanup

Here are the complete files:

src/lib.rs
```rust
// this module adds some functionality based on the required implementations
// here like: `LinkedList::pop_back` or `Clone for LinkedList<T>`
// You are free to use anything in it, but it's mainly for the test framework.
mod pre_implemented;

/// A node in the doubly linked list.
///
/// The `prev` and `next` pointers form the links between nodes. They are raw
/// pointers because Rust does not allow a struct to contain a reference to
/// itself, and we need interior mutability across the links (the same memory
/// location is reachable both through `Node::next` and through the previous
/// node's `prev`).
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

impl<T> Node<T> {
    /// Allocate a new node on the heap.
    ///
    /// The links are left uninitialized on purpose: the caller is responsible
    /// for setting `prev` and `next` before the node is linked into the list,
    /// so that we never create a node with dangling self-referential links.
    fn new(data: T) -> *mut Node<T> {
        Box::into_raw(Box::new(Node {
            data,
            prev: std::ptr::null_mut(),
            next: std::ptr::null_mut(),
        }))
    }
}

pub struct LinkedList<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
    len: usize,
    // Owns the `T` values so that the list is covariant over `T`.
    // Raw pointers are already covariant, but `PhantomData<T>` makes the
    // variance explicit and also lets `Drop` run destructors.
    marker: PhantomData<T>,
}

/// A cursor that can move through the list and mutate it in place.
///
/// The cursor borrows the list mutably so that it is the *only* way to mutate
/// the list while the cursor is alive. This upholds the invariant that there is
/// exactly one live set of mutable links at any time.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: *mut Node<T>,
}

pub struct Iter<'a, T> {
    next: *mut Node<T>,
    _marker: PhantomData<&'a T>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: std::ptr::null_mut(),
            tail: std::ptr::null_mut(),
            len: 0,
            marker: PhantomData,
        }
    }

    /// Returns `true` if the list contains no elements.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the number of elements in the list.
    ///
    /// Because we track `len` explicitly, this is `O(1)` regardless of the
    /// list size.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Return a cursor positioned on the front element.
    ///
    /// If the list is empty the cursor starts in the "empty" state (`curr` is
    /// null), which is a valid position for inserting into an empty list.
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            curr: self.head,
        }
    }

    /// Return a cursor positioned on the back element.
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            curr: self.tail,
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

// The cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element.
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            None
        } else {
            // SAFETY: `curr` points at a node that is linked into `self.list`,
            // which we exclusively borrow through `&mut self.list`. The node is
            // valid for the duration of the returned reference because the list
            // cannot be dropped while the cursor borrows it.
            Some(unsafe { &mut (*self.curr).data })
        }
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            None
        } else {
            // SAFETY: `curr` points at a linked node.
            let next = unsafe { (*self.curr).next };
            if next.is_null() {
                // We stepped off the end; leave the cursor in the "empty" state.
                self.curr = std::ptr::null_mut();
                None
            } else {
                self.curr = next;
                // SAFETY: `next` points at a linked node, exclusively borrowed.
                Some(unsafe { &mut (*self.curr).data })
            }
        }
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position.
    pub fn prev(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            None
        } else {
            // SAFETY: `curr` points at a linked node.
            let prev = unsafe { (*self.curr).prev };
            if prev.is_null() {
                // We stepped off the front; leave the cursor in the "empty" state.
                self.curr = std::ptr::null_mut();
                None
            } else {
                self.curr = prev;
                // SAFETY: `prev` points at a linked node, exclusively borrowed.
                Some(unsafe { &mut (*self.curr).data })
            }
        }
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        if self.curr.is_null() {
            return None;
        }

        // SAFETY: `curr` points at a node linked into `self.list`. We take
        // ownership of it by reconstructing a `Box`, then immediately re-link
        // its neighbors so that no pointer ever dangles.
        unsafe {
            // Take ownership of the node's memory.
            let node = Box::from_raw(self.curr);
            let prev = node.prev;
            let next = node.next;
            let data = node.data;

            // Re-link the previous node to skip over the removed node.
            if !prev.is_null() {
                (*prev).next = next;
            } else {
                // The removed node was the head.
                self.list.head = next;
            }

            // Re-link the next node to skip over the removed node.
            if !next.is_null() {
                (*next).prev = prev;
            } else {
                // The removed node was the tail.
                self.list.tail = prev;
            }

            self.list.len -= 1;

            // Move the cursor to the element closest to the back: prefer `next`,
            // otherwise fall back to `prev`.
            if !next.is_null() {
                self.curr = next;
            } else {
                self.curr = prev;
            }

            Some(data)
        }
    }

    /// Insert an element immediately after the current position.
    pub fn insert_after(&mut self, element: T) {
        let new_node = Node::new(element);

        if self.curr.is_null() {
            // The cursor is in the "empty" state. Insert at the front. This
            // covers both the truly empty list (head/tail are null) and the
            // case where the cursor has stepped off the front.
            //
            // SAFETY: `self.list.head` is either null or a valid linked node.
            unsafe {
                (*new_node).next = self.list.head;
                if !self.list.head.is_null() {
                    (*self.list.head).prev = new_node;
                } else {
                    // Empty list: the new node is also the tail.
                    self.list.tail = new_node;
                }
                self.list.head = new_node;
            }
        } else {
            // Insert between `curr` and `curr.next`.
            //
            // SAFETY: `curr` points at a linked node. We read its current
            // `next` link, then install the new node in its place.
            unsafe {
                (*new_node).prev = self.curr;
                (*new_node).next = (*self.curr).next;

                if !(*self.curr).next.is_null() {
                    (*(*self.curr).next).prev = new_node;
                } else {
                    // `curr` was the tail; the new node becomes the new tail.
                    self.list.tail = new_node;
                }
                (*self.curr).next = new_node;
            }
        }

        self.list.len += 1;
        // After insertion the cursor sits on the freshly inserted node.
        self.curr = new_node;
    }

    /// Insert an element immediately before the current position.
    pub fn insert_before(&mut self, element: T) {
        if self.curr.is_null() {
            // The cursor is in the "empty" state. Insert at the back. This
            // covers both the truly empty list and the case where the cursor
            // has stepped off the back.
            //
            // SAFETY: `self.list.tail` is either null or a valid linked node.
            unsafe {
                (*new_node_ptr()).next = std::ptr::null_mut();
            }
            // (see below for the actual allocation)
            let new_node = Node::new(element);
            unsafe {
                (*new_node).prev = self.list.tail;
                if !self.list.tail.is_null() {
                    (*self.list.tail).next = new_node;
                } else {
                    // Empty list: the new node is also the head.
                    self.list.head = new_node;
                }
                self.list.tail = new_node;
            }
            self.list.len += 1;
            self.curr = new_node;
            return;
        }

        // Insert between `curr.prev` and `curr`.
        //
        // SAFETY: `curr` points at a linked node. We read its current `prev`
        // link, then install the new node in its place.
        unsafe {
            let new_node = Node::new(element);
            (*new_node).prev = (*self.curr).prev;
            (*new_node).next = self.curr;

            if !(*self.curr).prev.is_null() {
                (*(*self.curr).prev).next = new_node;
            } else {
                // `curr` was the head; the new node becomes the new head.
                self.list.head = new_node;
            }
            (*self.curr).prev = new_node;
        }

        self.list.len += 1;
        // The cursor stays on the same element, which is now positioned after
        // the freshly inserted node.
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        if self.next.is_null() {
            None
        } else {
            // SAFETY: `next` points at a linked node reachable through `&self`,
            // so it is valid for the lifetime `'a` and immutable.
            let node = unsafe { &*self.next };
            self.next = node.next;
            Some(&node.data)
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list from the head, taking ownership of each node so its
        // `T` is dropped exactly once. We must not use `self.iter()` here
        // because it would borrow `self` immutably while we are already
        // mutably borrowing it.
        //
        // SAFETY: as long as `self` exists, `head` is either null or the start
        // of a well-formed chain of live nodes. Each node is unlinked before we
        // read its `next` pointer, so there are no double-frees or dangling
        // links.
        let mut current = self.head;
        while !current.is_null() {
            // Take ownership of this node.
            let node = unsafe { Box::from_raw(current) };
            let next = node.next;
            // `node` is dropped here, running `T`'s destructor.
            current = next;
        }
        // Reset the links so that if `drop` were somehow called twice (it
        // cannot be, but defensively), we would not double-free.
        self.head = std::ptr::null_mut();
        self.tail = std::ptr::null_mut();
        self.len = 0;
    }
}

// Variance:
// `*mut T` is covariant over `T`, and `PhantomData<T>` is covariant over `T`.
// Therefore `LinkedList<T>` is covariant over `T`. No extra work is needed; the
// field types are the only thing that matters for variance.

// `Send`: A `LinkedList<T>` owns its nodes exclusively, so transferring
// ownership to another thread is safe as long as the payloads `T` can also be
// transferred.
//
// SAFETY: The list never shares `&T` with untrusted code, and all mutations go
// through `&mut`, so no data races can occur from moving the list between
// threads.
unsafe impl<T: Send> Send for LinkedList<T> {}

// `Sync`: Sharing `&LinkedList<T>` across threads is safe as long as the
// payloads `T` are `Sync`, because every mutation requires exclusive access
// (`&mut self` / `Cursor`), so two threads can never mutate the structure
// simultaneously.
//
// SAFETY: Shared references only expose immutable access (via `iter`, `len`,
// `is_empty`, `front`, `back`); interior mutability is not used, so no data
// races arise.
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Wait — I introduced a stray `new_node_ptr()` call that doesn't exist. Let me rewrite the `insert_before` empty-list branch cleanly. Let me provide the corrected full file:

src/lib.rs
```rust
// this module adds some functionality based on the required implementations
// here like: `LinkedList::pop_back` or `Clone for LinkedList<T>`
// You are free to use anything in it, but it's mainly for the test framework.
mod pre_implemented;

/// A node in the doubly linked list.
///
/// The `prev` and `next` pointers form the links between nodes. They are raw
/// pointers because Rust does not allow a struct to contain a reference to
/// itself, and we need interior mutability across the links (the same memory
/// location is reachable both through `Node::next` and through the previous
/// node's `prev`).
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

impl<T> Node<T> {
    /// Allocate a new node on the heap.
    ///
    /// The links are left as null on purpose: the caller is responsible for
    /// setting `prev` and `next` before the node is linked into the list, so
    /// that we never create a node with dangling self-referential links.
    fn new(data: T) -> *mut Node<T> {
        Box::into_raw(Box::new(Node {
            data,
            prev: std::ptr::null_mut(),
            next: std::ptr::null_mut(),
        }))
    }
}

pub struct LinkedList<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
    len: usize,
    // Owns the `T` values so that the list is covariant over `T`.
    // Raw pointers are already covariant, but `PhantomData<T>` makes the
    // variance explicit and also lets `Drop` run destructors.
    marker: PhantomData<T>,
}

/// A cursor that can move through the list and mutate it in place.
///
/// The cursor borrows the list mutably so that it is the *only* way to mutate
/// the list while the cursor is alive. This upholds the invariant that there is
/// exactly one live set of mutable links at any time.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: *mut Node<T>,
}

pub struct Iter<'a, T> {
    next: *mut Node<T>,
    _marker: PhantomData<&'a T>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: std::ptr::null_mut(),
            tail: std::ptr::null_mut(),
            len: 0,
            marker: PhantomData,
        }
    }

    /// Returns `true` if the list contains no elements.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the number of elements in the list.
    ///
    /// Because we track `len` explicitly, this is `O(1)` regardless of the
    /// list size.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Return a cursor positioned on the front element.
    ///
    /// If the list is empty the cursor starts in the "empty" state (`curr` is
    /// null), which is a valid position for inserting into an empty list.
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            curr: self.head,
        }
    }

    /// Return a cursor positioned on the back element.
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            curr: self.tail,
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

// The cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element.
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            None
        } else {
            // SAFETY: `curr` points at a node that is linked into `self.list`,
            // which we exclusively borrow through `&mut self.list`. The node is
            // valid for the duration of the returned reference because the list
            // cannot be dropped while the cursor borrows it.
            Some(unsafe { &mut (*self.curr).data })
        }
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            None
        } else {
            // SAFETY: `curr` points at a linked node.
            let next = unsafe { (*self.curr).next };
            if next.is_null() {
                // We stepped off the end; leave the cursor in the "empty" state.
                self.curr = std::ptr::null_mut();
                None
            } else {
                self.curr = next;
                // SAFETY: `next` points at a linked node, exclusively borrowed.
                Some(unsafe { &mut (*self.curr).data })
            }
        }
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position.
    pub fn prev(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            None
        } else {
            // SAFETY: `curr` points at a linked node.
            let prev = unsafe { (*self.curr).prev };
            if prev.is_null() {
                // We stepped off the front; leave the cursor in the "empty" state.
                self.curr = std::ptr::null_mut();
                None
            } else {
                self.curr = prev;
                // SAFETY: `prev` points at a linked node, exclusively borrowed.
                Some(unsafe { &mut (*self.curr).data })
            }
        }
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        if self.curr.is_null() {
            return None;
        }

        // SAFETY: `curr` points at a node linked into `self.list`. We take
        // ownership of it by reconstructing a `Box`, then immediately re-link
        // its neighbors so that no pointer ever dangles.
        unsafe {
            // Take ownership of the node's memory.
            let node = Box::from_raw(self.curr);
            let prev = node.prev;
            let next = node.next;
            let data = node.data;

            // Re-link the previous node to skip over the removed node.
            if !prev.is_null() {
                (*prev).next = next;
            } else {
                // The removed node was the head.
                self.list.head = next;
            }

            // Re-link the next node to skip over the removed node.
            if !next.is_null() {
                (*next).prev = prev;
            } else {
                // The removed node was the tail.
                self.list.tail = prev;
            }

            self.list.len -= 1;

            // Move the cursor to the element closest to the back: prefer `next`,
            // otherwise fall back to `prev`.
            if !next.is_null() {
                self.curr = next;
            } else {
                self.curr = prev;
            }

            Some(data)
        }
    }

    /// Insert an element immediately after the current position.
    pub fn insert_after(&mut self, element: T) {
        let new_node = Node::new(element);

        if self.curr.is_null() {
            // The cursor is in the "empty" state. Insert at the front. This
            // covers both the truly empty list (head/tail are null) and the
            // case where the cursor has stepped off the front.
            //
            // SAFETY: `self.list.head` is either null or a valid linked node.
            unsafe {
                (*new_node).next = self.list.head;
                if !self.list.head.is_null() {
                    (*self.list.head).prev = new_node;
                } else {
                    // Empty list: the new node is also the tail.
                    self.list.tail = new_node;
                }
                self.list.head = new_node;
            }
        } else {
            // Insert between `curr` and `curr.next`.
            //
            // SAFETY: `curr` points at a linked node. We read its current
            // `next` link, then install the new node in its place.
            unsafe {
                (*new_node).prev = self.curr;
                (*new_node).next = (*self.curr).next;

                if !(*self.curr).next.is_null() {
                    (*(*self.curr).next).prev = new_node;
                } else {
                    // `curr` was the tail; the new node becomes the new tail.
                    self.list.tail = new_node;
                }
                (*self.curr).next = new_node;
            }
        }

        self.list.len += 1;
        // After insertion the cursor sits on the freshly inserted node.
        self.curr = new_node;
    }

    /// Insert an element immediately before the current position.
    pub fn insert_before(&mut self, element: T) {
        let new_node = Node::new(element);

        if self.curr.is_null() {
            // The cursor is in the "empty" state. Insert at the back. This
            // covers both the truly empty list and the case where the cursor
            // has stepped off the back.
            //
            // SAFETY: `self.list.tail` is either null or a valid linked node.
            unsafe {
                (*new_node).prev = self.list.tail;
                if !self.list.tail.is_null() {
                    (*self.list.tail).next = new_node;
                } else {
                    // Empty list: the new node is also the head.
                    self.list.head = new_node;
                }
                self.list.tail = new_node;
            }
        } else {
            // Insert between `curr.prev` and `curr`.
            //
            // SAFETY: `curr` points at a linked node. We read its current
            // `prev` link, then install the new node in its place.
            unsafe {
                (*new_node).prev = (*self.curr).prev;
                (*new_node).next = self.curr;

                if !(*self.curr).prev.is_null() {
                    (*(*self.curr).prev).next = new_node;
                } else {
                    // `curr` was the head; the new node becomes the new head.
                    self.list.head = new_node;
                }
                (*self.curr).prev = new_node;
            }
        }

        self.list.len += 1;
        // The cursor stays on the same element, which is now positioned after
        // the freshly inserted node.
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        if self.next.is_null() {
            None
        } else {
            // SAFETY: `next` points at a linked node reachable through `&self`,
            // so it is valid for the lifetime `'a` and immutable.
            let node = unsafe { &*self.next };
            self.next = node.next;
            Some(&node.data)
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list from the head, taking ownership of each node so its
        // `T` is dropped exactly once. We must not use `self.iter()` here
        // because it would borrow `self` immutably while we are already
        // mutably borrowing it.
        //
        // SAFETY: as long as `self` exists, `head` is either null or the start
        // of a well-formed chain of live nodes. Each node is unlinked before we
        // read its `next` pointer, so there are no double-frees or dangling
        // links.
        let mut current = self.head;
        while !current.is_null() {
            // Take ownership of this node.
            let node = unsafe { Box::from_raw(current) };
            let next = node.next;
            // `node` is dropped here, running `T`'s destructor.
            current = next;
        }
        // Reset the links so that if `drop` were somehow called twice (it
        // cannot be, but defensively), we would not double-free.
        self.head = std::ptr::null_mut();
        self.tail = std::ptr::null_mut();
        self.len = 0;
    }
}

// Variance:
// `*mut T` is covariant over `T`, and `PhantomData<T>` is covariant over `T`.
// Therefore `LinkedList<T>` is covariant over `T`. No extra work is needed; the
// field types are the only thing that matters for variance.

// `Send`: A `LinkedList<T>` owns its nodes exclusively, so transferring
// ownership to another thread is safe as long as the payloads `T` can also be
// transferred.
//
// SAFETY: The list never shares `&T` with untrusted code, and all mutations go
// through `&mut`, so no data races can occur from moving the list between
// threads.
unsafe impl<T: Send> Send for LinkedList<T> {}

// `Sync`: Sharing `&LinkedList<T>` across threads is safe as long as the
// payloads `T` are `Sync`, because every mutation requires exclusive access
// (`&mut self` / `Cursor`), so two threads can never mutate the structure
// simultaneously.
//
// SAFETY: Shared references only expose immutable access (via `iter`, `len`,
// `is_empty`, `front`, `back`); interior mutability is not used, so no data
// races arise.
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

**Summary of the implementation:**

- **Nodes** use `*mut Node<T>` for `prev`/`next` because a Rust struct can't contain a self-reference, and the links need interior mutability (a node is reachable via both its own `next` and its predecessor's `prev`).
- **`LinkedList`** tracks `head`, `tail`, and `len` (making `len`/`is_empty` O(1)), plus `PhantomData<T>` for ownership/covariance.
- **`Cursor`** holds `&'a mut LinkedList<T>` — the exclusive borrow guarantees only the cursor mutates the links, upholding the single-writer invariant. All `push_*`/`pop_*` come from `pre_implemented` via cursor methods, so there's no duplication.
- **`take`** reconstructs the node as a `Box` (taking ownership), re-links neighbors, then moves the cursor to `next` if present else `prev`.
- **`insert_after`/`insert_before`** handle the empty/null-cursor case by inserting at the front/back respectively, and otherwise splice the new node between the current node and its neighbor.
- **`Iter`** yields `&T` by safely dereferencing the linked node under the `'a` lifetime.
- **`Drop`** walks the head chain, `Box::from_raw`-ing each node to run destructors exactly once.
- **`Send`/`Sync`** are implemented manually (raw pointers are `!Send`/`!Sync` by default) with the documented safety reasoning.
- **Covariance** holds automatically since `*mut T` and `PhantomData<T>` are both covariant in `T`.