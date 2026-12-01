Let me work through this carefully. I need to implement a doubly linked list in unsafe Rust with an iterator and a cursor.

Let me think about the design.

## Data structures

I'll use raw pointers for the node links. Each node has:
- `data: T`
- `prev: Option<NonNull<Node<T>>>`
- `next: Option<NonNull<Node<T>>>`

The `LinkedList` will have:
- `head: Option<NonNull<Node<T>>>`
- `tail: Option<NonNull<Node<T>>>`
- `len: usize`
- Some way to manage ownership (Box or manual).

For ownership, I'll use `Box<Node<T>>` to allocate nodes, then extract the raw pointer.

Let me write the code.

```rust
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
    _marker: PhantomData<T>,
}
```

Wait, the given signature is `pub struct LinkedList<T>(std::marker::PhantomData<T>);`. But I need to add fields. I can change the struct definition since I'm editing lib.rs. Let me use a struct with fields.

Actually, let me think about variance. The task says to make it covariant over T. If I use `NonNull<Node<T>>`, `NonNull` is covariant in its type parameter. `PhantomData<T>` is covariant. So the whole thing is covariant. Good.

For `Send` and `Sync`: `NonNull<T>` is `Send` if `T: Send`, and `Sync` if `T: Sync`. `usize` is Send+Sync. `PhantomData<T>` is Send+Sync if T is. So I can implement Send and Sync manually:

```rust
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Wait, but I need to double check. The `advanced` feature flag is used for covariance and Send/Sync tests. But the Send/Sync impls should probably always be there (not gated by feature), since the tests check them. Let me check the pre_implemented — the `IllegalSend`/`IllegalSync` structs are `#[cfg(feature = "advanced")]` and contain `compile_fail` doctests. So the Send/Sync impls should be unconditional (or at least available). Let me make them unconditional so the doctests pass.

Actually, wait. The doctests use `compile_fail` to assert that `LinkedList<T>: Send` fails... no wait. Let me re-read.

```rust
#[cfg(feature = "advanced")]
/// ```compile_fail
/// use doubly_linked_list::LinkedList;
/// trait AssertSend: Send {}
/// impl<T> AssertSend for LinkedList<T> {}
/// ```
pub struct IllegalSend;
```

Hmm, this is confusing. `AssertSend: Send` means `AssertSend` itself must be `Send`. `impl<T> AssertSend for LinkedList<T>` — this creates a blanket impl. For this to compile, `LinkedList<T>` must be `Send`. But it's marked `compile_fail`, meaning it should NOT compile.

Wait, that seems backwards. If we implement `Send` for `LinkedList<T>`, then this should compile, not fail.

Oh I see — the point of these `compile_fail` tests is that they SHOULD fail to compile, and the fact that they're in a struct called `IllegalSend`/`IllegalSync` with `compile_fail` means... hmm.

Actually wait. Let me reconsider. The `compile_fail` block asserts that the code does NOT compile. The trait `AssertSend: Send` requires `AssertSend: Send`. Then `impl<T> AssertSend for LinkedList<T>`.

For `impl<T> AssertSend for LinkedList<T>` to hold, we need `LinkedList<T>: Send` for all T.

If we DO implement `Send` for `LinkedList<T>`, then this compiles, and the `compile_fail` test would FAIL (because it expected non-compilation but got compilation).

Hmm, so this suggests that the `compile_fail` tests are meant to verify that... no, that doesn't make sense either.

Wait, let me re-read the task:

"Make sure that your list is safe to send and share across thread boundaries and signal this to the type system by implementing `Send` and `Sync` manually."

So we DO implement Send and Sync. Then these `compile_fail` tests... 

Hold on. Let me reconsider. Maybe the doctests are intentionally written to demonstrate the OPPOSITE, and they should compile_fail because... no.

Actually, I think I'm misreading. Let me look very carefully.

```rust
#[allow(unused)]
#[cfg(feature = "advanced")]
/// ```compile_fail
/// use doubly_linked_list::LinkedList;
/// trait AssertSend: Send {}
/// impl<T> AssertSend for LinkedList<T> {}
/// ```
pub struct IllegalSend;
```

Hmm, so this says: this code should fail to compile.

`trait AssertSend: Send {}` — defines a trait with supertrait Send.
`impl<T> AssertSend for LinkedList<T> {}` — for this to work, `LinkedList<T>: Send` must hold.

If `LinkedList<T>: Send` is implemented, this COMPILES. So `compile_fail` would be violated.

This is contradictory with "implement Send manually". Unless... the intent is different.

Wait, maybe I have it backwards. Let me reconsider: perhaps the doctests are SUPPOSED to fail, and they fail because... Actually maybe the point is that these are showing what NOT to do? No...

Hmm, actually, wait. Let me reconsider whether these doctests are checking that Send IS implemented.

Actually, I bet the intended reading is: these `compile_fail` blocks are WRONG in a sense, OR they're testing something specific. Let me think about what makes them fail.

Actually, you know what, I think there might be a subtlety. Let me reconsider.

Oh! I think I finally understand. The `compile_fail` doctests are there to verify the OPPOSITE of what we want, as a guard. No...

Let me just think about it differently. The task explicitly says to implement `Send` and `Sync`. The test file (tests/doubly-linked-list.rs, which I don't see but is referenced) probably has a test like:

```rust
#[cfg(feature = "advanced")]
fn assert_send_sync() {
    fn assert_send<T: Send>() {}
    fn assert_sync<T: Sync>() {}
    assert_send::<LinkedList<u32>>();
    assert_sync::<LinkedList<u32>>();
}
```

And the `compile_fail` doctests in pre_implemented... hmm.

Actually, I wonder if the doctests are meant to fail because of some OTHER reason, and they're a bit of a red herring / placeholder. But they specifically reference Send/Sync.

Wait, actually, maybe I need to reconsider. Let me think about whether `impl<T> AssertSend for LinkedList<T>` would compile if `Send` is implemented.

```rust
use doubly_linked_list::LinkedList;
trait AssertSend: Send {}
impl<T> AssertSend for LinkedList<T> {}
```

If `impl<T: Send> Send for LinkedList<T>` exists, then for any `T: Send`, `LinkedList<T>: Send`, so `impl<T> AssertSend for LinkedList<T>` works (whenever `AssertSend: Send` is satisfiable, which requires `LinkedList<T>: Send`).

So this compiles. `compile_fail` expects failure. Contradiction.

Unless... the doctests are actually meant to be there to FAIL the build if we DON'T implement Send correctly? No, `compile_fail` just needs the code to not compile.

Hmm, let me reconsider. Maybe the doctests are actually checking that Send IS implemented.

OK here's my final interpretation: The `compile_fail` doctests are INCORRECTLY written OR they're testing that these traits do NOT get auto-derived in a way that would be unsound. But given the task explicitly asks us to implement Send and Sync, I'll implement them.

Actually, wait. Let me reconsider ONE more time. I bet the actual intent is:

These structs (`IllegalSend`, `IllegalSync`) with `compile_fail` doctests are meant to demonstrate code that should NOT compile. The trait names `AssertSend`/`AssertSync` might be misleading. The doctests show code that fails. And they fail because... 

Hmm, what if the doctests are supposed to fail because we should NOT implement Send/Sync? But the task says to implement them...

I'm going in circles. Let me just go with the explicit task instruction: implement `Send` and `Sync`. If the doctests fail, that's a problem with the doctests, not my implementation. But actually, the doctests are part of pre_implemented.rs which I'm told NOT to edit.

Wait, actually — maybe I should reconsider. Let me re-read the task Step 5:

"Make sure that your list is safe to send and share across thread boundaries and signal this to the type system by implementing `Send` and `Sync` manually."

OK so definitely implement them.

Now, about the doctests. Let me think about whether they'd actually pass (i.e., the code fails to compile) with my implementation.

Actually, hold on. I just realized — maybe the doctests are designed to FAIL because they're testing the NEGATIVE. Let me re-read very very carefully:

```rust
/// ```compile_fail
/// use doubly_linked_list::LinkedList;
/// trait AssertSend: Send {}
/// impl<T> AssertSend for LinkedList<T> {}
/// ```
```

Hmm what if this is testing that you CANNOT make `LinkedList<T>` send for ALL T (including T that aren't Send)? Like, the point is that `impl<T> AssertSend for LinkedList<T>` requires `LinkedList<T>: Send` for ALL T, including `T = SomeNonSendType`. And since we only implement `Send` for `LinkedList<T: Send>`, this blanket impl over ALL T fails to compile because `LinkedList<NonSend>: Send` doesn't hold.

YES! That's it! 

The doctest `impl<T> AssertSend for LinkedList<T> {}` is a blanket impl over ALL `T` (no bounds). For this to compile, `LinkedList<T>: Send` must hold for ALL `T`, including non-Send types. But our implementation only provides `Send` for `LinkedList<T>` when `T: Send`. So for a non-Send `T`, `LinkedList<T>: Send` fails, and the blanket impl fails to compile. Hence `compile_fail` passes.

Wait, but that's testing that the blanket impl over all T fails. That's a valid test of "Send is properly bounded". 

Hmm, but actually the trait `AssertSend` is generic over T too. Let me reconsider.

`trait AssertSend: Send {}` — this is a trait with supertrait Send.
`impl<T> AssertSend for LinkedList<T> {}` — blanket impl.

For `impl<T> AssertSend for LinkedList<T>` to be valid, the compiler must verify that for all T, `LinkedList<T>: Send` (the supertrait bound). Since we only have `impl<T: Send> Send for LinkedList<T>`, the supertrait bound `LinkedList<T>: Send` only holds when `T: Send`. But the impl has no such bound on T. So the compiler errors: "the trait bound `LinkedList<T>: Send` is not satisfied".

Therefore the code does NOT compile, and `compile_fail` passes. 

So my implementation with bounded `Send`/`Sync` is correct, and these doctests pass.

Great, now let me make sure I understand the variance requirement too.

Covariance: `LinkedList<T>` should be covariant. With `NonNull<Node<T>>` (covariant), `usize` (invariant but trivial), and `PhantomData<T>` (covariant), the struct is covariant. 

Now let me write everything.

## Node and allocation

```rust
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}
```

For allocation, I'll use Box:

```rust
fn new_node<T>(data: T) -> Option<NonNull<Node<T>>> {
    Some(NonNull::from(Box::new(Node {
        data,
        prev: None,
        next: None,
    })))
}
```

## LinkedList methods

```rust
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

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head,
            _marker: PhantomData,
        }
    }
}
```

## Cursor methods

The cursor holds a reference to the list and a pointer to the current node.

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}
```

### peek_mut

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.current.map(|ptr| unsafe {
        // Safety: ptr points to a valid node owned by the list.
        &mut (*ptr.as_ptr()).data
    })
}
```

### next

Move one position forward.

```rust
pub fn next(&mut self) -> Option<&mut T> {
    self.current = self.current.map(|ptr| unsafe {
        let node = ptr.as_ptr();
        match (*node).next {
            Some(next_ptr) => {
                self.current = Some(next_ptr);
                next_ptr
            }
            None => self.current, // stays None
        }
    });
    self.peek_mut()
}
```

Wait, but `next` should return a reference to the new position. If there's no next, it returns None and current stays at None (or wherever). Let me reconsider.

Actually, `next` moves forward. If current is None, returns None. If current has a next, move to it and return ref. Else current becomes None, return None.

```rust
pub fn next(&mut self) -> Option<&mut T> {
    match self.current {
        None => None,
        Some(ptr) => unsafe {
            let node = ptr.as_ptr();
            match (*node).next {
                Some(next_ptr) => {
                    self.current = Some(next_ptr);
                    self.peek_mut()
                }
                None => {
                    self.current = None;
                    None
                }
            }
        },
    }
}
```

Hmm, but `peek_mut` takes `&mut self` and returns `Option<&mut T>`. But I'm calling it inside. Let me be careful with borrow checker. Since `current` is a field, I can set it then call peek_mut.

Actually, let me restructure to avoid borrow issues. Let me write helper methods that operate on the raw pointers.

Let me think about helper methods on Cursor that manipulate the list's node links.

```rust
impl<T> Cursor<'_, T> {
    // Link a new node between `prev` and `next` pointers.
    fn link_nodes(&mut self, new_ptr: NonNull<Node<T>>, prev: Option<NonNull<Node<T>>>, next: Option<NonNull<Node<T>>>) {
        // Set the new node's links
        unsafe {
            let new_node = new_ptr.as_ptr();
            (*new_node).prev = prev;
            (*new_node).next = next;
        }
        // Update neighbors
        if let Some(prev_ptr) = prev {
            unsafe { (*prev_ptr.as_ptr()).next = Some(new_ptr); }
        }
        if let Some(next_ptr) = next {
            unsafe { (*next_ptr.as_ptr()).prev = Some(new_ptr); }
        }
    }
}
```

Now for insert_after:

```rust
pub fn insert_after(&mut self, element: T) {
    let new_ptr = new_node(element);
    let current = self.current;
    let next = match current {
        Some(ptr) => unsafe { (*ptr.as_ptr()).next },
        None => self.list.head,
    };
    self.link_nodes(new_ptr, current, next);
    self.list.len += 1;
    // Update head/tail
    if self.list.head.is_none() {
        self.list.head = Some(new_ptr);
    }
    if self.list.tail.is_none() {
        self.list.tail = Some(new_ptr);
    }
    // Move cursor to new node
    self.current = new_ptr;
}
```

Wait, I need to handle the case where current is None (empty list). In that case, prev = None, next = head = None. The new node becomes both head and tail. Good.

Let me trace: empty list, insert_after(5). current = None. next = head = None. link_nodes(new, None, None). head = tail = new. len = 1. current = new. 

Insert into single-element list at front: cursor at head. current = head_ptr. next = (*head).next = None. link_nodes(new, Some(head), None). (*head).prev = Some(new). new.prev = None, new.next = None. head was head, now head should be new. self.list.head.is_none()? No, head is Some. So head stays. tail? tail is Some (the old head). So tail stays. current = new. Now list: new <-> old_head. head = new. 

Wait, but I need to update head when inserting before the head. In insert_after, when current is head, the new node is inserted after head, so head doesn't change. But when current is None and list is non-empty... that can't happen because cursor_front/cursor_back on non-empty list gives a valid current. Actually cursor on empty list has current = None.

Hmm wait, when can current be None? Only when the list is empty (cursor_front/cursor_back on empty list). Because after take/next/prev, current could become None if we moved off the ends.

Let me reconsider insert_after when current is None but list is non-empty. Actually, can this happen? If the list is non-empty and we've moved the cursor... next() sets current to None only if we were at the tail. prev() sets current to None only if we were at the head. So current = None means we're "off the end". In that case, insert_after should insert at the back (after the tail).

Let me handle: if current is None, then for insert_after, we insert at the end (new tail). prev = tail, next = None.

Let me rewrite insert_after:

```rust
pub fn insert_after(&mut self, element: T) {
    let new_ptr = new_node(element).expect("allocation");
    let prev = self.current;
    let next = match prev {
        Some(ptr) => unsafe { (*ptr.as_ptr()).next },
        None => self.list.tail,
    };
    self.link_nodes(new_ptr, prev, next);
    self.list.len += 1;
    if self.list.head.is_none() {
        self.list.head = Some(new_ptr);
    }
    if self.list.tail.is_none() {
        self.list.tail = Some(new_ptr);
    } else if next.is_none() {
        // inserted at the end
        self.list.tail = Some(new_ptr);
    }
    self.current = new_ptr;
}
```

Hmm, this is getting complicated. Let me simplify the head/tail update logic.

Cases for insert_after(new, prev, next):
- If prev is None and next is None: list was empty. head = new, tail = new.
- If next is None (inserting at end): tail = new.
- If prev is None (inserting at front, only when list non-empty and current None): head = new.

```rust
if self.list.head.is_none() {
    self.list.head = Some(new_ptr);
}
if self.list.tail.is_none() {
    self.list.tail = Some(new_ptr);
} else if next.is_none() {
    self.list.tail = Some(new_ptr);
}
```

Wait, if list was empty, head and tail are None, so first two ifs set both to new. The third else-if isn't reached (because tail was None). Good.

If list non-empty and inserting at end (next None): head is Some, first if skipped. tail is Some, second if skipped. next.is_none() true, so tail = new. Good.

If list non-empty and inserting at front (prev None, next Some): head is Some, skipped. tail is Some, skipped. next.is_none() false. head unchanged (correct, new node is new head because prev was None meaning we're before the head). tail unchanged. Good.

If inserting in the middle: head/tail unchanged. Good.

Now insert_before:

```rust
pub fn insert_before(&mut self, element: T) {
    let new_ptr = new_node(element).expect("allocation");
    let next = self.current;
    let prev = match next {
        Some(ptr) => unsafe { (*ptr.as_ptr()).prev },
        None => self.list.head,
    };
    self.link_nodes(new_ptr, prev, next);
    self.list.len += 1;
    if self.list.head.is_none() {
        self.list.head = Some(new_ptr);
    } else if prev.is_none() {
        self.list.head = Some(new_ptr);
    }
    if self.list.tail.is_none() {
        self.list.tail = Some(new_ptr);
    }
    self.current = new_ptr;
}
```

Cases for insert_before(new, prev, next):
- prev None, next None: empty list. head = tail = new.
- prev None (insert at front): head = new.
- next None (insert at end): tail = new.

First if: head.is_none() → empty case, sets head = new. But wait, if prev is None but list is non-empty (inserting at front), head is Some, first if skipped, second if prev.is_none() true → head = new. Good.

Second part: tail.is_none() → if empty, sets tail = new. If inserting at front in non-empty list, tail is Some, skipped. Good. If inserting in middle, tail Some, skipped. Good.

Wait, but there's an issue. When prev is None and next is None (empty list), first if sets head = new, then second if sets tail = new. Good.

When inserting at front (prev None, next Some): first if skipped (head Some), second if sets head = new. Second part: tail Some, skipped. Good.

When inserting at end (prev Some, next None): first if skipped, second if skipped (prev Some). Second part: tail None → sets tail = new. Good.

When inserting in middle: head/tail unchanged. Good.

Now take:

```rust
pub fn take(&mut self) -> Option<T> {
    let ptr = self.current?;
    unsafe {
        let node = ptr.as_ptr();
        let prev = (*node).prev;
        let next = (*node).next;
        // Unlink
        if let Some(p) = prev {
            (*p.as_ptr()).next = next;
        } else {
            self.list.head = next;
        }
        if let Some(n) = next {
            (*n.as_ptr()).prev = prev;
        } else {
            self.list.tail = prev;
        }
        self.list.len -= 1;
        // Set current to next (or prev if next is None)
        self.current = next.or(prev);
        // Extract data
        // We need to get the data out. Use ptr::read or ManuallyDrop.
        let data = ptr::read(&(*node).data);
        // Free the node
        drop(NonNull::from(node));  // This frees via Box
        Some(data)
    }
}
```

Wait, `drop(NonNull::from(node))` — NonNull implements Drop which calls Box::drop. Actually, `NonNull<T>` implements `Drop` and calls `Box::from_raw`. Let me verify: yes, `impl<T> Drop for NonNull<T>` calls `Box::from_raw(self.as_ptr())`. Good.

But I need to be careful: after `ptr::read(&(*node).data)`, the data is moved out. Then I drop the node (which frees the memory including the uninitialized data slot). But `data` (a copy of the read) is returned. Since T might not be Copy, I need to make sure I don't double-drop. `ptr::read` copies the bits without dropping the original. Then `Box::drop` frees the memory, but doesn't drop T (Box<T> drop drops T... wait).

Hmm, actually `Box<Node<T>>`'s Drop will drop the `Node<T>`, which drops `data`, `prev`, `next`. But I've already read `data` out via ptr::read, so the original data slot still contains a valid T that will be dropped by Box. That's a double-drop!

I need to prevent the original data from being dropped. Options:
1. Use `ManuallyDrop<Node<T>>` and only drop the prev/next pointers.
2. Use `ptr::read` for data, then manually drop the prev/next pointers, then free the memory without dropping T.

Let me use approach with ManuallyDrop:

```rust
pub fn take(&mut self) -> Option<T> {
    let ptr = self.current?;
    unsafe {
        let node = ptr.as_ptr();
        let prev = (*node).prev;
        let next = (*node).next;
        // Unlink
        if let Some(p) = prev {
            (*p.as_ptr()).next = next;
        } else {
            self.list.head = next;
        }
        if let Some(n) = next {
            (*n.as_ptr()).prev = prev;
        } else {
            self.list.tail = prev;
        }
        self.list.len -= 1;
        self.current = next.or(prev);
        // Extract data without dropping, and drop remaining fields.
        let node = std::ptr::ManuallyDrop::new(node);
        let data = std::ptr::read(&(*node).data);
        // prev and next will be dropped when `node` goes out of scope
        // (ManuallyDrop prevents dropping data, but the struct fields prev/next are dropped).
        // Actually, ManuallyDrop doesn't drop anything. I need to manually drop prev/next.
        drop(prev);
        drop(next);
        Some(data)
    }
}
```

Wait, `ManuallyDrop<Node<T>>` — when it goes out of scope, it does NOT drop the Node. So prev/next pointers won't be dropped automatically. I need to manually drop them. But `prev` and `next` are `Option<NonNull<Node<T>>>`. Dropping an Option<NonNull> does nothing (NonNull has no Drop). So `drop(prev)` and `drop(next)` are effectively no-ops but correct.

Actually, `Option<NonNull<Node<T>>>` — NonNull is not Drop, Option is not Drop (for non-Drop inner). So drop is a no-op. Fine.

But wait, there's a subtlety with `std::ptr::ManuallyDrop::new(node)`. `node` is `*mut Node<T>`. `ManuallyDrop::new(node)` wraps it. Then `&(*node).data` — dereferencing ManuallyDrop gives &Node<T>, then .data. `ptr::read` reads it out. Then ManuallyDrop drops (no-op). Good.

Actually, `(*node).data` where node is `&mut ManuallyDrop<Node<T>>`... ManuallyDrop implements Deref and DerefMut. So `(*node).data` works. And `ptr::read(&(*node).data)` reads.

Let me double check the type flow. `ptr` is `NonNull<Node<T>>`. `let node = ptr.as_ptr();` gives `*mut Node<T>`. Then `let node = std::ptr::ManuallyDrop::new(node);` gives `&mut ManuallyDrop<Node<T>>`. Good.

Now the Drop impl for LinkedList:

```rust
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        let mut cur = self.head;
        while let Some(ptr) = cur {
            unsafe {
                let next = (*ptr.as_ptr()).next;
                cur = next;
                drop(NonNull::from(ptr));
            }
        }
    }
}
```

This walks the list freeing each node.

Now the Iter:

```rust
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a T>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.next.map(|ptr| unsafe {
            let data = &(*ptr.as_ptr()).data;
            self.next = (*ptr.as_ptr()).next;
            data
        })
    }
}
```

Wait, I need to return a reference with lifetime 'a. `&(*ptr.as_ptr()).data` gives `&T` with lifetime tied to the borrow. Since the reference lives as long as 'a (the list reference), this works. But I need to set self.next before returning. Let me restructure:

```rust
fn next(&mut self) -> Option<&'a T> {
    match self.next {
        None => None,
        Some(ptr) => unsafe {
            let next = (*ptr.as_ptr()).next;
            self.next = next;
            Some(&(*ptr.as_ptr()).data)
        },
    }
}
```

Hmm, but the returned reference `&(*ptr.as_ptr()).data` — its lifetime. `ptr.as_ptr()` creates a `*mut Node<T>` on the stack. `&(*ptr.as_ptr()).data` borrows from that temporary, which is extended to 'a via the return. This should work because the data is valid for 'a.

Actually, there might be a subtle issue with the temporary lifetime. Let me use a cleaner form:

```rust
fn next(&mut self) -> Option<&'a T> {
    self.next.map(|ptr| unsafe {
        let node = ptr.as_ptr();
        self.next = (*node).next;
        &(*node).data
    })
}
```

This should be fine.

Now let me also think about the PhantomData usage. The original signature uses `std::marker::PhantomData<T>`. I'll include it.

Let me also double-check variance. `LinkedList<T>` has:
- `head: Option<NonNull<Node<T>>>` — NonNull is covariant, Option is covariant, Node<T> covariant in T. ✓
- `tail: Option<NonNull<Node<T>>>` — same ✓
- `len: usize` — covariant (invariant but trivial, no T) ✓
- `_marker: PhantomData<T>` — covariant ✓

So `LinkedList<T>` is covariant in T. ✓

`Cursor<'a, T>`:
- `list: &'a mut LinkedList<T>` — mutable reference. `&mut T` is invariant in T. Hmm, but Cursor is a temporary structure, covariance doesn't matter much. Actually the signature is `Cursor<'a, T>` with PhantomData. Since Cursor is used transiently, invariance is fine.
- `current: Option<NonNull<Node<T>>>` — covariant.

`Iter<'a, T>`:
- `next: Option<NonNull<Node<T>>>` — covariant ✓
- `_marker: PhantomData<&'a T>` — covariant ✓

So Iter is covariant. Good.

Now, Send/Sync. Let me implement:

```rust
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Wait, I need to verify these are sound. 

For Send: LinkedList<T> can be sent to another thread if T can. The raw pointers `NonNull<Node<T>>` — NonNull<T> is Send iff T: Send. So if T: Send, all fields are Send. ✓

For Sync: LinkedList<T> can be shared across threads if T: Sync. We need &LinkedList<T> to be safe to share. The concern: multiple threads holding &LinkedList<T> could mutate via the cursor. But cursors require &mut LinkedList, so you can't have a cursor and a shared ref simultaneously. Multiple shared refs can only read (iter) or create cursors (which need &mut). Wait, but cursor takes &mut self. So if you have &LinkedList<T>, you can't get a cursor (needs &mut). So concurrent &LinkedList<T> access is safe as long as reads are safe. Reading T (via iter peek) is safe if T: Sync (well, actually just needs T to be readable, which is always safe for shared refs as long as no concurrent mutation). Actually for Sync, we need &T: Send essentially. T: Sync means &T is Send. Reading is safe. ✓

Actually, let me reconsider Sync more carefully. The main risk is data races. With `&LinkedList<T>`, the only operations are: iter (read-only), len, is_empty (read-only), front, back (read-only). None of these mutate. So concurrent reads are safe. To mutate, you need &mut self (cursor_front etc.), which is exclusive. So no data races. T: Sync ensures the data itself can be shared. ✓

Now, I realize I should double-check: does the test file reference `LinkedList::new` returning something? Let me make sure `new()` works.

Let me also reconsider the `new_node` helper. I'll make it a free function or associated function.

Let me also think about whether I need `#[derive]` for anything. No.

Let me also reconsider: the pre_implemented uses `self.cursor_back().insert_after(element)`. cursor_back returns Cursor with current = tail. insert_after inserts after tail → at the end. Good.

`push_front`: `self.cursor_front().insert_before(element)`. cursor_front → current = head. insert_before head → at the front. Good.

`pop_back`: `self.cursor_back().take()`. current = tail. take removes tail. Good.

`pop_front`: `self.cursor_front().take()`. current = head. take removes head. Good.

Now let me also handle the edge case in take where current is None. `self.current?` returns None. Good, but pop on empty returns None. Good.

Wait, but there's an issue with take when the list has one element. current = head = tail. prev = None, next = None. 
- prev is None → head = next = None.
- next is None → tail = prev = None.
- len -= 1 → 0.
- current = next.or(prev) = None.
- Read data, free node.
Good.

Now let me also verify insert_after then insert_before for double-ended queue correctness.

Actually, let me trace a full example mentally.

push_back(1): cursor_back on empty → current None. insert_after(1). prev=None, next=tail=None. link_nodes(new1, None, None). head=tail=new1. len=1. current=new1.
List: 1.

push_back(2): cursor_back → current = tail = new1. insert_after(2). prev=new1, next=(*new1).next=None. link_nodes(new2, new1, None): new2.prev=new1, new2.next=None, new1.next=new2. head=new1 (Some, unchanged). tail: was new1 (Some), next None → tail=new2. len=2. current=new2.
List: 1 <-> 2. head=1, tail=2.

push_front(0): cursor_front → current = head = new1. insert_before(0). next=new1, prev=(*new1).prev=None. link_nodes(new0, None, new1): new0.prev=None, new0.next=new1, new1.prev=new0. head: was new1 (Some), prev None → head=new0. tail=new2 (unchanged). len=3. current=new0.
List: 0 <-> 1 <-> 2. head=0, tail=2.

pop_front: cursor_front → current=new0. take. prev=None, next=new1. prev None → head=new1. next Some → new1.prev=None. len=2. current=new1. data=0.
List: 1 <-> 2. head=1, tail=2.

pop_back: cursor_back → current=new2. take. prev=new1, next=None. prev Some → new1.next=None. next None → tail=new1. len=1. current=new1. data=2.
List: 1. head=1, tail=1.

Great, works.

Now let me also make sure the iterator works.

iter() on list 0<->1<->2: next=new0.
next(): ptr=new0. next_node=(*new0).next=new1. self.next=new1. return &data=0.
next(): ptr=new1. next_node=new2. self.next=new2. return 1.
next(): ptr=new2. next_node=None. self.next=None. return 2.
next(): None.



Now let me also double check the `peek_mut` returns correct lifetime. It returns `Option<&mut T>`. The mutable reference is tied to `&mut self`. Good.

But wait, there's a borrow checker concern with `peek_mut` being called from `next`/`prev` after modifying self.current. Let me make sure the code compiles.

In `next`:
```rust
pub fn next(&mut self) -> Option<&mut T> {
    match self.current {
        None => None,
        Some(ptr) => unsafe {
            let node = ptr.as_ptr();
            let next = (*node).next;
            self.current = Some(next);
            self.peek_mut()
        },
    }
}
```

Here, `self.current` is moved out in the match (Option<NonNull> is Copy, so it's copied). Then I use `ptr`. Then set `self.current`. Then call `self.peek_mut()`. 

But there's a borrow issue: `self.peek_mut()` borrows `&mut self`. But I already did `self.current = ...` which is fine (immutable read done). The match on `self.current` — since Option<NonNull> is Copy, the match binds `ptr` by value, releasing the borrow. Then self.current = Some(next) is a write. Then peek_mut. Should be OK.

Actually wait, `match self.current` — `self.current` is `Option<NonNull<Node<T>>>`. Is NonNull Copy? Yes, NonNull<T> is Copy. So Option<NonNull> is Copy. The match copies it out, no borrow held. Good.

Let me also reconsider `peek_mut`:
```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.current.map(|ptr| unsafe {
        let node = ptr.as_ptr();
        &mut (*node).data
    })
}
```

`self.current.map(...)` — map takes FnOnce. Inside, `ptr` is NonNull (Copy). `ptr.as_ptr()` gives *mut. `&mut (*node).data` gives &mut T. The lifetime is tied to &mut self (through the deref). Should work.

Hmm, actually `&mut (*node).data` — the reference lifetime. Since we return `Option<&mut T>` and the signature is `fn peek_mut(&mut self) -> Option<&mut T>`, the returned ref has the lifetime of &mut self. `(*node).data` where node is a raw pointer gives a place, and &mut of it has arbitrary lifetime, coerced to the fn's output lifetime. Good.

Now let me reconsider the `link_nodes` helper. It's a private method. Should it be unsafe? The task says "Any function where the caller has to maintain safety-critical invariants should be marked unsafe." link_nodes assumes the pointers are valid and within the list. But since it's called only from our own safe methods with valid pointers, I could make it safe. However, to be safe and clear, let me make it safe but document the invariants. Actually, the task says private functions that require invariant maintenance should be unsafe. But link_nodes is an internal helper; making it unsafe adds noise. Let me think.

Actually, I'll make link_nodes a safe private method but document the invariants it requires (the new node is unowned, prev/next are existing nodes or None, and the new node will be inserted between them). Since it's only called internally with correct arguments, it's fine as safe. But the task emphasizes marking unsafe where invariants must be maintained. link_nodes maintains invariants itself (it sets all links correctly), so the caller doesn't need to maintain invariants — it just needs valid pointers. I'll keep it safe but document.

Hmm, but actually the in-memory consistency (prev/next of neighbors) is what makes it safe. The caller provides valid prev/next pointers. I think it's fine as safe.

Wait, but I should be careful. Let me reconsider whether to inline the unsafe blocks or use helpers. I'll use a helper `link_nodes` that's safe and documents invariants.

Let me also reconsider: in insert_after, I compute `next` from current's next, or tail if current is None. Then link. This is correct.

Let me now also think about potential issue: when current is Some but the node's next is None (at tail), insert_after inserts at end. next = None. Good.

Now, one more consideration: the `new_node` function returns Option<NonNull>. Box::new could fail? No, Box allocation panics on OOM, doesn't return Result. So I can unwrap or expect. Let me use `Box::new` and `NonNull::from`, returning NonNull directly (not Option). Actually let me return NonNull<Node<T>> directly since Box never fails.

```rust
fn new_node<T>(data: T) -> NonNull<Node<T>> {
    NonNull::from(Box::new(Node {
        data,
        prev: None,
        next: None,
    }))
}
```

`NonNull::from(&mut T)` — Box derefs to &mut T, and NonNull::from takes &mut T. Actually `NonNull::from` accepts `&mut T`. `Box::new(...)` returns `Box<Node<T>>`, and `NonNull::from(&mut *box)` or `NonNull::from(box.as_mut())`. Let me use `NonNull::from(Box::new(...))`. Does NonNull::from accept Box<Node<T>>? NonNull::from has an impl for `&mut T` and for `Box<T>`. Yes! `impl<T: ?Sized> From<Box<T>> for NonNull<T>`. So `NonNull::from(Box::new(...))` works.

Let me finalize.

Actually, let me reconsider the Drop for LinkedList and make sure no double-free. The Drop walks head, freeing each node. Since take() unlinks nodes before freeing, and Drop frees remaining, no double free. Good.

Let me also add `#![deny(unsafe_op_in_unsafe_fn)]`? Not necessary. But I should add safety comments to each unsafe block.

Let me write the final lib.rs.

Actually, let me reconsider the structure of the file. I need to replace the given skeleton.

Let me write it out:

```rust
//! A doubly linked list implemented with raw pointers in unsafe Rust.
//!
//! # Safety invariants
//!
//! The [`LinkedList`] maintains a doubly linked list of [`Node`]s. The following
//! invariants must hold whenever the safe API is used:
//!
//! * `head` and `tail` point to the first and last nodes, or `None` if the list is empty.
//! * For every node, `next.prev == self` and `prev.next == self` (when the pointers exist).
//! * Following `next` from `head` reaches `tail`, and vice versa.
//! * `len` equals the number of nodes reachable from `head`.
//! * Every node is owned by exactly one `Box` (either still in the list or freed).
//!
//! All the unsafe blocks below uphold these invariants. In particular, no two
//! `LinkedList`s may share or alias nodes: each node belongs to a single list,
//! which is what makes raw-pointer access sound.

use std::marker::PhantomData;
use std::ptr::{self, NonNull};

struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

/// A doubly linked list.
///
/// Covariant in `T`.
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<T>,
}

impl<T> LinkedList<T> {
    /// Create an empty list.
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

    /// Return a cursor positioned on the front element.
    ///
    /// If the list is empty the cursor's `current` is `None`.
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            current: self.head,
        }
    }

    /// Return a cursor positioned on the back element.
    ///
    /// If the list is empty the cursor's `current` is `None`.
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            current: self.tail,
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

/// A cursor that can move through the list and mutate it in place.
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}

impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element.
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.current.map(|ptr| unsafe {
            // Safety: `ptr` is a live node owned by `self.list`; the list
            // guarantees the node is fully initialized.
            &mut (*ptr.as_ptr()).data
        })
    }

    /// Move one position forward (towards the back) and return a reference to it.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        match self.current {
            None => None,
            Some(ptr) => unsafe {
                // Safety: `ptr` is a live node owned by `self.list`.
                let node = ptr.as_ptr();
                let next = (*node).next;
                // Move the cursor to the next node (or off the end).
                self.current = Some(next);
                self.peek_mut()
            },
        }
    }

    /// Move one position backward (towards the front) and return a reference to it.
    pub fn prev(&mut self) -> Option<&mut T> {
        match self.current {
            None => None,
            Some(ptr) => unsafe {
                // Safety: `ptr` is a live node owned by `self.list`.
                let node = ptr.as_ptr();
                let prev = (*node).prev;
                self.current = Some(prev);
                self.peek_mut()
            },
        }
    }

    /// Remove and return the element at the current position, moving the cursor
    /// to the neighboring element closest to the back (the old `next`, or the
    /// old `prev` if there is no `next`).
    pub fn take(&mut self) -> Option<T> {
        let ptr = self.current?;
        unsafe {
            // Safety: `ptr` is a live node owned by `self.list`.
            let node = ptr.as_ptr();
            let prev = (*node).prev;
            let next = (*node).next;

            // Unlink the node from the list.
            if let Some(prev_ptr) = prev {
                (*prev_ptr.as_ptr()).next = next;
            } else {
                // Removing the head.
                self.list.head = next;
            }
            if let Some(next_ptr) = next {
                (*next_ptr.as_ptr()).prev = prev;
            } else {
                // Removing the tail.
                self.list.tail = prev;
            }
            self.list.len -= 1;

            // Move the cursor to the neighbor closest to the back.
            self.current = next.or(prev);

            // Move the data out of the node without dropping the original, then
            // free the node. `ManuallyDrop` prevents `Box` from dropping `data`
            // (which we have already moved out); we manually drop the remaining
            // `prev`/`next` pointers.
            let node = ptr::ManuallyDrop::new(node);
            let data = ptr::read(&(*node).data);
            drop(prev);
            drop(next);
            Some(data)
        }
    }

    /// Insert a new element after the current position and move the cursor onto it.
    pub fn insert_after(&mut self, element: T) {
        let new_ptr = new_node(element);
        let prev = self.current;
        // The node to insert after is `prev`; the node after that is `next`.
        let next = match prev {
            Some(ptr) => unsafe { (*ptr.as_ptr()).next },
            None => self.list.tail,
        };

        self.link_nodes(new_ptr, prev, next);
        self.list.len += 1;

        // Update the head/tail sentinels.
        if self.list.head.is_none() {
            self.list.head = Some(new_ptr);
        } else if next.is_none() {
            // Inserted at the end.
            self.list.tail = Some(new_ptr);
        }
        if self.list.tail.is_none() {
            self.list.tail = Some(new_ptr);
        }

        self.current = Some(new_ptr);
    }

    /// Insert a new element before the current position and move the cursor onto it.
    pub fn insert_before(&mut self, element: T) {
        let new_ptr = new_node(element);
        let next = self.current;
        // The node to insert before is `next`; the node before that is `prev`.
        let prev = match next {
            Some(ptr) => unsafe { (*ptr.as_ptr()).prev },
            None => self.list.head,
        };

        self.link_nodes(new_ptr, prev, next);
        self.list.len += 1;

        // Update the head/tail sentinels.
        if self.list.head.is_none() {
            self.list.head = Some(new_ptr);
        } else if prev.is_none() {
            // Inserted at the front.
            self.list.head = Some(new_ptr);
        }
        if self.list.tail.is_none() {
            self.list.tail = Some(new_ptr);
        }

        self.current = Some(new_ptr);
    }

    /// Insert `new` between `prev` and `next`, wiring up all four links.
    ///
    /// # Invariants required of the caller
    ///
    /// * `new` is a freshly allocated, unowned node.
    /// * `prev` and `next` are existing nodes of this list (or `None`).
    /// * `new` will sit between them: `prev.next = new`, `next.prev = new`.
    fn link_nodes(
        &mut self,
        new: NonNull<Node<T>>,
        prev: Option<NonNull<Node<T>>>,
        next: Option<NonNull<Node<T>>>,
    ) {
        unsafe {
            // Safety: `new` is a freshly allocated, unowned node.
            let new_node = new.as_ptr();
            (*new_node).prev = prev;
            (*new_node).next = next;

            // Safety: `

Time is up. Stop thinking and write the final answer now.