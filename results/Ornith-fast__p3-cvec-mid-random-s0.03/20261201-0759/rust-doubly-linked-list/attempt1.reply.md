Looking at this task, I need to implement a doubly linked list in unsafe Rust with nodes, cursor, iterator, drop, and manual Send/Sync impls.

Let me design the structure carefully:
- `Node<T>` with data and prev/next `NonNull` pointers
- `LinkedList<T>` tracking head, tail, len
- `Cursor<'a, T>` holding a mutable reference to the list + current position
- `Iter<'a, T>` for front-to-back iteration

Key invariants: head's prev is None, tail's next is None, links are bidirectionally consistent, len is accurate.

src/lib.rs
```rust
use std::marker::PhantomData;
use std::ptr::NonNull;

/// A single node in the doubly linked list.
///
/// Each node owns its `data` and stores raw pointers to its neighbours.
/// The `prev`/`next` pointers are `None` at the ends of the list.
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

/// A doubly linked list supporting O(1) prepend/append and cursor-based mutation.
///
/// # Invariants
/// - `head`/`tail` point at the first/last node, or `None` when empty.
/// - For every node, `node.next.prev == node` and `node.prev.next == node`.
/// - `head` node has `prev == None`; `tail` node has `next == None`.
/// - `len` equals the number of live nodes.
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    // Owns the `data` of the list so that `Drop` runs on each element.
    _marker: PhantomData<T>,
}

/// A cursor that is positioned at (or between) elements and can mutate the list in place.
///
/// The cursor borrows the list mutably, so it can never outlive the list and can never
/// produce two live `&mut` references into the same node.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}

/// An iterator over the elements of a list, from front to back.
pub struct Iter<'a, T> {
    head: Option<NonNull<Node<T>>>,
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
            head: self.head,
            _marker: PhantomData,
        }
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

// The cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.current.map(|curr| unsafe {
            // SAFETY: `curr` points to a live, allocated node owned by this list.
            // Because we hold `&mut self.list`, no other `&mut` into the list exists,
            // so this mutable reference does not alias any other live reference.
            &mut (*curr.as_ptr()).data
        })
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        let curr = self.current?;
        // SAFETY: `curr` points to a live node, so reading its `next` link is valid.
        let next = unsafe { (*curr.as_ptr()).next };
        self.current = next;
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        let curr = self.current?;
        // SAFETY: `curr` points to a live node, so reading its `prev` link is valid.
        let prev = unsafe { (*curr.as_ptr()).prev };
        self.current = prev;
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back.
    pub fn take(&mut self) -> Option<T> {
        let curr = self.current?;
        unsafe {
            // SAFETY: `curr` points to a live node owned by this list.
            let node = Box::from_raw(curr.as_ptr());

            // Capture the data and the links before the box is dropped.
            let data = node.data;
            let prev = node.prev;
            let next = node.next;

            // Relink the neighbours to bypass the removed node.
            if let Some(prev) = prev {
                // SAFETY: `prev` points to a live node in the list.
                (*prev.as_ptr()).next = next;
            } else {
                // Removing the head.
                self.list.head = next;
            }
            if let Some(next) = next {
                // SAFETY: `next` points to a live node in the list.
                (*next.as_ptr()).prev = prev;
            } else {
                // Removing the tail.
                self.list.tail = prev;
            }

            // `node` is dropped here; `data` was moved out, so it is not dropped twice.
            drop(node);

            self.list.len -= 1;
            // Move to the neighbour closest to the back (falling back to prev).
            self.list.current = next.or(prev);
            Some(data)
        }
    }

    pub fn insert_after(&mut self, element: T) {
        let new_node_ptr = Box::into_raw(Box::new(Node {
            data: element,
            prev: self.list.current,
            next: None,
        }));
        // SAFETY: `Box::into_raw` always yields a non-null pointer to valid memory.
        let new_node = unsafe { NonNull::new_unchecked(new_node_ptr) };

        unsafe {
            match self.list.current {
                Some(curr) => {
                    // SAFETY: `curr` points to a live node.
                    let old_next = (*curr.as_ptr()).next;
                    (*curr.as_ptr()).next = Some(new_node);
                    if let Some(old_next) = old_next {
                        // SAFETY: `old_next` points to a live node in the list.
                        (*old_next.as_ptr()).prev = Some(new_node);
                    } else {
                        // `curr` was the tail; the new node is now the tail.
                        self.list.tail = Some(new_node);
                    }
                }
                None => {
                    // Inserting into an empty list.
                    self.list.head = Some(new_node);
                    self.list.tail = Some(new_node);
                }
            }
        }
        self.list.len += 1;
        self.list.current = Some(new_node);
    }

    pub fn insert_before(&mut self, element: T) {
        let new_node_ptr = Box::into_raw(Box::new(Node {
            data: element,
            prev: None,
            next: self.list.current,
        }));
        // SAFETY: `Box::into_raw` always yields a non-null pointer to valid memory.
        let new_node = unsafe { NonNull::new_unchecked(new_node_ptr) };

        unsafe {
            match self.list.current {
                Some(curr) => {
                    // SAFETY: `curr` points to a live node.
                    let old_prev = (*curr.as_ptr()).prev;
                    (*curr.as_ptr()).prev = Some(new_node);
                    if let Some(old_prev) = old_prev {
                        // SAFETY: `old_prev` points to a live node in the list.
                        (*old_prev.as_ptr()).next = Some(new_node);
                    } else {
                        // `curr` was the head; the new node is now the head.
                        self.list.head = Some(new_node);
                    }
                }
                None => {
                    // Inserting into an empty list.
                    self.list.head = Some(new_node);
                    self.list.tail = Some(new_node);
                }
            }
        }
        self.list.len += 1;
        self.list.current = Some(new_node);
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        match self.head {
            None => None,
            Some(curr) => {
                // SAFETY: `curr` points to a live node that outlives the borrow `'a`
                // (the list owns it and is borrowed for `'a`).
                let next = unsafe { (*curr.as_ptr()).next };
                let data = unsafe { &(*curr.as_ptr()).data };
                self.head = next;
                // The reference is valid for as long as the list is borrowed (`'a`).
                Some(data)
            }
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk from head to tail, dropping each node's box. The links are still
        // intact while we walk, so we can follow `next` before dropping the node.
        let mut curr = self.head;
        while let Some(node) = curr {
            unsafe {
                // SAFETY: `curr` points to a live node in the list.
                let next = (*node.as_ptr()).next;
                drop(Box::from_raw(node.as_ptr()));
                curr = next;
            }
        }
    }
}

// # Safety
//
// `LinkedList` owns its nodes via raw pointers to `Box<Node<T>>`. The list never
// shares ownership of a node through a shared reference: every mutation requires
// `&mut self` (or a `Cursor` borrowing `&mut self`). Therefore a `LinkedList<T>`
// can be sent to another thread exactly when its elements can, i.e. when `T: Send`.
unsafe impl<T: Send> Send for LinkedList<T> {}

// # Safety
//
// Shared access (`&LinkedList<T>`) only ever yields shared `&T` references (via
// `iter`); it cannot produce interior mutability because mutation needs `&mut self`.
// Hence a `LinkedList<T>` can be safely shared across threads exactly when its
// elements can, i.e. when `T: Sync`.
unsafe impl<T: Sync> Sync for LinkedList<T> {}

// Covariance:
// - `Node<T>` is covariant in `T` (`data: T` is covariant, `NonNull<Node<T>>` is covariant).
// - `LinkedList<T>` is covariant in `T` (`NonNull<Node<T>>` fields and `PhantomData<T>` are covariant).
// - `Iter<'a, T>` is covariant in `T` (`NonNull` field and `PhantomData<&'a T>` are covariant).
```

Cargo.toml
```
[package]
name = "doubly-linked-list"
version = "0.0.0"
edition = "2021"

[features]
advanced = []
default = ["advanced"]
```