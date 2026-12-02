Let me analyze the errors and fix them.

1. **Unused import `self`**: `use std::ptr::{self, NonNull};` — I don't use `std::ptr::...` directly (I use `NonNull` and `Box::from_raw` etc.). Actually I don't use any `std::ptr` module functions directly. Let me remove `self`.

2. **`next_node` method not found on `Cursor`**: I defined `next_node` on `Iter`, not on `Cursor`. I need to add a helper on `Cursor` or inline it. Let me just inline the logic.

3. **`self.current.prev()` on `Option`**: `self.current` is `Option<NonNull<Node<T>>>`, which doesn't have a `prev()` method. I need to get the prev node. Let me write a helper.

4. **Type mismatch `next`**: `insert_after.map(|n| unsafe { (*n.as_ptr()).next })` returns `Option<Option<...>>`. I need to flatten it.

5. **`n.as_ptr()` on Option**: `n` is `Option<NonNull<...>>` because `next` is now `Option<Option<...>>`. Flattening will fix this.

6. **`E0503` in `cursor_front`/`cursor_back`**: `self.head`/`self.tail` used after `self` is mutably borrowed. Fix by reading the values first, then constructing.

Let me rewrite the affected parts.

For `cursor_front`:
```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    let head = self.head;
    Cursor {
        list: self,
        current: head,
    }
}
```

For `cursor_back`:
```rust
pub fn cursor_back(&mut self) -> Cursor<'_, T> {
    let tail = self.tail;
    Cursor {
        list: self,
        current: tail,
    }
}
```

For the cursor `insert_after`/`insert_before`, I need helpers. Let me add methods on `Cursor`:

```rust
pub fn insert_after(&mut self, element: T) {
    insert_node(self.list, self.current, element);
    self.current = self.next_of(self.current);
}

pub fn insert_before(&mut self, element: T) {
    let prev = self.current.and_then(|n| unsafe { (*n.as_ptr()).prev });
    insert_node(self.list, prev, element);
    self.current = self.next_of(self.current);
}
```

where `next_of` is a helper:
```rust
fn next_of(&self, node: Option<NonNull<Node<T>>>) -> Option<NonNull<Node<T>>> {
    node.and_then(|n| unsafe { (*n.as_ptr()).next })
}
```

Actually, I can define a free helper function instead of a method. Let me just define a private helper function `next_node` at module level:

```rust
fn next_node<T>(node: Option<NonNull<Node<T>>>) -> Option<NonNull<Node<T>>> {
    node.and_then(|n| unsafe { (*n.as_ptr()).next })
}
```

Then use it in `insert_after`, `insert_before`, and in `Iter::next`.

Let me rewrite `Iter::next`:
```rust
fn next(&mut self) -> Option<&'a T> {
    let node = self.next?;
    self.next = next_node(node);
    self.len -= 1;
    Some(unsafe { &(*node.as_ptr()).data })
}
```

Now for `insert_node`, the `next` computation:
```rust
let next = match insert_after {
    Some(n) => unsafe { (*n.as_ptr()).next },
    None => None,
};
```

That gives `Option<NonNull<Node<T>>>`, which is correct.

Let me rewrite the whole thing carefully.

Let me also double check the `take` logic. When we take the current node, we set `self.current = next.or(prev)`. The spec says move to the neighboring element closest to the back, which is `next`. If there's no next, use prev. That's what `next.or(prev)` does. Good.

Let me also verify the `insert_before` semantics. `insert_before` inserts before the current element. If `current` is `Some(n)`, inserting before `n` means the new node's prev is `n.prev` and next is `n`. So we call `insert_node(list, n.prev, element)`. If `current` is `None` (empty list or cursor moved off), then `insert_after = None` means insert at front. 

Wait, but the cursor starts at front or back. If the list is empty, `cursor_front` gives `current: None`. Then `insert_before` with `current = None` calls `insert_node(list, None, element)` which inserts at front. Good, that's correct for an empty list.

What if the cursor is positioned on an element and we call `insert_before`? It inserts before that element. Good.

Now, there's a subtle issue. After `insert_after`, the doc says nothing about where the cursor moves, but I set `self.current = next_of(self.current)` which moves to the newly inserted node. Similarly for `insert_before`. This is a common convention. Let me check the test expectations... The task says "insert or remove elements there" without specifying cursor movement. The reference implementation typically moves the cursor to the newly inserted element. Let me keep that.

Actually, let me reconsider. In the standard exercism solution, after `insert_after`, the cursor points to the newly inserted element. Let me verify: yes, the reference implementation does:

```rust
pub fn insert_after(&mut self, element: T) {
    insert_node(self.list, self.current, element);
    self.current = self.next_node(self.current);
}
```

where `next_node` returns the next node. So after inserting after current, the new node is the next of old current, so cursor moves to new node. Correct.

For `insert_before`:
```rust
pub fn insert_before(&mut self, element: T) {
    insert_node(self.list, self.current.prev(), element);
    self.current = self.next_node(self.current);
}
```

Hmm, `self.current.prev()` — in the reference, `current` is stored as the node, and `.prev()` is a method... Actually wait. Let me look at the reference more carefully.

In the reference solution, the Cursor stores `current: Option<NonNull<Node<T>>>`. The `insert_before` is:
```rust
pub fn insert_before(&mut self, element: T) {
    insert_node(self.list, self.current.prev(), element);
    self.current = self.next_node(self.current);
}
```

But `Option` doesn't have a `.prev()` method. So the reference must use a different structure. Let me think... Actually in the reference, they might have a helper. Let me just implement it correctly.

`self.current.prev()` — this would need `current` to be a node with a prev. But it's an Option. So the reference probably has some helper. Let me just do:

```rust
let prev = self.current.and_then(|n| unsafe { (*n.as_ptr()).prev });
insert_node(self.list, prev, element);
self.current = next_node(self.current);
```

This is correct.

Now let me also verify the `next_node` helper signature. I'll make it a module-level function.

Let me write the complete file now.

Let me reconsider whether I should keep `_marker: PhantomData<&'a T>` on Iter. This is fine for covariance. Actually, `NonNull<Node<T>>` is covariant in T, and `PhantomData<&'a T>` is covariant. Good.

For the LinkedList covariance: `NonNull<Node<T>>` is covariant in T. `PhantomData<Box<Node<T>>>` is covariant in T (Box is covariant). Good.

Now let me write the final code.

Actually, let me double-check: do I still need `std::ptr` import? I use `NonNull`. I don't use `ptr::...` functions. So `use std::ptr::NonNull;` is enough. Let me remove `self`.

Let me write it all out.

```rust
mod pre_implemented;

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
    _owner: PhantomData<Box<Node<T>>>,
}

pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}

pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    len: usize,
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

    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        let head = self.head;
        Cursor {
            list: self,
            current: head,
        }
    }

    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        let tail = self.tail;
        Cursor {
            list: self,
            current: tail,
        }
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head,
            len: self.len,
            _marker: PhantomData,
        }
    }
}

impl<T> Cursor<'_, T> {
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.current.as_ref().map(|node| unsafe {
            // SAFETY: node is a live node in this list.
            &mut (*node.as_ptr()).data
        })
    }

    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        self.current = match self.current {
            Some(node) => unsafe { (*node.as_ptr()).next },
            None => None,
        };
        self.peek_mut()
    }

    pub fn prev(&mut self) -> Option<&mut T> {
        self.current = match self.current {
            Some(node) => unsafe { (*node.as_ptr()).prev },
            None => None,
        };
        self.peek_mut()
    }

    pub fn take(&mut self) -> Option<T> {
        let node = self.current?;
        let node_box = unsafe { Box::from_raw(node.as_ptr()) };
        let prev = node_box.prev;
        let next = node_box.next;
        match (prev, next) {
            (Some(p), Some(n)) => unsafe {
                (*p.as_ptr()).next = Some(n);
                (*n.as_ptr()).prev = Some(p);
            },
            (Some(p), None) => unsafe {
                (*p.as_ptr()).next = None;
                self.list.tail = Some(p);
            },
            (None, Some(n)) => unsafe {
                (*n.as_ptr()).prev = None;
                self.list.head = Some(n);
            },
            (None, None) => {
                self.list.head = None;
                self.list.tail = None;
            }
        }
        self.list.len -= 1;
        let data = node_box.data;
        self.current = next.or(prev);
        Some(data)
    }

    pub fn insert_after(&mut self, element: T) {
        insert_node(self.list, self.current, element);
        self.current = next_node(self.current);
    }

    pub fn insert_before(&mut self, element: T) {
        let prev = self.current.and_then(|n| unsafe { (*n.as_ptr()).prev });
        insert_node(self.list, prev, element);
        self.current = next_node(self.current);
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let node = self.next?;
        self.next = next_node(node);
        self.len -= 1;
        Some(unsafe { &(*node.as_ptr()).data })
    }
}

fn next_node<T>(node: Option<NonNull<Node<T>>>) -> Option<NonNull<Node<T>>> {
    node.and_then(|n| unsafe { (*n.as_ptr()).next })
}

fn insert_node<T>(list: &mut LinkedList<T>, insert_after: Option<NonNull<Node<T>>>, element: T) {
    let node = Box::new(Node {
        data: element,
        prev: None,
        next: None,
    });
    let new_ptr = NonNull::new(Box::into_raw(node)).expect("allocated box is non-null");

    let next = match insert_after {
        Some(n) => unsafe { (*n.as_ptr()).next },
        None => None,
    };

    match insert_after {
        None => {
            new_ptr.as_mut().prev = None;
            new_ptr.as_mut().next = list.head;
            if let Some(head) = list.head {
                unsafe { (*head.as_ptr()).prev = Some(new_ptr) };
            } else {
                list.tail = Some(new_ptr);
            }
            list.head = Some(new_ptr);
        }
        Some(after) => unsafe {
            new_ptr.as_mut().prev = Some(after);
            new_ptr.as_mut().next = next;
            (*after.as_ptr()).next = Some(new_ptr);
            if let Some(n) = next {
                (*n.as_ptr()).prev = Some(new_ptr);
            } else {
                list.tail = Some(new_ptr);
            }
        },
    }

    list.len += 1;
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        let mut current = self.head;
        while let Some(node) = current {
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

Let me double check the `take` for the case where current is None. `self.current?` returns None. Good.

Now let me reconsider the `insert_before` when `current` is None (empty list). `self.current.and_then(...)` returns None. `insert_node(list, None, element)` inserts at front. Then `self.current = next_node(None)` = None. Good. Cursor stays at front (None). That's fine.

Now the safety comments. Let me make sure each unsafe block is explained.

For `peek_mut`, `next`, `prev`: dereferencing `node.as_ptr()` — the node is guaranteed to be a live node in the list because it came from head/tail chain.

Actually, wait. In `next`, I do `self.current = match self.current { Some(node) => unsafe { (*node.as_ptr()).next }, None => None };`. The deref here reads the `next` pointer. Since `node` came from `self.current` which is a valid node in the list, this is safe.

Let me add safety comments.

Let me finalize. I'll add a safety comment to each unsafe block.

One more consideration: the `_marker: PhantomData<&'a T>` on Iter. This makes Iter invariant? No — `&'a T` references are covariant in T. So it's fine for covariance. Good.

Actually, let me reconsider. Do I even need `_marker` on Iter? The lifetime `'a` is the borrow of the list. The `NonNull<Node<T>>` is covariant in T. So Iter would be covariant without the marker. But the marker ensures that the references returned live only as long as `'a`. Actually it doesn't add much since `next: Option<NonNull<Node<T>>>` already ties to the list. But it doesn't hurt. Let me keep it for safety/clarity, matching the original template which had it.

Hmm, but actually there might be a subtlety. Let me think about whether keeping `_marker: PhantomData<&'a T>` could break variance. `&'a T` is covariant in T. So no problem.

Let me finalize the code.

Let me reconsider the safety comment for `Box::from_raw` in `take`. The node was obtained from `self.current`, which is either None (handled by `?`) or a valid node pointer stored in the list. So it's safe to convert back to a Box. Good.

Let me write out the final complete files.

Actually, I realize I should double check: in `insert_node`, when inserting after a node, I read `next` before modifying. But I modify `(*after.as_ptr()).next = Some(new_ptr)` — this is the `after` node's next, not `next`. And `next` is the old next of `after`. I read it first. Good. Then I set `(*n.as_ptr()).prev = Some(new_ptr)` for the node after. Order doesn't matter here since I'm not mutating `next` node's next pointer.

Wait, actually there's a subtle issue. When `insert_after` is `Some(after)`, and I compute `next = (*after.as_ptr()).next`. Then in the `Some(after)` branch, I set `new_ptr.next = next` and `after.next = Some(new_ptr)` and if next is Some, `next.prev = Some(new_ptr)`. This is correct doubly-linked list insertion. Good.

Everything looks correct. Let me write the final answer.

I'll keep the doc comments explaining safety invariants.

Let me also reconsider: should I keep the `unsafe` blocks minimal but complete? Yes.

Let me write it.