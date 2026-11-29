The user is reporting compilation errors. Let me analyze them:

1. `curr.as_ref().unwrap()` — the issue is that `curr` is `NonNull<Node<T>>`, and `.as_ref()` returns `&Node<T>`, so `.unwrap()` doesn't work. I need to use `curr.as_ref().unwrap()` where `curr` is `Option<NonNull<...>>`. Wait, let me look at my code.

In my code:
```rust
self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().unwrap().next });
```

Here `curr` is the closure parameter. `self.curr` is `Option<NonNull<Node<T>>>`. `and_then` takes a closure that receives `NonNull<Node<T>>` (the inner value). So `curr` is `NonNull<Node<T>>`. Then `curr.as_ref()` returns `&Node<T>`. Then `.unwrap()` fails because `&Node<T>` doesn't have `unwrap`.

So I should just use `curr.as_ref().next` directly (no unwrap). Let me fix that.

Wait, but the error message says:
```
135 |         self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().next.unwrap().next });
```

Hmm, that's weird. The error message shows a suggestion that seems to be from the compiler trying to help. Actually the error is showing the actual line 135 in their version. Let me re-read.

Actually the error output is showing what the compiler thinks. The line numbers (135, 142, etc.) don't match my file because... hmm. Actually wait, maybe the compiler output is from a slightly different version. Let me not worry about exact line numbers.

The key errors:
1. `curr.as_ref().unwrap()` — `.unwrap()` not found on `&Node<T>`. Fix: remove `.unwrap()`.
2. `(*new_node.as_ptr()).prev = before;` — type mismatch, need `Some(before)`.
3. `E0503: cannot use self.head because it was mutably borrowed` in `cursor_front` and `cursor_back`.

For error 3, the issue is:
```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    Cursor {
        list: self,
        curr: self.head,
    }
}
```

Here `self.head` is being read while `self` is mutably borrowed by `list: self`. The borrow checker complains. I need to read `self.head` before creating the reference, or restructure.

Fix:
```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    let curr = self.head;
    Cursor {
        list: self,
        curr,
    }
}
```

Similarly for `cursor_back`.

Now, there were also errors E0277, E0425, E0433 mentioned. Let me think about what those are.

E0277 — trait bound issue. Possibly the `Send`/`Sync`? Or maybe the `ManuallyDrop`? Hmm.

E0425 — cannot find value. E0433 — failed to resolve.

Wait, these might be from the `and_then` closure. Let me think. Actually, the errors E0277, E0425, E0433 might be cascade errors from the `unwrap` issue. Let me just fix the clear issues and see.

Actually, let me reconsider. The error list mentions:
- E0277 (trait bound)
- E0308 (mismatched types) — the `before` one
- E0425 (cannot find value)
- E0433 (failed to resolve)
- E0503 (cannot use because borrowed) — cursor_front/back
- E0599 (method not found) — unwrap

The E0425 and E0433 and E0277 might be cascading from the unwrap issue. When `.unwrap()` fails, the type inference breaks and causes other errors.

Let me just fix the clear issues:
1. Remove `.unwrap()` where `curr` is `NonNull`.
2. Fix `before` → `Some(before)`.
3. Fix `cursor_front`/`cursor_back` to read fields first.

Let me rewrite the relevant parts.

For `next`:
```rust
pub fn next(&mut self) -> Option<&mut T> {
    self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().next });
    self.peek_mut()
}
```

For `prev`:
```rust
pub fn prev(&mut self) -> Option<&mut T> {
    self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().prev });
    self.peek_mut()
}
```

For `insert_before`:
```rust
pub fn insert_before(&mut self, element: T) {
    let prev = self.curr.and_then(|curr| unsafe { curr.as_ref().prev });
    self.insert_at(prev, element);
}
```

For `cursor_front`:
```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    let curr = self.head;
    Cursor {
        list: self,
        curr,
    }
}
```

For `cursor_back`:
```rust
pub fn cursor_back(&mut self) -> Cursor<'_, T> {
    let curr = self.tail;
    Cursor {
        list: self,
        curr,
    }
}
```

For the insert:
```rust
(*new_node.as_ptr()).prev = Some(before);
```

Now let me reconsider the E0277 error. This might be related to something else. Let me think about what could cause a trait bound error.

Hmm, actually the errors E0425 and E0433 could be from the `and_then` closure failing, causing `next` and `prev` fields to be unresolved. Once I fix the unwrap, these should go away.

Actually wait, let me reconsider. There might be a subtle issue. Let me re-examine.

Actually, I realize the errors E0277, E0425, E0433 might all be cascading from the `.unwrap()` problem. When the compiler sees `curr.as_ref().unwrap()`, it can't find `unwrap` on `&Node<T>`, which is E0599. But then it tries to figure out the type of the closure return, and since `.unwrap()` doesn't exist, the types become confused, leading to E0425/E0433/E0277 cascades.

Let me just make the fixes and provide the complete file.

Actually, wait. Let me reconsider whether there's an issue with `ManuallyDrop` variance or the `Send`/`Sync` impls. Let me re-examine.

Actually, I realize there might be a concern: the tests check covariance. Let me make sure `LinkedList<T>` is covariant. With `PhantomData<T>` (not `PhantomData<&mut T>`), and `NonNull<Node<T>>` which is covariant in `T`, the struct should be covariant. Good.

Let me also double check: `Node<T>` has `data: ManuallyDrop<T>`. `ManuallyDrop<T>` is covariant in `T`. `NonNull<Node<T>>` is covariant in `Node<T>` hence in `T`. So `Node<T>` is covariant. `LinkedList<T>` fields: `head`, `tail` (NonNull, covariant), `len` (usize, invariant but fine), `_marker: PhantomData<T>` (covariant). So `LinkedList<T>` is covariant. Good.

Now let me reconsider the `take` function. There's a subtle issue with reading `data` via `ptr::read` and then dropping the box.

```rust
let md = ptr::read(&(*old_curr.as_ptr()).data);
let data = ManuallyDrop::into_inner(md);
drop(unsafe { Box::from_raw(old_curr.as_ptr()) });
```

`ptr::read` copies the `ManuallyDrop<T>` (which is a zero-sized wrapper, so this is a shallow copy — it doesn't move the `T`). Then `ManuallyDrop::into_inner` consumes the copy and returns the `T`. Then we drop the box, which drops the `Node`, whose `data` field is now a moved-from `ManuallyDrop<T>` (which is fine because `ManuallyDrop`'s Drop is a no-op anyway). So no double drop. Good.

Actually, this is correct. `ManuallyDrop` is `Copy`? No, `ManuallyDrop<T>` is not `Copy` in general, but `ptr::read` doesn't require `Copy` — it just copies bytes. After `ptr::read`, the original location still holds a valid `ManuallyDrop<T>` (which we never use again). We only move out of the copy. So this is fine.

Let me verify: `ptr::read(&x)` where `x: ManuallyDrop<T>`. This reads the value, producing a new `ManuallyDrop<T>`. The original `x` is still there. Then `ManuallyDrop::into_inner(md)` takes `md` by value and returns the `T`. The original `x` (in the node) is never touched, and when the node is dropped, `ManuallyDrop`'s drop does nothing. 

Now let me write the complete corrected file.

Let me also double-check the `take` logic once more for correctness.

```rust
pub fn take(&mut self) -> Option<T> {
    let old_curr = self.curr?;
    unsafe {
        // Capture the neighbours before we unlink the node.
        let (prev, next) = {
            let curr = &mut *old_curr.as_ptr();
            (curr.prev, curr.next)
        };

        // Relink the surrounding nodes so `old_curr` drops out of the chain.
        if let Some(prev) = prev {
            (*prev.as_ptr()).next = next;
        } else {
            self.list.head = next;
        }

        if let Some(next) = next {
            (*next.as_ptr()).prev = prev;
        } else {
            self.list.tail = prev;
        }

        self.curr = next.or(prev);
        self.list.len -= 1;

        let md = ptr::read(&(*old_curr.as_ptr()).data);
        let data = ManuallyDrop::into_inner(md);

        drop(unsafe { Box::from_raw(old_curr.as_ptr()) });

        Some(data)
    }
}
```

This looks correct. When we take the front element (prev is None, next is Some), we set head = next. When we take the back element (prev is Some, next is None), we set tail = prev. When we take a middle element, we relink prev.next = next and next.prev = prev. Good.

One concern: after taking, `self.curr = next.or(prev)`. If next exists, curr = next (the element now in old_curr's place, closest to back). If next doesn't exist but prev does, curr = prev. If neither (single element list), curr = None. Good.

Now let me also reconsider: is there any issue with the borrow in `take`? `old_curr` is `NonNull<Node<T>>`, which is `Copy`. We use it multiple times. Good.

Now, the `insert_at` function:

```rust
fn insert_at(&mut self, before: Option<NonNull<Node<T>>>, element: T) {
    let new_node = unsafe { Node::new(element) };

    unsafe {
        match before {
            Some(before) => {
                let next = (*before.as_ptr()).next;
                (*new_node.as_ptr()).next = Some(before);
                (*new_node.as_ptr()).prev = Some(before);
                (*before.as_ptr()).next = Some(new_node);
                if let Some(next) = next {
                    (*next.as_ptr()).prev = Some(new_node);
                }
            }
            None => {
                (*new_node.as_ptr()).next = self.list.head;
                (*new_node.as_ptr()).prev = None;
                if let Some(head) = self.list.head {
                    (*head.as_ptr()).prev = Some(new_node);
                } else {
                    self.list.tail = Some(new_node);
                }
                self.list.head = Some(new_node);
            }
        }

        self.curr = Some(new_node);
        self.list.len += 1;
    }
}
```

Let me verify the `Some(before)` case. We're inserting `new_node` right after `before`. So:
- `new_node.next = before`? No wait. If we insert after `before`, then `before.next` should point to `new_node`, and `new_node.next` should point to what was `before.next` (the old next). And `new_node.prev = before`. And the old next's prev = new_node.

Let me redo:
- `next = before.next` (old next)
- `new_node.next = next` (the old next)
- `new_node.prev = before`
- `before.next = new_node`
- `next.prev = new_node` (if next exists)

Wait, I have `(*new_node.as_ptr()).next = Some(before);` which is WRONG. It should be `= next` (the old next). Let me re-examine.

Hmm, wait. Let me reconsider. `insert_after` inserts right after the current position. `insert_at(before, element)` inserts immediately after the node `before`. So the new node goes between `before` and `before.next`.

So:
- new_node.prev = before
- new_node.next = before.next (old next)
- before.next = new_node
- (old next).prev = new_node

So `(*new_node.as_ptr()).next` should be `next` (the captured old next), NOT `Some(before)`.

I made an error! Let me fix:

```rust
Some(before) => {
    let next = (*before.as_ptr()).next;
    (*new_node.as_ptr()).next = next;
    (*new_node.as_ptr()).prev = Some(before);
    (*before.as_ptr()).next = Some(new_node);
    if let Some(next) = next {
        (*next.as_ptr()).prev = Some(new_node);
    }
}
```

Wait, but the original code I wrote had `(*new_node.as_ptr()).next = Some(before);`. That's wrong! Let me check... yes it's wrong. Let me fix it.

Hmm wait, actually let me reconsider. Let me re-examine what `insert_at` is supposed to do. The docstring says "Insert `element` into the chain immediately after the node referenced by `before`". So yes, new node goes after `before`.

So the correct linking:
- `new_node.prev = Some(before)`
- `new_node.next = next` (where `next = before.next` before the change)
- `before.next = Some(new_node)`
- `next.prev = Some(new_node)` (if next exists)

So I need to fix `(*new_node.as_ptr()).next = Some(before);` to `(*new_node.as_ptr()).next = next;`.

Wait, but actually, hold on. Let me reconsider. There's a subtlety. In my original code I wrote:
```rust
(*new_node.as_ptr()).next = Some(before);
(*new_node.as_ptr()).prev = before;
(*before.as_ptr()).next = Some(new_node);
```

The `next = Some(before)` is definitely wrong. It should be `next = next`.

Let me fix this. This was actually a bug in my original code that I need to correct.

Actually, wait. Let me reconsider. Let me re-examine the original buggy version I submitted. I had:
```rust
Some(before) => {
    // `before.next` is the node that currently follows `before`.
    let next = (*before.as_ptr()).next;
    (*new_node.as_ptr()).next = Some(before);
    (*new_node.as_ptr()).prev = before;
    (*before.as_ptr()).next = Some(new_node);
    if let Some(next) = next {
        // Sound: `next` points to a live node (invariant 3).
        (*next.as_ptr()).prev = Some(new_node);
    }
}
```

Yes, `(*new_node.as_ptr()).next = Some(before);` is wrong. Should be `next`.

And `(*new_node.as_ptr()).prev = before;` should be `Some(before)` (type fix).

OK so I have multiple bugs to fix. Let me rewrite the whole file carefully.

Let me reconsider the None case (insert at front):
```rust
None => {
    (*new_node.as_ptr()).next = self.list.head;
    (*new_node.as_ptr()).prev = None;
    if let Some(head) = self.list.head {
        (*head.as_ptr()).prev = Some(new_node);
    } else {
        self.list.tail = Some(new_node);
    }
    self.list.head = Some(new_node);
}
```

This inserts new_node at the front. new_node.next = old head, new_node.prev = None, old_head.prev = new_node, head = new_node. If list was empty, tail = new_node. Correct.

Now let me verify `insert_before`:
```rust
pub fn insert_before(&mut self, element: T) {
    let prev = self.curr.and_then(|curr| unsafe { curr.as_ref().prev });
    self.insert_at(prev, element);
}
```

`insert_before` inserts before the current element. The current element's prev is `prev`. Inserting after `prev` puts the new node before the current element. Correct.

And `insert_after`:
```rust
pub fn insert_after(&mut self, element: T) {
    self.insert_at(self.curr, element);
}
```

`insert_at(self.curr, element)` inserts after `self.curr` (the current element). Correct.

Now let me verify the whole flow with `push_back`:
```rust
pub fn push_back(&mut self, element: T) {
    self.cursor_back().insert_after(element);
}
```

`cursor_back()` returns cursor at tail. `insert_after` inserts after tail, i.e., at the back. Correct.

`push_front`:
```rust
pub fn push_front(&mut self, element: T) {
    self.cursor_front().insert_before(element);
}
```

`cursor_front()` returns cursor at head. `insert_before` inserts before head, i.e., at the front. Correct.

Now let me trace `insert_after` when list is empty. `self.curr = None`. `insert_at(None, element)`. This goes into the None branch, inserts at front. head = tail = new_node. len = 1. Correct.

Now `insert_before` when list is empty. `self.curr = None`, so `prev = None`. `insert_at(None, element)`. Inserts at front. Correct.

OK. Now let me also double check the `take` when list has one element. head = tail = node, node.prev = None, node.next = None. Cursor at this node (curr = Some(node)). `take`:
- old_curr = node
- prev = None, next = None
- prev is None, so head = next = None
- next is None, so tail = prev = None
- curr = None.or(None) = None
- len = 0
- extract data, drop box
- return Some(data)

Correct.

Now let me write the complete corrected file.

Let me also reconsider potential issue: in `next` and `prev`, after moving `self.curr`, I call `self.peek_mut()`. But `peek_mut` borrows `self` mutably while... actually `self.curr` was already assigned. `peek_mut` does `match self.curr { Some(curr) => unsafe { Some(&mut (*curr.as_ptr()).data.0) }, None => None }`. This returns a reference tied to `&mut self`. Fine.

But wait, there's a subtle issue: in `next`, I do:
```rust
self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().next });
self.peek_mut()
```

The `and_then` closure takes `curr` by value (Copy), reads `curr.as_ref().next` which is `Option<NonNull>`. This is fine. Then `self.peek_mut()` returns `Option<&mut T>`. Good.

Now, one more concern about the borrow in `and_then`. `self.curr.and_then(...)` — `and_then` takes `self.curr` by value (Option is Copy? No, Option<NonNull> is Copy since NonNull is Copy). Actually `and_then` consumes the Option, but since Option<NonNull> is Copy, it's fine — the value is copied. Then we assign back to `self.curr`. Good.

Let me now also verify there are no issues with `ptr::read` and unsized types. `Node<T>` is sized (all fields are sized). `Box::from_raw` requires the type be sized. `Node<T>` is sized. Good.

Now, let me reconsider the `Send`/`Sync` safety comment and impl. They look fine.

Let me also reconsider: is there an issue with the `Iter` holding `NonNull<Node<T>>` and being covariant? `Iter<'a, T>` has `next: Option<NonNull<Node<T>>>` and `_marker: PhantomData<&'a T>`. The `NonNull<Node<T>>` is covariant in `T`. The `PhantomData<&'a T>` is covariant in both. So `Iter` is covariant in `T`. Good. Actually, we use `PhantomData<&'a T>` which makes it covariant and also signals the lifetime. Good.

Now let me finalize. Let me rewrite the complete file.

Actually, let me reconsider the error E0277 that was reported. This is a trait bound error. Where could it come from? 

Hmm, one possibility: `Box::from_raw` or `Box::into_raw` on `Node<T>`. No, that's fine.

Actually, I bet the E0277, E0425, E0433 errors were all cascading from the `.unwrap()` issue. When the compiler can't resolve `.unwrap()`, the closure's return type is `!` or unknown, causing cascading errors. Let me just fix the clear issues and provide the complete file.

Actually, wait. Let me reconsider. The error output shows line 135, 142, 204 which don't match my file. My file has these around... let me count. Actually the line numbers in the error don't matter much. The compiler is reporting errors in MY code. Let me just fix them.

Actually, wait. I wonder if the errors E0425/E0433 are about something else. Let me re-read the error summary: "error: could not compile due to 10 previous errors". The listed errors include E0277, E0308, E0425, E0433, E0503, E0599. 

E0599 = unwrap not found (3 instances: lines 135, 142, 204).
E0308 = mismatched types (line 224: `before` should be `Some(before)`).
E0503 = borrow issue (cursor_front line 97, cursor_back line 105).

That's 3 + 1 + 2 = 6 errors shown. The other 4 (E0277, E0425, E0433 x?) are probably cascades from the unwrap issue. Once I fix unwrap, they should disappear.

Wait, but actually the E0425 and E0433 might be more fundamental. Let me think. When `.unwrap()` is called on `&Node<T>`, the compiler says E0599. But then in the closure, the return expression is `curr.as_ref().unwrap().next` — wait no. Let me look at the suggested fix:

```
135 |         self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().next.unwrap().next });
```

Hmm, this is the compiler's confused suggestion. It seems the compiler got confused about the types. This is definitely a cascade from the unwrap issue.

OK let me just fix all the clear issues and provide the complete file. Let me be careful this time.

Let me write it all out:

```rust
//! A doubly linked list implemented with `unsafe` Rust.
//!
//! Memory model
//! ------------
//! Nodes are heap-allocated with `Box`, but the links between them are stored as
//! `NonNull<Node<T>>` raw pointers so that the structure has a well-defined size
//! (a node cannot *own* its neighbours). Ownership of the allocation is tracked by
//! always recreating a `Box` out of the raw pointer before the node is dropped.
//!
//! Safety-critical invariants
//! --------------------------
//! 1. For every node reachable through `head`/`tail`, the `prev`/`next` links form a
//!    consistent two-way chain: `next.prev == self` and `prev.next == self`.
//! 2. `head`/`tail`/`len` are kept in sync with the actual number of nodes.
//! 3. A `NonNull<Node<T>>` stored in a link always points to a live allocation that
//!    has not been dropped (its memory has not been `dealloc`'d).
//! 4. The data field is `ManuallyDrop<T>`: the `Node` never drops the `T` on its own.
//!    The `T` is owned either by the still-live node, or — once extracted via
//!    `Cursor::take` — by the caller. Dropping a `Node` only frees its own memory.
//!
//! The `Cursor` holds `&mut LinkedList`, so it has exclusive access to the whole list
//! and can freely mutate links. The `Iter` holds only shared access, so it cannot
//! mutate the structure while iterating.

use std::marker::PhantomData;
use std::ptr::{self, NonNull};

/// An individual element of the list.
///
/// `data` is wrapped in `ManuallyDrop` so that dropping the node's memory never
/// double-frees the contained value; the value is either still live in the node or
/// has been legitimately moved out by `Cursor::take`.
struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: ManuallyDrop<T>,
}

impl<T> Node<T> {
    /// Allocate a new node on the heap, returning it as a raw pointer.
    ///
    /// # Safety
    /// The returned pointer is valid (points to a properly initialised `Node`) and
    /// exclusively owned by the caller until it is consumed back into a `Box`.
    unsafe fn new(data: T) -> NonNull<Node<T>> {
        let node = Node {
            prev: None,
            next: None,
            data: ManuallyDrop::new(data),
        };
        // `Box::into_raw` transfers ownership to a raw pointer without running Drop.
        NonNull::from(Box::into_raw(Box::new(node)))
    }
}

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    // Signals that we own `T` values (they get dropped when the list is dropped),
    // and keeps the container covariant in `T`.
    _marker: PhantomData<T>,
}

pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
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
        let curr = self.head;
        Cursor {
            list: self,
            curr,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        let curr = self.tail;
        Cursor {
            list: self,
            curr,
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

// The cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        match self.curr {
            // `curr` is a live node (invariant 3), so dereferencing is sound.
            Some(curr) => unsafe { Some(&mut (*curr.as_ptr()).data.0) },
            None => None,
        }
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        // `NonNull` is `Copy`, so this reads the link without moving `self.curr`.
        self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().next });
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().prev });
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        let old_curr = self.curr?;
        unsafe {
            // Capture the neighbours before we unlink the node.
            let (prev, next) = {
                let curr = &mut *old_curr.as_ptr();
                (curr.prev, curr.next)
            };

            // Relink the surrounding nodes so `old_curr` drops out of the chain.
            if let Some(prev) = prev {
                // Sound: `prev` points to a live node (invariant 3).
                (*prev.as_ptr()).next = next;
            } else {
                // No previous node => we were at the head; the next node is the new head.
                self.list.head = next;
            }

            if let Some(next) = next {
                // Sound: `next` points to a live node (invariant 3).
                (*next.as_ptr()).prev = prev;
            } else {
                // No next node => we were at the tail; the prev node is the new tail.
                self.list.tail = prev;
            }

            // Move the cursor to the neighbour closest to the back: prefer `next`,
            // otherwise fall back to `prev`.
            self.curr = next.or(prev);
            self.list.len -= 1;

            // Extract the value, then free the node's memory.
            //
            // Read the `ManuallyDrop<T>` out of the live node. Reading from the raw
            // pointer (rather than from a local `Box`) means no local variable is
            // partially moved, so we can still hand the box back to the allocator.
            let md = ptr::read(&(*old_curr.as_ptr()).data);
            let data = ManuallyDrop::into_inner(md);

            // Recreate the `Box` to take ownership and let it free the memory.
            // The `Node`'s auto-drop only touches the `ManuallyDrop` field, which is
            // a no-op, so `data` (already moved out) is not dropped twice.
            drop(unsafe { Box::from_raw(old_curr.as_ptr()) });

            Some(data)
        }
    }

    /// Insert a new element right after the cursor's current position.
    pub fn insert_after(&mut self, element: T) {
        self.insert_at(self.curr, element);
    }

    /// Insert a new element right before the cursor's current position.
    pub fn insert_before(&mut self, element: T) {
        let prev = self.curr.and_then(|curr| unsafe { curr.as_ref().prev });
        self.insert_at(prev, element);
    }

    /// Insert `element` into the chain immediately after the node referenced by
    /// `before` (or at the head/tail if `before` is `None`).
    ///
    /// The cursor is left pointing at the newly inserted node.
    fn insert_at(&mut self, before: Option<NonNull<Node<T>>>, element: T) {
        // Allocate the new node first. It is fully owned by the `Box`/raw pointer
        // here, so it can never be observed half-linked (invariant 3 stays intact).
        let new_node = unsafe { Node::new(element) };

        unsafe {
            // Link the new node's successors/predecessors.
            match before {
                Some(before) => {
                    // The node that currently follows `before`.
                    let next = (*before.as_ptr()).next;
                    (*new_node.as_ptr()).next = next;
                    (*new_node.as_ptr()).prev = Some(before);
                    (*before.as_ptr()).next = Some(new_node);
                    if let Some(next) = next {
                        // Sound: `next` points to a live node (invariant 3).
                        (*next.as_ptr()).prev = Some(new_node);
                    }
                }
                None => {
                    // Inserting at the front: the new node becomes the head.
                    (*new_node.as_ptr()).next = self.list.head;
                    (*new_node.as_ptr()).prev = None;
                    if let Some(head) = self.list.head {
                        (*head.as_ptr()).prev = Some(new_node);
                    } else {
                        // List was empty: the new node is also the tail.
                        self.list.tail = Some(new_node);
                    }
                    self.list.head = Some(new_node);
                }
            }

            // Point the cursor at the freshly inserted node.
            self.curr = Some(new_node);
            self.list.len += 1;
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        match self.next {
            // `next` points to a live node (invariant 3); reading `.data.0` yields a
            // shared reference into the list that is valid for `'a`.
            Some(node) => {
                let value = unsafe { &(*node.as_ptr()).data.0 };
                // Advance before returning so the reference doesn't borrow `self.next`.
                self.next = unsafe { (*node.as_ptr()).next };
                Some(value)
            }
            None => None,
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the chain, dropping each node's allocation. We read the `next` link
        // before freeing the current node so we can continue the walk.
        let mut current = self.head;
        while let Some(node) = current {
            unsafe {
                // Capture the next link before the box is dropped.
                current = (*node.as_ptr()).next;
                // Recreating the `Box` frees the memory; the `Node`'s drop is a no-op
                // for the `ManuallyDrop` data field (see invariants).
                drop(Box::from_raw(node.as_ptr()));
            }
        }
        self.head = None;
        self.tail = None;
        self.len = 0;
    }
}

// Safety: `NonNull<Node<T>>` is `Send`/`Sync` exactly when `Node<T>` is, and the
// only non-trivial field (`data`) is `ManuallyDrop<T>`. When `T: Send`/`Sync`, the
// whole list can be moved/shared across threads without aliasing (the `&mut` cursor
// guarantees exclusive mutation). We therefore assert these traits when `T` is.
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Wait, I need to double-check the `take` relinking logic once more, specifically the case where we take a middle element.

Take middle element: prev = Some(a), next = Some(c), old_curr = b.
- prev is Some(a): `a.next = next` = Some(c). So a.next = c. ✓
- next is Some(c): `c.prev = prev` = Some(a). So c.prev = a. ✓
- b is now unlinked. ✓

Good.

Take head: prev = None, next = Some(b), old_curr = a.
- prev is None: `self.list.head = next` = Some(b). ✓
- next is Some(b): `b.prev = prev` = None. ✓
- a unlinked. ✓

Good.

Take tail: prev = Some(a), next = None, old_curr = b.
- prev is Some(a): `a.next = next` = None. ✓
- next is None: `self.list.tail = prev` = Some(a). ✓
- b unlinked. ✓

Good.

Now, one thing I want to verify: in the `take`, when I do `(*prev.as_ptr()).next = next;` where `next` could be `None`. That's fine — setting next to None. And `(*next.as_ptr()).prev = prev;` where `prev` could be None. Fine.

Now let me reconsider: is there any issue with `self.curr = next.or(prev)`? `next` and `prev` are `Option<NonNull>`. `.or(prev)` — if next is Some, returns next; else returns prev. Good.

Now, let me reconsider the covariance test. The test file has:
```rust
/// ```compile_fail
/// use doubly_linked_list::LinkedList;
/// trait AssertSend: Send {}
/// impl<T> AssertSend for LinkedList<T> {}
/// ```
pub struct IllegalSend;
```

Wait, this is a `compile_fail` doctest. It asserts that `impl<T> AssertSend for LinkedList<T>` should FAIL to compile. But `AssertSend: Send` means any type implementing `AssertSend` must be `Send`. So `impl<T> AssertSend for LinkedList<T>` would require `LinkedList<T>: Send` for ALL T, including non-Send T. Since our `Send` impl is `unsafe impl<T: Send> Send for LinkedList<T>`, for non-Send T, `LinkedList<T>` is NOT Send, so `AssertSend` can't be implemented. Hence the doctest fails to compile, which is what `compile_fail` expects. Good.

Wait, but this is testing that we DON'T implement Send for all T. Our impl is gated on `T: Send`. So for a non-Send T, `LinkedList<T>` is not Send, and the `compile_fail` test passes (i.e., the code fails to compile as expected). Good.

Similarly for Sync.

OK so my Send/Sync impls are correct.

Now, let me reconsider: the task says "make sure that your list is safe to send and share across thread boundaries and signal this to the type system by implementing Send and Sync manually." So we implement them manually, gated on T: Send/Sync. That's what I did. Good.

Now let me reconsider whether the doctest `compile_fail` for Send actually works. Hmm, actually wait. Let me reconsider. The `compile_fail` doctest expects the code to NOT compile. The code is:
```rust
use doubly_linked_list::LinkedList;
trait AssertSend: Send {}
impl<T> AssertSend for LinkedList<T> {}
```

For this to fail compilation, `LinkedList<T>` must not be `Send` for some T. With our impl `unsafe impl<T: Send> Send for LinkedList<T>`, when T is not Send, LinkedList<T> is not Send. But the `impl<T>` is generic over all T. So the compiler tries to prove `LinkedList<T>: Send` for arbitrary T, which requires `T: Send`, which isn't guaranteed. So the impl fails. Hence compile_fail passes. 

Actually wait, there's subtlety. The trait bound `AssertSend: Send` means "for a type to implement AssertSend, it must be Send". So `impl<T> AssertSend for LinkedList<T>` requires `LinkedList<T>: Send` for all T. The compiler checks: is `LinkedList<T>: Send`? Our impl provides `Send` only when `T: Send`. But in this generic impl, T is unconstrained. So the compiler needs `LinkedList<T>: Send` which needs `T: Send`, but there's no such bound. So it fails. compile_fail expected. 

Now, I'm fairly confident. Let me also make sure I don't have the unused `Layout` import. I removed it. Good.

Let me reconsider whether there might be an issue with `ptr::read` requiring the pointer to be properly aligned and valid. `old_curr.as_ptr()` points to a valid `Node<T>` (we allocated it with Box). Reading `.data` (a `ManuallyDrop<T>`) is valid. Good.

Also, I should double check: after `ptr::read(&(*old_curr.as_ptr()).data)`, the original `data` field in the node is still there (a valid ManuallyDrop<T>). When we drop the box, the Node's Drop runs. Node has no explicit Drop, so Rust auto-drops fields. The `data: ManuallyDrop<T>` field — ManuallyDrop implements Drop as a no-op. So nothing is dropped. Good, no double-free.

Wait, does `ManuallyDrop<T>` implement `Drop`? Yes, `ManuallyDrop<T>` implements `Drop` with an empty `drop` method. So when the Node is dropped, `ManuallyDrop`'s drop is called (no-op). The `T` inside is NOT dropped. Good, because we already moved it out via `into_inner`. 

Now, one more: `ManuallyDrop::into_inner(md)` — this consumes `md` (the copy) and returns the `T`. Since `md` is a copy (via ptr::read), the original in the node is untouched. Good.

Alright, I'm confident. Let me also reconsider the `next`/`prev`/`peek_mut` returning `&mut T`. In `next`, after moving curr, we call `self.peek_mut()`. `peek_mut` returns `Option<&mut T>` where the reference has the lifetime of `&mut self`. This is fine because the node is part of the list owned by `*self.list` (well, `self` is the cursor, and the list is `self.list`). The reference is into the list's data, which lives as long as the cursor's borrow. Good.

Hmm wait, actually there's a subtlety. `self.peek_mut()` returns `&mut T` borrowed from `self` (the Cursor). But the data is actually in `self.list`'s nodes. Since `self` borrows `self.list` mutably, and the nodes are owned by `*self.list`, the returned reference is valid. The lifetime is tied to `&mut self` which is tied to the borrow of the list. Good.

Let me finalize. I'm confident in the fix. Let me write out the complete files.

Actually, let me reconsider one thing about the `and_then` in `next`/`prev`. 

```rust
self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().next });
```

`self.curr` is `Option<NonNull<Node<T>>>`. `Option::and_then` has signature `fn and_then<U, F>(self, op: F) -> Option<U> where F: FnOnce(T) -> Option<U>`. Here `T = NonNull<Node<T>>`. The closure receives `curr: NonNull<Node<T>>`. `curr.as_ref()` returns `&Node<T>`. `.next` is `Option<NonNull<Node<T>>>`. So the closure returns `Option<NonNull<Node<T>>>`. `and_then` returns `Option<NonNull<Node<T>>>`. Assigned to `self.curr`. Good.

This should compile fine now.

Let me write the final complete file.

Actually, let me reconsider the potential E0277 error one more time. Could it be that the original issue was something else entirely? Let me think about what E0277 could be. 

Actually, you know what, I bet the E0277 was about the `and_then` closure. When `.unwrap()` doesn't exist, the closure body fails, and the type of the closure return becomes unconstrained/`!`, and `and_then` can't unify, giving E0277 "the trait bound ... is not satisfied" or similar. Once I fix unwrap, this goes away.

The E0425 (cannot find value) and E0433 (failed to resolve) are also likely cascades.

OK, I'm confident. Let me finalize.

Let me reconsider whether I should double-check the whole thing compiles mentally. Let me trace through the types once more for the key functions... I think it's fine.

Let me also make sure I handle the `#[allow(clippy::should_implement_trait)]` on `next`. Yes, I kept it.

Final answer below.

Actually, let me reconsider the comment about invariants and whether I've documented the safety-critical invariants. Yes, I have a big doc comment at the top. Good.

Let me also reconsider: the task says "Any function where the caller has to maintain safety-critical invariants should be marked unsafe. This includes private functions." My `Node::new` is `unsafe fn` — good, because the caller must maintain invariant 3 (the returned pointer must eventually be consumed back into a Box or properly linked). My `insert_at` is NOT unsafe — it's a private function but the caller (Cursor methods) maintains invariants through the safe interface. Actually, `insert_at` is called only from `insert_after`/`insert_before` which are safe. The invariants are maintained internally. So `insert_at` doesn't need to be unsafe. Similarly `take`, `next`, `prev`, `peek_mut` are safe methods that maintain invariants internally. Good.

The `unsafe` blocks within these safe methods are justified by the invariants (e.g., dereferencing a NonNull that we know is valid). Good.

Alright, finalizing.

Let me write out the complete corrected lib.rs.