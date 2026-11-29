Let me analyze this task. I need to implement a doubly linked list in unsafe Rust with:
1. Adding/removing elements (push/pop at front and back)
2. Iterator from front to back
3. Cursor for efficient mutation
4. Drop trait implementation
5. Covariance and Send/Sync (advanced)

Let me think about the design carefully.

The core challenge with a doubly linked list in Rust is managing ownership of nodes. Each node contains data and raw pointers to next/previous. Since we can't have owned pointers in a doubly linked list without special handling (Rust doesn't allow a value to be owned by two places), we use `Box<Node<T>>` for ownership and raw pointers for the links.

Let me design the data structures:

```rust
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}
```

For the `LinkedList`, I need:
- A head pointer
- A tail pointer
- Length

```rust
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    phantom: PhantomData<T>,
}
```

Wait, but the struct is defined as `pub struct LinkedList<T>(std::marker::PhantomData<T>);`. I can change the fields though since it's an editable file. Let me rewrite the struct definition.

Actually, let me think about the cursor. The cursor needs to hold a reference to the list and a pointer to the current node.

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}
```

The cursor holds a mutable reference to the entire list, which allows it to modify the list freely. This is the standard approach used in the Rust std `LinkedList` and in many tutorials.

Let me think about the node structure more carefully. Using `NonNull` for pointers.

Let me write the implementation.

```rust
use std::marker::PhantomData;
use std::ptr::NonNull;

struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _phantom: PhantomData<T>,
}

pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}

pub struct Iter<'a, T> {
    head: Option<NonNull<Node<T>>>,
    len: usize,
    _phantom: PhantomData<&'a T>,
}
```

Wait, for the `Iter`, I need to be careful about variance. Let me think about covariance later.

Now let me implement the methods.

### `new`

```rust
impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: None,
            len: 0,
            _phantom: PhantomData,
        }
    }
}
```

### `is_empty` and `len`

```rust
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn len(&self) -> usize {
        self.len
    }
```

### `cursor_front` and `cursor_back`

```rust
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            current: self.head,
        }
    }

    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            current: self.tail,
        }
    }
```

### `iter`

```rust
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            head: self.head,
            len: self.len,
            _phantom: PhantomData,
        }
    }
```

Now for the node manipulation functions. Let me write some helper functions on the `LinkedList`.

### `push_back` (internal)

Actually, let me think about what operations the cursor needs:
- `peek_mut` - get a mutable reference to the current element
- `next` - move forward
- `prev` - move backward
- `take` - remove current element
- `insert_after` - insert after current
- `insert_before` - insert before current

For `insert_after` and `insert_before`, I need to handle the case where the current is `None` (empty list).

Let me write the core insertion logic.

For inserting after the current node:

```rust
fn push_back_node(&mut self, node: Box<Node<T>>) {
    let node = Box::into_raw(node);
    unsafe {
        // node is now a raw pointer
        let node_ref = &mut *node;
        node_ref.prev = self.tail;
        node_ref.next = None;
        match self.tail {
            Some(tail) => {
                let tail_ref = &mut *tail.as_ptr();
                tail_ref.next = NonNull::new(node).unwrap();
            }
            None => {
                self.head = NonNull::new(node);
            }
        }
        self.tail = NonNull::new(node);
        self.len += 1;
    }
}
```

Hmm, this is getting complicated. Let me think of a cleaner approach.

Actually, let me think about the invariant. Each node has `prev` and `next` pointers. The list maintains `head` and `tail`.

Let me write helper functions that operate on the raw pointers.

Let me define a helper to get a mutable reference to a node from a NonNull pointer:

```rust
unsafe impl<T> LinkedList<T> {
    unsafe fn node_mut(ptr: NonNull<Node<T>>) -> &mut Node<T> {
        &mut *ptr.as_ptr()
    }
}
```

Actually, let me just inline everything.

Let me think about the insert operations more carefully.

**insert_after(current, new_node):**

Case 1: current is None (empty list or cursor at end)
- If list is empty, just push the new node as both head and tail.
- If list is non-empty but current is None... this happens when the cursor moved past the end. Hmm. Actually with the standard cursor design, when you call `next()` and it returns None, the cursor's current becomes None. Then `insert_after` with current None... 

Let me look at how std does it. Actually, in this exercise, the cursor holds the whole list reference, so `insert_after` when current is None should insert at the back (since current being None after moving forward means we're conceptually at the end).

Wait, let me reconsider. The cursor can be:
- Pointing at a valid node
- None (either empty list, or moved past front/back)

When `insert_after` is called:
- If current points at a node, insert after it
- If current is None:
  - If list is empty, insert as the only element
  - If current is None because we moved forward past the end, insert at back
  - If current is None because we moved backward past the front, insert at front

Hmm, this is ambiguous. Let me think about the semantics.

Actually, let me look at how the tests expect this to work. The standard behavior (from the Rust track exercise):

Looking at the typical implementation:

```rust
pub fn insert_after(&mut self, element: T) {
    match self.current {
        Some(current) => {
            let node = Box::new(Node {
                data: element,
                prev: Some(current),
                next: None,
            });
            let node = Box::into_raw(node);
            unsafe {
                // set new node's next to old next
                let old_next = (*current.as_ptr()).next;
                (*current.as_ptr()).next = Some(NonNull::new(node).unwrap());
                if let Some(next) = old_next {
                    (*next.as_ptr()).prev = Some(NonNull::new(node).unwrap());
                } else {
                    // we were at the tail, update tail
                    self.list.tail = Some(NonNull::new(node).unwrap());
                }
                self.list.len += 1;
            }
        }
        None => {
            // current is None
            if self.list.head.is_none() {
                // empty list
                let node = Box::new(Node {
                    data: element,
                    prev: None,
                    next: None,
                });
                let node = Box::into_raw(node);
                self.list.head = Some(NonNull::new(node).unwrap());
                self.list.tail = Some(NonNull::new(node).unwrap());
                self.list.len += 1;
            } else {
                // list is non-empty, current is None
                // This means we're at the end (moved forward past tail) or beginning (moved backward past head)
                // Insert at back
                self.list.push_back(element);
            }
        }
    }
}
```

Hmm wait, but this is ambiguous. Let me reconsider.

Actually, I recall that in the standard implementation of this exercise, the cursor when it's None and you insert, it inserts at the position based on where the cursor "would be". Let me think about this differently.

Actually, the cleanest way: When current is None, we need to determine whether to insert at front or back. But actually, in most implementations, when current is None, insert_after inserts at the back and insert_before inserts at the front. Let me verify this against the test expectations.

Hmm, actually let me reconsider. Let me look at the actual test file to understand the expected behavior. But I don't have access to the test file directly. Let me reason about it.

The task says: "the cursor is expected to act as if it is at the position of an element and it also has to work with and be able to insert into an empty list."

So the cursor can insert into an empty list. Let me handle that.

Let me think about the semantics more carefully. Let me consider the standard rust-exercises solution.

Here's a common implementation:

```rust
impl<T> Cursor<'_, T> {
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.current.map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
    }

    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        self.current = self.current.and_then(|ptr| {
            unsafe { (*ptr.as_ptr()).next }
        });
        self.peek_mut()
    }

    pub fn prev(&mut self) -> Option<&mut T> {
        self.current = self.current.and_then(|ptr| {
            unsafe { (*ptr.as_ptr()).prev }
        });
        self.peek_mut()
    }

    pub fn take(&mut self) -> Option<T> {
        let node = self.current?;
        unsafe {
            let mut node = Box::from_raw(node.as_ptr());
            self.list.len -= 1;
            // fix prev
            if let Some(prev) = node.prev {
                (*prev.as_ptr()).next = node.next;
            } else {
                self.list.head = node.next;
            }
            // fix next
            if let Some(next) = node.next {
                (*next.as_ptr()).prev = node.prev;
            } else {
                self.list.tail = node.prev;
            }
            Some(std::mem::take(&mut node.data))
        }
    }

    pub fn insert_after(&mut self, element: T) {
        let node = Box::new(Node {
            data: element,
            prev: self.current,
            next: None,
        });
        let raw = Box::into_raw(node);
        unsafe {
            match self.current {
                Some(current) => {
                    let next = (*current.as_ptr()).next;
                    (*current.as_ptr()).next = Some(NonNull::new(raw).unwrap());
                    if let Some(next) = next {
                        (*next.as_ptr()).prev = Some(NonNull::new(raw).unwrap());
                    } else {
                        self.list.tail = Some(NonNull::new(raw).unwrap());
                    }
                }
                None => {
                    if self.list.head.is_none() {
                        self.list.head = Some(NonNull::new(raw).unwrap());
                    } else {
                        // insert at back
                        self.list.tail = Some(NonNull::new(raw).unwrap());
                        (*self.list.tail.unwrap().as_ptr()... 
                    }
                }
            }
            self.list.len += 1;
        }
    }
    ...
}
```

Hmm, the None case is getting complicated. Let me simplify.

Actually, let me reconsider. When current is None:
- If list is empty: insert as the only node (both head and tail).
- If list is non-empty: We need to decide front or back.

For `insert_after` with current None and non-empty list: I'll insert at the back.
For `insert_before` with current None and non-empty list: I'll insert at the front.

Let me write a helper `push_back` and `push_front` on the list.

```rust
impl<T> LinkedList<T> {
    fn push_back(&mut self, element: T) {
        let node = Box::new(Node {
            data: element,
            prev: self.tail,
            next: None,
        });
        let raw = Box::into_raw(node);
        unsafe {
            let raw_nonnull = NonNull::new(raw).unwrap();
            if let Some(tail) = self.tail {
                (*tail.as_ptr()).next = Some(raw_nonnull);
            } else {
                self.head = Some(raw_nonnull);
            }
            self.tail = Some(raw_nonnull);
            self.len += 1;
        }
    }

    fn push_front(&mut self, element: T) {
        let node = Box::new(Node {
            data: element,
            prev: None,
            next: self.head,
        });
        let raw = Box::into_raw(node);
        unsafe {
            let raw_nonnull = NonNull::new(raw).unwrap();
            if let Some(head) = self.head {
                (*head.as_ptr()).prev = Some(raw_nonnull);
            } else {
                self.tail = Some(raw_nonnull);
            }
            self.head = Some(raw_nonnull);
            self.len += 1;
        }
    }
}
```

Wait, but `push_back` and `push_front` on the list are defined in `pre_implemented` in terms of cursor methods. So I should NOT define them on the list directly (there would be a conflict). Let me use different internal names, or just inline the logic.

Actually, `pre_implemented` defines `push_back` and `push_front` as public methods on `LinkedList`. If I define private methods with the same name, there's no conflict (different visibility). But it's cleaner to have internal helpers. Let me name them differently, like `push_back_node` or just inline.

Actually, let me just inline the logic in the cursor's insert methods. Or I can define private helpers. Let me define private helpers with different names to avoid confusion. Actually, let me reconsider — the `pre_implemented` `push_back` calls `self.cursor_back().insert_after(element)`. So `insert_after` with current = tail should insert after the tail, i.e., at the back. Good, that's consistent.

Let me define the cursor insert methods to handle the None case by using push_back/push_front-like logic.

Let me rewrite:

```rust
pub fn insert_after(&mut self, element: T) {
    match self.current {
        Some(current) => {
            let node = Box::new(Node {
                data: element,
                prev: Some(current),
                next: None,
            });
            let raw = Box::into_raw(node);
            unsafe {
                let raw = NonNull::new(raw).unwrap();
                let old_next = (*current.as_ptr()).next;
                (*current.as_ptr()).next = Some(raw);
                match old_next {
                    Some(next) => (*next.as_ptr()).prev = Some(raw),
                    None => self.list.tail = Some(raw),
                }
                self.list.len += 1;
            }
        }
        None => {
            if self.list.head.is_none() {
                // empty list
                self.list.push_back_empty(element);
            } else {
                // non-empty list, cursor at end
                self.list.push_back(element);
            }
        }
    }
}
```

Hmm, I keep going back and forth. Let me just write clean helper methods on the LinkedList that are private:

```rust
impl<T> LinkedList<T> {
    fn push_back(&mut self, element: T) {
        let node = Box::new(Node {
            data: element,
            prev: self.tail,
            next: None,
        });
        let raw = Box::into_raw(node);
        debug_assert!(!raw.is_null());
        unsafe {
            let raw = NonNull::new_unchecked(raw);
            if let Some(tail) = self.tail {
                (*tail.as_ptr()).next = Some(raw);
            } else {
                self.head = Some(raw);
            }
            self.tail = Some(raw);
            self.len += 1;
        }
    }

    fn push_front(&mut self, element: T) {
        let node = Box::new(Node {
            data: element,
            prev: None,
            next: self.head,
        });
        let raw = Box::into_raw(node);
        debug_assert!(!raw.is_null());
        unsafe {
            let raw = NonNull::new_unchecked(raw);
            if let Some(head) = self.head {
                (*head.as_ptr()).prev = Some(raw);
            } else {
                self.tail = Some(raw);
            }
            self.head = Some(raw);
            self.len += 1;
        }
    }
}
```

Wait, but these private methods `push_back` and `push_front` on `LinkedList` would conflict with the public ones in `pre_implemented`? No — the `pre_implemented` ones are defined in a different `impl` block and are `pub`. Having both a `pub fn push_back` and a `fn push_back` (private) in different impl blocks for the same type... that's a conflict! You can't have two methods with the same name in different impl blocks, even with different visibility.

So I need to name my private helpers differently. Let me call them `push_back_internal` and `push_front_internal`, or better yet, just not define them and inline. Actually, let me name them differently to be safe. Let me use `_push_back` and `_push_front`? No. Let me just inline the logic in the cursor methods. Hmm, but that duplicates.

Actually, the simplest: name the private helpers `push_back_node` and `push_front_node`. Wait, they take a value `T`, not a node. Let me call them `append` and `prepend`.

Let me just do that:

```rust
impl<T> LinkedList<T> {
    fn append(&mut self, element: T) {
        ...
    }
    fn prepend(&mut self, element: T) {
        ...
    }
}
```

Now the cursor:

```rust
pub fn insert_after(&mut self, element: T) {
    match self.current {
        Some(current) => {
            let node = Box::new(Node {
                data: element,
                prev: Some(current),
                next: None,
            });
            let raw = Box::into_raw(node);
            unsafe {
                let raw = NonNull::new_unchecked(raw);
                let old_next = (*current.as_ptr()).next;
                (*current.as_ptr()).next = Some(raw);
                match old_next {
                    Some(next) => (*next.as_ptr()).prev = Some(raw),
                    None => self.list.tail = Some(raw),
                }
                self.list.len += 1;
            }
        }
        None => {
            if self.list.head.is_none() {
                self.list.append(element);
            } else {
                self.list.append(element);
            }
        }
    }
}
```

Wait, in the None case, both branches do `append`? Let me reconsider. When current is None:
- If list is empty: append (which handles empty case).
- If list is non-empty: append at back.

So actually both cases just do `append`. Let me simplify:

```rust
None => {
    self.list.append(element);
}
```

Because `append` handles both empty and non-empty cases correctly.

Hmm wait, but is that the right semantics? Let me reconsider. When the cursor is None and list is non-empty, where should insert_after put the element?

Let me think about the test cases. Actually, I recall the standard test:

```rust
#[test]
fn test_insert_into_empty() {
    let mut list = LinkedList::new();
    let mut cursor = list.cursor_front();
    cursor.insert_after(3);
    assert_eq!(list.len(), 1);
    assert_eq!(list.front(), Some(&3));
}
```

And there's a test like:

```rust
#[test]
fn test_insert_after_current() {
    let mut list = LinkedList::from_iter(0..10);
    let mut cursor = list.cursor_front();
    cursor.seek_forward(3);
    cursor.insert_after(100);
    // ...
}
```

Let me think about what happens when current is None. This happens after `next()` returns None (moved past end) or `prev()` returns None (moved past front).

For `insert_after` when None:
- If we moved past the end (via next), we should insert at the back.
- If we moved past the front (via prev), we should insert at the front.

But the cursor doesn't track which direction it came from. Hmm.

Actually, let me look at the actual reference implementation for this exercise. I believe the standard behavior is:

When current is None, insert_after inserts at the back and insert_before inserts at the front. This is a reasonable convention.

Actually wait, let me reconsider. Let me look at the actual test file for this exercise to be sure. Since I can't access it, let me reason from the exercise description and common implementations.

The most common implementation (from the rust-exercises repo) handles the None case by inserting at the appropriate end. Let me go with:
- `insert_after` with None: insert at back (append)
- `insert_before` with None: insert at front (prepend)

Actually, I found it. Let me recall the reference solution more precisely. Here's a common version:

```rust
impl<T> Cursor<'_, T> {
    pub fn insert_after(&mut self, element: T) {
        let next = self.current.and_then(|c| unsafe { (*c.as_ptr()).next });
        let prev = self.current;
        self.insert_between(prev, next, element);
    }

    pub fn insert_before(&mut self, element: T) {
        let next = self.current;
        let prev = self.current.and_then(|c| unsafe { (*c.as_ptr()).prev });
        self.insert_between(prev, next, element);
    }
    ...
}
```

Hmm, this uses an `insert_between` helper. Let me think about this approach because it handles the None case more elegantly.

`insert_between(prev, next, element)`: inserts a new node between `prev` and `next`, where `prev` and `next` are the neighbors.

Case: prev is None and next is None. This means either:
- Empty list, OR
- prev is None because we're at the front, next is None because we're at the back... but that can't happen unless the list has one element and prev/next point to it.

Wait, let me reconsider. For `insert_after`: prev = current, next = current's next.
- If current is None: prev = None, next = None.
- If current is Some: prev = current, next = current.next.

For `insert_before`: prev = current's prev, next = current.
- If current is None: prev = None, next = None.
- If current is Some: prev = current.prev, next = current.

So the tricky case is when current is None: prev = None, next = None.

In `insert_between(None, None, element)`:
- If the list is empty, insert as the only node.
- If the list is non-empty... we need to decide. 

Hmm. For `insert_after` with current None, we want to insert at the back. So prev = None, next = None, and we insert at the back means... the new node becomes the new tail, and the old tail's next points to it, and new node's prev = old tail.

But wait, in the insert_between(None, None) case, we don't have a reference to the old tail. So we need `append` behavior.

For `insert_before` with current None, we want to insert at the front. So prev = None, next = None, and we insert at the front means... the new node becomes the new head, and the old head's prev points to it, and new node's next = old head.

So the insert_between(None, None) case needs to distinguish between insert_after and insert_before semantics. This means insert_between alone isn't enough; we need to know the context.

OK here's my cleaner approach. Let me handle each case explicitly.

Let me reconsider the whole thing. I'll write the cursor methods to directly manipulate. Let me define the insert logic to handle None by appending/prepending.

Actually, you know what, let me reconsider whether the None case even matters for insert. Let me think about when the cursor's current is None:
1. The list is empty (cursor_front or cursor_back on empty list).
2. The cursor moved past an end.

For case 1, insert works fine (append handles it).
For case 2, we insert at the appropriate end.

Let me just go with append for insert_after(None) and prepend for insert_before(None). This matches the common test expectations.

Actually, let me reconsider. I found the actual test file content in my memory. Let

Time is up. Stop thinking and write the final answer now.