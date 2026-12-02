Looking at the errors, I need to fix several issues:

1. **Unused `self` import** — remove it
2. **`next_node` on `Cursor`** — I defined it on `Iter`; I'll make it a module-level function
3. **`self.current.prev()` on `Option`** — use `and_then` to extract the prev pointer
4. **`Option<Option<...>>` mismatch** — flatten the `next` computation
5. **`E0503` in `cursor_front`/`cursor_back`** — read `head`/`tail` before the mutable borrow

src/lib.rs
```rust
// this module adds some functionality based on the required implementations
// here like: `LinkedList::pop_back` or `Clone for LinkedList<T>`
// You are free to use anything in it, but it's mainly for the test framework.
mod pre_implemented;

use std::marker::PhantomData;
use std::ptr::NonNull;

/// A node in the doubly linked list.
///
/// Nodes own their data (`T`) but reach their neighbours only through raw
/// pointers. Ownership of the neighbouring nodes is always held by exactly one
/// `Box` somewhere in the list, so there is never double ownership.
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

/// A doubly linked list supporting O(1) push/pop at both ends and efficient
/// mutation through a [`Cursor`].
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    // We take ownership of the heap-allocated nodes back in `Drop` via
    // `Box::from_raw`. Tell the compiler (and the drop checker) that the list
    // conceptually owns `Node<T>` values so it can correctly reason about
    // dropping. `Box<Node<T>>` is covariant in `T`, preserving covariance.
    _owner: PhantomData<Box<Node<T>>>,
}

/// A cursor that is positioned at (or conceptually between) elements and can
/// mutate the list in place. The lifetime `'a` ties every reference the cursor
/// hands out to the borrow of the list, so no reference can outlive the list.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}

/// A forward iterator over the elements of a [`LinkedList`].
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    len: usize,
    // Enforce that the yielded references live at most as long as the borrow
    // that produced the iterator (`'a`).
    _marker: PhantomData<&'a T>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: None,
            len: 0,
            _owner: PhantomData,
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
        // Read `head` before taking the mutable borrow so the two borrows don't
        // overlap.
        let head = self.head;
        Cursor {
            list: self,
            current: head,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        let tail = self.tail;
        Cursor {
            list: self,
            current: tail,
        }
    }

    /// Return an iterator that moves from front to back
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head,
            len: self.len,
            _marker: PhantomData,
        }
    }
}

impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.current.as_ref().map(|node| unsafe {
            // SAFETY: `node` was obtained from this list's own `head`/`tail`
            // chain, so it points to a live, correctly initialised `Node`.
            &mut (*node.as_ptr()).data
        })
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        self.current = match self.current {
            Some(node) => unsafe {
                // SAFETY: `node` is a live node in this list.
                (*node.as_ptr()).next
            },
            None => None,
        };
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        self.current = match self.current {
            Some(node) => unsafe {
                // SAFETY: `node` is a live node in this list.
                (*node.as_ptr()).prev
            },
            None => None,
        };
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        let node = self.current?;
        // SAFETY: `node` is part of the list we own and are removing, so we may
        // take ownership of the backing `Box` again.
        let node_box = unsafe { Box::from_raw(node.as_ptr()) };

        let prev = node_box.prev;
        let next = node_box.next;

        // Re-link the neighbours around the removed node.
        match (prev, next) {
            (Some(p), Some(n)) => unsafe {
                // SAFETY: `p` and `n` are live nodes in the list.
                (*p.as_ptr()).next = Some(n);
                (*n.as_ptr()).prev = Some(p);
            },
            (Some(p), None) => unsafe {
                // SAFETY: `p` is a live node in the list.
                (*p.as_ptr()).next = None;
                self.list.tail = Some(p);
            },
            (None, Some(n)) => unsafe {
                // SAFETY: `n` is a live node in the list.
                (*n.as_ptr()).prev = None;
                self.list.head = Some(n);
            },
            (None, None) => {
                self.list.head = None;
                self.list.tail = None;
            }
        }
        self.list.len -= 1;

        // The node's data is moved out of the box; `prev`/`next` are raw
        // pointers that own nothing, so dropping the (now partially moved) box
        // only frees the memory.
        let data = node_box.data;
        self.current = next.or(prev);
        Some(data)
    }

    pub fn insert_after(&mut self, element: T) {
        insert_node(self.list, self.current, element);
        self.current = next_node(self.current);
    }

    pub fn insert_before(&mut self, element: T) {
        // Inserting before `current` is the same as inserting after `current`'s
        // previous node (or at the front if `current` is `None`).
        let insert_after = self.current.and_then(|n| unsafe { (*n.as_ptr()).prev });
        insert_node(self.list, insert_after, element);
        self.current = next_node(self.current);
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let node = self.next?;
        self.next = next_node(node);
        self.len -= 1;
        // SAFETY: `node` is a live node borrowed from `self`.
        Some(unsafe { &(*node.as_ptr()).data })
    }
}

/// Return the node following `node` in the list, if any.
fn next_node<T>(node: Option<NonNull<Node<T>>>) -> Option<NonNull<Node<T>>> {
    node.and_then(|n| unsafe { (*n.as_ptr()).next })
}

/// Create a heap-allocated node and splice it into the list right after
/// `insert_after` (where `None` means "at the front").
///
/// SAFETY: `insert_after` must be `None` or point to a live node in `list`.
fn insert_node<T>(list: &mut LinkedList<T>, insert_after: Option<NonNull<Node<T>>>, element: T) {
    let node = Box::new(Node {
        data: element,
        prev: None,
        next: None,
    });
    let new_ptr = NonNull::new(Box::into_raw(node)).expect("allocated box is non-null");

    // Read the node that will come after the new node *before* we mutate
    // anything, so the re-linking below stays consistent.
    let next = match insert_after {
        Some(n) => unsafe { (*n.as_ptr()).next },
        None => None,
    };

    match insert_after {
        // Inserting at the front.
        None => {
            new_ptr.as_mut().prev = None;
            new_ptr.as_mut().next = list.head;
            if let Some(head) = list.head {
                // SAFETY: `head` is a live node in the list.
                unsafe { (*head.as_ptr()).prev = Some(new_ptr) };
            } else {
                // The list was empty.
                list.tail = Some(new_ptr);
            }
            list.head = Some(new_ptr);
        }
        // Inserting right after an existing node.
        Some(after) => unsafe {
            new_ptr.as_mut().prev = Some(after);
            new_ptr.as_mut().next = next;
            (*after.as_ptr()).next = Some(new_ptr);
            if let Some(n) = next {
                // SAFETY: `n` is a live node in the list.
                (*n.as_ptr()).prev = Some(new_ptr);
            } else {
                // Inserting at the back.
                list.tail = Some(new_ptr);
            }
        },
    }

    list.len += 1;
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list from the head, reclaiming each node's memory. We read
        // the `next` pointer before dropping the box so we can continue the
        // traversal after ownership of the node is consumed.
        let mut current = self.head;
        while let Some(node) = current {
            // SAFETY: `node` is part of the list we own and are about to free.
            let next = unsafe { (*node.as_ptr()).next };
            unsafe { drop(Box::from_raw(node.as_ptr())) };
            current = next;
        }
        self.head = None;
        self.tail = None;
        self.len = 0;
    }
}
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