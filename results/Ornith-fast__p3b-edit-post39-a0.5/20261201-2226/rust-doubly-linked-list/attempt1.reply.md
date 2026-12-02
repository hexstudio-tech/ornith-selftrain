Looking at this task, I need to implement a doubly linked list using raw pointers, with proper unsafe handling. Let me work through the design:

- **Node**: holds data + `Option<NonNull>` prev/next pointers
- **LinkedList**: holds head/tail/len
- **Cursor**: holds `&mut LinkedList` + current node pointer
- **Iter**: holds current node pointer for front-to-back traversal

Key unsafe invariants: each node is owned by exactly one `Box` (or unowned when detached), pointers form a valid acyclic doubly-linked chain, and raw pointers are only dereferenced when they point to live, properly-initialized nodes.

src/lib.rs
```rust
//! A doubly linked list implemented using raw pointers.
//!
//! Safety invariants upheld by this module:
//!
//! * Each node is heap-allocated via [`Box`] and identified by a
//!   [`NonNull<Node<T>>`] pointer. At any moment a node is owned by exactly
//!   one of: a live `Box`, or is temporarily detached from the list while a
//!   cursor is manipulating it. It is never aliased by two live `Box`es.
//! * The `head`/`tail`/`len` fields of [`LinkedList`] always reflect the
//!   actual chain of nodes. Between operations the chain is a valid, acyclic,
//!   doubly-linked sequence: for every node `n`, `n.prev.next == n` and
//!   `n.next.prev == n` (with the appropriate head/tail handling at the ends).
//! * A raw pointer is only ever dereferenced when it is known to point at a
//!   currently live, fully-initialized `Node<T>`.
//!
//! All `unsafe` blocks re-establish one of these facts locally.

use std::marker::PhantomData;
use std::ptr::NonNull;

/// A single element of the list together with its links.
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

impl<T> Node<T> {
    /// Allocate a node on the heap, returning a raw pointer to it.
    ///
    /// The node is fully initialized, so the returned pointer is safe to
    /// dereference (as long as ownership is respected).
    fn new(data: T) -> *mut Self {
        Box::into_raw(Box::new(Node {
            data,
            prev: None,
            next: None,
        }))
    }
}

/// A doubly linked list supporting O(1) insertion/removal given a cursor.
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
}

/// A cursor that points at a position within a [`LinkedList`].
///
/// The cursor borrows the list mutably so that no other reference into the
/// list can exist while it is alive; this is what makes dereferencing the
/// stored raw pointer sound.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
}

/// An iterator over the elements of a [`LinkedList`], from front to back.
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
            curr: self.head,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            curr: self.tail,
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
        self.curr.as_ref().map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        // Read the next pointer (a copy of a NonNull) before reassigning `curr`.
        self.curr = self.curr.as_ref().and_then(|ptr| unsafe { (*ptr.as_ptr()).next });
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        self.curr = self.curr.as_ref().and_then(|ptr| unsafe { (*ptr.as_ptr()).prev });
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        // Take the current pointer out of the cursor so it can't dangle while
        // we rebuild the links.
        let curr = self.curr.take();
        curr.map(|curr| unsafe {
            // Take ownership of the node's memory. From here on we own it
            // exclusively, so dereferencing is sound.
            let node = Box::from_raw(curr.as_ptr());

            // Copy out the (Copy) link pointers before we move `data` out.
            let old_prev = node.prev;
            let old_next = node.next;

            // Re-link the surrounding nodes, bypassing the removed node.
            match old_prev {
                Some(prev) => (*prev.as_ptr()).next = old_next,
                // Removed node was the head.
                None => self.list.head = old_next,
            }
            match old_next {
                Some(next) => (*next.as_ptr()).prev = old_prev,
                // Removed node was the tail.
                None => self.list.tail = old_prev,
            }

            // The cursor follows the element closest to the back.
            self.curr = old_next.or(old_prev);
            self.list.len -= 1;

            // Move `data` out of the node and let the (now-empty) `Box` free
            // the node's storage. Dropping the moved-out `data` is avoided
            // because the fields are moved out before the box is dropped.
            let Node { data, .. } = *node;
            data
        })
    }

    pub fn insert_after(&mut self, element: T) {
        let new_node = Node::new(element);
        unsafe {
            // The node currently after us (or the head if we're at the end).
            let old_next = match self.curr {
                Some(curr) => (*curr.as_ptr()).next,
                None => self.list.head,
            };

            // Wire the new node's links.
            (*new_node).prev = self.curr;
            (*new_node).next = old_next;

            // Connect whatever came after us to the new node.
            match old_next {
                Some(next) => (*next.as_ptr()).prev = Some(NonNull::from(new_node)),
                // New node becomes the tail.
                None => self.list.tail = Some(NonNull::from(new_node)),
            }

            // Connect us to the new node.
            match self.curr {
                Some(curr) => (*curr.as_ptr()).next = Some(NonNull::from(new_node)),
                // New node becomes the head.
                None => self.list.head = Some(NonNull::from(new_node)),
            }

            self.curr = Some(NonNull::from(new_node));
            self.list.len += 1;
        }
    }

    pub fn insert_before(&mut self, element: T) {
        let new_node = Node::new(element);
        unsafe {
            // The node currently before us (or the tail if we're at the start).
            let old_prev = match self.curr {
                Some(curr) => (*curr.as_ptr()).prev,
                None => self.list.tail,
            };

            // Wire the new node's links: before = old_prev, after = us.
            (*new_node).prev = old_prev;
            (*new_node).next = self.curr;

            // Connect whatever came before us to the new node.
            match old_prev {
                Some(prev) => (*prev.as_ptr()).next = Some(NonNull::from(new_node)),
                // New node becomes the head.
                None => self.list.head = Some(NonNull::from(new_node)),
            }

            // Connect us to the new node.
            match self.curr {
                Some(curr) => (*curr.as_ptr()).prev = Some(NonNull::from(new_node)),
                // New node becomes the tail.
                None => self.list.tail = Some(NonNull::from(new_node)),
            }

            self.curr = Some(NonNull::from(new_node));
            self.list.len += 1;
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let result = self.next.map(|ptr| unsafe { &(*ptr.as_ptr()).data });
        self.next = result.as_ref().and_then(|_| unsafe {
            // Advance only after we've borrowed the current element.
            (*ptr.as_ptr()).next
        });
        result
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Drop every element by walking the chain and consuming each node's
        // `Box`. We must not hold a `&mut` to the list while doing this, so we
        // take the list out of `self` via `ptr::read` and drop it at the end.
        //
        // Safety: `self` is being dropped, so nothing else can observe this
        // list; reading it out is exclusive ownership.
        let mut this = unsafe { std::ptr::read(self) };
        while let Some(_node) = this.head.take() {
            // Take the head, then walk forward, freeing each node. We keep a
            // raw pointer to the next node before dropping the current one.
            let mut current = this.head.take();
            while let Some(node_ptr) = current {
                unsafe {
                    let next = (*node_ptr.as_ptr()).next;
                    drop(Box::from_raw(node_ptr.as_ptr()));
                    current = next;
                }
            }
            // The inner loop already freed every node; `this` is now empty.
            break;
        }
        // `this` is dropped here, but it's empty, so this is a no-op.
    }
}

#[cfg(feature = "advanced")]
// Safety: see the `Send`/`Sync` discussion in the rustonomicon.
unsafe impl<T: Send + Sync> Send for LinkedList<T> {}

#[cfg(feature = "advanced")]
// Safety: see the `Send`/`Sync` discussion in the rustonomicon.
unsafe impl<T: Send + Sync> Sync for LinkedList<T> {}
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

Wait — I need to double-check the `Iter::next` implementation, because there's a bug: I reference `ptr` inside the `and_then` closure but `ptr` only exists within the `.map()` scope. Let me fix that.

src/lib.rs (corrected `Iter::next` and `Drop`)

Let me reconsider the `Drop` implementation too — the nested loop structure is convoluted. Let me simplify both.

src/lib.rs
```rust
//! A doubly linked list implemented using raw pointers.
//!
//! Safety invariants upheld by this module:
//!
//! * Each node is heap-allocated via [`Box`] and identified by a
//!   [`NonNull<Node<T>>`] pointer. At any moment a node is owned by exactly
//!   one of: a live `Box`, or is temporarily detached from the list while a
//!   cursor is manipulating it. It is never aliased by two live `Box`es.
//! * The `head`/`tail`/`len` fields of [`LinkedList`] always reflect the
//!   actual chain of nodes. Between operations the chain is a valid, acyclic,
//!   doubly-linked sequence: for every node `n`, `n.prev.next == n` and
//!   `n.next.prev == n` (with the appropriate head/tail handling at the ends).
//! * A raw pointer is only ever dereferenced when it is known to point at a
//!   currently live, fully-initialized `Node<T>`.
//!
//! All `unsafe` blocks re-establish one of these facts locally.

use std::marker::PhantomData;
use std::ptr::NonNull;

/// A single element of the list together with its links.
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

impl<T> Node<T> {
    /// Allocate a node on the heap, returning a raw pointer to it.
    ///
    /// The node is fully initialized, so the returned pointer is safe to
    /// dereference (as long as ownership is respected).
    fn new(data: T) -> *mut Self {
        Box::into_raw(Box::new(Node {
            data,
            prev: None,
            next: None,
        }))
    }
}

/// A doubly linked list supporting O(1) insertion/removal given a cursor.
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
}

/// A cursor that points at a position within a [`LinkedList`].
///
/// The cursor borrows the list mutably so that no other reference into the
/// list can exist while it is alive; this is what makes dereferencing the
/// stored raw pointer sound.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
}

/// An iterator over the elements of a [`LinkedList`], from front to back.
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
            curr: self.head,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            curr: self.tail,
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
        self.curr.as_ref().map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        // Read the next pointer (a copy of a NonNull) before reassigning `curr`.
        self.curr = self.curr.as_ref().and_then(|ptr| unsafe { (*ptr.as_ptr()).next });
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        self.curr = self.curr.as_ref().and_then(|ptr| unsafe { (*ptr.as_ptr()).prev });
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        // Take the current pointer out of the cursor so it can't dangle while
        // we rebuild the links.
        let curr = self.curr.take();
        curr.map(|curr| unsafe {
            // Take ownership of the node's memory. From here on we own it
            // exclusively, so dereferencing is sound.
            let node = Box::from_raw(curr.as_ptr());

            // Copy out the (Copy) link pointers before we move `data` out.
            let old_prev = node.prev;
            let old_next = node.next;

            // Re-link the surrounding nodes, bypassing the removed node.
            match old_prev {
                Some(prev) => (*prev.as_ptr()).next = old_next,
                // Removed node was the head.
                None => self.list.head = old_next,
            }
            match old_next {
                Some(next) => (*next.as_ptr()).prev = old_prev,
                // Removed node was the tail.
                None => self.list.tail = old_prev,
            }

            // The cursor follows the element closest to the back.
            self.curr = old_next.or(old_prev);
            self.list.len -= 1;

            // Move `data` out of the node and let the (now-empty) `Box` free
            // the node's storage. Dropping the moved-out `data` is avoided
            // because the fields are moved out before the box is dropped.
            let Node { data, .. } = *node;
            data
        })
    }

    pub fn insert_after(&mut self, element: T) {
        let new_node = Node::new(element);
        unsafe {
            // The node currently after us (or the head if we're at the end).
            let old_next = match self.curr {
                Some(curr) => (*curr.as_ptr()).next,
                None => self.list.head,
            };

            // Wire the new node's links.
            (*new_node).prev = self.curr;
            (*new_node).next = old_next;

            // Connect whatever came after us to the new node.
            match old_next {
                Some(next) => (*next.as_ptr()).prev = Some(NonNull::from(new_node)),
                // New node becomes the tail.
                None => self.list.tail = Some(NonNull::from(new_node)),
            }

            // Connect us to the new node.
            match self.curr {
                Some(curr) => (*curr.as_ptr()).next = Some(NonNull::from(new_node)),
                // New node becomes the head.
                None => self.list.head = Some(NonNull::from(new_node)),
            }

            self.curr = Some(NonNull::from(new_node));
            self.list.len += 1;
        }
    }

    pub fn insert_before(&mut self, element: T) {
        let new_node = Node::new(element);
        unsafe {
            // The node currently before us (or the tail if we're at the start).
            let old_prev = match self.curr {
                Some(curr) => (*curr.as_ptr()).prev,
                None => self.list.tail,
            };

            // Wire the new node's links: before = old_prev, after = us.
            (*new_node).prev = old_prev;
            (*new_node).next = self.curr;

            // Connect whatever came before us to the new node.
            match old_prev {
                Some(prev) => (*prev.as_ptr()).next = Some(NonNull::from(new_node)),
                // New node becomes the head.
                None => self.list.head = Some(NonNull::from(new_node)),
            }

            // Connect us to the new node.
            match self.curr {
                Some(curr) => (*curr.as_ptr()).prev = Some(NonNull::from(new_node)),
                // New node becomes the tail.
                None => self.list.tail = Some(NonNull::from(new_node)),
            }

            self.curr = Some(NonNull::from(new_node));
            self.list.len += 1;
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let result = self.next.map(|ptr| unsafe { &(*ptr.as_ptr()).data });
        // Advance only after we've produced the reference to the current element.
        self.next = result.as_ref().and_then(|_| unsafe {
            // SAFETY: `result` borrowed from this node, so the node is still
            // live and `next` is a valid link (or `None`).
            (*ptr.as_ptr()).next
        });
        result
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Drop every element by walking the chain and consuming each node's
        // `Box`. We take the list out of `self` so that no `&mut` to it is
        // held while we free individual nodes.
        //
        // Safety: `self` is being dropped, so nothing else can observe this
        // list; reading it out gives us exclusive ownership.
        let mut this = unsafe { std::ptr::read(self) };
        while let Some(head) = this.head.take() {
            // SAFETY: `head` is a live node we own exclusively right now.
            unsafe {
                let mut current = head;
                while let Some(node) = current {
                    let next = (*node.as_ptr()).next;
                    drop(Box::from_raw(node.as_ptr()));
                    current = next;
                }
            }
            // The inner loop freed every reachable node, so `this` is now empty.
            break;
        }
        // `this` is dropped here; it's empty, so this is a no-op.
    }
}

#[cfg(feature = "advanced")]
// Safety: `LinkedList<T>`'s safety depends only on the nodes it contains. If
// `T: Send + Sync`, then the list as a whole can be safely transferred
// (`Send`) and shared (`Sync`) between threads, because interior mutations are
// always performed through exclusive `&mut` access via the cursor, and no
// raw pointer escapes the safe API.
unsafe impl<T: Send + Sync> Send for LinkedList<T> {}

#[cfg(feature = "advanced")]
// Safety: see the comment on the `Send` impl above.
unsafe impl<T: Send + Sync> Sync for LinkedList<T> {}
```

Now let me reconsider the `Iter::next` implementation. There's still a problem: `result.as_ref().and_then(|_| ...)` — inside the closure, I reference `ptr`, but `ptr` is only bound inside the `.map()` closure which has ended. Let me fix this properly by advancing the pointer before creating the reference, storing the next pointer separately.

src/lib.rs — corrected `Iter::next`:

```rust
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let result = self.next.map(|ptr| unsafe { &(*ptr.as_ptr()).data });
        // Advance only after we've produced the reference to the current element.
        self.next = result.as_ref().and_then(|_| unsafe {
            // SAFETY: `result` borrowed from this node, so the node is still
            // live and `next` is a valid link (or `None`).
            (*ptr.as_ptr()).next
        });
        result
    }
}
```

The bug: `ptr` is out of scope. Let me rewrite cleanly:

```rust
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let current = self.next;
        let result = current.map(|ptr| unsafe { &(*ptr.as_ptr()).data });
        // Advance the iterator, but only after the reference has been produced.
        self.next = current.and_then(|ptr| unsafe { (*ptr.as_ptr()).next });
        result
    }
}
```

This is correct: `current` holds the `NonNull` (Copy), we create a reference from it, then advance `self.next` using the same pointer. The reference `result` borrows from the node pointed to by `current`, and we only read `current`'s `next` field (which doesn't invalidate the `data` reference). 

Let me verify the borrow checker is happy: `result` is `Option<&'a T>` borrowing from the node. Then `self.next = current.and_then(...)` — this mutably borrows `self.next` while `result` holds an immutable borrow of the node's data. Since `self.next` is a different field than the node's data (the node is heap-allocated, separate from `self`), there's no conflict. The reference's lifetime `'a` comes from the `Iter`'s lifetime, which is fine.

Now, there's a subtle concern: the reference returned has lifetime `'a` (the borrow of the list), but we're storing it while also mutating `self.next`. Since the reference points to heap memory (the node), not to `self`, mutating `self.next` doesn't invalidate it. Good.

Now let me reconsider the `take` destructuring: `let Node { data, .. } = *node;`. This moves `data` out of `*node`. But wait — does this actually work with the Box being dropped afterward? Let me think again very carefully.

`node` is `Box<Node<T>>`. `*node` is the `Node<T>` value owned by the box. `let Node { data, .. } = *node;` destructures and moves `data` out. Now the `Node` (in the box's allocation) has had `data` moved out.

When `node` (the Box) is dropped, `Box::drop` calls `Node`'s drop glue. The drop glue drops each field. But `data` was moved out... 

Here's the key question: does Rust track that `data` was moved out and skip dropping it? 

Yes — this is the standard "partial move" semantics. When you move a field out of a struct, that field is marked as moved and won't be dropped. The struct itself, if it doesn't implement `Drop`, can still be dropped (the drop glue runs but skips moved-out fields). Since `Node` doesn't implement `Drop`, this is fine.

But wait — there's actually a subtlety. When you do `let Node { data, .. } = *node;`, you're moving out of `*node`. But `node` is a `Box`, and `*node` is accessed via `DerefMut`/`Deref`. Can you move out of a dereferenced Box? 

Actually, `let Node { data, .. } = *node;` — the RHS `*node` is a place expression (a dereference). Moving out of a place that's owned is allowed. Since `node` owns the `Node`, moving out of `*node` is a direct move from owned data. This is allowed.

Hmm, but actually I've seen this pattern cause issues. Let me think of an alternative that's definitely safe and clear. 

Alternative: since `prev` and `next` are `Copy` (Option<NonNull>), I can just copy them out, then use `Box::into_raw` again after moving data... no.

Actually, the cleanest and most obviously-correct approach: read prev/next, then move data out via destructuring, which is exactly what I have. This is a well-established pattern in unsafe Rust linked list implementations. Let me keep it.

Actually, wait. Let me reconsider whether there's an even simpler concern. After `let Node { data, .. } = *node;`, the variable `node` is "moved from". Can I still let it be dropped? Yes — a moved-from value can be dropped; the drop just skips the moved-out fields. This is standard.

But actually, hold on. There's a real subtlety I keep going back and forth on. Let me settle it: when you have `let Node { data, .. } = *node;`, the `..` part means "the remaining fields are moved out too". So `prev` and `next` are also moved out (into the void). So ALL fields are moved out. The `Node` is fully moved from. When the Box is dropped, the drop glue runs but has nothing to drop. The memory is freed by the Box. This is 100% safe.

Great, the implementation is correct.

Now let me reconsider the `Drop` for `LinkedList`. I use `std::ptr::read(self)` to take the list out. Then I walk and free nodes. After the loop, `this` is empty (head is None). Then `this` is dropped — but it's empty, so `Drop::drop` runs again on an empty list, which does nothing (the while loop doesn't execute). 

Wait, but there's a double-drop concern! When `this` is dropped at the end, `LinkedList::drop` runs again. But `this.head` is None (all nodes freed), so the loop body doesn't execute. So no double-free. Good.

But actually, there's a subtle issue: `std::ptr::read(self)` copies the `LinkedList` struct (head, tail, len) out, leaving `*self` in a moved-from state. Then at the end, both `this` and the original `self` will be dropped. The original `self` drop runs first (or is it `this`?). 

Actually, the order: `this` is a local variable. The original `*self` is being dropped (we're inside `Drop::drop` for it). When this function returns, `this` goes out of scope and is dropped. But wait — the original `self` is the value being dropped; its drop is in progress. After the function body, `this` is dropped (empty, no-op). The original value... hmm, actually the original value's drop is THIS function. There's nothing left to drop for the original (it's being dropped right now). 

Let me reconsider. When `LinkedList::drop(&mut self)` is called, `self` points to the value being dropped. I read it into `this`. Now `*self` is moved-from (but we don't touch it again). The function returns, and... does Rust try to drop `*self` again? No — `drop` is the drop itself; Rust doesn't auto-drop after a manual `Drop::drop` impl runs. The `this` local is what gets auto-dropped at scope exit, and it's empty. So no double-drop. 

Actually, to be safe and avoid any confusion, a cleaner pattern is to just take the fields out:

```rust
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Take ownership of the head so we can walk the chain without holding
        // a `&mut` to the list (which would be aliasing `self`).
        let mut current = self.head.take();
        while let Some(node) = current {
            // SAFETY: `node` is a live node we own exclusively right now.
            unsafe {
                let next = (*node.as_ptr()).next;
                drop(Box::from_raw(node.as_ptr()));
                current = next;
            }
        }
        // head, tail, len are now reset; the list is empty.
    }
}
```

Wait, this is simpler! `self.head.take()` takes the head out (setting it to None). Then I walk: for each node, read its `next` (a copy), then free the node via `Box::from_raw`. Since I've already read `next` before freeing, I don't dangle. This avoids the `ptr::read(self)` complexity entirely.

Let me verify: `self.head.take()` — this mutably borrows `self.head` and returns the old head. Now `self.head` is None. Then the loop: `current = head`. For each node, `let next = (*node.as_ptr()).next;` reads the next pointer (Copy). Then `drop(Box::from_raw(node.as_ptr()))` frees the node. `current = next`. 

This is clean and correct. The only mutable borrow of `self` is the initial `.take()`, which returns an owned value. After that, I only access raw pointers, not `self`. 

But wait — I access `self` only in `self.head.take()` at the start. After that, no `self` access. So there's no aliasing issue. This is much cleaner. Let me use this version.

Let me also double check: is there any issue with `drop(Box::from_raw(...))` while `current` holds the next pointer? No — `current` holds a `NonNull` (raw), and we free the current node. The next node is still owned by its Box (in the list). We'll free it in the next iteration. Good.

Let me finalize with this cleaner Drop.

Also, let me reconsider the covariance requirement (Step 5). For `LinkedList<T>` to be covariant over `T`, the struct must only contain `T` in covariant positions. My `LinkedList<T>` contains `Option<NonNull<Node<T>>>` for head/tail and `usize` for len. 

`NonNull<Node<T>>` is covariant in `T` (NonNull is covariant in its type parameter). `Option<...>` is covariant. So `LinkedList<T>` is covariant in `T`. Good — no `PhantomData<Mutex<T>>` or invariance-breaking constructs needed.

For `Cursor<'a, T>`: contains `&'a mut LinkedList<T>` and `Option<NonNull<Node<T>>>`. The `&mut` is invariant in `T`! So `Cursor<'a, T>` would be invariant in `T`. But the covariance requirement is only about `LinkedList<T>`, not `Cursor`. Let me re-read.

"To allow users of your structure maximum flexibility, make sure that your `LinkedList<T>` is covariant over `T`."

So only `LinkedList<T>` needs to be covariant. My implementation satisfies that. The `compile_fail` test checks that `LinkedList<T>` is NOT forced to be `Send`/`Sync` automatically (i.e., it should only be when `T: Send+Sync`). And there might be a covariance test. Let me make sure `LinkedList<T>` is covariant — yes it is.

Actually, wait — let me reconsider the `compile_fail` tests. They check:
```rust
use doubly_linked_list::LinkedList;
trait AssertSend: Send {}
impl<T> AssertSend for LinkedList<T> {}  // this should fail to compile if LinkedList<T> is always Send
```

Wait, this is confusing. The test says `compile_fail`, meaning this code should NOT compile. The code tries to impl `AssertSend for LinkedList<T>` for all `T` (including non-Send `T`). If `LinkedList<T>` were always `Send` (auto-derived), then `impl<T> AssertSend for LinkedList<T>` would succeed (since `AssertSend: Send` and `LinkedList<T>: Send`), so the block would compile — but the test expects it to FAIL. 

By manually implementing `Send` only when `T: Send + Sync`, `LinkedList<T>` is NOT `Send` for non-Send `T`. So `impl<T> AssertSend for LinkedList<T>` fails (because for non-Send T, LinkedList<T> isn't Send, so it can't impl AssertSend). Hence `compile_fail`. 

Similarly for Sync. My manual impls handle this correctly.

Now, there's a subtlety: the manual `unsafe impl<T: Send + Sync> Send` — this means `LinkedList<T>: Send` iff `T: Send + Sync`. The test `impl<T> AssertSend for LinkedList<T>` requires `LinkedList<T>: Send` for ALL `T`, which fails for non-Send T. Good, compile_fail.

Great.

Let me also double-check the covariance test isn't broken. There's no explicit covariance test shown, but the feature is there. My `LinkedList<T>` with `NonNull<Node<T>>` is covariant. Good.

Now let me reconsider whether `Iter` needs to be covariant. The task doesn't require it, but it's good practice. `Iter<'a, T>` contains `Option<NonNull<Node<T>>>` (covariant) and `PhantomData<&'a T>` (covariant). So `Iter` is covariant. Good.

`Cursor` contains `&'a mut LinkedList<T>` (invariant) — so Cursor is invariant, but that's not required.

Now, let me reconsider one thing about the `Iter` lifetime. The `Iter` holds `NonNull<Node<T>>` which is just a pointer (no lifetime). The `_marker: PhantomData<&'a T>` ties it to `'a`. This ensures the returned references have lifetime `'a`. Good.

Let me reconsider the `peek_mut`, `next`, `prev` methods regarding the returned reference lifetime. They return `Option<&mut T>` with an anonymous lifetime tied to `&mut self`. Since the cursor holds `&'a mut LinkedList<T>`, the references are valid as long as the cursor is alive. Good.

Now, let me reconsider a potential issue with `next`/`prev` and the borrow checker. 

```rust
pub fn next(&mut self) -> Option<&mut T> {
    self.curr = self.curr.as_ref().and_then(|ptr| unsafe { (*ptr.as_ptr()).next });
    self.peek_mut()
}
```

`self.curr.as_ref()` borrows `self.curr` immutably. `.and_then(|ptr| ...)` — inside, `ptr` is `&NonNull<Node<T>>`. `(*ptr.as_ptr()).next` reads the next field. This returns `Option<NonNull>` (Copy), so no borrow leaks out. Then `self.curr = ...` assigns. Then `self.peek_mut()` borrows `self` mutably. 

The `self.curr.as_ref()` borrow ends after the assignment (the `and_then` returns owned data). So `self.peek_mut()` can borrow mutably. This should compile. Good.

Wait, actually there's a subtle issue: `self.curr.as_ref()` creates an immutable borrow of `self.curr`. The `.and_then()` consumes that borrow and returns an owned `Option<NonNull>`. After the `=`, the borrow is released. Then `self.peek_mut()`. This is fine.

Now let me reconsider `peek_mut`:
```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.curr.as_ref().map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
}
```
`self.curr.as_ref()` borrows immutably. `.map(|ptr| ...)` — `ptr: &NonNull`. `&mut (*ptr.as_ptr()).data` creates a mutable reference to the data. This reference has a lifetime tied to... hmm. The `&mut` reference is created from a raw pointer, so it's not actually borrowing from `self.curr` in the borrow-checker's eyes (raw pointer deref produces an unbounded reference). So the immutable borrow of `self.curr` from `as_ref()` is released after `.map()`. The returned `&mut T` has whatever lifetime the function signature allows (tied to `&mut self`). 

Wait, but is this sound? The `&mut T` we return points to the node's data. The node is owned by the list. Since we have `&mut LinkedList<T>`, we have exclusive access, so returning `&mut T` is sound. The lifetime: the function returns `Option<&mut T>` where the `&mut` lifetime is tied to `&mut self`. Since the cursor holds `&'a mut LinkedList<T>`, this is fine.

OK, I'm confident. Let me also reconsider: in `next`, after `self.curr = ...`, we call `self.peek_mut()`. `peek_mut` returns a reference to the (possibly new) current node's data. This reference is valid because the cursor owns exclusive access. Good.

Now, one more consideration: the `Cursor` struct has a field `list: &'a mut LinkedList<T>` but I don't actually use `self.list` in most methods except `take`, `insert_after`, `insert_before` (via `self.list.head` etc.). Wait, in `insert_after` I use `self.list.head`, `self.list.tail`, `self.list.len`. And `self.curr`. But `self.curr` and `self.list` are both fields of the cursor. Since `list` is `&'a mut LinkedList<T>`, and `curr` is `Option<NonNull>`, accessing `self.list.head` and `self.curr` — is there a conflict? `self.list` is a reference field, `self.curr` is a separate field. Accessing both is fine (no aliasing between a `&mut` reference and a `NonNull`).

Hmm wait, but actually there's a subtlety. In `insert_after`, I do `match self.curr { ... }` and inside access `self.list.head`. Since `self.curr` is Copy (Option<NonNull>), matching on it by copy doesn't borrow self. Then `self.list.head` is accessed. These are different fields, so no conflict. Good.

But actually, wait: does `match self.curr { ... }` borrow `self`? `self.curr` is `Option<NonNull<Node<T>>>`. `NonNull` is Copy, so `Option<NonNull>` is Copy. `match self.curr { ... }` — this copies `self.curr` (since it's Copy, the match doesn't move or borrow it). Actually, `match` on a Copy value copies it. So no borrow of `self`. Then inside, `self.list.head` is a separate access. Fine.

Hmm, but actually there's a nuance. `match self.curr { Some(curr) => ... }` — if `Option<NonNull>` is Copy, then `match self.curr` copies `self.curr` into the match scrutinee, binding `curr` by value. So `curr` is a copy of the NonNull, not a borrow of `self`. Good.

Let me now also reconsider: in `insert_after`, the line `(*curr.as_ptr()).next = Some(NonNull::from(new_node))`. Here `curr` is a copy of `self.curr` (a NonNull). `(*curr.as_ptr())` dereferences to the node. We write to its `next` field. This is a raw pointer write. Fine. And `NonNull::from(new_node)` where `new_node: *mut Node<T>` gives `NonNull<Node<T>>`. Good.

Wait, `NonNull::from(*mut T)` — is that valid? `impl From<*mut T> for NonNull<T>`. Yes. Good.

Now, one concern: after `(*new_node).next = old_next;` and then `match old_next { Some(next) => (*next.as_ptr()).prev = Some(NonNull::from(new_node)) }`. If `old_next` is `Some(curr)` — wait, can `old_next` be `curr` itself? `old_next` is the node after `curr`. In a valid list, that's not `curr`. But if the list is corrupted... we assume validity. Actually, `old_next` could equal `curr` only if there's a self-loop, which we never create. So `next != curr`, and writing `(*next).prev` doesn't conflict with the current node. Good.

Also, could `old_next == new_node`? No, `new_node` is freshly allocated. Good.

Alright. Let me also handle the edge case in `insert_after` where `self.curr` is `Some(curr)` but we then write `(*curr.as_ptr()).next`. And separately `(*new_node).prev = self.curr`. These are different nodes (curr vs new_node), so no conflict. Good.

Now let me reconsider the potential issue: in `insert_after`, I read `old_next` from `curr.next`, then set `(*new_node).prev = self.curr` and `(*new_node).next = old_next`. Then I link. This is the standard insertion. Let me trace a middle insertion:

List: A <-> B. Cursor at B (curr = B). insert_after(C).
- old_next = B.next = None.
- new_node (C).prev = B, C.next = None.
- old_next is None → tail = C.
- curr is B → B.next = C.
- curr = C, len = 3.
Result: A <-> B <-> C, head=A, tail=C. Correct!

insert_before(C) with cursor at B:
- old_prev = B.prev = A.
- new_node (C).prev = A, C.next = B.
- old_prev is A → A.next = C.
- curr is B → B.prev = C.
- curr = C, len += 1.
Result: A <-> C <-> B. Correct!

Great.

Now let me reconsider `take` with the cursor moving to "closest to the back":

List: A <-> B <-> C. Cursor at B. take().
- curr = B.
- node = Box(B). old_prev = A, old_next = C.
- A.next = C, C.prev = A.
- curr = old_next.or(old_prev) = Some(C).
- len -= 1.
- data = B's data.
Result: A <-> C, cursor at C. Correct (moved to next, closest to back).

take at A (head):
- curr = A. old_prev = None, old_next = B.
- None → head = B. B.prev = None.
- curr = B.
Result: B <-> C, cursor at B. Correct.

take at C (tail):
- curr = C. old_prev = B, old_next = None.
- B.next = None. None → tail = B.
- curr = old_next.or(old_prev) = None.or(Some(B)) = Some(B).
Result: A <-> B, cursor at B. Correct (moved to prev, since no next).

take at single element A:
- curr = A. old_prev = None, old_next = None.
- None → head = None. None → tail = None.
- curr = None.
Result: empty. Correct.

take at empty list (curr = None):
- curr = None → map returns None.
Result: None. Correct.

All correct.

Now the `Iter::next`. Let me re-examine:
```rust
fn next(&mut self) -> Option<&'a T> {
    let current = self.next;
    let result = current.map(|ptr| unsafe { &(*ptr.as_ptr()).data });
    self.next = current.and_then(|ptr| unsafe { (*ptr.as_ptr()).next });
    result
}
```
- `current = self.next` (copy of Option<NonNull>).
- `result = current.map(|ptr| &data)` — creates reference to current node's data. Lifetime `'a`.
- `self.next = current.and_then(|ptr| next)` — advances to next node.
- return `result`.

The reference `result` borrows from the node (heap). `self.next` mutation is on the Iter struct. No conflict. The reference lifetime `'a` is the Iter's borrow lifetime. Good.

Wait, there's a subtlety: `result` has type `Option<&'a T>`. It borrows the node's data for `'a`. Then we mutate `self.next`. Since `self.next` is a field of Iter and `result` points to heap memory, no conflict. But does the borrow checker see `result` (which holds `&'a T`) as still alive when we do `self.next = ...`? Yes, `result` is alive. But `result` borrows the node, not `self`. So `self.next = ...` (mutable borrow of self.next) doesn't conflict with `result` (immutable borrow of node data). Good.

Let me double check that `&(*ptr.as_ptr()).data` produces a reference with lifetime `'a`. Since it's created from a raw pointer, the reference can have any lifetime, including `'a`. The function signature says `-> Option<&'a T>`, so the compiler will try to give it lifetime `'a`. Since we have `PhantomData<&'a T>` and the `Iter<'a, T>`, the reference is valid for `'a` as long as the nodes live that long, which they do (owned by the list which outlives the iter via the borrow). Good.

Alright, I'm confident in the implementation. Let me also make sure I handle the `#[allow(clippy::should_implement_trait)]` on `next` — yes, it's there.

Let me reconsider whether `Iter` needs the `_marker` field. Actually, `Option<NonNull<Node<T>>>` doesn't mention `T` in an invariant way... wait, `NonNull<Node<T>>` IS covariant in `T`. So technically `Iter` would be covariant even without the marker. But the marker `PhantomData<&'a T>` is needed to express that the iterator holds references of lifetime `'a` to `T`. Without it, the compiler might not correctly infer the covariance/lifetime relationship, and the returned references might not be tied to `'a`. Actually, the marker ensures the compiler knows `Iter<'a, T>` "owns" references to `T` for lifetime `'a`, which is important for correctness of the lifetime bounds. Let me keep it.

Actually, more importantly: without `PhantomData<&'a T>`, would the code even compile with the returned `&'a T`? The `next` method returns `Option<&'a T>`. The reference is created from a raw pointer. The compiler needs to know that such a reference is valid for `'a`. The `PhantomData<&'a T>` tells the compiler that `Iter` conceptually holds `&'a T` references, justifying the `'a` lifetime. Without it, the compiler might reject the return or infer a shorter lifetime. Keeping the marker is correct and standard. Good.

Now, let me reconsider the whole thing once more for the `Cursor` unused field warning. `Cursor` has `list` and `curr`. `list` is used in `take`, `insert_after`, `insert_before`. `curr` is used everywhere. So no unused field warnings. Good.

Let me reconsider: in `next`/`prev`/`peek_mut`, I don't use `self.list`. That's fine — the field is used in other methods, so no warning.

Let me also double-check the `impl<T> Default for LinkedList<T>` — I added it. The original skeleton didn't have it, but it's harmless and useful. Actually, let me check if it could conflict with anything. No. Keep it. Actually, let me reconsider — is it necessary? The tests might use `LinkedList::new()` directly. Adding Default is a nice touch and standard. I'll keep it.

Now, let me reconsider the `unsafe impl Send/Sync`. These are gated behind `#[cfg(feature = "advanced")]`. The `compile_fail` tests in pre_implemented.rs are also gated behind `advanced`. So when `advanced` is on (default), everything is checked. Good.

Wait, but there's an issue. The `compile_fail` doctests reference `IllegalSend` and `IllegalSync` structs which are defined in