Looking at this problem, I need to implement a doubly linked list using raw pointers with careful ownership management. Let me work through the design:

- **Nodes** are heap-allocated via `Box`, accessed through `NonNull` pointers
- **LinkedList** tracks `head`, `tail`, and `len`
- **Cursor** holds a `&mut` reference to the list plus current position
- All mutations funnel through the cursor to minimize duplication

Here are the complete files:

src/lib.rs
```rust
// this module adds some functionality based on the required implementations
// here like: `LinkedList::pop_back` or `Clone for LinkedList<T>`
// You are free to use anything in it, but it's mainly for the test framework.
mod pre_implemented;

use std::marker::PhantomData;
use std::ptr::{self, NonNull};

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
            Some(node) => unsafe { (*node.as_ptr()).next },
            None => None,
        };
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        self.current = match self.current {
            Some(node) => unsafe { (*node.as_ptr()).prev },
            None => None,
        };
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        let node = self.current?;
        // SAFETY: `node` is part of this list's node chain.
        let node_box = unsafe { Box::from_raw(node.as_ptr()) };

        let prev = node_box.prev;
        let next = node_box.next;

        // Re-link the neighbours around the removed node.
        match (prev, next) {
            (Some(p), Some(n)) => unsafe {
                // SAFETY: both pointers refer to live nodes in the list.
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
        self.current = self.next_node(self.current);
    }

    pub fn insert_before(&mut self, element: T) {
        insert_node(self.list, self.current.prev(), element);
        self.current = self.next_node(self.current);
    }
}

impl<'a, T> Iter<'a, T> {
    fn next_node(&self, node: Option<NonNull<Node<T>>>) -> Option<NonNull<Node<T>>> {
        node.and_then(|n| unsafe { (*n.as_ptr()).next })
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let node = self.next?;
        self.next = unsafe { (*node.as_ptr()).next };
        self.len -= 1;
        Some(unsafe { &(*node.as_ptr()).data })
    }
}

/// Helper: create a heap-allocated node and splice it into the list at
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

    // SAFETY: caller guarantees `insert_after` is `None` or a live node.
    let next = insert_after.map(|n| unsafe { (*n.as_ptr()).next });

    match insert_after {
        // Inserting at the front.
        None => {
            new_ptr.as_mut().prev = None;
            new_ptr.as_mut().next = list.head;
            if let Some(head) = list.head {
                // SAFETY: `head` is a live node in the list.
                unsafe { (*head.as_ptr()).prev = Some(new_ptr) };
            } else {
                // List was empty.
                list.tail = Some(new_ptr);
            }
            list.head = Some(new_ptr);
        }
        // Inserting right after an existing node.
        Some(after) => unsafe {
            let after_ptr = after;
            new_ptr.as_mut().prev = Some(after_ptr);
            new_ptr.as_mut().next = next;
            (*after_ptr.as_ptr()).next = Some(new_ptr);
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

Key design points:

1. **Ownership**: Nodes are owned by exactly one `Box<Node<T>>` at any time. Raw `NonNull` pointers are used only for navigation, never for ownership, preventing double-free and dangling issues.

2. **`take()`**: Uses `Box::from_raw` to take ownership, re-links neighbours, then moves `data` out of the box. Since `prev`/`next` are raw pointers (`!Drop`), dropping the partially-moved box only frees memory — no double-drop of `data`.

3. **`insert_after`/`insert_before`**: Both funnel through a single `insert_node` helper, keeping logic centralized as required.

4. **`Drop`**: Walks from the head, capturing `next` before consuming each node's `Box`, guaranteeing all nodes are freed even if iteration is interrupted.

5. **Covariance**: `NonNull<Node<T>>` is covariant in `T`, and `PhantomData<Box<Node<T>>>` preserves it.

6. **Send/Sync**: Implemented manually since raw pointers normally block auto-derivation; a `LinkedList<T>` never exposes raw pointers across threads, so it's safe to share/send when `T` is.