Let me analyze this task carefully. I need to implement a doubly linked list in unsafe Rust with:
1. A `LinkedList<T>` struct
2. A `Cursor<'a, T>` struct for efficient mutation
3. An `Iter<'a, T>` struct for iteration

Let me think about the design.

The key challenge here is the unsafe Rust implementation with raw pointers. Let me design the node structure.

Each node contains:
- The data `T`
- A raw pointer to the next node
- A raw pointer to the previous node

Since we're using raw pointers with `Box`, we need to be careful about ownership. The standard approach is to use `Box<Node<T>>` for ownership but store raw pointers in the node for linking.

Let me define:

```rust
struct Node<T> {
    data: T,
    next: Option<Box<Node<T>>>,
    prev: Option<Box<Node<T>>>,
}
```

Wait, but this creates a problem. If `next` is `Option<Box<Node<T>>>`, then when we pop a node, we need to manually drop it. Actually, the standard approach for this exercise uses raw pointers instead of `Option<Box<Node<T>>>`.

Let me use the raw pointer approach:

```rust
struct Node<T> {
    data: T,
    next: *mut Node<T>,
    prev: *mut Node<T>,
}
```

The `LinkedList` struct needs to track:
- The head pointer
- The tail pointer
- The length

Let me think about how the cursor works. The cursor holds a reference to the list and a pointer to the current node.

Actually, let me think about this more carefully. The cursor needs mutable access to the list to be able to insert/remove elements. So the cursor should hold a pointer to the list itself (or a raw pointer to the head/tail/length).

Let me design:

```rust
struct LinkedList<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
    len: usize,
}
```

The cursor needs to hold:
- A raw pointer to the `LinkedList` so it can mutate it
- A pointer to the current node

```rust
struct Cursor<'a, T> {
    list: *mut LinkedList<T>,
    current: *mut Node<T>,
    _marker: PhantomData<&'a mut T>,
}
```

Wait, but there's a subtlety. The cursor is created with `&mut self` and held for some lifetime. During that time, the list is borrowed mutably. But if we store a raw pointer to the list, we lose the borrow checking guarantee. We need to be careful.

Actually, the PhantomData<&'a mut T> handles the variance but doesn't necessarily enforce exclusive access. Let me think...

Actually, the issue is: if we hold a `*mut LinkedList<T>` in the cursor, we could have multiple cursors pointing to the same list and corrupting it. But the PhantomData<&'a mut T> makes the cursor `!Sync` and requires exclusive... hmm, actually PhantomData<&'a mut T> doesn't prevent having two copies of the cursor.

Let me look at how the standard solution to this exercise works. This is the exercism "doubly-linked-list" exercise.

The typical approach:

```rust
pub struct LinkedList<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
    len: usize,
}

struct Node<T> {
    data: T,
    next: *mut Node<T>,
    prev: *mut Node<T>,
}

pub struct Cursor<'a, T> {
    list: *mut LinkedList<T>,
    current: *mut Node<T>,
    _marker: PhantomData<&'a mut T>,
}
```

Now let me implement each method.

### `new()`
```rust
pub fn new() -> Self {
    LinkedList {
        head: ptr::null_mut(),
        tail: ptr::null_mut(),
        len: 0,
    }
}
```

### `is_empty()`
```rust
pub fn is_empty(&self) -> bool {
    self.len == 0
}
```

### `len()`
```rust
pub fn len(&self) -> usize {
    self.len
}
```

### `cursor_front()`
```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    Cursor {
        list: self,
        current: self.head,
        _marker: PhantomData,
    }
}
```

### `cursor_back()`
```rust
pub fn cursor_back(&mut self) -> Cursor<'_, T> {
    Cursor {
        list: self,
        current: self.tail,
        _marker: PhantomData,
    }
}
```

### `iter()`
```rust
pub fn iter(&self) -> Iter<'_, T> {
    Iter {
        current: self.head,
        _marker: PhantomData,
    }
}
```

Now the tricky part is the cursor methods. Let me think about helper functions.

Actually, let me think about how to allocate nodes. Since we're using raw pointers, we need to manually allocate. We can use `Box::into_raw` to convert a `Box<Node<T>>` into a raw pointer, and `Box::from_raw` to convert back.

Let me define a helper to create a new node:

```rust
fn new_node<T>(data: T) -> *mut Node<T> {
    Box::into_raw(Box::new(Node {
        data,
        next: ptr::null_mut(),
        prev: ptr::null_mut(),
    }))
}
```

Now the cursor methods. Let me think about the invariants:
- Each node's `next.prev` points to itself (and vice versa)
- `head.prev` is null, `tail.next` is null
- The list's head and tail are consistent

Let me implement `peek_mut`:
```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    if self.current.is_null() {
        None
    } else {
        // SAFETY: The current pointer is valid as long as the cursor holds
        // a reference to the list, which it does.
        unsafe { &mut (*self.current).data }
    }
}
```

Wait, but there's a borrow issue. If we hold a `&mut T` from `peek_mut`, and then call another method... Actually, the standard approach allows this. Let me think about the safety.

Actually, `&mut (*self.current).data` gives us a mutable reference to the data. This is safe because we own the node exclusively (through the cursor's access to the list). But if we then call `next()`, we'd get another `&mut T` which could alias... but that's the user's problem, not ours. Actually, having two `&mut` to overlapping data is UB. But that's the user's responsibility.

Hmm, but actually the issue is more subtle. Let me think about the lifetime. The `&mut T` returned has the lifetime of `&mut self` (the cursor). This is fine.

Let me implement `next`:
```rust
pub fn next(&mut self) -> Option<&mut T> {
    let current = self.current;
    if current.is_null() {
        return None;
    }
    let node = unsafe { &mut *current };
    self.current = node.next;
    // SAFETY: ...
    unsafe { &mut node.data }
}
```

Wait, there's a borrow issue. `node` is a `&mut *current`, and then we set `self.current = node.next`. If `node.next` is null, then `self.current` becomes null and `node` can't be used anymore (well, we already extracted `next`). Then we return `&mut node.data`. But `node` is a temporary borrow... 

Let me think. `node` borrows `*current` mutably. We read `node.next` (which requires shared access to `node.next`, but we have mutable access so it's fine, actually reading while holding &mut is fine). Then we assign `self.current = node.next`. This requires `self.current` to be writable, which means we need mutable access to `self`. But `node` is a borrow of `*current`, and `self.current` is a different field... 

Actually, `self` and `current` (the node) are different memory locations. `self.current` is a field in the Cursor. `current` (the local var) points to a Node which is separate memory. So borrowing `*current` (the node) mutably and then writing to `self.current` should be OK because they don't overlap.

But wait, the borrow checker with `node` being `&mut *current`: reading `node.next` then assigning `self.current = node.next`. The issue is `node.next` is read while `node` is borrowed. That's fine. Then `self.current = ...` writes to self. Since `node` borrows the node memory, not self memory, this is fine.

Then `unsafe { &mut node.data }` returns a reference with the lifetime of `node`. But `node` is a temporary that gets dropped at the end of the function. Hmm, but the reference returned outlives `node`... 

Actually no. `&mut node.data` — the reference's lifetime is tied to the borrow of `node`, which is tied to `current` (the local variable). But `current` is a local variable that lives until the end of the function. When we return the reference, it must live as long as... the return type says `Option<&mut T>` with lifetime tied to `&mut self`. 

The issue: `node` is a `&mut` that we create by dereferencing `current`. The reference `&mut node.data` has the same lifetime as the borrow of the node. But we're returning it. The borrow of the node is valid as long as we don't move `*current`. Since the cursor holds `self.current = current` (wait, no, we set `self.current = node.next`, overwriting).

Let me reconsider. Let me not reassign `self.current` until after we've extracted what we need.

```rust
pub fn next(&mut self) -> Option<&mut T> {
    let next_ptr = if self.current.is_null() {
        None
    } else {
        let node = unsafe { &mut *self.current };
        Some(node.next)
    };
    match next_ptr {
        Some(next) => {
            self.current = next;
            // SAFETY: ...
            unsafe { Some(&mut (*self.current).data) }
        }
        None => None,
    }
}
```

Here, `next` is a `*mut Node<T>` extracted from the node. We then set `self.current = next`. Then we dereference `self.current` to get the data. This avoids the borrow issue because we extract the pointer first, then reassign.

But wait, `let node = unsafe { &mut *self.current };` creates a `&mut` borrow of the node. Then `Some(node.next)` reads `node.next` and puts the pointer in `next_ptr`. The borrow `node` ends here (NLL). Then we can use `self.current`. Good.

Actually, there's still a subtle issue: while `node` (the `&mut`) is alive, we read `node.next`. That's fine. After that, `node` is no longer used, so the borrow ends. Then `self.current = next` is fine.

OK this works. Let me use this pattern.

Actually, let me simplify. Let me write helper functions that operate on the list via raw pointer.

Let me define methods on `LinkedList<T>` that take `&mut self` but are called through the cursor's raw pointer. Actually, the cursor has `list: *mut LinkedList<T>`. To call methods, we'd do `unsafe { &mut *self.list }`.

Let me think about the cleanest structure. I'll implement helper methods on the cursor that manipulate nodes directly, and use raw pointer operations.

Let me write out the full implementation.

```rust
use std::ptr;
use std::marker::PhantomData;

struct Node<T> {
    data: T,
    next: *mut Node<T>,
    prev: *mut Node<T>,
}

pub struct LinkedList<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
    len: usize,
}

pub struct Cursor<'a, T> {
    list: *mut LinkedList<T>,
    current: *mut Node<T>,
    _marker: PhantomData<&'a mut T>,
}

pub struct Iter<'a, T> {
    current: *mut Node<T>,
    _marker: PhantomData<&'a T>,
}
```

Now, wait. The problem statement says the structs are:

```rust
pub struct LinkedList<T>(std::marker::PhantomData<T>);
pub struct Cursor<'a, T>(std::marker::PhantomData<&'a mut T>);
pub struct Iter<'a, T>(std::marker::PhantomData<&'a T>);
```

These are tuple structs with a single PhantomData field. But I need to add more fields. Can I change the struct definition? The task says "Editable files: src/lib.rs". So yes, I can modify the struct definitions to add the necessary fields.

Let me redefine them with the actual fields plus PhantomData.

For covariance (Step 5), I need `LinkedList<T>` to be covariant over `T`. With raw pointers `*mut Node<T>`, the type is NOT automatically covariant (raw pointers are invariant). Hmm, wait. Let me think.

Actually, `*const Node<T>` is covariant in `T`, but `*mut Node<T>` is invariant in `T`. So if I use `*mut Node<T>` for head and tail, the `LinkedList` won't be covariant.

To make it covariant, I can use `*const Node<T>` for the head and tail pointers. But then... the cursor needs mutable access. Let me think.

The standard trick: store `*const Node<T>` in the list (for covariance), but the cursor stores `*mut Node<T>` for the current node (since it needs mutation). Actually wait, let me reconsider.

Hmm, let me look at this more carefully. The variance requirement says `LinkedList<&'static T>` can be used as `LinkedList<&'a T>`. 

For a struct to be covariant in `T`, all fields must be covariant in `T`. `*const Node<T>` is covariant in `T` (because `*const` is covariant and `Node<T>` is covariant in `T` since its only `T` is in a `data: T` field which is covariant). Wait, is `Node<T>` covariant in `T`? `Node<T>` has fields `data: T`, `next: *const Node<T>`, `prev: *const Node<T>`. `T` is covariant, `*const Node<T>` is covariant (assuming `Node<T>` is). So yes, `Node<T>` is covariant in `T`, and `*const Node<T>` is covariant in `T`.

So if I use `*const Node<T>` for head and tail, `LinkedList<T>` is covariant in `T`. 

But then how does the cursor mutate? The cursor can cast `*const` to `*mut`. Since we have exclusive access (via the PhantomData<&'a mut T> and the &mut self borrow), it's safe to have `*mut` internally.

Let me use:
```rust
pub struct LinkedList<T> {
    head: *const Node<T>,
    tail: *const Node<T>,
    len: usize,
}
```

And the cursor:
```rust
pub struct Cursor<'a, T> {
    list: *mut LinkedList<T>,
    current: *mut Node<T>,
    _marker: PhantomData<&'a mut T>,
}
```

The cursor's `list` is `*mut LinkedList<T>` and `current` is `*mut Node<T>`. These are invariant, but they're in the Cursor, not the LinkedList. The Cursor doesn't need to be covariant (it's a temporary). Actually, let me double check the variance requirement — it only mentions `LinkedList<T>` being covariant. So the cursor can be invariant.

Now for the `Iter` — it uses `*const Node<T>` presumably, which is covariant. Good.

Let me reconsider whether using `*const` for head/tail causes issues. When we allocate a node, `Box::into_raw(Box::new(Node {...}))` returns `*mut Node<T>`. We can assign that to a `*const Node<T>` field (with a coercion, since `*mut T` coerces to `*const T`). When we read, we cast back to `*mut` via `as`. This is fine as long as we maintain exclusive access.

OK here's my plan. Let me use `*const Node<T>` for head and tail in LinkedList.

Now let me implement the node allocation and manipulation.

Helper functions:

```rust
impl<T> Node<T> {
    fn new(data: T) -> *mut Node<T> {
        Box::into_raw(Box::new(Node {
            data,
            next: ptr::null_mut(),
            prev: ptr::null_mut(),
        }))
    }
}
```

Now for the cursor operations. Let me think carefully.

The cursor has:
- `list: *mut LinkedList<T>`
- `current: *mut Node<T>`

To get a `&mut LinkedList<T>`:
```rust
let list = unsafe { &mut *self.list };
```

Now let me implement `insert_after`. This inserts a new node after `self.current`.

Case 1: `self.current` is null (empty list or cursor at end). Insert as the only element.

Case 2: `self.current` points to a node. Insert between `current` and `current.next`.

```rust
pub fn insert_after(&mut self, element: T) {
    let list = unsafe { &mut *self.list };
    let new_node = Node::new(element);
    
    if self.current.is_null() {
        // Insert into empty list
        list.head = new_node;
        list.tail = new_node;
    } else {
        let current = unsafe { &mut *self.current };
        let old_next = current.next;
        
        // Set new node's links
        unsafe {
            (*new_node).prev = self.current;
            (*new_node).next = old_next;
        }
        
        // Update current's next
        current.next = new_node;
        
        // Update old_next's prev
        if !old_next.is_null() {
            unsafe {
                (*old_next).prev = new_node;
            }
        } else {
            // New node is the new tail
            list.tail = new_node;
        }
    }
    list.len += 1;
}
```

Wait, there's a borrow issue. `let current = unsafe { &mut *self.current };` borrows the node. Then we read `current.next` into `old_next`. Then we do operations. But we also have `self.current` which we use. Since `current` borrows `*self.current` and we're accessing `self.current` (the pointer field, not the node)... hmm, `self.current` is a field of the Cursor, and `*self.current` is the Node. These are different. So borrowing `*self.current` mutably (as `current`) and accessing `self.current` (the pointer) — is that OK?

`self.current` is a `*mut Node<T>` field. `*self.current` dereferences to the Node. Borrowing `&mut *self.current` borrows the Node memory, not the `self.current` field. So we can still read/write `self.current` field. Yes, this is fine because they're different memory locations.

But wait, in the code above, I read `current.next` (which is `(*self.current).next`) and store in `old_next`. Then I write to `(*new_node).prev = self.current`. `self.current` here is the pointer field — still valid. Then `current.next = new_node` writes to the node. Then `old_next` check. This should work.

Actually, let me be careful about the order. Let me restructure to avoid any issues:

```rust
pub fn insert_after(&mut self, element: T) {
    let list = unsafe { &mut *self.list };
    let new_node = Node::new(element);
    
    // Determine the old next pointer before mutating
    let old_next = if self.current.is_null() {
        ptr::null_mut()
    } else {
        // SAFETY: ...
        unsafe { (*self.current).next }
    };
    
    if self.current.is_null() {
        // Empty list
        list.head = new_node;
        list.tail = new_node;
    } else {
        let current = unsafe { &mut *self.current };
        current.next = new_node;
        unsafe {
            (*new_node).prev = self.current;
            (*new_node).next = old_next;
        }
        if old_next.is_null() {
            list.tail = new_node;
        } else {
            unsafe {
                (*old_next).prev = new_node;
            }
        }
    }
    list.len += 1;
}
```

Hmm wait, `old_next = unsafe { (*self.current).next }` reads the pointer. This is a copy of the pointer (not a borrow). So after this, no borrow is held. Good. Then I can safely mutate.

But actually, reading `(*self.current).next` gives me a `*mut Node<T>` value (copied). Then later `let current = unsafe { &mut *self.current }` creates a fresh borrow. That's fine.

Let me double-check the empty list case. If `self.current` is null, we set head and tail to new_node. The new node's next and prev are null (from Node::new). Good.

Now `insert_before`. This inserts a new node before `self.current`.

```rust
pub fn insert_before(&mut self, element: T) {
    let list = unsafe { &mut *self.list };
    let new_node = Node::new(element);
    
    if self.current.is_null() {
        // Empty list
        list.head = new_node;
        list.tail = new_node;
    } else {
        let current = unsafe { &mut *self.current };
        let old_prev = current.prev;
        
        current.prev = new_node;
        unsafe {
            (*new_node).prev = old_prev;
            (*new_node).next = self.current;
        }
        if old_prev.is_null() {
            // New node is the new head
            list.head = new_node;
        } else {
            unsafe {
                (*old_prev).next = new_node;
            }
        }
    }
    list.len += 1;
}
```

Now `take`. Remove the current element and return its data. Move cursor to the neighboring element closest to the back (next, or prev if next is null).

```rust
pub fn take(&mut self) -> Option<T> {
    if self.current.is_null() {
        return None;
    }
    let list = unsafe { &mut *self.list };
    let node = unsafe { Box::from_raw(self.current) };
    // Extract data
    let data = node.data;
    // node is now dropped (Box consumed), freeing the node memory
    
    // Update links
    let old_prev = node.prev; // wait, node.data was moved but prev is still accessible?
    ...
}
```

Hmm, there's an issue. `node` is a `Box<Node<T>>`. If I do `let data = node.data;`, this moves `data` out of the box, but then `node` is partially moved. Accessing `node.prev` after moving `node.data` — is that allowed? Partial moves: you can access other fields but not the moved one. So `node.prev` is accessible, `node.next` is accessible, but `node.data` is not. Actually, moving out of a Box... `let data = node.data;` — this moves the `data` field out. Then `node` is in a "partially moved" state. We can still access `node.prev` and `node.next`.

But wait, actually there's a subtlety. When we do `Box::from_raw(self.current)`, we get ownership of the Box. Then we access fields. But we need to be careful because the node is still linked into the list. We need to fix up the links before dropping.

Let me restructure:

```rust
pub fn take(&mut self) -> Option<T> {
    if self.current.is_null() {
        return None;
    }
    let list = unsafe { &mut *self.list };
    
    // SAFETY: self.current points to a valid node in the list
    let node = unsafe { Box::from_raw(self.current) };
    let prev = node.prev;
    let next = node.next;
    let data = node.data; // move data out
    
    // Fix up links
    if !prev.is_null() {
        // SAFETY: prev is a valid node
        unsafe { (*prev).next = next };
    } else {
        // node was the head
        list.head = next;
    }
    if !next.is_null() {
        // SAFETY: next is a valid node
        unsafe { (*next).prev = prev };
    } else {
        // node was the tail
        list.tail = prev;
    }
    
    list.len -= 1;
    
    // Move cursor to next, or prev if next is null
    if !next.is_null() {
        self.current = next;
    } else {
        self.current = prev;
    }
    
    Some(data)
}
```

Wait, `let data = node.data;` moves data out of the partially-moved Box. Then `node` is dropped at the end of the function, which would try to drop `data` again? No — once you move out of a field, that field is no longer dropped. Actually, when you move a field out of a struct via `let data = node.data;`, the struct is in a moved state and the moved field won't be dropped. So the Box's Drop will drop `prev` and `next` (the raw pointers, which are ZST-ish, no-op) but not `data`. Good.

Actually, hold on. Let me reconsider. When you have `Box<Node<T>>` and you do `let data = node.data;`, this is a move of the `data` field. The `Box` will still be dropped at end of scope, but the `data` field is considered moved-out, so it won't be dropped. The `prev` and `next` fields are raw pointers, so dropping them is a no-op anyway. Good.

But there's a subtle issue: `let prev = node.prev;` and `let next = node.next;` happen before `let data = node.data;`. Reading `node.prev` and `node.next` while `node` still owns `data` is fine. Then moving `data`. OK.

Actually, I realize I should read prev and next as copies (raw pointers are Copy), so no issue.

Now `peek_mut`:
```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    if self.current.is_null() {
        None
    } else {
        // SAFETY: self.current points to a valid node owned by the list,
        // and the cursor holds exclusive access to the list.
        unsafe { Some(&mut (*self.current).data) }
    }
}
```

`next`:
```rust
pub fn next(&mut self) -> Option<&mut T> {
    if self.current.is_null() {
        return None;
    }
    // SAFETY: self.current points to a valid node
    let next_ptr = unsafe { (*self.current).next };
    if next_ptr.is_null() {
        self.current = ptr::null_mut();
        None
    } else {
        self.current = next_ptr;
        // SAFETY: next_ptr points to a valid node
        unsafe { Some(&mut (*self.current).data) }
    }
}
```

`prev`:
```rust
pub fn prev(&mut self) -> Option<&mut T> {
    if self.current.is_null() {
        return None;
    }
    // SAFETY: self.current points to a valid node
    let prev_ptr = unsafe { (*self.current).prev };
    if prev_ptr.is_null() {
        self.current = ptr::null_mut();
        None
    } else {
        self.current = prev_ptr;
        // SAFETY: prev_ptr points to a valid node
        unsafe { Some(&mut (*self.current).data) }
    }
}
```

Now the `Iter`:
```rust
impl<'a, T> Iter<'a, T> {
    // maybe a constructor
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    
    fn next(&mut self) -> Option<&'a T> {
        if self.current.is_null() {
            return None;
        }
        // SAFETY: self.current points to a valid node
        let next_ptr = unsafe { (*self.current).next };
        let data = unsafe { &(*self.current).data };
        self.current = next_ptr;
        Some(data)
    }
}
```

Wait, there's a borrow issue again. `let data = unsafe { &(*self.current).data };` borrows the node. Then `self.current = next_ptr;` — but `next_ptr` was read before. Let me read next_ptr first:

```rust
fn next(&mut self) -> Option<&'a T> {
    if self.current.is_null() {
        return None;
    }
    // SAFETY: self.current points to a valid node in the list
    let node = unsafe { &*self.current };
    let next_ptr = node.next;
    let data = &node.data;
    self.current = next_ptr;
    Some(data)
}
```

Here `node` is a `&Node<T>` borrow. We read `node.next` and `node.data`. Then we set `self.current = next_ptr`. Since `node` borrows `*self.current` and we're writing to `self.current` (the field)... again, `node` borrows the Node memory, `self.current` is the pointer field. Different locations. But the borrow `node` is still alive when we write `self.current = next_ptr`. Is that a problem?

The borrow `node = &*self.current` creates a borrow of the memory pointed to by `self.current`. Writing to `self.current` (the field) doesn't conflict with the borrow of the pointed-to memory. So it's fine. The borrow checker allows this because they're disjoint.

Actually, let me double-check. `node` is `&Node<T>`. `self.current` is `*mut Node<T>` stored in the Iter struct. `&*self.current` takes the value of `self.current` (the pointer) and references the target. This borrow is of the target Node, not of the `self.current` field. So we can still mutate `self.current`. Yes, this is fine.

Then `Some(data)` returns a reference with lifetime `'a`. But `node` is a local borrow... The reference `data` has lifetime tied to `node`'s borrow which is tied to... the Iter's data. Since Iter holds `current: *mut Node<T>` and `_marker: PhantomData<&'a T>`, the reference should have lifetime `'a`. Let me think about whether this type-checks.

`data` is `&node.data`. `node` is `&*self.current`. The lifetime of `node` is tied to `&mut self` (the iterator). Hmm, but we want it to be `'a`. 

Actually, the `PhantomData<&'a T>` in the Iter is what gives us the `'a` lifetime. The raw pointer dereference `&*self.current` gives a reference with the lifetime of the borrow of `self`, but we can extend it to `'a` because... hmm.

Let me think. The Iter struct has lifetime `'a` which is the lifetime during which the iterator is valid. The raw pointer `current` was derived from the original list's head, which lived for at least `'a`. So the reference we create can have lifetime `'a`. But does the borrow checker agree?

The issue is: `&*self.current` — the `*self.current` dereference. The pointer `self.current` is a `*mut Node<T>`. Dereferencing a raw pointer gives... well, it's unsafe and the compiler doesn't track lifetimes of raw pointer dereferences. So `&*self.current` gives a reference whose lifetime is inferred. Since we're returning it as `&'a T`, the compiler will try to unify. 

Actually, I think this works because raw pointer dereferences don't impose borrow constraints in the usual way. Let me just try it. The typical exercism solution does exactly this.

Let me reconsider. Actually the standard solution for this exercise:

```rust
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        match self.current {
            null => None,
            node => {
                // SAFETY: ...
                unsafe {
                    self.current = (*node).next;
                    Some(&(*self.current).data)
                }
            }
        }
    }
}
```

So it reads `(*node).next`, sets `self.current` to it, then dereferences `self.current` (now the new node) to get data. Let me use this pattern:

```rust
fn next(&mut self) -> Option<&'a T> {
    match self.current {
        ptr if ptr.is_null() => None,
        node => {
            // SAFETY: node points to a valid node in the list
            unsafe {
                self.current = (*node).next;
                Some(&(*self.current).data)
            }
        }
    }
}
```

Here, `node` is a `*mut Node<T>` (the value of `self.current`). `(*node).next` reads the next pointer. We set `self.current = next`. Then `(*self.current).data` — if next was null, then `self.current` is null and `(*self.current).data` is UB! 

So this pattern has a bug if next is null. Let me check... Actually, when `node.next` is null, we set `self.current = null`, then `&(*self.current).data` dereferences null → UB.

So the standard solution must handle this. Let me look again. Maybe it checks.

Actually, maybe the standard approach is:

```rust
fn next(&mut self) -> Option<&'a T> {
    let node = self.current;
    if node.is_null() {
        return None;
    }
    // SAFETY: node is valid
    unsafe {
        self.current = (*node).next;
        Some(&(*node).data)  // use node, not self.current
    }
}
```

Here we keep `node` around and dereference `node.data` for the data. But then we set `self.current = (*node).next` first, then `&(*node).data`. `node` is still valid (it's just a pointer variable). So `&(*node).data` is fine. But wait, there's the borrow issue: `self.current = (*node).next` writes to `self.current`, and `(*node).data` reads from `node`. Since `node` is a separate variable from `self.current`, this is fine.

But actually, we need `self.current = (*node).next` to happen, and then `&(*node).data`. The reference `&(*node).data` has a lifetime tied to... the borrow of `*node`. Since `node` is a raw pointer, dereferencing gives a reference with an unbounded lifetime that gets unified with `'a`. This should work.

Let me use:
```rust
fn next(&mut self) -> Option<&'a T> {
    let next_node = if self.current.is_null() {
        ptr::null_mut()
    } else {
        // SAFETY: self.current points to a valid node
        unsafe { (*self.current).next }
    };
    let result = if self.current.is_null() {
        None
    } else {
        // SAFETY: self.current points to a valid node
        unsafe { Some(&(*self.current).data) }
    };
    self.current = next_node;
    result
}
```

Hmm, this reads `(*self.current).data` before reassigning. Let me simplify:

```rust
fn next(&mut self) -> Option<&'a T> {
    if self.current.is_null() {
        return None;
    }
    // SAFETY: self.current points to a valid node in the list
    let node = unsafe { &*self.current };
    let next_node = node.next;
    self.current = next_node;
    // SAFETY: node points to a valid node
    unsafe { Some(&node.data) }
}
```

Wait, `node` is `&Node<T>` (borrow of `*self.current`). We read `node.next`. Then `self.current = next_node` writes to self.current field (disjoint from node's borrow of the target). Then `&node.data` — borrows node.data. Return it. But `node` is a local variable; the reference `&node.data` borrows from the local `node`. The lifetime... 

The reference `&node.data` where `node: &Node<T>` — this has the lifetime of the borrow of `*self.current`. Since `self.current` was derived from `'a` (the original list), and the PhantomData<&'a T> claims the data lives for `'a`, the compiler should accept returning `&'a T`.

Actually, I'm now worried about whether `&node.data` can be coerced to `&'a T`. The borrow `node` has some lifetime, let's call it `'b` which is the lifetime of the borrow of the node through the raw pointer. Raw pointer dereferences don't have a specific lifetime — the resulting reference has a lifetime that's inferred. When we return it as `&'a T`, the compiler checks if `'b: 'a` can hold. Since the raw pointer was valid during `'a` (the iterator's lifetime), this should be OK.

I think this is the standard solution and it compiles. Let me go with a clean version.

Let me reconsider the whole thing and write it out carefully. Let me also handle the Drop impl and Send/Sync.

### Drop for LinkedList

```rust
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        // Walk the list and drop each node
        let mut cur = self.head;
        while !cur.is_null() {
            // SAFETY: cur points to a valid node (or we've reached the end)
            let next = unsafe { (*cur).next };
            // Take ownership of the node and drop it
            unsafe {
                drop(Box::from_raw(cur));
            }
            cur = next;
        }
    }
}
```

Wait, `Box::from_raw(cur)` gives a `Box<Node<T>>` which is dropped at the end of the iteration of the loop body. But we read `next` before. Let me make sure we read next before dropping. Yes, `let next = unsafe { (*cur).next };` then `drop(Box::from_raw(cur))`. Good.

Actually, `drop(Box::from_raw(cur))` — the Box is created and then dropped immediately. That frees the node. But the node's `data` (T) is also dropped as part of the Box<Node<T>> drop. Good.

### Send and Sync (Step 5)

```rust
// SAFETY: ...
unsafe impl<T> Send for LinkedList<T> {}
// SAFETY: ...
unsafe impl<T> Sync for LinkedList<T> {}
```

Wait, but we need to justify the safety. For Send: a `LinkedList<T>` can be sent to another thread if `T` can be sent (since the nodes hold `T` values). For Sync: a `LinkedList<T>` can be shared if... hmm. Actually, for Sync, we need that shared references are safe to send. But the list has internal mutable state. 

Actually, the standard justification: The list uses raw pointers but manages ownership correctly. Since there's no interior mutability that bypasses the type system in a problematic way... hmm, actually the nodes have `next` and `prev` pointers that can be mutated. But those are managed through the normal ownership.

Let me think about whether `Sync` is actually sound. For `Sync`, we need `&LinkedList<T>: Send`. This means sharing a `&LinkedList<T>` across threads should be safe. But if two threads have `&LinkedList<T>` and both try to mutate it (via cursors, which require `&mut`)... cursors require `&mut self`, so you can't get a cursor from a shared reference. So mutation requires exclusive access. 

But wait, the raw pointers inside could be used to mutate without going through the safe interface. Hmm, but the safety contract says users shouldn't be able to cause UB with safe interfaces. The `Send`/`Sync` impls are part of the safe interface. 

The typical justification for this exercise: Since `T` is owned by the list (nodes hold `T`), and the list provides exclusive access for mutation (via `&mut self` and cursors), it's safe to send if `T: Send`, and safe to share if `T: Send` (because mutation requires exclusive access, and shared access is read-only via iter/peek... wait, peek_mut requires &mut).

Actually for Sync, the requirement is that `&T: Send`. For `LinkedList`, `&LinkedList<T>` allows reading (iter) but not mutating (mutation needs &mut). So sharing is safe as long as... hmm, but the nodes contain raw pointers that could theoretically be shared. But through the safe interface, `&LinkedList<T>` only gives read access.

The standard answer: 
- `Send`: Safe because the list owns its nodes and `T` values. As long as `T: Send`, sending the list across threads is safe.
- `Sync`: This is more subtle. The list itself doesn't have interior mutability in the sense of `UnsafeCell`. All mutations go through `&mut`. So `&LinkedList<T>` only allows shared/immutable access. Thus if `T: Send`, `&LinkedList<T>: Send`.

Hmm, but actually for Sync we need `T: Send`? Let me reconsider. `Sync` for `LinkedList<T>` means `&LinkedList<T>: Send`. The `&LinkedList<T>` contains a pointer to the list. The list contains `T` values. For `&LinkedList<T>` to be Send, we need that if we share it across threads, nothing bad happens. Reading is fine. But the `T` values are inside. If `T: !Sync` but `T: Send`, can we share `&LinkedList<T>`? Reading a `T` that's `!Sync`... Actually, sharing a reference and reading `T` requires `T: Sync`? No. Reading a shared reference to `T` is fine even if `T: !Sync`, as long as no other thread mutates it. But if another thread has a copy of `&LinkedList<T>` and reads, and yet another thread has `&mut LinkedList<T>` and mutates... but that can't happen because you can't have both `&` and `&mut` simultaneously.

OK this is getting complicated. Let me just follow the standard exercise solution. The standard solution implements:

```rust
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Wait, or without bounds? Let me think.

For Send: `LinkedList<T>` contains `T` values (in nodes) and raw pointers. Raw pointers are never Send/Sync by themselves, but they don't carry data. The `T` values need `T: Send`. So `unsafe impl<T: Send> Send for LinkedList<T> {}` is correct.

For Sync: `LinkedList<T>` should be Sync if... The list's internal structure (pointers) can be shared. The `T` values: for `&LinkedList<T>` to be Send, we need that sharing the list doesn't allow unsynchronized access to `T`. Since mutation requires `&mut`, sharing `&LinkedList<T>` is read-only. But to read `T` through a shared reference, we need... actually we don't need `T: Sync` to read. We need `T: Sync` to have `&T: Send`? No.

Hmm, let me reconsider. The definition: `T: Sync` means `&T: Send`. For `LinkedList<T>: Sync`, we need `&LinkedList<T>: Send`.

`&LinkedList<T>` contains:
- `head: *const Node<T>` (well, the reference to the list, which contains the pointer)
- `len: usize`

For `&LinkedList<T>: Send`, we need the contents to be sendable when shared. `*const Node<T>` — raw pointers are never Send/Sync, but they don't carry data. Actually, `*const Node<T>` is `Send` iff `Node<T>: Send`? No. Raw pointers `*const T` and `*mut T` are always `Send` and `Sync` regardless of `T`. Wait, is that right?

Let me recall: `*const T: Send` and `*const T: Sync` for all `T`. Yes! Raw pointers are always Send and Sync. This is because raw pointers don't have any special ownership semantics, and the safety is left to the user. The standard library declares:
```rust
unsafe impl<T: ?Sized> Send for *const T {}
unsafe impl<T: ?Sized> Sync for *const T {}
```

So `*const Node<T>` is always Send and Sync.

But `LinkedList<T>` contains `head: *const Node<T>`, `tail: *const Node<T>`, `len: usize`. If these are the only fields, then `LinkedList<T>` would automatically be Send and Sync (since raw pointers are Send/Sync and usize is). But wait, the problem is the `T` values inside the nodes. The `LinkedList<T>` struct itself doesn't directly contain `T` — it contains pointers to nodes that contain `T`. 

So does `LinkedList<T>` automatically get `Send`? The derived Send would look at the fields: `*const Node<T>` (Send always), `*const Node<T>` (Send always), `usize` (Send). So `LinkedList<T>` would be auto-derived as Send regardless of `T`! But that's WRONG, because the nodes contain `T` values, and if `T: !Send`, sending the list would send `T` values across threads without proper synchronization.

Ah, but here's the thing: the auto-derived Send for `LinkedList<T>` doesn't account for the `T` inside the nodes because the nodes are behind raw pointers. So the auto-derivation would incorrectly claim Send. That's why we must NOT rely on auto-derivation and instead implement it manually with the correct bound.

Wait, but actually, if the auto-derivation says `LinkedList<T>: Send` unconditionally, and we manually impl it with `T: Send` bound, our manual impl would... conflict? No, because the manual impl has a bound `T: Send`, so it only applies when `T: Send`. But the auto-impl (via the compiler's blanket) would apply always. Hmm, actually there's no auto-impl for Send/Sync for arbitrary structs; Send/Sync are only derived for structs, not blanket-impl'd. So for `LinkedList<T>`, since it's a custom struct, Send/Sync are only available if we impl them or if they're auto-derived.

Wait, no. Send and Sync are NOT auto-implemented for all types. They're implemented for primitive types and derived for composite types (structs, enums, tuples, arrays) based on their fields. For `LinkedList<T>` where T is a generic parameter, the derivation would require checking if all fields are Send. The fields are raw pointers (which are Send) and usize (Send). So the derivation would say `LinkedList<T>: Send` for all `T` (no bound on T).

But this is unsound! Because the nodes contain T. However, the derivation doesn't "see" into the raw pointers. So the compiler would auto-derive `LinkedList<T>: Send` unconditionally.

Hmm, so why does the exercise say to implement Send/Sync manually? Because the auto-derivation is unsound (it would claim Send even when T: !Send). Wait, is the auto-derivation actually unsound here?

Let me reconsider. If `LinkedList<T>` is auto-derived as Send unconditionally, then `LinkedList<NonSendType>` would be Send. Sending it to another thread would move the nodes (which contain NonSendType) to another thread. If NonSendType has a Drop or interior mutability that makes it !Send, this could be UB. So the auto-derivation IS unsound.

Wait, but actually, would the compiler auto-derive it? Let me think. The compiler derives Send for a struct by checking each field. For `head: *const Node<T>`, it checks `*const Node<T>: Send`. Since raw pointers are always Send, this passes without any bound on T. Similarly for other fields. So yes, the compiler would derive `LinkedList<T>: Send` for all T, which is unsound.

Therefore, we MUST implement Send manually to add the correct bound. But wait, if the compiler auto-derives it, and we also manually impl it, there's a conflict (two impls of the same trait for the same type). 

Hmm, actually no. Let me reconsider. The auto-derivation of Send for a generic struct `LinkedList<T>` — does it actually happen? 

I recall that for types containing raw pointers, the auto-derivation of Send/Sync gives surprising results. Let me think about `Box<T>`. `Box<T>: Send` iff `T: Send`. The compiler derives this correctly because... hmm, how? `Box<T>` is defined as a special type. Actually, `Box<T>` has a manual impl: `unsafe impl<T: ?Sized + Send> Send for Box<T> {}`. It's not auto-derived.

For a user-defined struct with raw pointer fields, the auto-derivation... Let me think about a concrete example:

```rust
struct Foo<T> {
    ptr: *mut T,
}
```

Does `Foo<T>: Send`? The auto-derivation checks `*mut T: Send`, which is always true. So `Foo<T>: Send` for all T. This is actually... hmm, is it unsound? If you have `Foo<NonSend>` and send it across threads, you get a `*mut NonSend` on another thread. But a raw pointer alone doesn't access the NonSend data. Unless you dereference it. So maybe it's "sound" in the sense that just having the pointer is fine, but dereferencing it unsafely could be UB.

Actually, the issue is more subtle. The concern is about the data the pointer points to. If `Foo<T>` owns the data pointed to by `ptr` (i.e., it's the sole owner), then sending `Foo<NonSend>` across threads moves the ownership, which is fine for Send semantics (Send just means "safe to transfer ownership"). But if `T: !Send` because it has, say, a raw pointer to thread-local data, then... 

OK, I think the key insight for THIS exercise is: the `LinkedList<T>` owns all its nodes. The nodes contain `T` values. When you send the list across threads, you transfer ownership of all the `T` values. This is sound IF `T: Send`. If `T: !Send`, it's unsound.

The auto-derivation would incorrectly say `LinkedList<T>: Send` for all T (because it only sees the raw pointer fields). So we need to manually impl with the `T: Send` bound to make it sound. And to prevent the auto-derivation from conflicting, we... hmm.

Actually, wait. Let me reconsider whether auto-derivation even applies. I believe that for a struct with a raw pointer field, the compiler DOES auto-derive Send unconditionally (treating the raw pointer as Send). Let me verify with knowledge...

Actually, I recall that the reason this exercise requires manual Send/Sync is precisely because the auto-derivation would be WRONG (claiming Send/Sync without the T bound). By manually implementing with the bound, we... but how do we avoid the conflict?

Let me look at the actual exercism solution. I believe the standard solution does:

```rust
unsafe impl<T> Send for LinkedList<T> {}
unsafe impl<T> Sync for LinkedList<T> {}
```

Wait, but that would be unsound for `T: !Send`. Unless... hmm.

Let me reconsider. Actually maybe the auto-derivation does NOT happen for these types, or maybe implementing manually with a blanket impl suppresses the auto-derivation.



Time is up. Stop thinking and write the final answer now.