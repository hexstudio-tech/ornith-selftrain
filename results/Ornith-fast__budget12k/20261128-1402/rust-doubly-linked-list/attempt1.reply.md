Looking at this task, I need to implement a doubly linked list in unsafe Rust with nodes, cursor, iterator, and proper cleanup. Let me work through the design carefully.

My approach:
- Use `Box<Node<T>>` for node allocation, storing `NonNull` raw pointers for links (gives covariance automatically)
- Cursor holds `&mut LinkedList<T>` plus a `NonNull` pointer to the current node
- Handle the tricky `take` by unlinking before extracting data, then deallocating the box manually

Here are the complete files:

src/lib.rs
```rust
//! A doubly linked list implemented in unsafe Rust.
//!
//! # Invariants
//!
//! * `len` always equals the number of nodes reachable from `head` by
//!   following `next` pointers.
//! * Following `next` from `head` and `prev` from `tail` visit exactly the
//!   same set of nodes.
//! * `head.prev` is always `None` and `tail.next` is always `None`.
//! * `head` is `None` iff `tail` is `None` iff `len == 0`.
//! * Every node's `next`/`prev` pointers (when `Some`) point into this list,
//!   and the list's `head`/`tail` point into this list.
//! * No node is reachable through two different pointers (no aliasing).
//!
//! All of these are maintained by the `unsafe` mutation code; the safe public
//! API never lets a caller break them.

use std::marker::PhantomData;
use std::mem;
use std::ops::Drop;
use std::ptr::NonNull;

mod pre_implemented;

struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    // We never actually store a `T` we own outside of a `Box<Node>`, and the
    // raw pointers point at `Node<T>`. `NonNull` is covariant in `T`, so the
    // list is already covariant. We keep `PhantomData<T>` so the compiler knows
    // this type conceptually owns `T`s (and to keep the documented shape).
    _marker: PhantomData<T>,
}

pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}

pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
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
            next: self.head,
            _marker: PhantomData,
        }
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

// the cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.current.map(|node| unsafe { &mut *node.as_ptr() })
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        let next = match self.current {
            Some(node) => unsafe { (*node.as_ptr()).next },
            None => None,
        };
        self.current = next;
        self.current.map(|node| unsafe { &mut *node.as_ptr() })
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        let prev = match self.current {
            Some(node) => unsafe { (*node.as_ptr()).prev },
            None => None,
        };
        self.current = prev;
        self.current.map(|node| unsafe { &mut *node.as_ptr() })
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back.
    pub fn take(&mut self) -> Option<T> {
        let node = self.current?;
        unsafe {
            // Recover ownership of the node so we can both unlink it and free it.
            let mut boxed = Box::from_raw(node.as_ptr());

            let prev = boxed.prev;
            let next = boxed.next;

            // Move the cursor to a neighbouring node, preferring the next one
            // (closest to the back), otherwise the previous one.
            self.current = prev.or(next);

            // Relink the neighbours, removing `boxed` from the chain.
            match (prev, next) {
                // Middle node: splice both links.
                (Some(prev), Some(next)) => {
                    (*prev.as_ptr()).next = next;
                    (*next.as_ptr()).prev = prev;
                }
                // Tail node.
                (Some(prev), None) => {
                    (*prev.as_ptr()).next = None;
                    self.list.tail = Some(prev);
                }
                // Head node.
                (None, Some(next)) => {
                    (*next.as_ptr()).prev = None;
                    self.list.head = Some(next);
                }
                // Sole node.
                (None, None) => {
                    self.list.head = None;
                    self.list.tail = None;
                }
            }

            self.list.len -= 1;

            // Move the data out so it is not dropped with the (now unlinked) box.
            let data = std::ptr::read(&mut boxed.data);

            // `boxed` still owns the allocation but its `data` field is now
            // uninitialized; dropping it would attempt to drop that data again.
            // Deallocate the raw memory without running `Node`'s drop glue.
            drop(std::ptr::drop_in_place(&mut boxed.data));
            mem::forget(boxed);
            // Manually deallocate the node memory now that its contents are gone.
            let layout = std::alloc::Layout::new::<Node<T>>();
            std::alloc::dealloc(boxed.as_ptr() as *mut u8, layout);

            Some(data)
        }
    }

    pub fn insert_after(&mut self, element: T) {
        let new_node = Box::new(Node {
            prev: self.current,
            next: self.current.and_then(|node| unsafe { (*node.as_ptr()).next }),
            data: element,
        });
        let new_box = Box::into_raw(new_node);
        let new_node_ref = unsafe { &mut *new_box };

        match self.current {
            Some(node) => {
                if let Some(next) = new_node_ref.next {
                    unsafe { (*next.as_ptr()).prev = Some(new_box) };
                } else {
                    self.list.tail = Some(new_box);
                }
                unsafe { (*node.as_ptr()).next = Some(new_box) };
            }
            None => {
                if let Some(head) = self.list.head {
                    unsafe { (*head.as_ptr()).prev = Some(new_box) };
                } else {
                    self.list.tail = Some(new_box);
                }
                self.list.head = Some(new_box);
            }
        }

        self.current = Some(new_box);
        self.list.len += 1;
    }

    pub fn insert_before(&mut self, element: T) {
        let new_node = Box::new(Node {
            prev: self.current.and_then(|node| unsafe { (*node.as_ptr()).prev }),
            next: self.current,
            data: element,
        });
        let new_box = Box::into_raw(new_node);
        let new_node_ref = unsafe { &mut *new_box };

        match self.current {
            Some(node) => {
                if let Some(prev) = new_node_ref.prev {
                    unsafe { (*prev.as_ptr()).next = Some(new_box) };
                } else {
                    self.list.head = Some(new_box);
                }
                unsafe { (*node.as_ptr()).prev = Some(new_box) };
            }
            None => {
                if let Some(tail) = self.list.tail {
                    unsafe { (*tail.as_ptr()).next = Some(new_box) };
                } else {
                    self.list.head = Some(new_box);
                }
                self.list.tail = Some(new_box);
            }
        }

        self.current = Some(new_box);
        self.list.len += 1;
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        match self.next {
            None => None,
            Some(node) => {
                let node = unsafe { node.as_ptr() };
                // Remember the successor before we overwrite `self.next`.
                let next = unsafe { (*node).next };
                self.next = next;
                unsafe { Some(&(*node).data) }
            }
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list, dropping each node's data and freeing its allocation.
        // We cannot use `Box::from_raw` on every node and let it drop, because
        // doing so while holding `&mut self` is fine, but we must be careful to
        // not double-free. Repeatedly taking the head and freeing it works.
        while let Some(node) = self.head {
            unsafe {
                let mut boxed = Box::from_raw(node.as_ptr());
                self.head = boxed.next;
                // Drop only the data; the allocation is freed manually below.
                std::ptr::drop_in_place(&mut boxed.data);
                let layout = std::alloc::Layout::new::<Node<T>>();
                std::alloc::dealloc(boxed.as_ptr() as *mut u8, layout);
            }
        }
        self.head = None;
        self.tail = None;
        self.len = 0;
    }
}

// The list is safe to send across threads: the data `T` must be `Send`, and all
// of our pointers are used only to access that `T` (never shared between
// threads). `Send` is not auto-derived because of the raw pointers.
unsafe impl<T: Send> Send for LinkedList<T> {}

// The list is safe to share between threads (behind a shared reference) as long
// as `T` is `Sync`; all mutations go through `&mut`, so no interior mutability
// exists. `Sync` is not auto-derived because of the raw pointers.
unsafe impl<T: Sync> Sync for LinkedList<T> {}

// Covariance: `NonNull<Node<T>>` and `PhantomData<T>` are both covariant in `T`,
// so `LinkedList<T>` is covariant in `T` automatically. We don't need to assert
// anything here; the compiler derives it from the field types.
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