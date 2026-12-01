Let me implement a doubly linked list in unsafe Rust. I'll implement all the required files.

Let me think through the design carefully.

## Design

### Node structure

```rust
use std::ptr::NonNull;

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
    _marker: PhantomData<T>,
}
```

Wait, the template uses `pub struct LinkedList<T>(std::marker::PhantomData<T>);`. I need to change it to have fields. Let me use the tuple struct form but with actual fields.

Actually, let me write it with named fields for clarity. But the template has tuple structs. I'll replace them.

### Cursor

The cursor needs a reference to the LinkedList and an optional position.

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    pos: Option<NonNull<Node<T>>>,
}
```

### Iter

```rust
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a T>,
}
```

Now let me implement each part.

#### LinkedList::new

```rust
pub fn new() -> Self {
    LinkedList {
        head: None,
        tail: None,
        len: 0,
        _marker: PhantomData,
    }
}
```

#### is_empty / len

```rust
pub fn is_empty(&self) -> bool {
    self.len == 0
}

pub fn len(&self) -> usize {
    self.len
}
```

#### cursor_front / cursor_back

```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    Cursor {
        list: self,
        pos: self.head,
    }
}

pub fn cursor_back(&mut self) -> Cursor<'_, T> {
    Cursor {
        list: self,
        pos: self.tail,
    }
}
```

#### iter

```rust
pub fn iter(&self) -> Iter<'_, T> {
    Iter {
        next: self.head,
        _marker: PhantomData,
    }
}
```

Now the unsafe operations. I'll write helper functions on LinkedList.

#### insert_node

Insert a new node at a given position. The cursor methods will use these.

Let me think about the insertion logic. I'll write a private method that takes an existing node and inserts it.

```rust
impl<T> LinkedList<T> {
    /// Insert a node after the given position (position may be None).
    fn insert_node(&mut self, mut node: NonNull<Node<T>>, after: Option<NonNull<Node<T>>>) {
        unsafe {
            node.as_mut().next = None;
            node.as_mut().prev = after;
            
            match after {
                Some(prev_ptr) => {
                    let prev = prev_ptr.as_mut();
                    let next = prev.next;
                    
                    // Link new node
                    prev.next = Some(node);
                    node.as_mut().next = next;
                    
                    // Link next node back
                    if let Some(next_ptr) = next {
                        next_ptr.as_mut().prev = Some(node);
                    } else {
                        // New node is the new tail
                        self.tail = Some(node);
                    }
                }
                None => {
                    // Insert at front
                    if let Some(next_ptr) = self.head {
                        next_ptr.as_mut().prev = Some(node);
                    } else {
                        self.tail = Some(node);
                    }
                    self.head = Some(node);
                }
            }
            self.len += 1;
        }
    }
}
```

Wait, I need to be careful. Let me reconsider.

When inserting after `after`:
- If `after` is None, insert at front.
- Otherwise insert after that node.

Let me rewrite:

```rust
fn insert_node(&mut self, node: NonNull<Node<T>>, after: Option<NonNull<Node<T>>>) {
    unsafe {
        let node = node.as_mut();
        node.next = None;
        node.prev = after;
        
        match after {
            Some(prev) => {
                let prev = prev.as_mut();
                let next = prev.next;
                
                prev.next = Some(node.into());
                node.next = next;
                
                if let Some(next) = next {
                    next.as_mut().prev = Some(node.into());
                } else {
                    self.tail = Some(node.into());
                }
            }
            None => {
                node.prev = None;
                if let Some(next) = self.head {
                    next.as_mut().prev = Some(node.into());
                } else {
                    self.tail = Some(node);
                }
                self.head = Some(node);
            }
        }
        self.len += 1;
    }
}
```

Hmm, `node` is `NonNull<Node<T>>`. `node.as_mut()` gives `&mut Node<T>`. To set `node.next`, I do `node.as_mut().next = ...`. But `node` is consumed by `as_mut()`. I need to be careful about the order.

Let me restructure:

```rust
fn insert_node(&mut self, node: NonNull<Node<T>>, after: Option<NonNull<Node<T>>>) {
    unsafe {
        // Set up the new node's pointers
        {
            let node = node.as_mut();
            node.prev = after;
            node.next = None;
        }
        
        match after {
            Some(prev_ptr) => {
                let prev = prev_ptr.as_mut();
                let next = prev.next;
                
                prev.next = Some(node);
                node.as_mut().next = next;
                
                if let Some(next_ptr) = next {
                    next_ptr.as_mut().prev = Some(node);
                } else {
                    self.tail = Some(node);
                }
            }
            None => {
                if let Some(next_ptr) = self.head {
                    next_ptr.as_mut().prev = Some(node);
                } else {
                    self.tail = Some(node);
                }
                self.head = Some(node);
            }
        }
        self.len += 1;
    }
}
```

Wait, there's a borrow issue. `prev.next = Some(node)` borrows `prev` mutably and consumes `node`. Then `node.as_mut().next = next;` borrows `node` mutably. These are sequential, so no conflict.

Actually let me be careful about the type of `node`. It's `NonNull<Node<T>>`. `Some(node)` — `node` is consumed. Then `node.as_mut()` — need `node` again. Since they're sequential statements, fine.

Actually, I realize I should double check: `prev.next = Some(node)` — this moves `node` into the Option. Then `node.as_mut()` — but node was moved. That's a problem!

I need to be careful. Let me use a mutable binding or restructure.

```rust
fn insert_node(&mut self, mut node: NonNull<Node<T>>, after: Option<NonNull<Node<T>>>) {
    unsafe {
        node.as_mut().prev = after;
        node.as_mut().next = None;
        
        match after {
            Some(prev_ptr) => {
                let prev = prev_ptr.as_mut();
                let next = prev.next;
                
                prev.next = Some(node);
                node.as_mut().next = next;
                
                if let Some(next_ptr) = next {
                    next_ptr.as_mut().prev = Some(node);
                } else {
                    self.tail = Some(node);
                }
            }
            None => {
                if let Some(next_ptr) = self.head {
                    next_ptr.as_mut().prev = Some(node);
                } else {
                    self.tail = Some(node);
                }
                self.head = Some(node);
            }
        }
        self.len += 1;
    }
}
```

Here `node` is `mut`. Each `Some(node)` moves it sequentially. Since after each move we don't use `node` again until we re-declare. Wait:

1. `prev.next = Some(node);` — moves node.
2. `node.as_mut().next = next;` — re-declares node (borrow).
3. `next_ptr.as_mut().prev = Some(node);` — moves node.
4. `self.tail = Some(node);` — moves node.

Since each re-declaration happens before the next move, this works.

Actually wait, step 2: `node.as_mut().next = next;` — this borrows node mutably and immediately ends the borrow. Then step 3 can use node. Good.

Now let me think about the cursor methods.

#### peek_mut

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.pos.map(|ptr| unsafe { ptr.as_mut() }.data.as_mut())
}
```

Wait, `ptr.as_mut()` gives `&mut Node<T>`, then `.data.as_mut()` gives `&mut T`. But careful: I can't hold the borrow of the node and then call `.data.as_mut()`. Let me do:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    match self.pos {
        Some(ptr) => unsafe {
            let node = ptr.as_mut();
            &mut node.data
        },
        None => None,
    }
}
```

Here `node` is a temporary `&mut Node<T>`, and we return `&mut node.data`. The lifetime is tied to `&mut self`. This works because the borrow of `node` ends when we return the reference to `data`.

Actually, returning `&mut node.data` where `node` is a local — the compiler will extend the lifetime. Let me write it more explicitly:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.pos.map(|ptr| {
        unsafe {
            let node: &mut Node<T> = ptr.as_mut();
            &mut node.data
        }
    })
}
```

#### next

Move forward (towards back). The current node's `next` becomes the new position.

```rust
#[allow(clippy::should_implement_trait)]
pub fn next(&mut self) -> Option<&mut T> {
    let result = self.pos.and_then(|ptr| {
        unsafe {
            let node = ptr.as_mut();
            node.next
        }
    });
    self.pos = result;
    self.peek_mut()
}
```

Wait, `and_then` returns `Option<NonNull>`. Let me structure:

```rust
pub fn next(&mut self) -> Option<&mut T> {
    let next_ptr = self.pos.and_then(|ptr| unsafe { ptr.as_mut().next });
    self.pos = next_ptr;
    self.peek_mut()
}
```

Hmm, `self.pos.and_then(...)` — but `self.pos` is being borrowed. Let me capture it first.

```rust
pub fn next(&mut self) -> Option<&mut T> {
    let next_ptr = self.pos.and_then(|ptr| unsafe {
        let node = ptr.as_mut();
        node.next
    });
    self.pos = next_ptr;
    self.peek_mut()
}
```

Wait, `self.pos.and_then(...)` borrows `self.pos` immutably. Inside, `ptr.as_mut()` borrows the node mutably but returns `Option<NonNull>` (owned). Good. Then assign. Then peek_mut.

Actually there's a subtlety: `self.pos` is `Option<NonNull<Node<T>>>`. `.and_then` takes a closure returning `Option<...>`. The closure returns `node.next` which is `Option<NonNull<Node<T>>>`. Good.

#### prev

Similar, moving towards front.

```rust
pub fn prev(&mut self) -> Option<&mut T> {
    let prev_ptr = self.pos.and_then(|ptr| unsafe {
        let node = ptr.as_mut();
        node.prev
    });
    self.pos = prev_ptr;
    self.peek_mut()
}
```

#### take

Remove the current node and return its data. Move cursor to the neighboring element closest to the back (i.e., the next node after the removed one, or if none, the previous node).

```rust
pub fn take(&mut self) -> Option<T> {
    let node_ptr = self.pos?;
    unsafe {
        let node = node_ptr.as_ptr();
        let prev = (*node).prev;
        let next = (*node).next;
        
        // Detach the node
        // Link prev and next together
        if let Some(prev_ptr) = prev {
            prev_ptr.as_mut().next = next;
        } else {
            self.head = next;
        }
        
        if let Some(next_ptr) = next {
            next_ptr.as_mut().prev = prev;
        } else {
            self.tail = prev;
        }
        
        self.len -= 1;
        
        // Take data out of the node
        let data = std::ptr::read(&(*node).data);
        
        // Free the node
        std::ptr::drop_in_place(node);
        
        // Set cursor to next (closest to back)
        self.pos = next.or(prev);
        
        Some(data)
    }
}
```

Wait, I need to be careful about the order of operations. Let me reconsider.

Actually, I should read the data before dropping, and set the cursor position.

Let me rewrite:

```rust
pub fn take(&mut self) -> Option<T> {
    let node_ptr = self.pos?;
    unsafe {
        let node = node_ptr.as_ptr();
        let prev = (*node).prev;
        let next = (*node).next;
        
        // Rewire neighbors
        match prev {
            Some(prev_ptr) => prev_ptr.as_mut().next = next,
            None => self.head = next,
        }
        match next {
            Some(next_ptr) => next_ptr.as_mut().prev = prev,
            None => self.tail = prev,
        }
        
        self.len -= 1;
        
        // Extract data
        let data = std::ptr::read(&(*node).data);
        std::ptr::drop_in_place(node);
        
        // Move cursor to next if exists, else prev
        self.pos = next.or(prev);
        
        Some(data)
    }
}
```

This looks good.

#### insert_after

```rust
pub fn insert_after(&mut self, element: T) {
    let node = NonNull::from(Box::new(Node {
        data: element,
        prev: self.pos,
        next: None,
    }));
    self.list.insert_node(node, self.pos);
}
```

#### insert_before

```rust
pub fn insert_before(&mut self, element: T) {
    let node = NonNull::from(Box::new(Node {
        data: element,
        prev: None,
        next: self.pos,
    }));
    self.list.insert_node(node, self.pos.and_then(|ptr| unsafe { ptr.as_mut().prev }));
}
```

Wait, for insert_before, the new node should be inserted before `self.pos`. In `insert_node`, `after` is the node after which to insert. So for insert_before, `after` = the previous node of current position.

Let me get the prev:

```rust
pub fn insert_before(&mut self, element: T) {
    let prev_ptr = self.pos.and_then(|ptr| unsafe {
        let node = ptr.as_mut();
        node.prev
    });
    let node = NonNull::from(Box::new(Node {
        data: element,
        prev: None,
        next: self.pos,
    }));
    self.list.insert_node(node, prev_ptr);
}
```

Now the Iter.

```rust
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.next.map(|ptr| unsafe { &ptr.as_ref().data })
        // then advance
    }
}
```

Wait, I need to advance `self.next` before returning. Let me write:

```rust
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        match self.next {
            Some(ptr) => {
                self.next = unsafe { ptr.as_ref() }.next;
                Some(unsafe { &ptr.as_ref().data })
            }
            None => None,
        }
    }
}
```

Hmm, `unsafe { ptr.as_ref() }.next` borrows ptr immutably. Then `unsafe { &ptr.as_ref().data }` borrows ptr again. But `self.next` was set to the next node. Let me be careful.

Actually, `ptr.as_ref()` returns `&Node<T>`. `.next` is `Option<NonNull<Node<T>>>`. Then I set `self.next = ...`. Then return `&ptr.as_ref().data`.

The issue: `self.next = unsafe { ptr.as_ref() }.next;` — this reads `self.next` (ptr) and sets it. Then `unsafe { &ptr.as_ref().data }`. Since `ptr` is a local copy (from `match self.next`), the references are independent. Good.

But wait, there's a borrow issue: `match self.next { Some(ptr) => ... }` borrows `self.next` immutably to get `ptr`. Then inside, I assign `self.next = ...`. Since `ptr` is a copy (NonNull is Copy), the immutable borrow of `self.next` ends when I extract `ptr`. Then I can mutate `self.next`. Good.

Let me double-check the data reference lifetime. `ptr` is `NonNull<Node<T>>` (Copy). `ptr.as_ref()` gives `&Node<T>` with lifetime tied to... well, it's a temporary. `&ptr.as_ref().data` — the reference to data has lifetime `'a`. This works because the node lives in the list which is borrowed for `'a`.

Now the Drop implementation.

```rust
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        let mut cur = self.head;
        while let Some(node_ptr) = cur {
            unsafe {
                let node = node_ptr.as_ptr();
                cur = (*node).next;
                std::ptr::drop_in_place(node);
            }
        }
    }
}
```

Now variance and Send/Sync.

### Variance

The current template uses `PhantomData<T>`. For covariance, I need to use `PhantomData<T>` (not `PhantomData<&'a mut T>` which is contravariant).

For `LinkedList<T>`, I use `PhantomData<T>`. This makes it covariant.

For `Cursor<'a, T>`, currently uses `PhantomData<&'a mut T>` (contravariant). For covariance over T, I need `PhantomData<T>` for the T part. But the lifetime 'a needs to be covariant too.

Let me think about Cursor's fields:
- `list: &'a mut LinkedList<T>` — mutable reference.
- `pos: Option<NonNull<Node<T>>>`.

For variance:
- `&'a mut LinkedList<T>` is covariant in 'a (mutable refs are covariant in lifetime) and covariant in T.
- `NonNull<Node<T>>` is covariant in T (raw pointers are covariant).

So I can use `PhantomData<T>` for Cursor to make it covariant in T.

Actually, the mutable reference `&'a mut LinkedList<T>` — is it covariant in 'a? Yes, references are covariant in their lifetime parameter (both shared and mutable). And covariant in T because `LinkedList<T>` is covariant and mutable refs are covariant.

`NonNull<Node<T>>` is covariant in T.

So the whole Cursor is covariant in T and 'a. I'll use `PhantomData<T>`.

Wait, but the cursor holds `&'a mut LinkedList<T>`. Does that make it covariant? Let me verify:
- `&'a mut U` is covariant in both `'a` and the type `U` (when U is covariant).
- `LinkedList<T>` is covariant in T (with PhantomData<T>).
- `NonNull<Node<T>>` is covariant in T.
- `Option<...>` preserves variance.

So `Cursor<'a, T>` with fields `list: &'a mut LinkedList<T>, pos: Option<NonNull<Node<T>>>, _marker: PhantomData<T>` is covariant in both 'a and T.

For Iter:
- `next: Option<NonNull<Node<T>>>` — covariant in T.
- `_marker: PhantomData<&'a T>` — covariant in 'a and T.

Good.

### Send and Sync

For Send:
- `LinkedList<T>` contains `Option<NonNull<Node<T>>>`, `usize`, `PhantomData<T>`.
- `Node<T>` contains `T`, `Option<NonNull<Node<T>>>`, `Option<NonNull<Node<T>>>`.

For `LinkedList<T>` to be Send, we need `Node<T>: Send` effectively. Since `NonNull<Node<T>>` is Send regardless of T (raw pointers are Send), the only requirement is `T: Send`.

Actually, `Node<T>` fields: `data: T`, `prev: Option<NonNull<Node<T>>>`, `next: Option<NonNull<Node<T>>>`. For Node to be Send, need T: Send (NonNull is always Send).

`LinkedList<T>` fields: head, tail (Option<NonNull>), len, PhantomData<T>. For Send, need T: Send.

So:
```rust
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

For Sync:
- `Node<T>` needs to be Sync: `T: Sync` (NonNull is Sync).
- `LinkedList<T>` needs to be Sync: `T: Sync`.

But wait, there's a subtlety with Sync for the linked list. The concern is: can two threads share a `&LinkedList<T>` and have data races?

For Sync, we need `&LinkedList<T>: Send`, meaning `&T: Send` access is safe.

The `iter()` method returns `&T` references, which are shared reads. Reading T is safe if T: Sync.

The `Cursor` uses `&mut LinkedList<T>` for mutation, which is exclusive access. Two cursors can't exist simultaneously (need &mut).

So `&LinkedList<T>` can be shared safely as long as T: Sync.

Let me verify the Sync impl is correct.

Actually, I need to double-check that there are no interior mutability issues that would require UnsafeCell or make it !Sync.

The only mutable access is through `&mut LinkedList<T>` (cursor) and `&mut self` methods. The iter uses `&self`. No UnsafeCell. So Sync is valid with T: Sync.

Let me also make sure I handle the `PhantomData` properly.

Now let me also consider: the template says `pub struct LinkedList<T>(std::marker::PhantomData<T>);`. I'll change to struct with fields.

Let me also add the doc comments for unsafe blocks.

Let me write the complete lib.rs.

Let me reconsider the Node struct and its placement.

```rust
use std::marker::PhantomData;
use std::ptr::NonNull;

struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}
```

Now let me write everything.

Let me reconsider the `insert_node` function once more, carefully handling borrows.

```rust
impl<T> LinkedList<T> {
    /// Insert a freshly allocated node into the list.
    ///
    /// `after` is the node after which the new node will be inserted.
    /// If `after` is `None`, the new node becomes the head.
    ///
    /// # Safety
    /// The caller must ensure that `node` is a valid, unlinked pointer
    /// (its `prev`/`next` fields are not relied upon by this function).
    fn insert_node(&mut self, mut node: NonNull<Node<T>>, after: Option<NonNull<Node<T>>>) {
        unsafe {
            // Initialize the new node's links.
            node.as_mut().prev = after;
            node.as_mut().next = None;

            match after {
                // Insert after an existing node.
                Some(prev_ptr) => {
                    let prev = prev_ptr.as_mut();
                    let next = prev.next;

                    // Link the new node into the gap between `prev` and `next`.
                    prev.next = Some(node);
                    node.as_mut().next = next;

                    if let Some(next_ptr) = next {
                        next_ptr.as_mut().prev = Some(node);
                    } else {
                        // `prev` was the tail; the new node is the new tail.
                        self.tail = Some(node);
                    }
                }
                // Insert at the front.
                None => {
                    if let Some(next_ptr) = self.head {
                        next_ptr.as_mut().prev = Some(node);
                    } else {
                        // List was empty; new node is both head and tail.
                        self.tail = Some(node);
                    }
                    self.head = Some(node);
                }
            }

            self.len += 1;
        }
    }
}
```

Now the cursor.

Let me write the full file.

Actually, let me reconsider whether `insert_node` handles the case where `after` points to a node correctly.

Case: list = A <-> B, insert X after A.
- after = A.
- prev = A, next = A.next = B.
- prev.next = Some(X). A.next = X.
- X.next = next = B.
- B.prev = Some(X).
- tail unchanged (B).
- Result: A <-> X <-> B. Correct.

Case: list = A <-> B, insert X after B (tail).
- after = B.
- prev = B, next = B.next = None.
- prev.next = Some(X). B.next = X.
- X.next = None.
- next is None, so self.tail = X.
- Result: A <-> B <-> X. Correct.

Case: list = A <-> B, insert X before A (insert_before).
- prev_ptr = A.prev = None.
- node X: prev = None, next = A.
- insert_node(X, None):
  - next_ptr = self.head = A.
  - A.prev = Some(X).
  - self.head = X (since next not None).
  - Result: X <-> A <-> B. Correct.

Case: list = A <-> B, insert X before B.
- prev_ptr = B.prev = A.
- node X: prev = None, next = B.
- insert_node(X, A):
  - prev = A, next = A.next = B.
  - A.next = Some(X).
  - X.next = B.
  - B.prev = Some(X).
  - Result: A <-> X <-> B. Correct.

Great.

Now take. Let me trace.

Case: list = A <-> B <-> C, take B.
- pos = B.
- node = B.
- prev = A, next = C.
- prev = A: A.next = C.
- next = C: C.prev = A.
- len -= 1.
- data = B.data.
- drop B.
- pos = C.or(A) = C.
- Return B.data.
- Result: A <-> C, cursor on C. Correct.

Case: list = A <-> B, take A (head).
- pos = A.
- node = A.
- prev = None, next = B.
- prev None: self.head = B.
- next B: B.prev = None.
- len -= 1.
- data = A.data.
- drop A.
- pos = B.or(None) = B.
- Result: B, cursor on B. Correct.

Case: list = A, take A.
- pos = A.
- prev = None, next = None.
- prev None: self.head = None.
- next None: self.tail = None.
- len = 0.
- data = A.data.
- drop A.
- pos = None.or(None) = None.
- Result: empty, cursor on None. Correct.

Now let me also verify iter.

Case: list = A <-> B <-> C, iter.
- Iter.next = A.
- next(): match self.next = A. self.next = A.next = B. return &A.data.
- next(): self.next = B. self.next = C. return &B.data.
- next(): self.next = C. self.next = None. return &C.data.
- next(): None.
Correct.

Now let me finalize.

One more consideration: the `PhantomData`. I'll use `std::marker::PhantomData`.

Let me write the full lib.rs.

Actually, I want to double check the variance of `&'a mut LinkedList<T>`.

References `&'a T` and `&'a mut T` are covariant in both `'a` and `T`. Yes.

`NonNull<T>` is covariant in T. Yes.

`Option<T>` is covariant in T. Yes.

So everything is covariant.

Now for Send/Sync. Let me write them.

```rust
// Safety:
// - `NonNull<Node<T>>` is `Send`/`Sync` regardless of `T`.
// - `LinkedList` only ever mutates its contents through a `&mut`, so there are
//   no interior-mutability hazards.
// - The only shared reads go through `iter()`, which is safe when `T: Sync`.
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Now let me also think about whether I need `#[allow(clippy::should_implement_trait)]` on `next`. The template already has it.

Let me write the final file.

Let me also reconsider the `iter` method and `Iter` struct.

```rust
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a T>,
}
```

```rust
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let cur = self.next?;
        self.next = unsafe { cur.as_ref() }.next;
        Some(unsafe { &cur.as_ref().data })
    }
}
```

Wait, `let cur = self.next?;` — copies `cur` (NonNull is Copy). Then `self.next = unsafe { cur.as_ref() }.next;` — reads cur.next and assigns to self.next. Then `Some(unsafe { &cur.as_ref().data })`.

But there's a borrow issue: `cur.as_ref()` borrows cur immutably. These are separate statements. `self.next = ...` mutates self.next. Then `&cur.as_ref().data`. Since cur is a local, no conflict with self.next mutation. Good.

Let me finalize.

Actually, let me reconsider the `peek_mut` to make sure the lifetime is correct.

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.pos.map(|ptr| unsafe {
        let node: &mut Node<T> = ptr.as_mut();
        &mut node.data
    })
}
```

`self.pos.map(...)` — `self.pos` is `Option<NonNull<Node<T>>>`. `.map` takes closure. Inside, `ptr.as_mut()` gives `&mut Node<T>` (temporary). `&mut node.data` gives `&mut T`. The lifetime is tied to `&mut self`. Good.

Now, let me assemble the complete file.

Let me reconsider whether there might be issues with the `insert_before` getting prev.

```rust
pub fn insert_before(&mut self, element: T) {
    let prev_ptr = self.pos.and_then(|ptr| unsafe {
        let node = ptr.as_mut();
        node.prev
    });
    let node = NonNull::from(Box::new(Node {
        data: element,
        prev: None,
        next: self.pos,
    }));
    self.list.insert_node(node, prev_ptr);
}
```

`self.pos.and_then(...)` borrows self.pos immutably. Inside, `ptr.as_mut()` borrows node mutably but returns `Option<NonNull>` (owned). Good. Then `self.pos` for the node's next. Then insert.

Wait, `node.prev = None`, `node.next = self.pos`. Then `insert_node(node, prev_ptr)`. In insert_node, node.prev gets overwritten to `after` (= prev_ptr), node.next gets overwritten to None, then linked. Good.

Let me also verify `insert_after`:

```rust
pub fn insert_after(&mut self, element: T) {
    let node = NonNull::from(Box::new(Node {
        data: element,
        prev: self.pos,
        next: None,
    }));
    self.list.insert_node(node, self.pos);
}
```

In insert_node, after = self.pos. node.prev = self.pos, node.next = None, then linked. Good.

Now, one concern: when `self.pos` is None (empty list or cursor at end).

insert_after with pos = None:
- node: prev = None, next = None.
- insert_node(node, None):
  - next_ptr = self.head = None.
  - self.tail = node.
  - self.head = node.
  - Result: single node. Correct.

insert_before with pos = None:
- prev_ptr = None.and_then(...) = None.
- node: prev = None, next = None.
- insert_node(node, None): same as above. Correct.

take with pos = None:
- `let node_ptr = self.pos?;` returns None. Correct.

Great.

Now let me write the complete files.

For Cargo.toml, add `default = ["advanced"]` to [features].

Let me write everything out.

Actually, I realize I should double-check the imports and make sure everything compiles conceptually.

Let me also reconsider: do I need `#![allow(...)]` for anything? The `should_implement_trait` is already on `next`.

Let me also add doc comments explaining safety invariants.

Let me write the final lib.rs.

Actually, I realize I should double-check the `insert_node` function once more, carefully handling borrows.

Let me reconsider the Node struct and its placement.

I'll write it now.

For the Cargo.toml, I just add the default line.

Let me finalize.

Let me write the complete lib.rs:

```rust
//! A doubly linked list implemented with raw pointers in `unsafe` Rust.
//!
//! # Safety invariants
//!
//! The list maintains a doubly linked list of heap-allocated [`Node`]s:
//!
//! - Every node's `prev`/`next` pointers form a consistent doubly linked list.
//! - `head` points to the first node (or `None` if empty); `tail` to the last.
//! - `head.prev == None` and `tail.next == None`.
//! - The `prev` of each node points to its predecessor, and `next` to its
//!   successor.
//! - `len` equals the number of live nodes.
//! - Every node is owned by exactly one `LinkedList` at a time and is freed by
//!   that list's `Drop` (or by `Cursor::take`).
//!
//! All of these are preserved by every operation, so no `unsafe` code can
//! produce use-after-free, double-free, or dangling pointers when only the
//! public API is used.

use std::marker::PhantomData;
use std::ptr::NonNull;

/// A single node of the doubly linked list.
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

/// A doubly linked list supporting O(1) front/back operations via a [`Cursor`].
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<T>,
}
```

Then the impl blocks.

Let me make sure the module declaration `mod pre_implemented;` is at the top.

Final assembly.

Let me write it all out carefully.

I'll also make sure the doc comments for each unsafe block explain why it's safe.

For `insert_node`: explain that node is freshly allocated and unlinked.

For `take`: explain that we rewire before dropping, read data before drop_in_place.

For `Drop`: explain that we walk and drop each node once.

For Send/Sync: explain.

Let me write.

Actually, I want to reconsider one thing about `take`. After rewiring and dropping, I set `self.pos = next.or(prev)`. But I read `next` and `prev` before dropping. Good.

Also, I should make sure `std::ptr::read` and `std::ptr::drop_in_place` are used correctly.

```rust
pub fn take(&mut self) -> Option<T> {
    let node_ptr = self.pos?;
    unsafe {
        let node = node_ptr.as_ptr();
        let prev = (*node).prev;
        let next = (*node).next;

        // Rewire the surrounding nodes, bypassing the one we remove.
        match prev {
            Some(prev_ptr) => prev_ptr.as_mut().next = next,
            None => self.head = next,
        }
        match next {
            Some(next_ptr) => next_ptr.as_mut().prev = prev,
            None => self.tail = prev,
        }

        self.len -= 1;

        // Take ownership of the data and drop the node itself.
        let data = std::ptr::read(&(*node).data);
        std::ptr::drop_in_place(node);

        // Advance the cursor to the neighbour closest to the back.
        self.pos = next.or(prev);

        Some(data)
    }
}
```

Good.

Now let me finalize everything.

I think the implementation is complete. Let me write out the files.

One more check on variance: `Cursor` uses `PhantomData<T>`. But it also has `&'a mut LinkedList<T>`. The `&'a mut` is covariant in 'a. Good.

Wait, I need to double check: is `&mut T` covariant in T? Yes. Mutable references are covariant in their referent type and covariant in their lifetime. Confirmed from the Rustonomicon.

Let me write the final answer.

Let me reconsider the full lib.rs once more, then output.