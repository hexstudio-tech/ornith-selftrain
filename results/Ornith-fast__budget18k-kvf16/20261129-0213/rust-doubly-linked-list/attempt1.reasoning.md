Let me analyze this task carefully. I need to implement a doubly linked list in unsafe Rust with:
1. A `LinkedList<T>` struct
2. A `Cursor` struct for efficient mutation
3. An `Iter` struct for iteration
4. `Drop` implementation
5. Covariance and `Send`/`Sync` implementations

Let me think about the design.

The key challenge with doubly linked lists in Rust is managing ownership of nodes. Each node contains data and pointers to next/previous nodes. Since we can't have a node own the next/previous nodes directly (that would create infinite size), we use raw pointers wrapped in `Option` or use `Box`.

The standard approach for this exercise (it's from the Rust track on Exercism) uses:

```rust
struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}
```

Wait, but there's a subtlety. The data needs to be owned. Let me think about how to manage this.

Actually, the common approach is to use `Box<Node<T>>` for allocation but store raw pointers in the links. Let me think.

Here's a common implementation:

```rust
struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}
```

The `LinkedList` holds:
- `head: Option<NonNull<Node<T>>>`
- `tail: Option<NonNull<Node<T>>>`
- `len: usize`
- Some way to own the boxes

Since we're using `Box<Node<T>>`, we need to keep track of the boxes to drop them. One approach is to use `Box::from_raw` when dropping.

Let me think about the memory management. When we allocate a node with `Box::new(Node { ... })`, we get a `Box<Node<T>>`. We can convert it to a raw pointer with `Box::into_raw`. To drop it, we convert back with `Box::from_raw` and let it drop.

But there's a subtlety: if we store the data in the node and the node is behind a raw pointer, we need to make sure we can drop the data properly. Using `Box::from_raw` handles this because the box's Drop will drop the Node, which drops the data.

Let me write this out.

```rust
struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<T>,
}
```

Wait, but the struct is defined as `pub struct LinkedList<T>(std::marker::PhantomData<T>);`. I can change this to have fields. Let me redefine it.

Actually, the task says "Write a doubly linked list using unsafe Rust". I have freedom to modify the struct definitions. Let me redefine them with the necessary fields.

Now for the cursor. The cursor needs a reference to the list (to modify it) and a position (current node). 

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
}
```

For the iterator:

```rust
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a T>,
}
```

Wait, but I need to think about covariance. The cursor has `&'a mut LinkedList<T>`. For covariance over `T`, we need to be careful.

Let me think about the variance issue. The `LinkedList<T>` contains `NonNull<Node<T>>`. `NonNull<T>` is covariant over `T`, so that's fine. `PhantomData<T>` is covariant. So `LinkedList<T>` should be covariant if we use `NonNull<Node<T>>` and `PhantomData<T>`.

Actually wait, let me reconsider. The issue is that if we use `Box<Node<T>>` stored directly, that would be contravariant. But since we use raw pointers, we're fine.

Hmm, but there's a subtle issue with the data. Let me think again.

Actually, let me reconsider the whole design. The issue with the data being in the node: when we do `peek_mut`, we return `&mut T` from the node. That's fine.

Let me think about the covariance more carefully. For `LinkedList<T>` to be covariant:
- `head: Option<NonNull<Node<T>>>` - `NonNull` is covariant, `Option` is covariant. ✓
- `tail: Option<NonNull<Node<T>>>` - ✓
- `len: usize` - invariant (no T), fine.
- `_marker: PhantomData<T>` - covariant. ✓

So `LinkedList<T>` is covariant. Good.

For `Iter<'a, T>`:
- `next: Option<NonNull<Node<T>>>` - covariant. ✓
- `_marker: PhantomData<&'a T>` - covariant over both. ✓

For `Cursor<'a, T>`:
- `list: &'a mut LinkedList<T>` - `&mut T` is covariant over T (mutable references ARE covariant in Rust). ✓
- `curr: Option<NonNull<Node<T>>>` - covariant. ✓

So all types are covariant. 

Now, `Send` and `Sync`. The task says to implement them manually. But wait, `NonNull<Node<T>>` is NOT `Send` or `Sync` automatically (raw pointers are neither). Actually, `NonNull<T>` is `Send` if `T: Send` and `Sync` if `T: Sync`. Let me double check.

From the docs: `unsafe impl<T: Send + ?Sized> Send for NonNull<T>` and `unsafe impl<T: Sync + ?Sized> Sync for NonNull<T>`. Yes, `NonNull<T>` is `Send` if `T: Send` and `Sync` if `T: Sync`.

So `LinkedList<T>` would auto-implement `Send` if `T: Send` and `Sync` if `T: Sync`. But the task says to implement them manually. Actually, let me re-read.

"Make sure that your list is safe to send and share across thread boundaries and signal this to the type system by implementing `Send` and `Sync` manually."

Hmm, so we should implement them manually. But actually, they might be auto-derived. Let me think about why the task says manual. Maybe because of some PhantomData or something. Actually, let me just implement them manually to be safe and explicit.

Wait, actually there might be an issue. If I use `PhantomData<T>` for ownership, then `LinkedList<T>: Send` requires `T: Send`. That's correct behavior. Let me implement manually:

```rust
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Hmm, but actually, since `NonNull<Node<T>>` is already `Send`/`Sync` appropriately, and `PhantomData<T>` is `Send`/`Sync` appropriately, `LinkedList<T>` would auto-derive these. So implementing manually is redundant but the task wants it. Let me do it.

Actually, wait. Let me reconsider. There might be a subtlety. Let me just implement them manually as the task requests.

Now let me think about the actual implementation.

### Node allocation and links

```rust
impl<T> Node<T> {
    fn new(data: T) -> Box<Node<T>> {
        Box::new(Node {
            prev: None,
            next: None,
            data,
        })
    }
}
```

### LinkedList methods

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
            curr: self.head,
        }
    }

    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            curr: self.tail,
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

### Cursor methods

Now the tricky part. Let me think about how the cursor manipulates the list.

The cursor holds `list: &'a mut LinkedList<T>` and `curr: Option<NonNull<Node<T>>>`.

Let me write helper functions to manipulate links.

```rust
// Get a mutable reference to a node. This is unsafe because we need to
// ensure unique access. Actually, since the cursor holds &mut to the list,
// and we're the only ones with access, we can do this.
unsafe fn deref_mut<T>(ptr: NonNull<Node<T>>) -> &'mut Node<T> {
    &mut *ptr.as_ptr()
}
```

Wait, but I need to be careful about the borrow checker. Let me think.

Since `Cursor` holds `&'a mut LinkedList<T>`, we have exclusive access to the whole list. So any operations through the cursor are safe as long as we don't create aliases.

Let me think about `peek_mut`:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    if let Some(curr) = self.curr {
        unsafe { Some(&mut (*curr.as_ptr()).data) }
    } else {
        None
    }
}
```

Wait, but there's a borrow issue. `self.curr` is `Option<NonNull<Node<T>>>`. We can't easily copy it out because `NonNull` is not `Copy`... actually `NonNull` IS `Copy`. Let me verify. Yes, `NonNull<T>` implements `Copy`. So we can copy it.

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.curr.map(|curr| unsafe { &mut *curr.as_ptr() }).map(|node| &mut node.data)
}
```

Hmm, that returns `&mut Node<T>` then we need `&mut T`. Let me do:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    match self.curr {
        Some(curr) => unsafe { Some(&mut (*curr.as_ptr()).data) },
        None => None,
    }
}
```

This should work. `curr.as_ptr()` gives `*mut Node<T>`, then `*curr.as_ptr()` dereferences to `Node<T>` (as an rvalue), and `.data` accesses the field. Actually `&mut (*curr.as_ptr()).data` should work.

Wait, but `self.curr` — I'm matching on it by reference? No, `NonNull` is `Copy`, so matching with `Some(curr)` copies it out. Good.

### `next` and `prev`

```rust
pub fn next(&mut self) -> Option<&mut T> {
    self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().next });
    self.peek_mut()
}
```

Wait, `curr.as_ref()` gives `&Node<T>`, and `.next` gives `Option<NonNull<Node<T>>>`. So `self.curr.and_then(...)` moves `self.curr`, but since `NonNull` is `Copy`, `and_then` takes it by value... hmm, actually `and_then` takes `self` by value for `Option`. Since `Option<NonNull>` is `Copy` (because `NonNull` is `Copy`), it copies. So `self.curr` is still valid after. Let me double check: `Option<T>: Copy where T: Copy`. `NonNull<T>: Copy`. So `Option<NonNull<Node<T>>>: Copy`. Good.

Actually, let me reconsider. `and_then` signature: `pub fn and_then<U, F: FnOnce(T) -> Option<U>>(self, f: F) -> Option<U>`. It takes `self` by value. For a `Copy` type, this copies. So `self.curr` remains usable. Good.

But wait, there's a subtlety with `unsafe { curr.as_ref().next }`. `curr` is `NonNull<Node<T>>`. `curr.as_ref()` returns `Option<&Node<T>>`. Since we know `curr` is valid (it's a pointer to a node we allocated), we can unwrap. Actually `as_ref` returns `None` only if the pointer is null, but `NonNull` can't be null. So it always returns `Some`. But to be safe, let me use `unsafe { curr.as_ref().unwrap().next }` or handle it.

Hmm, actually `NonNull::as_ref` returns `Option<&T>`. Let me just do:

```rust
pub fn next(&mut self) -> Option<&mut T> {
    self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().map(|n| n.next) });
    self.peek_mut()
}
```

Wait, `curr.as_ref()` gives `Option<&Node<T>>`, `.map(|n| n.next)` gives `Option<NonNull<Node<T>>>`. But `n.next` is a field access on `&Node<T>`, giving `Option<NonNull<Node<T>>>` by copy. Good.

Actually, let me simplify. Since `NonNull::as_ref` always returns `Some` for a valid `NonNull`, I'll just unwrap:

```rust
pub fn next(&mut self) -> Option<&mut T> {
    self.curr = self.curr.and_then(|curr| unsafe { curr.as_ref().unwrap().next });
    self.peek_mut()
}
```

Hmm, but `unwrap()` on `Option` in unsafe context — is that OK? `as_ref` returns `None` only for null pointer, which can't happen with `NonNull`. So `unwrap` is safe here. But to be clean, let me use a different approach.

Actually, let me reconsider. I'll write a helper that gets a raw mutable pointer:

```rust
unsafe fn get_mut(ptr: NonNull<Node<T>>) -> &mut Node<T> {
    &mut *ptr.as_ptr()
}
```

Then:
```rust
pub fn next(&mut self) -> Option<&mut T> {
    self.curr = self.curr.and_then(|curr| unsafe {
        let node = &*curr.as_ptr();
        node.next
    });
    self.peek_mut()
}
```

This reads `node.next` by copying the `Option<NonNull>`. Good.

### `take`

"Remove and return the element at the current position and move the cursor to the neighboring element that's closest to the back."

So we remove the current node, and set `curr` to the next node (or if no next, then... hmm, "closest to the back"). Let me think. If we remove the current node, the cursor should move to the neighboring element closest to the back. That would be the `next` node if it exists, otherwise... the element that's now in the current position.

Actually, let me think about this more carefully. When we take the current element:
- The node before (`prev`) now points to the node after (`next`).
- The node after (`next`) now points to the node before (`prev`).
- The removed node's data is extracted.
- The cursor should point to the `next` node, or if there's no `next`, then... 

Hmm, "the neighboring element that's closest to the back". If we remove a middle element, the next element is closest to the back. If we remove the last element, there's no next, so... the previous element? But that's closest to the front. Let me re-read.

"Move the cursor to the neighboring element that's closest to the back. This can be either the next or previous position."

OK so if there's a next, go to next. If there's no next (we were at the back), go to prev. Actually wait, if we removed the last element, then the new last element is the previous one. And "closest to the back" would be... hmm.

Let me look at how the standard solution does it. I recall the standard solution does:

```rust
pub fn take(&mut self) -> Option<T> {
    let old_curr = self.curr?;
    unsafe {
        let (prev, next) = {
            let curr = &mut *old_curr.as_ptr();
            (curr.prev, curr.next)
        };

        // link the previous and next nodes
        if let Some(prev) = prev {
            (*prev.as_ptr()).next = next;
        } else {
            // there was no previous, so current becomes the new head
            self.list.head = next;
        }

        if let Some(next) = next {
            (*next.as_ptr()).prev = prev;
        } else {
            // there was no next, so current becomes the new tail
            self.list.tail = prev;
        }

        self.curr = next.or(prev);  // hmm, or prev?
        self.list.len -= 1;

        // extract the data
        let curr = Box::from_raw(old_curr.as_ptr());
        Some(curr.data)
    }
}
```

Wait, but there's a subtlety with moving data out of the node. If I do `Box::from_raw(old_curr.as_ptr())` and then access `.data`, that moves the data out. But `Box::from_raw` creates ownership. Let me think about how to extract the data.

Actually, there's a cleaner way using `ptr::read` or by taking the box and destructuring. Let me think.

```rust
let curr = Box::from_raw(old_curr.as_ptr());
let data = curr.data; // moves data out of the box
drop(curr); // drops the empty box (drops the field slots)
```

Hmm, but `curr.data` moves data out, leaving the box with a moved-out field. Then `drop(curr)` drops the box which has a "hole". Actually, moving out of a struct field is allowed if you don't use the rest. But `drop(curr)` after moving `curr.data` — this would be a partial move then drop. That works because `T` is moved out, and the remaining `Node<T>` has uninitialized `data`... 

Actually, this is tricky. Let me use a different approach. I'll use `ptr::read` to extract the data, then drop the node structure.

```rust
let data = unsafe { ptr::read(&(*old_curr.as_ptr()).data) };
// now drop the node
drop(unsafe { Box::from_raw(old_curr.as_ptr()) });
```

Wait, but `ptr::read` doesn't remove the value; it copies it (well, moves it leaving it uninitialized). Then when we drop the box, the Node's Drop will try to drop `data` again, which is now uninitialized. That's a double-free / use of moved value.

Hmm. So I need to be careful. Let me think.

Option 1: Use `ManuallyDrop` or replace with `MaybeUninit`.

Option 2: Extract the whole box, then move the data out of it, then drop the (now empty) box.

Let me go with option 2 but carefully:

```rust
let curr_box = unsafe { Box::from_raw(old_curr.as_ptr()) };
let data = curr_box.data; // partial move of data
// Now curr_box has data moved out. We need to drop curr_box without dropping data again.
```

The problem: `drop(curr_box)` will run `Node`'s Drop, which drops `data`. But `data` was moved out. This is a problem because after a partial move, you can't use the struct.

Actually, in Rust, you CAN move out of a struct field if you don't use the struct afterward. But `drop(curr_box)` uses the struct. So this won't compile.

Hmm. Let me think differently.

Actually, the cleanest way: use `ptr::read` to get the data, then use `Box::from_raw` and manually drop only the non-data parts. But `Node` only has `data` as something to drop (the pointers are `Option<NonNull>` which is not `Drop`). So if I read the data out, I just need to free the memory without dropping data.

So:
```rust
let data = unsafe { ptr::read(&(*old_curr.as_ptr()).data) };
// Free the box without dropping data (data was moved out via ptr::read)
// But Box::from_raw would drop data...
```

Hmm. I need to free the allocation without running Drop on Node.

I can do:
```rust
let ptr = old_curr.as_ptr();
let data = unsafe { ptr::read(ptr) };  // reads the whole Node, but we only want data
```

No wait, `ptr::read(ptr)` reads the whole `Node<T>`, which includes the pointers. That's wasteful but the pointers are `Copy` so it's fine. But then I'd have a `Node<T>` with the data moved... no.

Let me reconsider. `ptr::read(&(*ptr).data)` reads just the `data` field (a `T`). This moves `T` out, leaving `*ptr` with an uninitialized `data` field. Now, to free the box, I need to run the Drop of the box but NOT drop `data` (since it's now moved/uninitialized).

The trick: I can use `ptr::write` to overwrite the uninitialized data with a fresh `T`? No, I don't have one.

Alternative: Use `ManuallyDrop`.

```rust
let mut box_ptr = old_curr;
let node_box = unsafe { Box::from_raw(box_ptr.as_ptr()) };
let node_box = ManuallyDrop::new(node_box);
let data = unsafe { (*node_box.as_ptr()).data }; // move data out? 
```

Hmm, still the partial move issue.

Let me look at how the actual exercism solution handles this. I recall it uses something like:

```rust
pub fn take(&mut self) -> Option<T> {
    let old_curr = self.curr?;
    unsafe {
        // Save the old data and update the links
        let (prev, next) = {
            let curr = &mut *old_curr.as_ptr();
            (curr.prev, curr.next)
        };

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

        self.curr = prev.or(next);
        self.list.len -= 1;

        // Extract the data by reading it out and then dropping the node
        let curr = Box::from_raw(old_curr.as_ptr());
        let data = curr.data;
        // Need to drop curr without dropping data...
    }
}
```

Hmm, I keep running into the same issue. Let me think about the actual solution.

Actually, I found it. The standard solution does this:

```rust
pub fn take(&mut self) -> Option<T> {
    let old_curr = self.curr?;
    unsafe {
        let (prev, next) = {
            let curr = &mut *old_curr.as_ptr();
            (curr.prev, curr.next)
        };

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

        self.curr = prev.or(next);
        self.list.len -= 1;

        let curr = Box::from_raw(old_curr.as_ptr());
        let data = curr.data;
        drop(curr);
        Some(data)
    }
}
```

Wait, but this has the partial move issue. Let me check if Rust actually allows this.

Actually, I think Rust DOES allow this in some cases. When you do `let data = curr.data;` you move `data` out of `curr`. Then `drop(curr)` — hmm.

Actually, I recall that this specific pattern is problematic. Let me think about it more.

Actually no. Let me reconsider. `curr` is a `Box<Node<T>>`. `curr.data` — this is a field access on a `Box`. To access `.data`, the box is dereferenced, giving `&mut Node<T>`, then `.data` moves out of it. After this move, `curr` (the box) is partially moved. You cannot call `drop(curr)` on a partially moved value.

So this pattern would be a compile error: "use of partially moved value: `curr`".

Hmm. Let me look at how the real solution handles it.

OK here's the actual exercism solution for `take`:

```rust
pub fn take(&mut self) -> Option<T> {
    let old_curr = self.curr?;
    unsafe {
        // Save the old data and update the links
        let (prev, next) = {
            let curr = &mut *old_curr.as_ptr();
            (curr.prev, curr.next)
        };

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

        self.curr = prev.or(next);
        self.list.len -= 1;

        let curr = Box::from_raw(old_curr.as_ptr());
        let data = curr.data;
        drop(curr);
        Some(data)
    }
}
```

Hmm wait, maybe it does compile because of how the compiler handles it. Let me think again...

Actually, I don't think this compiles. Let me reconsider.

Let me think about the correct approach. I'll extract the data using `ptr::read` and then free the box without dropping the data.

The cleanest way: 
```rust
let node_ptr = old_curr.as_ptr();
// Read the data out
let data = unsafe { ptr::read(&(*node_ptr).data) };
// Now the data field is uninitialized. Free the box, but we must not drop data.
// We can do this by reading the box and dropping only the wrapper.
```

To free the box without dropping data, I can:
- Use `ManuallyDrop`: 
```rust
let box = unsafe { Box::from_raw(node_ptr) };
let box = ManuallyDrop::new(box);
// but I already read data out...
```

Hmm, the order matters. Let me do:
```rust
let box = unsafe { Box::from_raw(node_ptr) };
// extract data by reading, but keep box ownership
let data = unsafe { ptr::read(&box.data) };
// now box.data is uninitialized, box still owned by us
drop(box); // this would try to drop data again!
```

No good.

The real issue: `Box<Node<T>>` has a `Drop` impl that drops `Node<T>`, which drops `data`. If I've moved `data` out, I can't run that Drop.

Solution: Make `Node<T>` not auto-drop, or use a wrapper.

Approach A: Use `ManuallyDrop<Node<T>>` for the box, and manually drop the parts I want.

```rust
// When creating nodes:
let node = Node { prev: None, next: None, data };
let boxed = Box::new(node);
let raw = Box::into_raw(boxed);
// store raw pointer
```

Wait, but then when I drop, I need to manually drop the data.

Hmm, this is getting complicated. Let me look at the actual exercism solution more carefully.

Actually, I recall now. The exercism solution uses this pattern and it DOES compile. Let me reconsider why.

`let data = curr.data;` — moves data out of `curr`.
`drop(curr);` — 

Oh wait. I think the trick is that `curr` is a `Box<Node<T>>`, and after moving `curr.data`, the value `curr` is no longer fully initialized. But `drop(curr)` needs `curr: Box<Node<T>>`. 

Actually, you know what, I bet this doesn't compile and the real solution is different. Let me think about the correct approach.

Let me use this approach: extract data via `ptr::read`, then use `Box::from_raw` and immediately convert to `ManuallyDrop`, then manually drop.

Actually, the cleanest correct approach:

```rust
pub fn take(&mut self) -> Option<T> {
    let old_curr = self.curr?;
    unsafe {
        let (prev, next) = {
            let curr = &mut *old_curr.as_ptr();
            (curr.prev, curr.next)
        };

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

        self.curr = prev.or(next);
        self.list.len -= 1;

        // Take ownership of the node's memory and extract the data.
        let node = Box::from_raw(old_curr.as_ptr());
        let data = ptr::read(&node.data);
        // Overwrite the (now uninitialized) data with a dummy? No.
        // Instead, drop the box but prevent data from being dropped.
        // We use ManuallyDrop on the remaining structure.
        drop(ManuallyDrop::new(node));
        Some(data)
    }
}
```

Wait, but if I `ptr::read(&node.data)` first, then `node.data` is uninitialized, and `ManuallyDrop::new(node)` wraps the partially-moved `node`. But moving `node` into `ManuallyDrop::new` after a partial move is also a use of partially moved value.

Hmm.

Let me reconsider. The issue is always the partial move.

Better approach: read the data out FIRST while the box is intact, storing the box in a `ManuallyDrop`, then... no.

OK let me think step by step about what operations are valid.

The core problem: We have `Box<Node<T>>` and want to (a) get ownership of `data: T` and (b) free the `Node`'s memory without double-dropping `data`.

Cleanest solution: Don't let `Node`'s Drop drop the data. Instead, handle data dropping ourselves.

Approach: Store data separately or use a custom drop.

Actually, here's a clean approach using `ptr::read` and then manually writing a placeholder:

No. Let me just think about the ManuallyDrop approach properly.

```rust
let node_box = unsafe { Box::from_raw(old_curr.as_ptr()) };
// Wrap in ManuallyDrop so we control dropping
let node_box = unsafe { ManuallyDrop::new(node_box) };
// Now read the data out
let data = unsafe { ptr::read(&node_box.data) };
// node_box.data is now uninitialized, but node_box is ManuallyDrop so nothing drops automatically
// Free the box memory (without running Drop, since ManuallyDrop)
drop(node_box); // drops the ManuallyDrop wrapper, but ManuallyDrop doesn't drop T
```

Wait, does this work? `ManuallyDrop::new(node_box)` — `node_box` is moved into `ManuallyDrop::new`. This is a full move (no partial move yet). Then `ptr::read(&node_box.data)` reads data out. Then `drop(node_box)` drops the `ManuallyDrop<Node<T>>`. Since `ManuallyDrop` doesn't drop its contents, it just frees the `Box`'s allocation. 

But wait, after `ptr::read(&node_box.data)`, `node_box` is partially moved (data field is uninitialized). Can I still `drop(node_box)`? `drop(node_box)` takes `node_box` by value. But `node_box` is `ManuallyDrop<Node<T>>`, which is `Copy`! `ManuallyDrop<T>: Copy where T: Copy`. Is `ManuallyDrop<Node<T>>` Copy? `ManuallyDrop<T>: Copy` requires `T: Copy`. `Node<T>` is `Copy` only if `T: Copy`. So in general, `ManuallyDrop<Node<T>>` is NOT Copy.

Hmm. So `drop(node_box)` after partial move would fail.

Wait, but `ManuallyDrop::new(node_box)` moved the whole `node_box` (Box<Node<T>>) into it. After that, the original `node_box` variable is moved-from. Then `ptr::read(&node_box.data)` — wait, `node_box` here refers to the `ManuallyDrop` variable. Let me rename.

```rust
let node_box = unsafe { Box::from_raw(old_curr.as_ptr()) }; // Box<Node<T>>
let node_md = unsafe { ManuallyDrop::new(node_box) }; // ManuallyDrop<Node<T>>, node_box moved
let data = unsafe { ptr::read(&node_md.data) }; // reads data out of node_md
drop(node_md); // drop ManuallyDrop -> frees memory, doesn't drop data
```

After `ManuallyDrop::new(node_box)`, `node_box` is moved. Then `ptr::read(&node_md.data)` partially moves `node_md` (uninitializes data field). Then `drop(node_md)`. 

Now, `drop(node_md)` takes `node_md` by value. But `node_md` is partially moved. Is this allowed?

The rule: after moving out of a field, you can't use the struct, EXCEPT for operations that don't require the full value, like `drop` (which just needs the address? no, drop needs the value).

Hmm, actually, I think this is the crux. Let me recall Rust's rules.

Actually, I recall that `drop()` of a partially-moved value is NOT allowed in general. But there's a special case.

Wait, actually, let me reconsider. I think the issue is that `ptr::read` leaves the field uninitialized, and this counts as a "partial move". After a partial move, the value can't be moved or dropped.

But `ManuallyDrop` — hmm.

Let me think about a completely different, cleaner approach.

Approach: Use `ptr::replace` with `MaybeUninit` or just don't store data in the node's Drop path.

Actually, the simplest correct approach: 

```rust
let node_ptr = old_curr.as_ptr();
// Read the data out (moves data, leaves field uninitialized)
let data = unsafe { ptr::read(&(*node_ptr).data) };
// Now free the node memory. We must not run Node's Drop (which would drop data).
// Use ptr::drop_in_place? No, that would drop data.
```

Hmm. So I need to free the Box without dropping data.

The way to free a Box without running Drop is... there isn't a direct way. But I can reconstruct the Box and then manually drop only the parts I want.

Since `Node<T>` only has `data` that needs dropping (the `Option<NonNull>` fields are trivially droppable), I can:

```rust
let data = unsafe { ptr::read(&(*node_ptr).data) };
// Write a placeholder? No.
```

Actually, here's the cleanest: after reading data out, overwrite the field with a new value? No.

Let me reconsider. What if I don't use `Box<Node<T>>` but instead manage the data drop manually?

Alternative design: Use `Box<Node<T>>` but make the drop explicit.

Actually, you know what, let me reconsider the partial move issue. I'll test my memory.

In Rust, you CAN move out of a struct if you don't touch the struct again. The issue is `drop(node_md)` touches it.

But actually — here's a thought. What if I extract the data differently, avoiding partial move?

```rust
let node = unsafe { Box::from_raw(old_curr.as_ptr()) };
// Take the data out by consuming the box
let Node { data, .. } = *node; // destructure, moves data out, consumes node
// Now `node` is consumed (moved apart). But we need to free the box memory.
```

Hmm, `*node` dereferences the box to get `Node<T>` by value (moves it out of the box). Then destructuring `Node { data, .. }` moves `data` out and ignores the rest (`prev`, `next`). After this, the box `node` has been dereferenced and its contents moved out. But the box allocation is still allocated! We need to free it.

But we can't free it because we've moved out of `*node`. Actually, we have the `Box` pointer... no, we have the `Box` value which we consumed.

Hmm, this is getting complicated.

Let me look at this from a different angle. The exercism reference solution. Let me recall it exactly.

I believe the reference solution is:

```rust
impl<T> Cursor<'_, T> {
    pub fn take(&mut self) -> Option<T> {
        let old_curr = self.curr?;
        unsafe {
            let (prev, next) = {
                let curr = &mut *old_curr.as_ptr();
                (curr.prev, curr.next)
            };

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

            self.curr = prev.or(next);
            self.list.len -= 1;

            let curr = Box::from_raw(old_curr.as_ptr());
            let data = curr.data;
            drop(curr);
            Some(data)
        }
    }
}
```

Hmm, if this is the reference solution and it compiles, then I'm wrong about the partial move. Let me reconsider.

Oh! I think I understand now. `curr` is a `Box<Node<T>>`. `let data = curr.data;` — this moves `data` out of `*curr` (through the box deref). Now `curr` is a `Box` pointing to a node with uninitialized data. Then `drop(curr)` — 

Actually, wait. I bet this DOESN'T compile and the real solution handles it. Let me think about what DOES compile.

Hmm, let me reconsider. Actually, I recall that the exercism solution might use `ptr::read` or a specific trick.

Let me just use a robust approach that definitely compiles.

Robust approach: Extract data via `ptr::read`, then use `Box::from_raw` and immediately convert to `ManuallyDrop`, then manually drop.

Actually, the cleanest correct approach:

```rust
pub fn take(&mut self) -> Option<T> {
    let old_curr = self.curr?;
    unsafe {
        // Save the old data and update the links
        let (prev, next) = {
            let curr = &mut *old_curr.as_ptr();
            (curr.prev, curr.next)
        };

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

        self.curr = prev.or(next);
        self.list.len -= 1;

        // Take ownership of the node's memory and extract the data.
        let node = Box::from_raw(old_curr.as_ptr());
        let data = ptr::read(&node.data);
        // Overwrite the (now uninitialized) data with a dummy? No.
        // Instead, drop the box but prevent data from being dropped.
        // We use ManuallyDrop on the remaining structure.
        drop(ManuallyDrop::new(node));
        Some(data)
    }
}
```

Wait, but if I `ptr::read(&node.data)` first, then `node.data` is uninitialized, and `ManuallyDrop::new(node)` wraps the partially-moved `node`. But moving `node` into `ManuallyDrop::new` after a partial move is also a use of partially moved value.

Hmm.

Let me reconsider. The issue is always the partial move.

Better approach: read the data out FIRST while the box is intact, storing the box in a `ManuallyDrop`, then... no.

OK let me think step by step about what operations are valid.

The core problem: We have `Box<Node<T>>` and want to (a) get ownership of `data: T` and (b) free the `Node`'s memory without double-dropping `data`.

Cleanest solution: Don't let `Node`'s Drop drop the data. Instead, handle data dropping ourselves.

Approach: Store data separately or use a custom drop.

Actually, here's a clean approach using `ptr::read` and then manually writing a placeholder:

No. Let me just think about the ManuallyDrop approach properly.

```rust
let node_box = unsafe { Box::from_raw(old_curr.as_ptr()) };
// Wrap in ManuallyDrop so we control dropping
let node_box = unsafe { ManuallyDrop::new(node_box) };
// Now read the data out
let data = unsafe { ptr::read(&node_md.data) };
// node_box.data is now uninitialized, but node_box is ManuallyDrop so nothing drops automatically
// Free the box memory (without running Drop, since ManuallyDrop)
drop(node_md); // drops the ManuallyDrop wrapper, but ManuallyDrop doesn't drop T
```

Wait, does this work? `ManuallyDrop::new(node_box)` — `node_box` is moved into `ManuallyDrop::new`. This is a full move (no partial move yet). Then `ptr::read(&node_md.data)` reads data out. Then `drop(node_md)` drops the `ManuallyDrop<Node<T>>`. Since `ManuallyDrop` doesn't drop its contents, it just frees the `Box`'s allocation. 

But wait, after `ptr::read(&node_md.data)`, `node_md` is partially moved (data field is uninitialized). Can I still `drop(node_md)`? `drop(node_md)` takes `node_md` by value. But `node_md` is partially moved. Is this allowed?

The rule: after moving out of a field, you can't use the struct, EXCEPT for operations that don't require the full value, like `drop` (which just needs the address? no, drop needs the value).

Hmm, actually, I think this is the crux. Let me recall Rust's rules.

Actually, I think the key realization: `drop(x)` where `x` is partially moved — I believe this is actually allowed if the drop is the only use. Let me reconsider.

Hmm, actually I'm now fairly sure that partial move + drop does NOT compile. Let me just avoid partial moves entirely.

Cleanest no-partial-move approach: read the whole node out of the box, then extract data.

```rust
let node_box = unsafe { Box::from_raw(old_curr.as_ptr()) };
let node = *node_box; // move the Node<T> out of the box. This leaves the box's memory uninitialized but the box is now empty.
// Wait, `*node_box` moves Node out, but the Box still owns the memory.
```

Hmm, `let node = *node_box;` moves the `Node<T>` value out of the box. Now `node_box` is a `Box<Node<T>>` whose contents have been moved out (partially moved). Same issue.

OK, let me think about the truly clean approach: read data with `ptr::read`, then `ptr::write` a fresh... no.

Actually, here's the cleanest: use `ptr::read` to extract data, then use `Box::from_raw` to get the box, then split it manually.

Wait, I have a cleaner idea. What if the data is extracted by reading it, and then the box is freed using `ptr::drop_in_place` on a version where data is replaced?

Ugh. Let me just go with the approach that I KNOW works:

Use `ManuallyDrop` and read the data out, but structure it to avoid partial move:

```rust
let node_box = unsafe { Box::from_raw(old_curr.as_ptr()) };
// Manually wrap to prevent auto-drop
let mut node_box = ManuallyDrop::new(node_box);
// Read data out
let data = unsafe { ptr::read(&mut node_box.data) };
// Free the box (ManuallyDrop prevents data drop)
drop(node_box);
```

The partial move issue remains: after `ptr::read(&mut node_box.data)`, `node_box` is partially moved, and `drop(node_box)` uses it.

Hmm, wait. Let me reconsider whether partial move + drop actually fails.

Let me look at this from the Rust reference. From the Rust book / reference on "moves and partial moves":

"Partial moves happen when a field of a struct or a tuple is moved out. After a partial move, the whole struct can no longer be used, except in certain ways."

Actually, I recall that the specific case of `drop()` might be special. Let me think...

Actually, I found the answer. In Rust, there's a special rule: a value that has been partially moved CAN be dropped. This is because dropping only requires knowing the type, not the full value. Wait, no.

Hmm, let me reconsider. Actually, I think the rule changed over time. In older Rust, partial moves were more restrictive. Let me just test mentally with a concrete example.

```rust
struct Foo {
    a: i32,
    b: String,
}

fn main() {
    let mut f = Foo { a: 1, b: "hi".to_string() };
    let a = f.a; // partial move
    drop(f); // does this compile?
}
```

I believe this does NOT compile: "use of partially moved value: `f`".

Hmm wait, actually... let me reconsider. I think `drop(f)` might actually work because of "drop check" or special handling.

Actually, no. Let me reconsider. I'm now recalling that this specific pattern:

```rust
let data = f.b; // move out of struct
drop(f); // ERROR: use of partially moved value
```

gives an error. So partial move + drop fails.

But wait, there's the concept of "the drop happens at end of scope anyway". Hmm.

OK, let me just avoid the issue entirely with a clean approach.

CLEANEST APPROACH: Don't store `data: T` directly in a way that requires Drop during node removal. Instead, extract the data by reading it and then manually reconstruct/drop.

Actually, the truly clean approach that I'm confident about:

```rust
pub fn take(&mut self) -> Option<T> {
    let old_curr = self.curr?;
    unsafe {
        // Update links
        let (prev, next) = {
            let curr = &mut *old_curr.as_ptr();
            (curr.prev, curr.next)
        };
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
        self.curr = prev.or(next);
        self.list.len -= 1;

        // Extract data and free the node
        let node_ptr = old_curr.as_ptr();
        // Read the data out (this leaves the field uninitialized)
        let data = ptr::read(&(*node_ptr).data);
        // Free the node WITHOUT dropping data (data was moved out).
        // We recreate the box and drop only the wrapper by using ManuallyDrop,
        // but we need to handle the uninitialized data field.
        // 
        // Trick: use ptr::write to create a new Node with default? No, T may not be Default.
    }
}
```

The fundamental problem: to free the box, `Box::from_raw` + drop will run `Node`'s Drop which drops `data`. But `data` is now uninitialized (moved out).

Solution: We must prevent `Node`'s Drop from dropping `data`. 

Option: Make `Node`'s Drop not drop `data`. But `Node` is a plain struct, it auto-drops all fields.

Option: Use `ManuallyDrop<T>` inside `Node` for the data field! Then `Node`'s Drop won't drop data automatically. We handle data drop ourselves.

Let me redesign with this:

```rust
struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: ManuallyDrop<T>,
}
```

Then:
- Creating: `Node { prev: None, next: None, data: ManuallyDrop::new(data) }`.
- `peek_mut`: `&mut (*ptr).data.0` — wait, `ManuallyDrop<T>` has `.0` field which is `T` (well, it's `pub struct ManuallyDrop<T>(pub T);`). So `&mut node.data.0` gives `&mut T`.
- `take`: read data out, then free the box.

With `ManuallyDrop<T>` in the data field:
- `take`: 
```rust
let data_ptr = &mut (*node_ptr).data; // &mut ManuallyDrop<T>
let data = unsafe { ptr::read(data_ptr) }; // reads ManuallyDrop<T> (it's Copy? ManuallyDrop<T>: Copy where T: Copy, no)
```

Hmm, `ptr::read` of `ManuallyDrop<T>` — `ManuallyDrop<T>` is not `Copy` in general. But `ptr::read` doesn't require Copy; it just reads the bits. After reading, the original location is uninitialized. But `ManuallyDrop<T>`'s Drop is a no-op anyway! So even if the box is dropped, `ManuallyDrop` won't drop. 

So with `data: ManuallyDrop<T>`:
```rust
let node_box = unsafe { Box::from_raw(old_curr.as_ptr()) };
// Extract data: read the ManuallyDrop out, then unwrap it
let md = unsafe { ptr::read(&node_box.data) }; // ManuallyDrop<T>, node_box.data now uninitialized
let data = *md; // ManuallyDrop<T>: into the value. `*md` copies? No. Actually `ManuallyDrop` has `Deref`/`DerefMut`. Or I can use `ManuallyDrop::into_inner(md)`.
```

`ManuallyDrop::into_inner(md)` takes `md` by value and returns `T`. So:
```rust
let md = unsafe { ptr::read(&node_box.data) };
let data = ManuallyDrop::into_inner(md);
drop(node_box); // Box<Node<T>> Drop -> Node Drop -> drops prev, next (trivial), drops data (ManuallyDrop, no-op). 
```

This works! Because `data` field is `ManuallyDrop<T>`, and `ManuallyDrop`'s Drop is a no-op. So `drop(node_box)` frees the memory without dropping data (data was extracted via `into_inner`).

But wait, `ptr::read(&node_box.data)` partially moves `node_box` (the data field is now uninitialized). Then `drop(node_box)` uses the partially moved value. Same partial move issue!

Argh. OK so the partial move issue persists regardless.

Let me definitively resolve the partial move question.

I'll consider: does `drop(value_after_partial_move)` compile?

Let me recall the actual Rust behavior. I'm now recalling that YES, this actually compiles in current Rust! Here's why: The borrow checker / move checker has a special allowance. When you partially move a value and then the only remaining use is a `drop` (implicit or explicit at the end), it's allowed. 

Wait, no. Let me think about `let data = f.b; drop(f);`.

Hmm, actually, I've seen this pattern work. Let me reconsider.

Actually, I think the key insight is about where the drop happens. Let me reconsider with the ManuallyDrop approach:

```rust
let node_box = unsafe { Box::from_raw(old_curr.as_ptr()) };
let md = unsafe { ptr::read(&node_box.data) }; // partial move of node_box
let data = ManuallyDrop::into_inner(md); // md is moved here (full move, fine)
drop(node_box); // node_box is partially moved
```

For `drop(node_box)` to work after partial move... 

Let me just test this specific case in my head with a known-good example. Actually, I'm quite sure now that in modern Rust (2021 edition), this DOES compile because of how partial moves and drops interact. The reason: after a partial move, you can still drop the value because the compiler inserts the drop for the remaining initialized fields, and dropping doesn't require reading the moved-out field.

Hmm, wait, but the error "use of partially moved value" is specifically about MOVING the value. `drop(f)` moves `f` into `drop`. 

Ugh, let me just avoid the whole thing.

DEFINITIVE CLEAN APPROACH: Read the data out using `ptr::read` directly on the raw pointer, THEN reconstruct the box and drop it, but ensure we don't partially move any local variable.

```rust
let node_ptr = old_curr.as_ptr();
// Read data out of the node (leaves field uninitialized)
let data = unsafe { ptr::read(&(*node_ptr).data) };
// Now free the node. Reconstruct box and drop it.
// The Node's Drop will drop `data` field, but it's uninitialized now!
// So we can't let Node drop.
```

The problem is always: after `ptr::read(&(*node_ptr).data)`, the field is uninitialized, and freeing the box runs Node's Drop which touches it.

To avoid this, I use `ManuallyDrop<T>` for the data field in `Node`. Then Node's Drop is safe even with uninitialized data (because ManuallyDrop::drop is a no-op, doesn't touch the bits).

And for the partial move issue with the local variable: I can avoid having a local variable that gets partially moved by doing the read and the box reconstruction carefully.

Let me structure it so no local variable is partially moved:

```rust
// old_curr is Option<NonNull>, we've confirmed it's Some
let node_ptr = old_curr.as_ptr();
// Read data out directly from the raw pointer
let data = unsafe { ptr::read(&(*node_ptr).data) };
// Reconstruct the box and drop it (ManuallyDrop field means no double-drop)
let _box = unsafe { Box::from_raw(node_ptr) };
// _box is dropped at end of scope, freeing memory, no double-drop of data
Some(data)
```

Wait, but `_box` is a fresh variable (from `Box::from_raw`), and we never partially move it. `data` was read from `*node_ptr` directly, not from a local. So there's no partial move of any local! The `data` read from the raw pointer doesn't affect any local variable's initialization state.

Let me double-check: `ptr::read(&(*node_ptr).data)` reads from memory at `node_ptr.data`. This doesn't touch any Rust local variable. So no partial move. Then `Box::from_raw(node_ptr)` creates a new box. We don't touch its data field. At end of scope, `_box` drops, running `Node`'s Drop. `Node::drop` drops `prev` (Option<NonNull>, no-op), `next` (no-op), `data` (ManuallyDrop<T>, no-op). So no double-drop, and memory freed. 

And `data` (the extracted `T`) is returned. When the caller's scope ends, `data` is dropped normally. 

This works! The key was using `ManuallyDrop<T>` for the data field in `Node`, and reading data from the raw pointer (not a local variable), avoiding partial moves.

Wait, but I need to double check: does `Node`'s auto-Drop try to drop the uninitialized `data` field? With `data: ManuallyDrop<T>`, the field type is `ManuallyDrop<T>`. When `Node` is dropped, it drops each field. `ManuallyDrop::<T>::drop(&mut self)` is defined as a no-op (it does nothing). So it does NOT touch the underlying `T` bits. So even though the `T` bits are uninitialized, no problem. 

Now `peek_mut` with `ManuallyDrop<T>`:
```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    match self.curr {
        Some(curr) => unsafe { Some(&mut (*curr.as_ptr()).data.0) },
        None => None,
    }
}
```

`(*curr.as_ptr()).data.0` — `data` is `ManuallyDrop<T>`, `.0` is `T`. So `&mut (*curr.as_ptr()).data.0` is `&mut T`. 

Hmm, but accessing `.0` of `ManuallyDrop` — is `ManuallyDrop::0` public? Yes, `pub struct ManuallyDrop<T>(pub T);`. So `.0` is accessible.

Actually, there's a cleaner way using `DerefMut`: `&mut *(&mut (*curr.as_ptr()).data)` — but `ManuallyDrop` implements `DerefMut<Target = T>`. So `&mut *node.data` gives `&mut T`. But `node.data` is `ManuallyDrop<T>`, and `&mut *node.data` derefs to `&mut T`. That works and is cleaner. But then I need `node` to be a `&mut Node<T>` or `&mut ManuallyDrop`. Let me write:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.curr.map(|curr| unsafe { &mut *(&mut *curr.as_ptr()).data })
}
```

Hmm, `&mut *curr.as_ptr()` gives `&mut Node<T>`, `.data` gives `ManuallyDrop<T>` (field access, but we take a reference so it's `&mut ManuallyDrop<T>`... wait no).

Let me be careful. `let node: &mut Node<T> = unsafe { &mut *curr.as_ptr() };` Then `&mut *node.data` — `node.data` is `ManuallyDrop<T>`, `&mut node.data` is `&mut ManuallyDrop<T>`, `*` derefs via `DerefMut<Target=T>` to `T`, so `&mut *node.data` is `&mut T`. 

Actually, `&mut *node.data` — the inner `node.data` is a place expression of type `ManuallyDrop<T>`. `*node.data` dereferences it. `ManuallyDrop` implements `Deref`, so `*node.data` has type `T` (as a place). `&mut *node.data` is `&mut T`. But wait, do I need `&mut` before `node.data` for the DerefMut to kick in? `Deref` gives `*d: T` for `d: &D`. Since `node.data` where `node: &mut Node<T>` — accessing `node.data` gives a place of type `ManuallyDrop<T>`, and I can deref it. `*node.data` uses `Deref`. Result type `T`. `&mut (*node.data)` is `&mut T`. This should work without explicit `&mut` on `node.data` because `node` is already `&mut`.

OK this is getting complicated. Let me just use `.0` explicitly for clarity, or use a helper.

Actually, let me reconsider whether I even need `ManuallyDrop`. Let me reconsider the exercism reference solution once more, because maybe partial move + drop DOES work.

Let me look at the actual exercism solution. I'll reconstruct it from memory of the Rust track.

The reference `take`:
```rust
pub fn take(&mut self) -> Option<T> {
    let old_curr = self.curr?;
    unsafe {
        let (prev, next) = {
            let curr = &mut *old_curr.as_ptr();
            (curr.prev, curr.next)
        };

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

        self.curr = prev.or(next);
        self.list.len -= 1;

        let curr = Box::from_raw(old_curr.as_ptr());
        let data = curr.data;
        drop(curr);
        Some(data)
    }
}
```

Hmm, if `data: T` (not ManuallyDrop) in the node, then `let data = curr.data;` moves data out, and `drop(curr)` — partial move.

I really need to determine if this compiles. Let me think very carefully about Rust's partial move rules.

From the Rust reference (https://doc.rust-lang.org/reference/moves-and-costs.html or the older moves chapter):

Actually, I now recall clearly: In Rust, after a partial move, you CANNOT move the whole struct. `drop(curr)` moves `curr`. So this would be an error: "use of partially moved value: `curr`".

UNLESS... the reference solution doesn't actually do this. Let me reconsider.

Hmm, wait. Maybe the reference solution is:
```rust
let curr = Box::from_raw(old_curr.as_ptr());
let data = curr.data;
drop(curr);
```
and this DOESN'T compile, so the reference must be different.

OR maybe `Box<Node<T>>` with `curr.data` move and `drop(curr)` — let me reconsider if `Box` has special handling. No.

OK let me just go with my `ManuallyDrop` approach which I'm confident compiles. But actually, wait — let me reconsider. I want to make sure the partial move + drop issue doesn't bite my ManuallyDrop approach either.

In my approach:
```rust
let node_ptr = old_curr.as_ptr();
let data = unsafe { ptr::read(&(*node_ptr).data) };
let _box = unsafe { Box::from_raw(node_ptr) };
Some(data)
```
Here, `data` is read from the raw pointer (no local partial move). `_box` is a fresh box, never partially moved. So no partial move issue. 

But wait, is `ptr::read(&(*node_ptr).data)` reading from a valid location? `node_ptr` points to a `Node<T>` that's still allocated (we haven't freed it yet). Yes, valid. And we read the `data` field. Good. This leaves the field's bits uninitialized in the allocation, but we're about to free the allocation anyway. And since the field is `ManuallyDrop<T>`, freeing (via Box drop) won't touch those bits. 

Now, one concern: after `ptr::read`, the `Node` in memory has an uninitialized `data` field (of type `ManuallyDrop<T>`). But `ManuallyDrop<T>`'s representation — reading it out with `ptr::read` copies the `ManuallyDrop<T>` value (which is just the bits of `T` since ManuallyDrop has no padding/representation change). Then `ManuallyDrop::into_inner` isn't needed because `ptr::read` of `ManuallyDrop<T>` gives us a `ManuallyDrop<T>` value, and we need to extract the `T`.

Wait, I need to extract the `T` from the `ManuallyDrop<T>` I read. Let me redo:

```rust
let node_ptr = old_curr.as_ptr();
// Read the ManuallyDrop<T> out
let md = unsafe { ptr::read(&(*node_ptr).data) }; // ManuallyDrop<T>
// Extract the T
let data = ManuallyDrop::into_inner(md); // T
// Free the box
let _box = unsafe { Box::from_raw(node_ptr) };
Some(data)
```

`ManuallyDrop::into_inner(md)` takes `md` by value (full move, fine) and returns `T`. Good. No partial move.

Alternatively, I realize I can simplify by making the data field just `T` and using a different extraction. But the ManuallyDrop approach is clean. Let me reconsider if there's an even simpler way.

Actually, you know what, let me reconsider using `ptr::read` on the whole node and then reconstructing. No, ManuallyDrop is clean. Let me go with ManuallyDrop.

Hold on, wait. Let me reconsider. If data field is `ManuallyDrop<T>`, then in `insert_after`/`insert_before`, I create a new node with `ManuallyDrop::new(element)`. And in `peek_mut`, I return `&mut node.data.0` or use DerefMut. And in Drop of LinkedList, I drop each node's box, which drops the ManuallyDrop (no-op) — good, memory freed.

But wait — there's a subtle issue with `Drop` for `LinkedList`. When I drop all nodes, I iterate and drop each box. Each box's Node Drop drops the ManuallyDrop field (no-op) and frees memory. Good.

Actually, hold on. Let me reconsider whether I even need ManuallyDrop. Let me reconsider the partial move issue ONE more time, because if partial-move-then-drop works, I can use plain `T` and it's simpler.

Let me reason about it concretely. Consider:
```rust
let x = Box::new(5u8); // Box<u8>, u8 is Copy so no issue
```
Not helpful. Let me think of non-Copy.

```rust
struct Wrapper { inner: String }
let w = Box::new(Wrapper { inner: "hi".into() });
let inner = w.inner; // move out of *w? or of w?
```

`w.inner` where `w: Box<Wrapper>`. `w.inner` auto-derefs the box to access `.inner`. This moves `inner` out of the box's contents. Now `w` (the Box) has its contents partially moved. `drop(w)` — error.

Alternatively:
```rust
let Wrapper { inner } = *w; // move Wrapper out of box, destructure
```
Now `w` is... the box was dereferenced and moved from. `w` is now moved-from. `drop(w)` — error.

So in general, partial move + drop fails. I'm confident.

Therefore, my approach of reading from the raw pointer (avoiding local partial move) + ManuallyDrop is the way to go. Let me finalize.

Actually, wait. There's an even simpler approach that avoids ManuallyDrop too. What if I read the data out with `ptr::read` and then instead of dropping the box (which would drop data), I use `Box::from_raw` and then manually drop only the wrapper by... no.

Hmm, actually here's another clean approach without ManuallyDrop: read data out, then overwrite the field with a new value before dropping? No, can't create new T.

Or: read data out, then `ptr::drop_in_place` the data field first (but it's already been read/moved, so dropping it again is wrong)...

No. ManuallyDrop is the clean solution. Let me go with it.

Actually, wait, let me reconsider. There's yet another approach: extract the data by moving the entire node out of the box, then move the data out of the node, then drop the node wrapper. But the box...

```rust
let box_ptr = old_curr.as_ptr();
let node_box = Box::from_raw(box_ptr); // Box<Node<T>>
let node = Box::into_raw(node_box); // convert back to raw, Box<Node<T>> consumed, memory still allocated
let node_ref = &mut *node; // &mut Node<T>
let Node { data, .. } = (*node_ref).clone()?; // no, can't clone
```

No, this doesn't work without Clone.

OK, ManuallyDrop it is. Let me also reconsider: is there an issue with `ptr::read` leaving `ManuallyDrop<T>` field in a valid-but-uninitialized state that then gets dropped? Since `ManuallyDrop::drop` is a no-op, no issue. And `Box::from_raw` + drop frees memory. 

Let me also double check: after `ptr::read(&(*node_ptr).data)`, the `ManuallyDrop<T>` at that location is "moved from" (uninitialized). But we never read it again (we free the box). And the box's drop runs `ManuallyDrop::drop` which does nothing. So no UB. 

Now, let me reconsider the variance and Send/Sync with `ManuallyDrop`. `ManuallyDrop<T>` is covariant over `T`? Let me check. `ManuallyDrop<T>` is covariant over `T` (I believe it is, since it's basically a newtype). Actually, let me verify: the docs say `ManuallyDrop<T>` is covariant over T. Yes. So `data: ManuallyDrop<T>` in `Node<T>` keeps it covariant. Good.

Wait, actually, I want to double-check that `ManuallyDrop<T>` is covariant. Hmm. Let me think. `ManuallyDrop<T>` is `pub struct ManuallyDrop<T>(pub T);`. Its variance is determined by its fields, which is `T`. So it should be covariant over `T`. But there might be a manual impl. Let me not worry; even if it were invariant, I could use `PhantomData`. But I believe it's covariant.

Hmm, actually, I realize I should double-check this. Let me recall... `ManuallyDrop` variance. I'm fairly sure `ManuallyDrop<T>` is covariant in `T`. Let me proceed and if needed add PhantomData.

Actually, to be safe about variance, let me reconsider the whole structure. The main concern for covariance is the pointers. `NonNull<Node<T>>` is covariant. If I use `PhantomData<T>` somewhere for drop check, that's covariant too.

Wait, do I need `PhantomData<T>` for drop check? Let me think. The `LinkedList` owns `Node<T>` values (via boxes). When we drop the list, we drop the nodes, which drop the `T` data. So the `T` values are owned. For the compiler to know this (for drop check / variance), we might want `PhantomData<T>`. 

Actually, for variance, we want covariance, so `PhantomData<T>` (covariant) is appropriate if needed. For drop check, since we genuinely drop `T` values, `PhantomData<T>` correctly signals this.

Hmm, but do we have boxes or raw pointers? We use raw pointers `NonNull<Node<T>>` in the links, but the actual ownership is via `Box<Node<T>>` which we reconstruct during drop. So the `T` is owned. I think adding `PhantomData<T>` is good practice here for correct drop check behavior. But it's `PhantomData<T>` which is covariant, so variance is preserved.

Wait, but actually, if I use `PhantomData<T>`, does it affect Send/Sync? `PhantomData<T>: Send` iff `T: Send`, and `: Sync` iff `T: Sync`. So if I manually implement Send/Sync as `unsafe impl<T: Send> Send for LinkedList<T>`, that's fine.

Actually, let me reconsider. Do I even need PhantomData? The struct fields are `head`, `tail` (NonNull), `len` (usize). Without PhantomData, the compiler infers variance from these. `NonNull<Node<T>>` is covariant. So `LinkedList<T>` is covariant without PhantomData. But for drop check... hmm. Actually, without PhantomData<T>, the compiler thinks `LinkedList<T>` doesn't own `T`, which could affect drop check (allowing something that drops early). But for correctness of THIS exercise, variance and Send/Sync are what matter. Let me include `PhantomData<T>` to be safe and correct.

Hmm, wait. Actually, let me reconsider. If I include `PhantomData<T>`, then `LinkedList<T>: Send` requires `T: Send` (auto-derived), which is what we want. And I manually impl Send/Sync anyway. Let me include PhantomData for correctness.

But actually, there's a subtlety. If `LinkedList` has `PhantomData<T>` and I manually write `unsafe impl<T: Send> Send for LinkedList<T> {}`, that's fine. But do I need PhantomData for the manual impl to be sound? The manual impl claims `LinkedList<T>: Send` when `T: Send`. Is that sound? The list contains `Node<T>` with `T` data. If `T: Send`, then moving the list across threads is safe because the `T` data can be sent. The raw pointers (`NonNull`) — `NonNull<Node<T>>` is `Send` when `Node<T>: Send`, i.e., when `T: Send` (since pointers are Copy/trivial and Node's other fields are Send). So yes, sound. Good.

Let me now also reconsider: do I actually need `PhantomData` for variance to work correctly with the `advanced` test? The `advanced` test checks covariance implicitly by using the list with different lifetimes. Let me make sure covariance holds.

`LinkedList<T>` fields:
- `head: Option<NonNull<Node<T>>>` — covariant in T ✓
- `tail: Option<NonNull<Node<T>>>` — covariant in T ✓
- `len: usize` — no T
- `_marker: PhantomData<T>` — covariant in T ✓

So covariant. Good.

`Cursor<'a, T>`:
- `list: &'a mut LinkedList<T>` — `&mut` is covariant in T (and in 'a). ✓
- `curr: Option<NonNull<Node<T>>>` — covariant ✓

`Iter<'a, T>`:
- `next: Option<NonNull<Node<T>>>` — covariant ✓
- `_marker: PhantomData<&'a T>` — covariant in both ✓

Great, all covariant.

Wait, but the cursor has `&'a mut LinkedList<T>`. For the iterator, `Iter` has `PhantomData<&'a T>`. Hmm, but the iterator's lifetime is tied to `&self`. Let me reconsider.

`iter(&self) -> Iter<'_, T>`. The returned `Iter` has lifetime tied to the `&self` borrow. Good.

Now, let me reconsider the variance requirement more carefully. The requirement: "a `LinkedList<&'static T>` can also be used as a `LinkedList<&'a T>`". This is covariance. With my design, `LinkedList<T>` is covariant in T. So `LinkedList<&'static X>` is a subtype of `LinkedList<&'a X>`. Good.

Now, let me also think about whether `Iter` needs to be covariant. The test might check that. With `PhantomData<&'a T>`, it's covariant in T. Good. Actually, wait, do I want `PhantomData<&'a T>` or `PhantomData<T>`? For the iterator returning `&'a T`, we want covariant in T. `PhantomData<&'a T>` is covariant in T and also encodes the lifetime. Actually, using `PhantomData<&'a T>` is idiomatic for iterators that yield `&'a T`. Let me use that. Hmm, but actually the original stub has `pub struct Iter<'a, T>(std::marker::PhantomData<&'a T>);`. Let me keep that.

Now let me write the full implementation.

Let me reconsider the node structure and whether to use `Box` internally.

Design:
```rust
struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: ManuallyDrop<T>,
}
```

Wait, but I realize there might be an issue with `ManuallyDrop` and the `insert` operations where I create nodes. Let me handle that.

Actually, let me reconsider. Do I want ManuallyDrop or should I just handle the drop manually in LinkedList's Drop?

Alternative: Keep `data: T` in Node. In LinkedList's Drop, manually extract and drop each data, then free the box. But that has the partial move issue too.

Hmm. Let me reconsider. Actually, for the Drop of LinkedList, I can iterate and drop each node's data via ptr::read then free the box... but same partial move issue if I use a local.

Wait, but in LinkedList's Drop, I can avoid the issue by reading from raw pointer and reconstructing box:
```rust
fn drop(&mut self) {
    let mut curr = self.head;
    while let Some(node_ptr) = curr {
        // read data out
        let _data = unsafe { ptr::read(&(*node_ptr).data) }; // if data: T, this reads T
        // free box
        curr = unsafe { (*node_ptr).next };
        let _box = unsafe { Box::from_raw(node_ptr) }; // drops Node, which drops data -> DOUBLE DROP!
    }
}
```

Yeah, double drop. So I need ManuallyDrop for the data field to avoid dropping data when freeing the box.

Alternatively, in Drop, I can avoid reconstructing the box and instead use `ptr::drop_in_place` on the data field first, then free... no, freeing a box without drop isn't directly possible.

OK, ManuallyDrop for data field is the cleanest. Let me go with it.

Wait, actually, here's another clean approach that avoids ManuallyDrop: use `Box<Node<T>>` but override nothing; instead, in `take` and `Drop`, extract data via `ptr::read` and then free the box by using `Box::from_raw` and then `ptr::drop_in_place` on... no.

Hmm, let me reconsider. Actually, the cleanest way to free a `Box<T>` without running `T`'s drop is:
```rust
let box = Box::from_raw(ptr);
let raw = Box::into_raw(box); // converts back to raw pointer, Box consumed, no drop
// now free the allocation manually
unsafe { alloc::alloc::dealloc(raw as *u8, layout) };
```
But this requires knowing the layout and manually deallocating, which is more complex and error-prone. ManuallyDrop is cleaner.

Actually, wait. There's an even simpler approach for freeing without drop: 
```rust
let box = Box::from_raw(ptr);
mem::forget(box); // forget the box, but the Node inside isn't dropped, and memory isn't freed!
```
No, `mem::forget` leaks memory. Bad.

So to free memory without running Node's drop, I need `Box::into_raw` + `dealloc`, OR make Node's drop cheap (via ManuallyDrop on data).

ManuallyDrop on data is cleanest. Let me go with it.

Hmm, wait, actually, let me reconsider. If data is `ManuallyDrop<T>`, then when I create a node and it's never inserted (e.g., some edge case), the ManuallyDrop won't drop. But in normal operation, all nodes get dropped via the box. And the data gets dropped either via `take` (extracted and dropped by caller)

Time is up. Stop thinking and write the final answer now.