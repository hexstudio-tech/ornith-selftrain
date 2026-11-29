Looking at this task, I need to implement a doubly linked list in unsafe Rust with a cursor and iterator. Let me design it carefully with proper invariants.

My approach: use a doubly-linked list of nodes with raw pointers (`*mut`), a `Cursor` that holds a mutable reference to the list plus a current node pointer, and careful `unsafe` handling with documentation of invariants.

src/lib.rs
```rust
// this module adds some functionality based on the required implementations
// here like: `LinkedList::pop_back` or `Clone for LinkedList<T>`
// You are free to use anything in it, but it's mainly for the test framework.
mod pre_implemented;

/// A node in the doubly linked list.
///
/// `prev` and `next` are raw pointers. They are always valid while the node
/// is part of the list, and are `null` at the list boundaries (head has no
/// `prev`, tail has no `next`).
struct LinkedListNode<T> {
    prev: *mut LinkedListNode<T>,
    next: *mut LinkedListNode<T>,
    data: T,
}

struct LinkedList<T> {
    head: *mut LinkedListNode<T>,
    tail: *mut LinkedListNode<T>,
    len: usize,
}

pub struct LinkedList<T> {
    inner: LinkedList<T>,
}

pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: *mut LinkedListNode<T>,
}

pub struct Iter<'a, T> {
    current: *mut LinkedListNode<T>,
    len: usize,
    _marker: std::marker::PhantomData<&'a T>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            inner: LinkedList {
                head: std::ptr::null_mut(),
                tail: std::ptr::null_mut(),
                len: 0,
            }
        }
    }

    // You may be wondering why it's necessary to have is_empty()
    // when it can easily be determined from len().
    // It's good custom to have both because len() can be expensive for some types,
    // whereas is_empty() is almost always cheap.
    // (Also ask yourself whether len() is expensive for LinkedList)
    pub fn is_empty(&self) -> bool {
        self.inner.len == 0
    }

    pub fn len(&self) -> usize {
        self.inner.len
    }

    /// Return a cursor positioned on the front element
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: &mut self.inner,
            current: self.inner.head,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: &mut self.inner,
            current: self.inner.tail,
        }
    }

    /// Return an iterator that moves from front to back
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            current: self.inner.head,
            len: self.inner.len,
            _marker: std::marker::PhantomData,
        }
    }
}

// The cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        if self.current.is_null() {
            None
        } else {
            // SAFETY: `current` points at a live node owned by the list we hold
            // a mutable reference to. While this `&mut T` is alive the borrow
            // checker forbids touching `self` again, so no aliasing can occur.
            Some(unsafe { &mut (*self.current).data })
        }
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        if self.current.is_null() {
            return None;
        }
        let next_ptr = unsafe { (*self.current).next };
        self.current = next_ptr;
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        if self.current.is_null() {
            return None;
        }
        let prev_ptr = unsafe { (*self.current).prev };
        self.current = prev_ptr;
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        if self.current.is_null() {
            return None;
        }
        unsafe {
            // Reclaim ownership of the node so we can free it at end of scope.
            let node_box = std::ptr::Box::from_raw(self.current);
            // Move the fields out of the box. `prev`/`next` are raw pointers
            // (no Drop); `data` is moved out so the box's Drop won't double-drop it.
            let LinkedListNode { prev, next, data } = *node_box;

            // Rewire the neighbours to skip the removed node.
            if !prev.is_null() {
                // SAFETY: `prev` is a valid node because it is non-null and,
                // by the list invariant, always points at a live node.
                (*prev).next = next;
            } else {
                // Removed node was the head.
                self.list.head = next;
            }
            if !next.is_null() {
                // SAFETY: `next` is a valid node because it is non-null and,
                // by the list invariant, always points at a live node.
                (*next).prev = prev;
            } else {
                // Removed node was the tail.
                self.list.tail = prev;
            }

            self.list.len -= 1;
            // Leave the cursor on the neighbour closest to the back.
            self.current = next;

            // `node_box` (now moved-from) is dropped here, freeing the node's
            // memory. `data` has been moved out and is returned below.
            Some(data)
        }
    }

    pub fn insert_after(&mut self, element: T) {
        self.insert(self.current, element, InsertPosition::After)
    }

    pub fn insert_before(&mut self, element: T) {
        self.insert(self.current, element, InsertPosition::Before)
    }
}

enum InsertPosition {
    After,
    Before,
}

impl<T> Cursor<'_, T> {
    /// Insert `element` either just after or just before `node_ptr`, updating
    /// head/tail/len as necessary.
    fn insert(&mut self, node_ptr: *mut LinkedListNode<T>, element: T, position: InsertPosition) {
        unsafe {
            let new_node = Box::new(LinkedListNode {
                prev: std::ptr::null_mut(),
                next: std::ptr::null_mut(),
                data: element,
            });
            let new_ptr = Box::into_raw(new_node);

            match position {
                InsertPosition::After => {
                    let next_ptr = if node_ptr.is_null() {
                        self.list.head
                    } else {
                        (*node_ptr).next
                    };

                    (*new_ptr).prev = node_ptr;
                    (*new_ptr).next = next_ptr;

                    if !node_ptr.is_null() {
                        // SAFETY: `node_ptr` is a valid live node here.
                        (*node_ptr).next = new_ptr;
                        if next_ptr.is_null() {
                            // Inserted at the tail.
                            self.list.tail = new_ptr;
                        }
                    } else {
                        // Inserted into an empty list (or before the head): new node is head.
                        self.list.head = new_ptr;
                        self.list.tail = new_ptr;
                    }
                }
                InsertPosition::Before => {
                    let prev_ptr = if node_ptr.is_null() {
                        self.list.tail
                    } else {
                        (*node_ptr).prev
                    };

                    (*new_ptr).prev = prev_ptr;
                    (*new_ptr).next = node_ptr;

                    if !node_ptr.is_null() {
                        // SAFETY: `node_ptr` is a valid live node here.
                        (*node_ptr).prev = new_ptr;
                        if prev_ptr.is_null() {
                            // Inserted at the head.
                            self.list.head = new_ptr;
                        }
                    } else {
                        // Inserted into an empty list (or after the tail): new node is tail.
                        self.list.head = new_ptr;
                        self.list.tail = new_ptr;
                    }
                }
            }

            self.list.len += 1;
            // Keep the cursor on the freshly inserted element.
            self.current = new_ptr;
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        if self.current.is_null() || self.len == 0 {
            return None;
        }
        let node = self.current;
        // Advance before reading so the returned reference does not alias `self.current`.
        self.current = unsafe { (*node).next };
        self.len -= 1;
        // SAFETY: `node` points at a live node inside the list which is borrowed
        // for `'a`; the data therefore outlives `'a`. Widen the reference lifetime.
        Some(unsafe { std::mem::transmute::<&T, &'a T>(&(*node).data) })
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list from the head, freeing every node. Nodes are only
        // reachable through the list at this point, so no dangling pointers
        // can be produced.
        let mut current = self.inner.head;
        while !current.is_null() {
            // SAFETY: `current` is non-null and points at a node that is part
            // of this list (list invariant). Take ownership to free it.
            let next = unsafe { (*current).next };
            unsafe { drop(std::ptr::Box::from_raw(current)) };
            current = next;
        }
        self.inner.head = std::ptr::null_mut();
        self.inner.tail = std::ptr::null_mut();
    }
}

#[cfg(feature = "advanced")]
// SAFETY: A `LinkedList<T>` only ever contains `T` values owned by the list.
// Sending the list across threads is safe iff `T` is `Send`, because the only
// way to obtain a `T` is to take it out of the list (consuming ownership).
unsafe impl<T: Send> Send for LinkedList<T> {}

#[cfg(feature = "advanced")]
// SAFETY: Shared references to the list allow read-only traversal via `iter`.
// Mutations require `&mut`, so two shared references can never observe
// conflicting mutations. The list is `Sync` iff its contents are `Sync`.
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