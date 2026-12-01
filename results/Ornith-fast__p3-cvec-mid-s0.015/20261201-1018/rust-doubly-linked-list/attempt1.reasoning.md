Let me analyze this task. I need to implement a doubly linked list in unsafe Rust with:
1. A `LinkedList<T>` struct
2. A `Cursor` for efficient mutation
3. An `Iter` for iteration from front to back
4. `Drop` implementation
5. Covariance and Send/Sync (advanced)

Let me think about the design.

The key challenge with a doubly linked list in Rust is that we need raw pointers to nodes, since we can't have references that borrow from the list itself (that would create circular borrows).

Let me design the node structure:

```rust
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}
```

And the LinkedList:

```rust
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    phantom: PhantomData<T>,
}
```

Wait, the given signature is:
```rust
pub struct LinkedList<T>(std::marker::PhantomData<T>);
```

Hmm, but this is a tuple struct with a single PhantomData field. I think I'm allowed to change this since it's an editable file. Actually, let me re-read.

The task says "Editable files: src/lib.rs". So I can modify the struct definitions. Let me redefine them properly.

Actually, let me keep the PhantomData for variance control, but add the actual fields.

Let me think about variance. The `LinkedList<T>` should be covariant over `T`. Since we use `NonNull<Node<T>>`, and `NonNull<T>` is covariant over `T`, this should work out naturally. But we also need to make sure we don't accidentally make it invariant.

Actually, the issue with variance: if we store `PhantomData<T>` it's covariant. If we store raw pointers `NonNull<Node<T>>`, these are covariant over `T` (since `NonNull` is covariant). So `LinkedList<T>` would be covariant.

Wait, but there's a subtlety. The `Cursor<'a, T>` has `PhantomData<&'a mut T>` which makes it *invariant* over both `'a` and `T`. That's fine for the cursor since it's temporary.

Let me think about the Drop implementation. We need to drop all nodes. We can pop from the front repeatedly, or walk the list and drop each node.

For Send and Sync: We need to manually implement them. The concern is that `NonNull<Node<T>>` is not `Send`/`Sync` automatically. We implement `Send` and `Sync` manually, but we need `T: Send`/`Sync` for the list to be safe to send/share.

Actually, let me think carefully. For `Send`: A `LinkedList<T>` can be sent to another thread if all its contents can be. The contents are `T` values stored in nodes. So `LinkedList<T>: Send` requires `T: Send`. Similarly for `Sync`, we need `T: Sync` (and the ability to share references to nodes, which requires `T: Sync`).

Let me write:

```rust
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Now let me write the actual implementation.

### Node structure

```rust
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}
```

### LinkedList

```rust
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _phantom: PhantomData<T>,
}
```

Wait, but the cursor needs to hold a reference to the list and a pointer to the current node. Let me think about the cursor design.

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
    _phantom: PhantomData<T>,
}
```

The cursor holds a mutable reference to the list and a pointer to the current node. This is a common pattern.

Now let me implement the methods.

#### LinkedList::new

```rust
pub fn new() -> Self {
    LinkedList {
        head: None,
        tail: None,
        len: 0,
        _phantom: PhantomData,
    }
}
```

#### is_empty, len

```rust
pub fn is_empty(&self) -> bool {
    self.len == 0
}

pub fn len(&self) -> usize {
    self.len
}
```

#### cursor_front, cursor_back

```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    Cursor {
        list: self,
        curr: self.head,
        _phantom: PhantomData,
    }
}

pub fn cursor_back(&mut self) -> Cursor<'_, T> {
    Cursor {
        list: self,
        curr: self.tail,
        _phantom: PhantomData,
    }
}
```

#### iter

```rust
pub fn iter(&self) -> Iter<'_, T> {
    Iter {
        next: self.head,
        _phantom: PhantomData,
    }
}
```

Wait, `Iter` needs a `next` pointer. Let me define it.

```rust
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _phantom: PhantomData<T>,
}
```

Hmm, but the given signature is `pub struct Iter<'a, T>(std::marker::PhantomData<&'a T>);`. I'll redefine it.

Actually, for the iterator, I need to be careful about variance. `Iter<'a, T>` should be covariant over `'a` and `T`. `NonNull<Node<T>>` is covariant over `T`. But wait, `NonNull` is covariant, so that's fine.

Actually wait, there's a subtlety. If I use `NonNull<Node<T>>` directly, it's covariant. Good.

Now the tricky part: the cursor methods.

### Cursor methods

Let me think about how to manipulate the nodes.

#### peek_mut

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.curr.as_mut().map(|ptr| unsafe {
        // SAFETY: ptr points to a valid node in the list, and we have exclusive
        // access to the whole list through self.list.
        &mut (*ptr.as_ptr()).data
    })
}
```

Wait, but `NonNull::as_mut` returns `Option<&mut T>`. Let me use that.

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.curr.as_mut().map(|ptr| {
        // SAFETY: ptr is a valid pointer to a node in our list. We hold a
        // &mut LinkedList<T>, so we have unique access to all nodes.
        unsafe { ptr.as_mut() }
    })
}
```

Hmm, but `NonNull::as_mut` requires the caller to ensure the reference doesn't outlive the borrow and there are no other mutable references. Since we have `&mut self` and the list, this is fine.

#### next

```rust
pub fn next(&mut self) -> Option<&mut T> {
    let curr = self.curr?;
    // SAFETY: curr is a valid node in the list.
    let next_ptr = unsafe { (*curr.as_ptr()).next };
    self.curr = next_ptr;
    self.curr.as_mut().map(|ptr| unsafe { ptr.as_mut() })
}
```

Wait, but if `self.curr` is `None`, we return `None`. Let me handle that.

Actually, let me be careful. `next` moves to the next node and returns a reference to it. If the current node is `None` (empty list or past the end), we should... hmm. Let me think.

Actually, the semantics: "Move one position forward (towards the back) and return a reference to the new position." If the current position is None, what happens? Let me consider it returns None.

Let me write it:

```rust
pub fn next(&mut self) -> Option<&mut T> {
    let curr = self.curr?;
    // SAFETY: curr points to a node in our list.
    let next = unsafe { (*curr.as_ptr()).next };
    self.curr = next;
    self.curr.as_deref().map(|node| unsafe { &mut node.data })
}
```

Hmm, `as_deref` gives `Option<&Node<T>>`. Then I map to get `&mut node.data`. But I need to be careful with the borrow.

Actually, let me restructure:

```rust
pub fn next(&mut self) -> Option<&mut T> {
    if let Some(curr) = self.curr {
        // SAFETY: curr is a valid node within the list we own.
        let next = unsafe { (*curr.as_ptr()).next };
        self.curr = next;
    }
    self.curr.as_mut().map(|ptr| unsafe { ptr.as_mut() })
}
```

Wait, `NonNull::as_mut` returns `Option<&mut Node<T>>`. Then `.map(|ptr| unsafe { ptr.as_mut() })` gives `Option<&mut T>`.

Actually `NonNull::as_mut(&mut self) -> Option<&mut T>` where T is `Node<T>`. So `ptr.as_mut()` gives `&mut Node<T>`, and then `ptr.as_mut().data`... hmm, let me just do:

```rust
self.curr.as_mut().map(|node_ptr| {
    // SAFETY: node_ptr points to a valid node in our list.
    unsafe { &mut node_ptr.data }
})
```

where `node_ptr: &mut NonNull<Node<T>>`.

Let me be consistent. `self.curr: Option<NonNull<Node<T>>>`. 

`self.curr.as_mut()` gives `Option<&mut NonNull<Node<T>>>`.

`.map(|node_ptr| unsafe { &mut node_ptr.data })` — here `node_ptr: &mut NonNode<Node<T>>`, `node_ptr.data` is the data field. Wait, `NonNull` doesn't have a public `data` field access. `NonNull<Node<T>>` — I need to dereference it. `(*node_ptr).data` gives `T`, and `&mut (*node_ptr).data` gives `&mut T`.

So:

```rust
self.curr.as_mut().map(|node_ptr| {
    // SAFETY: node_ptr points to a valid node in our list, and we have
    // exclusive access via &mut self.list.
    unsafe { &mut (*node_ptr).data }
})
```

OK that works.

Let me reconsider. Actually `NonNull::as_mut` is cleaner:

```rust
self.curr.as_mut().map(|node_ptr| {
    // SAFETY: node_ptr points to a valid node in our list, and we have
    // exclusive access via &mut self.list.
    unsafe { node_ptr.as_mut() }
})
```

Here `node_ptr: &mut NonNull<Node<T>>`, `node_ptr.as_mut()` returns `Option<&mut Node<T>>`. Hmm, `NonNull::as_mut` takes `&mut self` and returns `Option<&mut T>`. So for `&mut NonNode<Node<T>>`, it returns `Option<&mut Node<T>>`. Then I need `.data`.

Let me do:
```rust
self.curr.as_mut().and_then(|node_ptr| {
    // SAFETY: ...
    Some(unsafe { node_ptr.as_mut()? }.data)
})
```

Hmm, `node_ptr.as_mut()?` gives `&mut Node<T>`, then `.data` gives `&mut T`. But wait, `&mut Node<T>` deref... `(&mut node).data` — actually `node.data` where `node: &mut Node<T>` gives `&mut T` due to auto-deref. Good.

Actually, let me simplify by just using raw pointer deref:

```rust
fn curr_mut(&mut self) -> Option<&mut T> {
    self.curr.as_mut().map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
}
```

`ptr: &mut NonNull<Node<T>>`, `ptr.as_ptr()` gives `NonNull<Node<T>>`, `(*ptr.as_ptr())` gives `Node<T>`, `&mut ...data` gives `&mut T`. 

Let me define a helper.

#### prev

Similar to next but uses `prev`.

```rust
pub fn prev(&mut self) -> Option<&mut T> {
    if let Some(curr) = self.curr {
        // SAFETY: curr is a valid node within the list we own.
        let prev = unsafe { (*curr.as_ptr()).prev };
        self.curr = prev;
    }
    self.curr.as_mut().map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
}
```

#### take

"Remove and return the element at the current position and move the cursor to the neighboring element that's closest to the back."

So we remove the current node. Then set `self.curr` to the next node (if exists), else the previous node.

Let me think about the removal logic. This is the core.

To remove a node `curr`:
- Let `prev = curr.prev`, `next = curr.next`.
- Update `prev.next = next` (if prev exists).
- Update `next.prev = prev` (if next exists).
- If curr was head, update head = next.
- If curr was tail, update tail = prev.
- Decrement len.
- Box::from_raw and drop the node.

But we need to be careful about the order of operations to avoid dangling pointers.

Let me write a helper method on the list that removes a node given its pointer, and returns the pointer (so the cursor can continue).

Actually, let me write it inline in `take`.

```rust
pub fn take(&mut self) -> Option<T> {
    let curr = self.curr?;
    // SAFETY: curr is a valid node in our list.
    let (prev, next) = unsafe {
        let node = &mut *curr.as_ptr();
        (node.prev, node.next)
    };

    // Link the neighbors.
    if let Some(prev) = prev {
        // SAFETY: prev is a valid node in our list.
        unsafe { (*prev.as_ptr()).next = next };
    }
    if let Some(next) = next {
        // SAFETY: next is a valid node in our list.
        unsafe { (*next.as_ptr()).prev = prev };
    }

    // Update head/tail.
    if Some(curr) == self.list.head {
        self.list.head = next;
    }
    if Some(curr) == self.list.tail {
        self.list.tail = prev;
    }

    self.list.len -= 1;

    // Move the cursor to the next node (closest to back), or prev if none.
    self.curr = next.or(prev);

    // Extract and drop the data.
    // SAFETY: curr is now unlinked from the list, so we can take ownership of its data.
    let data = unsafe {
        let node = Box::from_raw(curr.as_ptr());
        node.data
    };
    Some(data)
}
```

Wait, there's a borrow issue. Let me reconsider. `self.curr` is `Option<NonNull<Node<T>>>`. I take `curr = self.curr?`. Then I compute `prev` and `next` by reading the node's fields.

But I read `node.prev` and `node.next` where `node = &mut *curr.as_ptr()`. This borrow ends after I extract prev and next (they're `Copy` since they're `Option<NonNull<...>>`).

Then I update neighbors. Then head/tail. Then set `self.curr`. Then drop the node.

Actually, there's a subtle issue: after I unlink curr, I compute `self.curr = next.or(prev)`. Then I drop curr. That's fine.

But wait, when I do `Box::from_raw`, I'm taking ownership of the node and dropping it. The data is extracted. Good.

Let me double check the borrow of `self.list`. `self.list: &'a mut LinkedList<T>`. When I access `self.list.head`, `self.list.len`, etc., that's fine since I have `&mut`.

Actually, I realize I can just use `self.list` directly instead of `self`. Let me use `self.list` for clarity, or just `self` since `Cursor` derefs... no it doesn't. Let me use `self.list`.

Hmm, actually the cursor holds `list: &'a mut LinkedList<T>`. Let me refer to `self.list`.

Let me reconsider `take`. After unlinking, I want `self.curr` to point to the node closest to the back, which is `next` if it exists, else `prev`.

```rust
self.curr = next.or(prev);
```

Then drop.

Actually, I realize there might be an issue with computing prev/next then modifying. Let me re-examine. When I read `node.prev` and `node.next`, I get the pointers. Then I set `(*prev).next = next` and `(*next).prev = prev`. These modify the *other* nodes, not curr. So curr's fields are now stale but we don't care since we drop it. Good.

Wait, but there's a potential aliasing issue. If `curr` has both prev and next being the same? No, in a proper doubly linked list, prev and next are distinct (unless it's a single node where prev=next=None). Actually prev and next can never be the same node in a valid list. So no aliasing issue.

But actually, could `prev` and `next` alias `curr`? No.

Let me also handle the single-element list case: head == tail == curr. prev = next = None. After unlinking, head = None, tail = None. Good.

#### insert_after

Insert a new node after the current position.

```rust
pub fn insert_after(&mut self, element: T) {
    let new_node = Box::new(Node {
        data: element,
        prev: self.curr,
        next: None,
    });
    let new_ptr = Box::into_raw(new_node);

    match self.curr {
        Some(curr) => {
            // SAFETY: curr is a valid node in our list.
            unsafe {
                let curr_node = &mut *curr.as_ptr();
                let old_next = curr_node.next;
                curr_node.next = Some(new_ptr);
                if let Some(old_next) = old_next {
                    // SAFETY: old_next is a valid node in our list.
                    (*old_next.as_ptr()).prev = Some(new_ptr);
                }
            }
        }
        None => {
            // Empty list or at the end.
            self.list.head = Some(new_ptr);
            if self.list.tail.is_none() {
                self.list.tail = Some(new_ptr);
            }
        }
    }
    self.list.len += 1;
    self.curr = Some(new_ptr);
}
```

Hmm wait, let me reconsider. When inserting after the current position:
- If curr is Some: new node goes between curr and curr.next.
  - new.prev = curr
  - new.next = curr.next
  - curr.next = new
  - (if curr.next was Some, its prev = new)
- If curr is None:
  - This means we're at the "end" (or empty list). Inserting after means appending to the back.
  - new.prev = None (since curr is None)... 

Wait, but what if the list is non-empty but curr is None? That happens when the cursor has moved past the end. In that case, inserting after should append to the back.

Hmm, let me think. Actually, when would `self.curr` be None?
- Initially on an empty list.
- After `next()` moves past the end.
- After `take()` removed the last node.

In all these cases, inserting "after" means appending to the back of the list.

So for the None case:
- If list is empty (head is None): new becomes head and tail.
- If list is non-empty (head is Some, tail is Some): new goes after tail.
  - new.prev = tail
  - tail.next = new

Let me combine:

```rust
None => {
    // We're at the end of the list (or the list is empty).
    // Append to the back.
    if let Some(tail) = self.list.tail {
        // SAFETY: tail is a valid node in our list.
        unsafe { (*tail.as_ptr()).next = Some(new_ptr) };
    } else {
        self.list.head = Some(new_ptr);
    }
    self.list.tail = Some(new_ptr);
}
```

Wait, but if curr is None and list is empty, tail is None, so we set head = new, then tail = new. Good.

If curr is None and list is non-empty, tail is Some, we set tail.next = new, then tail = new. Good.

But wait, there's a subtlety. When curr is None but we've moved forward past the end, the tail is still the last element. Appending after it is correct. Good.

Hmm, but actually, let me reconsider. What if curr is None because we're at the front of an empty list? Then head = None, tail = None. We set head = new, tail = new. Good.

Let me rewrite insert_after more carefully:

```rust
pub fn insert_after(&mut self, element: T) {
    let new_ptr = Box::into_raw(Box::new(Node {
        data: element,
        prev: self.curr,
        next: None,
    }));

    match self.curr {
        Some(curr) => {
            // SAFETY: curr points to a valid node in our list.
            unsafe {
                let curr_node = &mut *curr.as_ptr();
                let old_next = curr_node.next;
                curr_node.next = Some(new_ptr);
                if let Some(old_next) = old_next {
                    // SAFETY: old_next points to a valid node in our list.
                    unsafe { (*old_next.as_ptr()).prev = Some(new_ptr) };
                }
            }
        }
        None => {
            // curr is None: append to the back of the list.
            if let Some(tail) = self.list.tail {
                // SAFETY: tail points to a valid node in our list.
                unsafe { (*tail.as_ptr()).next = Some(new_ptr) };
            } else {
                self.list.head = Some(new_ptr);
            }
            self.list.tail = Some(new_ptr);
        }
    }

    self.list.len += 1;
    self.curr = Some(new_ptr);
}
```

Wait, there's a borrow-checking issue. `self.curr` is read in the struct literal `prev: self.curr`. Since `Option<NonNull<Node<T>>>` is Copy, this moves a copy. Then `match self.curr` — but I already moved it. Hmm.

Let me copy it first:

```rust
pub fn insert_after(&mut self, element: T) {
    let curr = self.curr;
    let new_ptr = Box::into_raw(Box::new(Node {
        data: element,
        prev: curr,
        next: None,
    }));

    match curr {
        ...
    }
}
```

Good.

#### insert_before

Insert a new node before the current position.

```rust
pub fn insert_before(&mut self, element: T) {
    let curr = self.curr;
    let new_ptr = Box::into_raw(Box::new(Node {
        data: element,
        prev: None,
        next: curr,
    }));

    match curr {
        Some(curr) => {
            // SAFETY: curr points to a valid node in our list.
            unsafe {
                let curr_node = &mut *curr.as_ptr();
                let old_prev = curr_node.prev;
                curr_node.prev = Some(new_ptr);
                if let Some(old_prev) = old_prev {
                    // SAFETY: old_prev points to a valid node in our list.
                    unsafe { (*old_prev.as_ptr()).next = Some(new_ptr) };
                }
            }
        }
        None => {
            // curr is None: prepend to the front of the list.
            if let Some(head) = self.list.head {
                // SAFETY: head points to a valid node in our list.
                unsafe { (*head.as_ptr()).prev = Some(new_ptr) };
            } else {
                self.list.tail = Some(new_ptr);
            }
            self.list.head = Some(new_ptr);
        }
    }

    self.list.len += 1;
    self.curr = Some(new_ptr);
}
```

For insert_before with curr = None: This means we're at the front (empty list) or moved backward past the front. Prepending to the front.
- If head is None (empty): head = new, tail = new.
- If head is Some: head.prev = new, head = new.

Let me verify: 
- Empty: head = None, so tail = new, then head = new. Good.
- Non-empty: head = Some, so head.prev = new, then head = new. Good.

Now, the cursor's `curr` after insert is the new node. This makes sense — after inserting before or after, the cursor points to the newly inserted node.

Wait, let me reconsider. The exercism test expects that after `insert_after`, the cursor is on the new element. Let me check the test expectations... I don't have the test file, but the standard exercism tests do this. Let me go with cursor pointing to the new node.

Actually, let me reconsider the semantics. Looking at the reference implementation of exercism's doubly-linked-list:

The cursor's `insert_after` inserts after current and moves cursor to the new element. Similarly for `insert_before`. Yes.

Now, the `Iter`:

```rust
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let curr = self.next?;
        // SAFETY: curr points to a valid node in the list, and the list outlives
        // the borrow ('a).
        let next = unsafe { (*curr.as_ptr()).next };
        self.next = next;
        Some(unsafe { &(*curr.as_ptr()).data })
    }
}
```

Wait, there's a borrow issue. `curr: NonNull<Node<T>>` (copied out). I read `(*curr.as_ptr()).next`. Then set `self.next = next`. Then return `&(*curr.as_ptr()).data`.

But `curr` is a copy of the pointer, and `self.next` is updated. The returned reference borrows from the node, which is valid for `'a`. Good.

But wait, I need to make sure the reference outlives correctly. The reference `&(*curr.as_ptr()).data` has lifetime tied to `'a` (the reference to the list). Since the list is borrowed for `'a`, and nodes live as long as the list, this is valid.

Hmm, but there's a subtlety. `curr.as_ptr()` returns `*mut Node<T>`. Dereferencing gives `Node<T>`. `&...data` gives `&T`. The lifetime: the pointer is derived from `'a`, so the reference is valid for `'a`. But the borrow checker needs to see this. Let me check.

Actually, `self.next` is `Option<NonNull<Node<T>>>`. `NonNull<Node<T>>` is covariant over `T` and doesn't tie to `'a` directly (it's just a pointer). But the data it points to is valid for `'a`. So returning `&'a T` should be OK.

Let me write it more carefully to satisfy the borrow checker:

```rust
fn next(&mut self) -> Option<&'a T> {
    let curr = self.next?;
    // SAFETY: `curr` points to a node that is part of the list borrowed for
    // `'a`, so dereferencing is valid and the data lives for `'a`.
    let next = unsafe { (*curr.as_ptr()).next };
    self.next = next;
    // SAFETY: same as above.
    Some(unsafe { &(*curr.as_ptr()).data })
}
```

This should work. Let me double-check the lifetimes. `curr` is a local `NonNull<Node<T>>`. `(*curr.as_ptr()).data` is accessed via the raw pointer. The returned reference's lifetime is `'a` because we annotate the return type as `Option<&'a T>`. The borrow checker checks that the data is valid for `'a`, which it is because the list (and hence the node) lives for `'a`.

Actually, I want to double check: does the return type `Option<&'a T>` force the reference to be `'a`? Yes, and the borrow checker verifies the pointer points to valid data for that lifetime. Since the `Iter` holds `&'a` (implicitly through the list borrow), and `Iter<'a, T>` — wait, how does `Iter` relate to `'a`?

`Iter<'a, T>` has field `next: Option<NonNull<Node<T>>>` and `phantom: PhantomData<T>`. But it doesn't hold a `&'a`. The `'a` is only in the PhantomData... wait, I defined `Iter<'a, T>` but the field is just `NonNull<Node<T>>`. How is `'a` used?

Hmm. The `'a` needs to be captured somehow. Let me think.

The `iter(&self)` method returns `Iter<'_, T>` where `'_` is the lifetime of `&self`. So `Iter<'a, T>` where `'a` is the borrow of the list. But the `Iter` struct doesn't hold a reference; it holds raw pointers. So `'a` would be unused, causing a warning.

I need to tie `'a` to the `Iter`. Options:
1. Store a `PhantomData<&'a T>` or similar.
2. Store the list reference.

Actually, the cleanest is to store a `&'a LinkedList<T>` or use `PhantomData`. But `PhantomData<&'a T>` would make it covariant over `'a` and `T`. Hmm, but `&'a T` is covariant in both. But wait, we don't actually own a `&'a T`. 

Actually, a common pattern is `PhantomData<&'a T>` to indicate that the iterator produces `&'a T` and borrows the data covariantly. But this might not perfectly capture the "we're reading from a `&'a LinkedList`" semantics.

Hmm, let me think about what's correct. The iterator borrows the list immutably for `'a`. It produces `&'a T`. The most accurate representation would be to store `&'a LinkedList<T>`. But that changes the struct. Let me just store the head pointer plus a phantom.

Actually, for correctness and to avoid warnings, let me store a `&'a LinkedList<T>` reference. Wait, but then the `next` pointer is redundant with reading from head. Hmm, but I need to track the current position.

Let me reconsider. Let me store:

```rust
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a T>,
}
```

Using `PhantomData<&'a T>` captures the `'a` lifetime and makes it covariant. But is it semantically correct? `PhantomData<&'a T>` says "this type conceptually holds a `&'a T`". Since the iterator produces `&'a T` and the data is borrowed for `'a`, this is a reasonable approximation. It ensures `'a` is used and variance is correct.

Actually, I realize there might be an issue: `PhantomData<&'a T>` makes `Iter` covariant over `'a` and `T`. That's what we want. And it signals that the iterator's output is valid for `'a`. Good.

But wait, does the actual data access respect `'a`? The `NonNull<Node<T>>` pointer doesn't carry a lifetime, so the borrow checker won't automatically tie the returned reference to `'a` based on the pointer. But since I annotate the return type as `&'a T`, and the data is genuinely valid for `'a` (because the list is borrowed for `'a`), it's sound. But I need to make sure the `iter` method passes the right lifetime.

Actually, let me reconsider. When `iter(&self)` is called, `self` has some lifetime, say `'b`. The returned `Iter<'b, T>` uses `'b`. The pointers point into the list which lives for `'b`. So `&'b T` is valid. Good.

But here's a concern: is it sound to return `&'a T` where `'a` is longer than the actual borrow? No, because `'a` is exactly the borrow lifetime. The user can't extend it.

Hmm, but actually there's a subtle soundness concern with raw pointers and lifetimes. The `NonNull` pointer doesn't enforce that the data lives for `'a`. But since the `LinkedList` owns the nodes and they're dropped when the list is dropped, and the list is borrowed for `'a`, the nodes live for at least `'a`. So it's sound. Good.

Let me use `PhantomData<&'a T>`.

Actually, wait. Let me reconsider whether to store the reference. If I store `&'a LinkedList<T>`, then the iterator genuinely holds the borrow, and the borrow checker enforces everything. But then `next` field tracks position. Let me think if that's cleaner.

```rust
pub struct Iter<'a, T> {
    list: &'a LinkedList<T>,
    next: Option<NonNull<Node<T>>>,
}
```

Hmm, but then I don't need PhantomData. And variance: `&'a LinkedList<T>` is covariant in `'a` and `T` (since `LinkedList<T>` is covariant in `T`). `NonNull<Node<T>>` is covariant in `T`. So `Iter` is covariant. Good.

But storing the reference is cleaner and more obviously correct. Let me go with that. Actually wait, but the given signature is `pub struct Iter<'a, T>(std::marker::PhantomData<&'a T>);`. This suggests using `PhantomData<&'a T>`. Let me follow that hint and use `PhantomData<&'a T>`.

Actually, I'll redefine the struct anyway. Let me think about which is better.

The hint `PhantomData<&'a T>` suggests the intended design uses that. Let me use it. It's simpler.

```rust
pub struct Iter<'a, T>(std::marker::PhantomData<&'a T>);
```

Wait, but I need the `next` field. Let me redefine:

```rust
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a T>,
}
```

Hmm, but this has an unused field warning? No, `next` is used. `_marker` is fine with the underscore.

Actually, let me reconsider. I could keep the tuple struct form but add fields:

```rust
pub struct Iter<'a, T>(
    Option<NonNull<Node<T>>>,
    PhantomData<&'a T>,
);
```

That matches the style. Let me use named fields for clarity though. Actually, let me match the given style with tuple structs but add fields.

Let me reconsider the whole thing and write it out.

### Drop implementation

```rust
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        while self.pop_front().is_some() {}
    }
}
```

Wait, `pop_front` is defined in `pre_implemented` in terms of `cursor_front().take()`. But `pre_implemented` is a separate module. Can I call it from within the same crate? Yes, it's `mod pre_implemented;` (private module), and its methods are `pub` within the crate. So `self.pop_front()` should work.

But wait, there's a subtlety. `pop_front` calls `self.cursor_front().take()`. `cursor_front` borrows `self` mutably. During `drop`, we have `&mut self`. So `self.pop_front()` works.

Alternatively, I can drop nodes directly:

```rust
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        let mut current = self.head.take();
        while let Some(node_ptr) = current {
            // SAFETY: node_ptr points to a valid node in our list.
            let next = unsafe { (*node_ptr.as_ptr()).next };
            // Drop the node (which drops its data).
            drop(unsafe { Box::from_raw(node_ptr.as_ptr()) });
            current = next;
        }
    }
}
```

This is more direct and doesn't rely on `pop_front`. Let me use this. Actually, using `pop_front` is simpler and reuses code. But calling `pop_front` repeatedly creates and drops cursors. That's fine. But let me use the direct approach to be safe and clear. Actually, either works. Let me use the direct approach but it's a bit more code. Or use pop_front.

Hmm, let me use the direct approach for clarity and independence. Actually, let me reconsider — the direct approach needs to be careful. Let me trace:

- `current = self.head.take()` — now head is None, current holds old head.
- Loop: while current is Some(node_ptr):
  - Read `next = (*node_ptr).next`.
  - Drop the node via Box::from_raw.
  - current = next.

This walks the list from head to tail, dropping each. Good. Since we've taken head = None, we won't have issues with the list being modified.

Let me write it.

Now, let me reconsider variance for `LinkedList<T>`.

```rust
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<T>,
}
```

- `head`, `tail`: `Option<NonNull<Node<T>>>`. `NonNull<T>` is covariant in `T`. So covariant.
- `len`: `usize`, invariant (but doesn't involve `T`).
- `_marker`: `PhantomData<T>`, covariant.

So `LinkedList<T>` is covariant in `T`. Good.

Wait, but `Node<T>` contains `data: T`, `prev: Option<NonNull<Node<T>>>`, `next: Option<NonNull<Node<T>>>`. `Node<T>` is covariant in `T` (since `T` appears in covariant position, and the NonNulls are covariant). Good.

Now Send/Sync:

```rust
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Are these sound? 

For `Send`: We need that transferring ownership of a `LinkedList<T>` to another thread is safe. The list owns nodes containing `T` values. If `T: Send`, then each `T` can be moved to another thread. The raw pointers are just addresses; moving them is fine. When the new thread drops the list, it drops the nodes and their `T` data, which is safe since `T: Send`. So `unsafe impl<T: Send> Send` is sound.

For `Sync`: We need that sharing `&LinkedList<T>` across threads is safe. The list can be read concurrently (iter, len, is_empty, front, back). But can it be mutated concurrently? The cursor requires `&mut self`, so mutations are exclusive. Reading the head/tail/len requires only `&self`. Hmm, but there's a concern: `len` is a `usize` that's read without synchronization. If one thread reads `len` while another writes it... but writes to `len` only happen through `&mut self` (exclusive access). So concurrent reads are fine, and no concurrent read+write. 

Wait, but is `Sync` really sound here? The concern with `Sync` is that `&T` can be sent to another thread. If someone gets `&LinkedList<T>` and sends it to another thread, both threads have shared access. They can call `iter()`, `len()`, etc. These only read. No mutation without `&mut`. So concurrent reads are safe as long as reads don't mutate. `iter()` returns `Iter` which only has raw pointers for reading; it doesn't mutate. `len()` reads usize. `is_empty()` reads usize. `front()`/`back()` use iter. All read-only. So it's sound to have `Sync` when `T: Sync`.

Actually, hold on. Is there any interior mutability? No. The list uses exclusive mutation via `&mut self`. So `Sync` with `T: Sync` is sound. Good.

Now let me also double check: the `Cursor` holds `&'a mut LinkedList<T>`. It's not Send/Sync by default (because of the mutable reference, which is fine actually — `&mut T` is Send if T is Send, but `&mut T` is never Sync). But cursors are temporary, so we don't need to worry. The given signature uses `PhantomData<&'a mut T>` which makes it invariant. That's fine.

Let me reconsider the Cursor struct:

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
    _marker: PhantomData<T>,
}
```

Wait, do I need the PhantomData? The `&'a mut LinkedList<T>` — `&mut T` is invariant in `T`. So `Cursor` is invariant in `T` anyway due to `&'a mut`. And `curr: Option<NonNull<Node<T>>>` is covariant but the invariant wins. So `Cursor` is invariant in `T`, which is correct (cursors shouldn't be covariant). I don't strictly need the PhantomData, but the given signature includes `PhantomData<&'a mut T>`. Let me keep a PhantomData to match, or remove it. Actually, since I have `list: &'a mut LinkedList<T>`, I don't need extra phantom. But let me keep `PhantomData<T>` for clarity? No, it's not needed. Let me just have the two fields.

Hmm, actually, wait. Do I even need `_marker: PhantomData<T>`? The `curr` field uses `T` in `NonNull<Node<T>>`. So `T` is used. No phantom needed. Good.

Let me reconsider `Node`. It's a private struct, not exposed. Let me define it.

Now let me also think about the `iter` method and whether `Iter` needs to be able to be constructed. `iter(&self) -> Iter<'_, T>`. It creates `Iter { next: self.head, _marker: PhantomData }`. Wait, but `self.head` is `Option<NonNull<Node<T>>>`, and I need to copy it. `NonNull` is Copy, so `self.head` copies fine.

```rust
pub fn iter(&self) -> Iter<'_, T> {
    Iter {
        next: self.head,
        _marker: PhantomData,
    }
}
```

Now, the `Iter` struct definition. Let me use:

```rust
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a T>,
}
```

Now let me reconsider the variance of `Iter`. `NonNull<Node<T>>` is covariant in `T`. `PhantomData<&'a T>` is covariant in `'a` and `T`. So `Iter<'a, T>` is covariant in both. Good.

Now, let me write the full lib.rs.

Wait, I need to import `NonNull`, `PhantomData`.

```rust
use std::marker::PhantomData;
use std::ptr::NonNull;
```

Let me also think about whether I need `unsafe impl` for anything else. No.

Let me also reconsider the `take` method's cursor movement. After taking, cursor should be at the node closest to the back, which is `next` (the old next) if it exists, else `prev`.

Let me re-examine:

```rust
pub fn take(&mut self) -> Option<T> {
    let curr = self.curr?;
    let (prev, next) = unsafe {
        let node = &mut *curr.as_ptr();
        (node.prev, node.next)
    };

    // Unlink curr from the list.
    match prev {
        Some(prev) => {
            // SAFETY: prev is a valid node in our list.
            unsafe { (*prev.as_ptr()).next = next };
        }
        None => {
            // curr was the head.
            self.list.head = next;
        }
    }
    match next {
        Some(next) => {
            // SAFETY: next is a valid node in our list.
            unsafe { (*next.as_ptr()).prev = prev };
        }
        None => {
            // curr was the tail.
            self.list.tail = prev;
        }
    }

    self.list.len -= 1;
    self.curr = next.or(prev);

    // Extract and drop the data.
    // SAFETY: curr has been unlinked from the list, so we uniquely own its data.
    let data = unsafe { Box::from_raw(curr.as_ptr()).data };
    Some(data)
}
```

Wait, there's a borrow issue with reading `node.prev` and `node.next` via `&mut`. Let me make sure the borrow ends before I modify. Since I destructure into `prev` and `next` (which are `Copy`), the mutable borrow of `node` ends after that statement. Then I can modify other nodes. Good.

Actually, `let (prev, next) = unsafe { let node = &mut *curr.as_ptr(); (node.prev, node.next) };` — the `node` borrow is scoped to the block. After the block, `prev` and `next` are owned. Good.

Now, `Box::from_raw(curr.as_ptr()).data` — this creates a Box, drops it (destructor runs after the statement), and `.data` extracts the value. Wait, order of operations: `Box::from_raw(ptr)` creates a `Box<Node<T>>`. Then `.data` accesses the field, moving `data` out. Then the Box is dropped, but its `data` field has been moved out, so only the `prev`/`next` fields (which are `Option<NonNull>`, no Drop) are dropped. Actually, when you move `data` out of a Box via `.data`, the Box's destructor still runs but `data` is gone (moved). So the `T` is not double-dropped. Good.

Hmm wait, is that right? `Box::from_raw(ptr).data` — this is `(Box::from_raw(ptr)).data`. The temporary Box owns a `Node<T>`. `.data` moves out the `data: T`. The temporary Box is then dropped, but since `data` was moved out, the remaining fields (`prev`, `next`) are dropped (they're `Option<NonNull>`, no-op drop). So `T` is not dropped again. 

Actually, let me double-check: when you do `struct_field` access on a value that's a temporary, it moves the field out. The temporary is dropped at the end of the statement. If the field was moved out, the drop glue skips it. Yes, this is correct Rust behavior.

Let me also double check: `curr.as_ptr()` returns `*mut Node<T>`. `Box::from_raw` takes `*mut Node<T>` and returns `Box<Node<T>>`. Good.

Now, let me reconsider `insert_after` and `insert_before` borrow issues.

For `insert_after`:
```rust
pub fn insert_after(&mut self, element: T) {
    let curr = self.curr;
    let new_ptr = Box::into_raw(Box::new(Node {
        data: element,
        prev: curr,
        next: None,
    }));

    match curr {
        Some(curr) => {
            // SAFETY: curr points to a valid node in our list.
            unsafe {
                let curr_node = &mut *curr.as_ptr();
                let old_next = curr_node.next;
                curr_node.next = Some(new_ptr);
                if let Some(old_next) = old_next {
                    // SAFETY: old_next points to a valid node in our list.
                    unsafe { (*old_next.as_ptr()).prev = Some(new_ptr) };
                }
            }
        }
        None => {
            if let Some(tail) = self.list.tail {
                // SAFETY: tail points to a valid node in our list.
                unsafe { (*tail.as_ptr()).next = Some(new_ptr) };
            } else {
                self.list.head = Some(new_ptr);
            }
            self.list.tail = Some(new_ptr);
        }
    }

    self.list.len += 1;
    self.curr = Some(new_ptr);
}
```

There's a borrow issue: `self.list.tail` is read in the `None` branch, and then `self.list.tail` is written. Since these are sequential statements (not simultaneous borrows), it's fine. But wait, `if let Some(tail) = self.list.tail` copies the pointer (Copy), so the borrow ends. Then `self.list.tail = Some(new_ptr)`. Good.

For `insert_before`:
```rust
pub fn insert_before(&mut self, element: T) {
    let curr = self.curr;
    let new_ptr = Box::into_raw(Box::new(Node {
        data: element,
        prev: None,
        next: curr,
    }));

    match curr {
        Some(curr) => {
            // SAFETY: curr points to a valid node in our list.
            unsafe {
                let curr_node = &mut *curr.as_ptr();
                let old_prev = curr_node.prev;
                curr_node.prev = Some(new_ptr);
                if let Some(old_prev) = old_prev {
                    // SAFETY: old_prev points to a valid node in our list.
                    unsafe { (*old_prev.as_ptr()).next = Some(new_ptr) };
                }
            }
        }
        None => {
            if let Some(head) = self.list.head {
                // SAFETY: head points to a valid node in our list.
                unsafe { (*head.as_ptr()).prev = Some(new_ptr) };
            } else {
                self.list.tail = Some(new_ptr);
            }
            self.list.head = Some(new_ptr);
        }
    }

    self.list.len += 1;
    self.curr = Some(new_ptr);
}
```

Good.

Now, there's a concern about the cursor's `curr` after insertion. After `insert_after`, `self.curr = Some(new_ptr)`. The cursor now points to the new node. Its `prev` is the old curr (or None), its `next` is the old curr's next (or None). Good.

Let me trace a scenario: empty list. cursor_front() → curr = None. insert_after(x):
- curr = None.
- new_ptr = node(x), prev=None, next=None.
- match None: tail is None → head = new_ptr. tail = new_ptr.
- len = 1. curr = new_ptr.
Result: list has one node x, head=tail=curr=x. Good.

Now cursor_back() on this: curr = tail = x. insert_after(y):
- curr = x (Some).
- new_ptr = node(y), prev=x, next=None.
- match Some(x): curr_node = x. old_next = x.next = None. x.next = Some(y). old_next is None, skip.
- len = 2. curr = y.
Result: x <-> y. head=x, tail=y. Good.

Now insert_before(z) with curr=y:
- curr = y.
- new_ptr = node(z), prev=None, next=y.
- match Some(y): curr_node = y. old_prev = y.prev = x. y.prev = Some(z). old_prev = x → x.next = Some(z).
- len = 3. curr = z.
Result: x <-> z <-> y. head=x, tail=y. Good.

Great, the logic works.

Let me now also verify `take` on the middle. List: x <-> z <-> y. curr = z.
- curr = z. prev = x, next = y.
- prev = Some(x): x.next = next = y.
- next = Some(y): y.prev =

Time is up. Stop thinking and write the final answer now.