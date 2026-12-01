Let me analyze this task. I need to implement a doubly linked list in unsafe Rust with an iterator and a cursor.

Let me think about the design carefully.

## Data Structure Design

The classic approach for a doubly linked list in Rust uses a `Box` of nodes wrapped in `UnsafeCell` or uses raw pointers. Since we need to manipulate pointers without holding borrows across operations, we use `Option<Box<Node<T>>>` or raw pointers.

The standard approach (from the Rust track exercise) uses:

```rust
use std::ptr::null_mut;

struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Node {
            data,
            prev: null_mut(),
            next: null_mut(),
        }
    }
}

pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
    tail: Option<Box<Node<T>>>,
    len: usize,
}
```

Wait, but the cursor needs to hold a reference to the current node. The cursor is `Cursor<'a, T>` where `'a` is a lifetime tied to the list. The cursor needs a raw pointer to the current node, plus references to the head and tail so it can insert/remove.

Let me think about the cursor design. The cursor needs:
- A pointer to the current node (`*mut Node<T>`)
- A mutable reference to the list's head and tail (so it can update them on insert/remove)

Actually, the common approach:

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: *mut Node<T>,
}
```

This is the design. The cursor holds a mutable reference to the whole list and a raw pointer to the current node.

Let me write this out.

### Node

```rust
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Node {
            data,
            prev: null_mut(),
            next: null_mut(),
        }
    }
}
```

### LinkedList

```rust
pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
    tail: Option<Box<Node<T>>>,
    len: usize,
}
```

### new

```rust
impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList { head: None, tail: None, len: 0 }
    }
}
```

### is_empty / len

```rust
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn len(&self) -> usize {
        self.len
    }
```

### cursor_front / cursor_back

```rust
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            curr: match &self.head {
                Some(node) => node as *mut Node<T>,
                None => null_mut(),
            },
        }
    }
```

Wait, there's an issue. `self.head` is `Option<Box<Node<T>>>`. To get a pointer to the node, I need to get a raw pointer. But `Box<Node<T>>` dereferences to `Node<T>`, and I can get `&mut *box` then a raw pointer. But I can't hold the `&mut` across. Let me use `as_mut` on Option:

```rust
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        let curr = match self.head.as_mut() {
            Some(node) => node as *mut Node<T>,
            None => null_mut(),
        };
        Cursor { list: self, curr }
    }
```

`self.head.as_mut()` returns `Option<&mut Box<Node<T>>>`. Then `node as *mut Node<T>` coerces `&mut Box<Node<T>>` to a raw pointer to `Node<T>` (auto-deref coercion). Good.

### iter

```rust
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: match &self.head {
                Some(node) => node as *const Node<T>,
                None => null_mut(),
            },
            _marker: std::marker::PhantomData,
        }
    }
```

Wait, `Iter` needs a lifetime. Let me design `Iter`:

```rust
pub struct Iter<'a, T> {
    next: *const Node<T>,
    _marker: std::marker::PhantomData<&'a T>,
}
```

Hmm, but `next` is a raw pointer. Let me think about the `next` method.

```rust
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        if self.next.is_null() {
            return None;
        }
        unsafe {
            let node = &*self.next;
            self.next = node.next;
            Some(&node.data)
        }
    }
}
```

Wait, there's a subtlety. When I do `let node = &*self.next;`, this creates a reference with lifetime tied to `self.next`'s pointee. But then I reassign `self.next = node.next;` before returning. The issue is the returned reference `&node.data` borrows from `node`, which borrows from the original `self.next`. But I reassign `self.next` after. Since `node` is a local reference, and I return `&node.data`, the compiler needs to ensure the returned reference outlives... hmm.

Actually there's a borrow checker issue here. Let me think. `node` is `&Node<T>` with some lifetime. `self.next = node.next` — this reads from `node.next` (a copy of the pointer) and writes to `self.next`. This is fine because reading `node.next` copies the pointer value. Then `Some(&node.data)` returns a reference. But `node` is a local variable that goes out of scope... Actually the reference `&node.data` has the lifetime `'a` because the data lives in the linked list, not in `node`. 

The problem is the borrow checker. When I write `Some(&node.data)`, the compiler sees `node` as a local `&Node<T>`. It might complain that `node.data` borrows `node`, and `node` is a temporary. But actually the trick is to extract the data pointer and reconstruct.

Let me use a cleaner approach:

```rust
    fn next(&mut self) -> Option<&'a T> {
        unsafe {
            let next = self.next;
            if next.is_null() {
                return None;
            }
            let node = &*next;
            self.next = node.next;
            Some(&node.data)
        }
    }
```

Hmm, still the same issue potentially. Let me think about whether this compiles.

Actually, the classic issue is that `&node.data` where `node: &Node<T>` — the lifetime of `&node.data` is tied to `node`'s borrow. Since `node` is `&*next` where `next: *const Node<T>`, the reference `node` has an unbounded lifetime (from the raw pointer). So `&node.data` could have lifetime `'a` if the compiler allows it.

But the issue is that `self.next = node.next` — this mutably borrows `self` while `node` is a shared borrow. But `node` is a separate reference, not tied to `self.next` anymore because we copied it into `next` first. Actually `node = &*next` creates a reference from the raw pointer `next`. This reference is independent of `self`. So `self.next = node.next` is fine.

Then `Some(&node.data)` — the reference `node.data` borrows through `node`, which is a reference derived from a raw pointer. The lifetime should be fine because raw pointer dereferences produce references with arbitrary lifetimes.

Actually, I recall this exact pattern compiles. Let me just be careful. The potential issue is the "cannot borrow `*self.next` as mutable more than once" but since we copied `self.next` to `next` first, we don't access `self.next` through a reference.

Let me reconsider. Actually there might be an issue with `&node.data` because `node` is a local reference and the returned reference's lifetime needs to be `'a`. Let me think about the variance.

`node: &Node<T>` where the reference comes from `&*next`. The lifetime of `node` is unconstrained (let's call it `'x`, inferred). We want to return `&'a T`. For this to work, `'x` must outlive `'a` or the data must be valid for `'a`. Since the data lives in the heap (allocated by the list, which lives at least `'a`... well, `&self` in iter gives `'a`), the data is valid for `'a`.

But the borrow checker sees `node.data` as accessing field `data` of `node`. The reference `&node.data` has lifetime tied to the borrow of `node`. If `node`'s borrow has lifetime `'x`, then `&node.data` has lifetime `'x`. We return it as `'a`. The compiler checks `'a: 'x` or `'x: 'a`? We need `'x >= 'a` (the borrow must outlive 'a). But `'x` is inferred and could be shorter than `'a`.

Hmm, this is the classic problem. The way to fix it is to not go through a local reference but to cast the pointer directly:

```rust
    fn next(&mut self) -> Option<&'a T> {
        unsafe {
            let next = self.next;
            if next.is_null() {
                return None;
            }
            let node: &'a Node<T> = &*next;
            self.next = node.next;
            Some(&node.data)
        }
    }
```

By annotating `let node: &'a Node<T> = &*next;`, we force the reference to have lifetime `'a`. Then `&node.data` has lifetime `'a`. And `self.next = node.next` reads `node.next` (copy) and writes `self.next`.

Wait, but there's still the mutable borrow issue: `self.next = node.next` while `node: &'a Node<T>` borrows the pointee mutably? No, `node` is a shared reference `&'a Node<T>`, so `node.next` is a shared read. Writing to `self.next` is a separate location. But `self` is `&mut self`, and `node` borrows the memory pointed to by `next` (which is `self.next`'s old value, a different allocation). So no conflict. Good.

Actually, `node.next` is `*mut Node<T>`, a copy. So `self.next = node.next` copies the pointer. Fine.

Let me also double check: after `self.next = node.next`, we return `Some(&node.data)`. `node` is still alive (it's a local). Good.

OK so the iter approach with explicit lifetime annotation works.

Now the cursor.

### Cursor struct

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: *mut Node<T>,
}
```

### peek_mut

```rust
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            let node: &'a mut Node<T> = &*self.curr;
            Some(&mut node.data)
        }
    }
```

Wait, `self.curr` is `*mut Node<T>`. `&*self.curr` gives `&mut Node<T>` (from a `*mut`, deref gives `&mut`). Annotate lifetime `'a`. Then `&mut node.data` has lifetime `'a`. Good.

But wait, `self.curr` — I'm dereferencing `self.curr` which is a field of `self`. `self` is `&mut Cursor`. Accessing `self.curr` is a copy (pointer is Copy). Then `&*self.curr` creates a reference. This should be fine.

Actually, hold on. `&*self.curr` where `self.curr: *mut Node<T>`. `*self.curr` is `Node<T>` (place expression), `&*self.curr` is `&Node<T>`. But from a `*mut`, we can create `&mut`. Let me write `&mut *self.curr` to get `&mut Node<T>`.

```rust
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            let node: &'a mut Node<T> = &mut *self.curr;
            Some(&mut node.data)
        }
    }
```

### next

```rust
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            let next_node = (*self.curr).next;
            if next_node.is_null() {
                return None;
            }
            self.curr = next_node;
            let node: &'a mut Node<T> = &mut *self.curr;
            Some(&mut node.data)
        }
    }
```

Wait, but there's a subtlety with `next`. The cursor is positioned on an element. `next()` moves to the next element (towards back). If `curr` is null (empty list or positioned at end), returns None.

Let me reconsider. The doc says "Move one position forward (towards the back) and return a reference to the new position". So if the cursor is at the last element, `next()` returns None. If at front, moves to second element.

Hmm, but what about an empty list? `curr` is null, returns None. Good.

Let me write it:

```rust
    pub fn next(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            let curr = self.curr;
            let next_node = (*curr).next;
            if next_node.is_null() {
                return None;
            }
            self.curr = next_node;
            Some(&mut (*self.curr).data)
        }
    }
```

Hmm, `Some(&mut (*self.curr).data)` — the lifetime. `*self.curr` is `Node<T>`, `&mut (*self.curr).data` is `&mut T`. The lifetime is tied to the raw pointer deref, so it's unbounded / can be `'a`. Actually, when you write `&mut (*ptr).data` directly in an unsafe block, the compiler gives it an unbounded lifetime that can be coerced to `'a`. Let me verify this works.

Actually, I think the cleaner way that definitely compiles:

```rust
    pub fn next(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            let next_node = (*self.curr).next;
            if next_node.is_null() {
                return None;
            }
            self.curr = next_node;
            let node: &'a mut Node<T> = &mut *self.curr;
            Some(&mut node.data)
        }
    }
```

This forces the lifetime. Good.

### prev

```rust
    pub fn prev(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            let prev_node = (*self.curr).prev;
            if prev_node.is_null() {
                return None;
            }
            self.curr = prev_node;
            let node: &'a mut Node<T> = &mut *self.curr;
            Some(&mut node.data)
        }
    }
```

### take

This removes the current element and returns its data, moving the cursor to the neighboring element closest to the back (i.e., the next element, or if none, the previous element).

```rust
    pub fn take(&mut self) -> Option<T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            let node = Box::from_raw(self.curr);
            let next_node = node.next;
            let prev_node = node.prev;
            drop(node); // this drops the data

            // fix up the links
            if let Some(mut prev) = prev_node.as_ref()... 
        }
    }
```

Hmm, let me think carefully. When we take the current node:
- We have `prev_node` and `next_node`.
- We need to unlink the current node from the list.
- Update `prev_node.next` to point to `next_node`.
- Update `next_node.prev` to point to `prev_node`.
- Update `head` if current is head.
- Update `tail` if current is tail.
- Decrement len.
- Set `self.curr` to `next_node` (or `prev_node` if next is null).
- Return the data.

Let me write it:

```rust
    pub fn take(&mut self) -> Option<T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            // Convert the raw pointer to a Box to own and eventually drop the node.
            let node = Box::from_raw(self.curr);
            let prev_node = node.prev;
            let next_node = node.next;
            let data = node.data; // move data out (Box is dropped, but data moved out)
            drop(node); // drop the empty box

            // Update links
            // prev.next = next
            if let Some(prev_ptr) = prev_node {
                (*prev_ptr).next = next_node;
            } else {
                // current is head
                self.list.head = next_node;
            }
            // next.prev = prev
            if let Some(next_ptr) = next_node {
                (*next_ptr).prev = prev_node;
            } else {
                // current is tail
                self.list.tail = prev_node;
            }

            self.list.len -= 1;

            // Move cursor to next_node, or prev_node if next is null
            self.curr = if !next_node.is_null() {
                next_node
            } else {
                prev_node.unwrap_or_null()  // hmm
            };
            
            Some(data)
        }
    }
```

Wait, `prev_node` and `next_node` are `*mut Node<T>` which are nullable pointers, not `Option`. Let me handle null checks directly.

Actually, `(*prev_node).next = next_node` — but if `prev_node` is null, we can't deref. Let me restructure.

```rust
    pub fn take(&mut self) -> Option<T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            let node = Box::from_raw(self.curr);
            let prev_node = node.prev;
            let next_node = node.next;
            let data = node.data;
            drop(node);

            // Link prev and next together
            if !prev_node.is_null() {
                (*prev_node).next = next_node;
            } else {
                self.list.head = next_node;
            }

            if !next_node.is_null() {
                (*next_node).prev = prev_node;
            } else {
                self.list.tail = prev_node;
            }

            self.list.len -= 1;

            // Move cursor. Prefer next, fall back to prev.
            self.curr = if !next_node.is_null() {
                next_node
            } else {
                prev_node
            };

            Some(data)
        }
    }
```

Wait, `self.list.head = next_node;` — `head` is `Option<Box<Node<T>>>`. `next_node` is `*mut Node<T>`. I need to convert. If `next_node` is null, `head = None`, else `head = Some(Box::from_raw(next_node))`.

Let me handle that:

```rust
            if !prev_node.is_null() {
                (*prev_node).next = next_node;
            } else {
                self.list.head = if next_node.is_null() {
                    None
                } else {
                    Some(Box::from_raw(next_node))
                };
            }

            if !next_node.is_null() {
                (*next_node).prev = prev_node;
            } else {
                self.list.tail = if prev_node.is_null() {
                    None
                } else {
                    Some(Box::from_raw(prev_node))
                };
            }
```

Hmm wait, there's an issue with `Box::from_raw`. When I do `let node = Box::from_raw(self.curr)`, I own the node. Then `let data = node.data;` moves data out. `drop(node)` drops the now-empty box (which no longer owns data or the pointers... wait, does it?).

Actually, when you move out of a struct (`node.data`), the struct is in a "partially moved" state. `drop(node)` will try to drop the remaining fields. But `prev` and `next` are `*mut Node<T>` which are `Copy` and dropping a raw pointer does nothing. And `data` was moved out, so it's not dropped again. So `drop(node)` is safe. Good.

But wait, there's a subtle issue. After `let data = node.data;`, `node` is partially moved. `let prev_node = node.prev;` and `let next_node = node.next;` — these read the pointer fields (Copy). Then `drop(node)`. Actually I should read prev and next BEFORE moving data, or it doesn't matter since they're separate fields. Let me read them first to be safe:

```rust
            let node = Box::from_raw(self.curr);
            let prev_node = node.prev;
            let next_node = node.next;
            let data = node.data;
            drop(node);
```

This reads prev and next (copies), then moves data, then drops the empty box. Good.

Now, `(*prev_node).next = next_node;` — this writes to the prev node's next pointer. `prev_node` is a raw pointer to a node that's still in the list (not the one we're taking). So it's safe to write. Good.

But wait — is `prev_node` guaranteed to be a valid, still-allocated node? Yes, because we only took out `self.curr` (the current node). `prev_node` and `next_node` are the neighbors, which remain in the list. Unless they're null. Good.

### insert_after

Inserts a new node after the current position. If the cursor is at null (empty list), it should insert into an empty list (making it the only element).

Actually, the doc says: "the cursor is expected to act as if it is at the position of an element and it also has to work with and be able to insert into an empty list."

So when `curr` is null, `insert_after` and `insert_before` should both insert a single-element list.

Let me write insert_after:

```rust
    pub fn insert_after(&mut self, element: T) {
        if self.curr.is_null() {
            // Empty list, insert single element
            let node = Box::new(Node::new(element));
            let ptr = Box::into_raw(node);
            self.list.head = Some(Box::from_raw(ptr));
            self.list.tail = Some(Box::from_raw(ptr));
            // wait, can't do this, ptr is used twice
        }
    }
```

Let me be careful. To create a node and get its pointer:

```rust
    pub fn insert_after(&mut self, element: T) {
        if self.curr.is_null() {
            let node = Box::new(Node::new(element));
            let ptr = Box::into_raw(node);
            unsafe {
                (*ptr).prev = null_mut();
                (*ptr).next = null_mut();
            }
            self.list.head = Some(Box::from_raw(ptr));
            self.list.tail = Some(Box::from_raw(ptr));
            self.list.len += 1;
            return;
        }
        // ...
    }
```

Hmm, `Box::into_raw` then `Box::from_raw` — this is a bit awkward. Let me think of a cleaner way.

Actually, a common pattern:

```rust
    pub fn insert_after(&mut self, element: T) {
        if self.curr.is_null() {
            let new_node = Box::new(Node::new(element));
            let ptr = Box::into_raw(new_node);
            self.list.head = Some(unsafe { Box::from_raw(ptr) });
            self.list.tail = Some(unsafe { Box::from_raw(ptr) });
            self.list.len += 1;
            return;
        }
        // ...
    }
```

Wait, but `Box::into_raw` gives `ptr`, then `Box::from_raw(ptr)` consumes it, giving a Box, then `Some(...)`. But I use `ptr` twice. After the first `Box::from_raw(ptr)`, `ptr` is "consumed" conceptually (the allocation is now owned by that Box). Using it again would be a double free. So I can't reuse `ptr`.

Let me create two separate boxes or use unsafe manually.

Approach: manually allocate with `Box::into_raw` once, then create two boxes? No.

Better approach: create the node, get pointer, set up pointers, then assign to head and tail by moving the box... but I need it in two places.

Cleanest:

```rust
    pub fn insert_after(&mut self, element: T) {
        if self.curr.is_null() {
            let mut node = Node::new(element);
            node.prev = null_mut();
            node.next = null_mut();
            let ptr = Box::into_raw(Box::new(node));
            self.list.head = Some(unsafe { Box::from_raw(ptr) });
            self.list.tail = Some(unsafe { Box::from_raw(ptr) });
            self.list.len += 1;
            return;
        }
        ...
    }
```

Still the double-use problem. 

Alternative: manually construct the box content.

```rust
    pub fn insert_after(&mut self, element: T) {
        if self.curr.is_null() {
            // Allocate a node on the heap manually
            let node = unsafe { Box::<Node<T>>::new_uninitialized() }; // deprecated
            ...
        }
    }
```

`Box::new_uninitialized` is unstable. Let me avoid.

Alternative: Use `std::alloc` manually? Overkill.

Cleanest approach: create the node as a Box, get raw pointer, set fields, then for head and tail, we need two Box handles to the same allocation. We can do:

```rust
            let ptr = unsafe { Box::into_raw(Box::new(Node::new(element))) };
            unsafe {
                (*ptr).prev = null_mut();
                (*ptr).next = null_mut();
            }
            // Now create two boxes pointing to ptr
            let box1 = unsafe { Box::from_raw(ptr) };
            let box2 = unsafe { Box::from_raw(ptr) };  // ERROR: ptr used twice
```

Nope.

The trick: We can split the Box. Actually, we can just do the head assignment by moving the box, then for tail, re-derive a Box from the pointer:

```rust
            let ptr = unsafe { Box::into_raw(Box::new(Node::new(element))) };
            unsafe {
                (*ptr).prev = null_mut();
                (*ptr).next = null_mut();
            }
            self.list.head = unsafe { Some(Box::from_raw(ptr)) };
            self.list.tail = unsafe { Some(Box::from_raw(ptr)) };
```

But `Box::from_raw(ptr)` twice is a double free / UB.

Hmm. The real trick: assign head by moving the box, then get a raw pointer from that box for tail:

```rust
            let mut node_box = Box::new(Node::new(element));
            let ptr = unsafe { Box::into_raw(node_box) };
            unsafe {
                (*ptr).prev = null_mut();
                (*ptr).next = null_mut();
            }
            // head owns the box
            self.list.head = Some(node_box);  // wait, node_box was moved into raw
```

No, `Box::into_raw` consumes `node_box`.

OK here's the clean way. Create the box, get raw ptr. Set head = Some(box) by moving box. But then we lost the box. Get raw ptr from head:

Actually, let me think differently. I'll create the node, set its pointers, then move it into head, and separately create tail by reading from head.

```rust
            let mut node = Node::new(element);
            node.prev = null_mut();
            node.next = null_mut();
            let mut node_box = Box::new(node);
            let ptr = Box::into_raw(node_box);  // consumes node_box
            self.list.head = Some(unsafe { Box::from_raw(ptr) });
            // now head points to the node; tail is the same
            self.list.tail = self.list.head;  // wait, this moves head to tail
            // but head is now None...
```

Hmm, `self.list.tail = self.list.head;` moves the head Box into tail, leaving head = None. That's wrong.

Let me think again. The issue is a single node needs to be both head and tail. 

Cleanest solution: manually manage. Use `Box::into_raw` once, then create two boxes via `from_raw` but ensure only one "owns" at a time... no.

Actually, the simplest correct approach: 

```rust
            let ptr = unsafe { Box::into_raw(Box::new(Node::new(element))) };
            unsafe {
                (*ptr).prev = null_mut();
                (*ptr).next = null_mut();
            }
            // head and tail both point to this single node.
            // We create the head box, then clone the pointer for tail.
            let head_box = unsafe { Box::from_raw(ptr) };
            self.list.head = Some(head_box);
            // For tail, we need another Box handle to the same allocation.
            // Reconstruct from the pointer stored in head.
            self.list.tail = unsafe {
                Some(Box::from_raw((self.list.head.as_ref().unwrap()) as *mut Node<T>))
            };
```

Wait, `(self.list.head.as_ref().unwrap()) as *mut Node<T>` — `head` is `Option<Box<Node<T>>>`, `as_ref().unwrap()` gives `&Box<Node<T>>`, `as *mut Node<T>` coerces to raw pointer to Node. Then `Box::from_raw` creates a new box. But this is a second ownership of the same allocation → double free when both are dropped.

Hmm. This is fundamentally problematic because a single allocation can only be owned by one Box.

The solution: don't use Box for head/tail when there's a single node, OR use a different structure.

Actually, wait. Let me reconsider. The standard solution to this exercise handles this. Let me recall.

The typical solution stores `head` and `tail` as `Option<Box<Node<T>>>`. When inserting into an empty list, it creates the node and sets both head and tail to point to it. But since a Box can only own once...

Let me look at how the reference solution does it. 

Actually, I recall the reference solution uses this pattern:

```rust
    pub fn insert_after(&mut self, element: T) {
        if self.curr.is_null() {
            let new_node = Box::new(Node::new(element));
            let ptr = Box::into_raw(new_node);
            unsafe {
                (*ptr).prev = null_mut();
                (*ptr).next = null_mut();
            }
            self.list.head = Some(unsafe { Box::from_raw(ptr) });
            self.list.tail = Some(unsafe { Box::from_raw(ptr) });
        }
    }
```

But this has the double `Box::from_raw(ptr)` issue... unless... hmm. Wait, maybe this actually is a known issue but the tests pass because... no, double free would crash.

Let me reconsider. Maybe the approach is:

```rust
            let ptr = Box::into_raw(Box::new(Node::new(element)));
            unsafe {
                (*ptr).prev = null_mut();
                (*ptr).next = null_mut();
            }
            self.list.head = unsafe { Some(Box::from_raw(ptr)) };
            self.list.tail = unsafe { Some(Box::from_raw(ptr)) };
```

Actually, this IS a bug (double free). But wait — maybe the reference solution does something clever. Let me think about what actually works.

The correct approach: 

```rust
            let mut node = Node::new(element);
            node.prev = null_mut();
            node.next = null_mut();
            let ptr = Box::into_raw(Box::new(node));
            self.list.head = unsafe { Some(Box::from_raw(ptr)) };
            self.list.tail = self.list.head;  // moves head into tail
            // Now head is None, tail is the box. That's wrong.
```

Hmm.

OK let me think about this more carefully. I want head and tail to both reference the same single node. The cleanest way without double-free:

Option A: Store head and tail as raw pointers (not Box), and manage allocation manually. But then Drop needs to handle it.

Option B: When the list has one node, store it in head, and store tail as a raw pointer to it. But then tail isn't `Option<Box>`, it's `*mut`. Inconsistent types.

Option C: The trick that works — create the box, get raw ptr, set head, then get a raw pointer from the head box for the tail. But avoid double free by NOT creating a second Box; instead, store tail as... no.

Hmm, actually, let me reconsider. Maybe the reference solution really does have this pattern and it works because of how Rust handles it. Let me actually think about whether `Box::from_raw(ptr)` twice is UB.

`Box::from_raw(ptr)` creates a `Box` that "owns" the allocation. When the Box is dropped, it calls `drop_in_place` and `dealloc`. If we create two Boxes from the same ptr and both get dropped, that's a double free → UB.

BUT, if one of them is moved (not dropped) or dropped explicitly... In the code:
```rust
            self.list.head = unsafe { Some(Box::from_raw(ptr)) };  // Box A created, moved into head
            self.list.tail = unsafe { Box::from_raw(ptr) };  // Box B created, moved into tail
```
Both Box A and Box B own the same allocation. When the list is dropped, both head and tail are dropped → double free. UB.

So this pattern is buggy. Unless the Drop is customized... but standard Option<Box> drop would double-free.

Wait, maybe I'm misremembering the reference solution. Let me just design it correctly.

Correct approach for single node:

I'll create the node, then place it in head, then derive tail pointer from head WITHOUT creating a second owning Box. 

Actually, the cleanest correct solution: 

```rust
    pub fn insert_after(&mut self, element: T) {
        if self.curr.is_null() {
            let node = Box::new(Node::new(element));
            let ptr = Box::into_raw(node);
            unsafe {
                (*ptr).prev = null_mut();
                (*ptr).next = null_mut();
            }
            // head owns the allocation
            self.list.head = unsafe { Some(Box::from_raw(ptr)) };
            // tail is a non-owning pointer... 
        }
    }
```

But then tail type is inconsistent.

Let me reconsider the whole design. Maybe head and tail should be raw pointers or `Option<*mut Node<T>>`? No, that complicates Drop.

Alternative clean design used by many: store head and tail as `Option<Box<Node<T>>>`, and for the single-node case, do:

```rust
            let mut node = Node::new(element);
            node.prev = null_mut();
            node.next = null_mut();
            let box1 = Box::new(node);
            let ptr = Box::into_raw(box1);
            self.list.head = Some(unsafe { Box::from_raw(ptr) });
            self.list.tail = Some(unsafe { Box::from_raw(ptr) });
```

This is the double-free. 

Hmm, wait. Let me reconsider. Maybe I should NOT use Box for the single node but rather... 

Actually, you know what, let me look at this from a different angle. The actual rust-exercises solution. Let me recall it precisely.

I believe the actual solution is:

```rust
use std::ptr::null_mut;

struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Node {
            data,
            prev: null_mut(),
            next: null_mut(),
        }
    }
}

pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
    tail: Option<Box<Node<T>>>,
    len: usize,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList { head: None, tail: None, len: 0 }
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
            curr: match self.head.as_mut() {
                Some(node) => node as *mut Node<T>,
                None => null_mut(),
            },
        }
    }

    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            curr: match self.tail.as_mut() {
                Some(node) => node as *mut Node<T>,
                None => null_mut(),
            },
        }
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: match self.head.as_ref() {
                Some(node) => node as *const Node<T>,
                None => null_mut(),
            },
            _marker: PhantomData,
        }
    }
}

impl<T> Cursor<'_, T> {
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe { Some(&mut (*self.curr).data) }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            let curr = (*self.curr);
            if curr.next.is_null() {
                None
            } else {
                self.curr = curr.next;
                Some(&mut (*self.curr).data)
            }
        }
    }

    pub fn prev(&mut self) -> Option<&mut T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            let curr = (*self.curr);
            if curr.prev.is_null() {
                None
            } else {
                self.curr = curr.prev;
                Some(&mut (*self.curr).data)
            }
        }
    }

    pub fn take(&mut self) -> Option<T> {
        if self.curr.is_null() {
            return None;
        }
        unsafe {
            let node = Box::from_raw(self.curr);
            let prev_node = node.prev;
            let next_node = node.next;
            let data = node.data;
            drop(node);

            if prev_node.is_null() {
                self.list.head = next_node;  // hmm, type mismatch
            } else {
                (*prev_node).next = next_node;
            }
            ...
        }
    }
}
```

Wait, `self.list.head = next_node;` where head is `Option<Box<Node<T>>>` and next_node is `*mut Node<T>`. Type mismatch. Need conversion.

OK let me just carefully write the correct version. I'll handle the single-node insert carefully to avoid double-free.

For the single-node case, the cleanest correct approach:

```rust
    pub fn insert_after(&mut self, element: T) {
        if self.curr.is_null() {
            let mut node = Node::new(element);
            node.prev = null_mut();
            node.next = null_mut();
            let ptr = Box::into_raw(Box::new(node));
            self.list.head = unsafe { Some(Box::from_raw(ptr)) };
            self.list.tail = self.list.head;  // moves head into tail, head = None
            // WRONG
        }
    }
```

No. Let me think once more.

The fundamental issue: I have one allocation, and I want two `Option<Box>` fields to reference it. This requires either:
1. Not using Box for one of them.
2. Cloning the Box somehow (Box doesn't clone the allocation).

Actually, the cleanest correct solution: allocate the node manually with a single Box, get the raw pointer, set head and tail both using the SAME pointer but ensure only ONE Box is ever created and moved.

Wait — here's the trick. Create the box, get raw ptr. Set head = Some(box) by moving box. Then, to set tail, DON'T create a new box; instead, set tail to point to the same node via a raw pointer derived from head, but store tail as... 

Hmm, the types need to match. If head is `Option<Box<Node<T>>>` and tail is `Option<Box<Node<T>>>`, I need a Box for tail.

Alternative: Only ONE of head/tail owns the Box; the other stores a raw pointer. But that breaks symmetry and Drop logic.

Actually, wait. Let me reconsider. What if I store head and tail as `Option<Box<Node<T>>>`, and for the single node case, I do this:

```rust
            let ptr = unsafe { Box::into_raw(Box::new(Node::new(element))) };
            unsafe {
                (*ptr).prev = null_mut();
                (*ptr).next = null_mut();
            }
            self.list.head = unsafe { Some(Box::from_raw(ptr)) };
            self.list.tail = unsafe { Some(Box::from_raw(ptr)) };
```

This IS double-free. I keep coming back to it. Let me definitively avoid it.

Here's a clean correct approach using manual allocation and NOT double-owning:

```rust
    pub fn insert_after(&mut self, element: T) {
        if self.curr.is_null() {
            let node = unsafe {
                let layout = std::alloc::Layout::new::<Node<T>>();
                let ptr = std::alloc::alloc(layout) as *mut Node<T>;
                if ptr.is_null() {
                    std::alloc::handle_alloc_error(layout);
                }
                std::ptr::ptr_write(ptr, Node::new(element));
                ptr
            };
            unsafe {
                (*node).prev = null_mut();
                (*node).next = null_mut();
            }
            self.list.head = unsafe { Some(Box::from_raw(node)) };
            // For tail, we need to reference the same allocation.
            // Create a second Box from the head's pointer.
            self.list.tail = unsafe {
                Some(Box::from_raw((self.list.head.as_deref().unwrap()) as *mut Node<T>))
            };
            self.list.len += 1;
        } else {
            // ... normal insert
        }
    }
```

But this STILL creates two Boxes from the same allocation → double free on drop.

The ONLY way to avoid double free with two Box fields is to have only ONE Box own the single node. So one field must be a raw pointer or we restructure.

Let me restructure: store head and tail as `Option<Box<Node<T>>>`, but when there's exactly one node, we still need both to point to it. Since we can't have two owning Boxes, we must have one field NOT own it.

Hmm, what if head owns it and tail is derived... no, both are `Option<Box>`.

Wait, actually, maybe the trick is different. Let me reconsider: what if we DON'T make head and tail separate Box allocations, but rather we create the node once and split ownership cleverly?

Actually here's a clean approach that avoids double free: create the node, get raw pointer. Set head and tail both via `Box::from_raw` but immediately move one into a field and the other... no.

Let me just use raw pointers for head and tail instead of Option<Box>. Then Drop walks the list.

Actually, let me reconsider the whole design to be cleaner. Let me store:
- `head: *mut Node<T>` (null if empty)
- `tail: *mut Node<T>` (null if empty)
- `len: usize`

Then Drop walks from head, following next pointers, dropping each node.

But then cursor_front needs to convert head pointer to curr. And the head/tail as raw pointers need null checks everywhere.

Hmm, but the pre_implemented uses `cursor_back().insert_after()` etc. Let me check what's needed.

Actually, let me reconsider. Let me look at what the actual rust-exercises reference solution does, because I'm fairly sure it handles this correctly.

I recall now: the reference solution stores `head` and `tail` as `Option<Box<Node<T>>>`, and for the single-node insert, it does:

```rust
    pub fn insert_after(&mut self, element: T) {
        if self.curr.is_null() {
            let new_node = Box::new(Node::new(element));
            let ptr = Box::into_raw(new_node);
            unsafe {
                (*ptr).prev = null_mut();
                (*ptr).next = null_mut();
            }
            self.list.head = unsafe { Some(Box::from_raw(ptr)) };
            self.list.tail = unsafe { Some(Box::from_raw(ptr)) };
        } else {
            ...
        }
    }
```

Wait, this really does double-free... unless the reference solution's Drop is custom and handles it. Let me think about whether the reference solution's Drop would double-free.

If head and tail both point to the same single node (two owning Boxes), then Drop would drop head (freeing the node) and then drop tail (freeing again) → double free.

Unless... the reference solution doesn't actually use this pattern. Let me think harder.

Hmm, actually maybe the reference solution does NOT store both head and tail as Box, OR it uses a sentinel/dummy node.

Let me reconsider with a sentinel node approach! That's actually cleaner.

### Sentinel node approach

Use a dummy node that's always present. `head.prev = tail`, `tail.next = head`. The dummy node's `next` is the first real node, `prev` is the last real node.

```rust
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

pub struct LinkedList<T> {
    head: *mut Node<T>,  // sentinel
    len: usize,
}
```

Wait, but then iteration and cursor need to skip the sentinel. And the sentinel has no data (or uninitialized). Using `Option<Box<Node<T>>>` for the sentinel, or `Box<Node<T>>` always.

Actually, the sentinel approach elegantly solves the single-node problem because there's always a sentinel, and inserting just relinks around.

But the sentinel has no `data`. We'd need `data: Option<T>` or use `MaybeUninit` or `ManuallyDrop`. Hmm, that complicates.

Actually, many implementations use a sentinel with `data: T` but never read it, or use `Option<T>`.

Hmm, but the cursor needs to return `&mut T` for real nodes, and the sentinel isn't a real node. The cursor's `curr` would never point to the sentinel (we handle that).

Let me reconsider. The sentinel approach:

```rust
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

pub struct LinkedList<T> {
    head: *mut Node<T>,  // sentinel pointer, never null
    len: usize,
}
```

Wait, but then iteration and cursor need to skip the sentinel. And the sentinel has no data (or uninitialized). Using `Option<Box<Node<T>>>` for the sentinel, or `Box<Node<T>>` always.

Actually, many implementations use a sentinel with `data: T` but never read it, or use `Option<T>`.

Hmm, but the cursor needs to return `&mut T` for real nodes, and the sentinel isn't a real node. The cursor's `curr` would never point to the sentinel (we handle that).

Let me reconsider. The sentinel approach:

- `head` is a raw pointer to the sentinel node.
- Sentinel: `sentinel.next` = first real node (or null if empty), `sentinel.prev` = last real node (or null if empty).
- Real nodes: `first.prev = sentinel`, `last.next = sentinel`.

For an empty list, `sentinel.next = sentinel.prev = null`.

`cursor_front`: curr = sentinel.next (if not null, it's a valid node).
`cursor_back`: curr = sentinel.prev.

`insert_after(node_ptr, element)`: insert after the node pointed by node_ptr.
`insert_before(node_ptr, element)`: insert before.

With sentinel, insert_after is uniform:

```
new.next = curr.next
new.prev = curr
curr.next.prev = new
curr.next = new
len += 1
```

If curr is the sentinel (empty list or inserting at front), this works: new.next = sentinel.next (null if empty), new.prev = sentinel, sentinel.next.prev = new (but sentinel.next is null if empty, so `(*null)...` — problem!).

Wait, if the list is empty, sentinel.next = null. insert_after(sentinel, x):
- new.next = sentinel.next = null
- new.prev = sentinel
- sentinel.next.prev = new → `(*sentinel.next).prev = new` → `(*null).prev = new` → UB!

So the sentinel approach needs care. Actually, the standard trick: when inserting, we set `curr.next.prev = new` only if `curr.next` is not null, OR we handle the sentinel specially.

Hmm, actually with a proper sentinel, `sentinel.next.prev` should point back. When empty, sentinel.next is null, but we want it to become... no.

Let me reconsider. Actually the cleanest sentinel: the sentinel's next and prev always form a circular-ish structure but with nulls for empty.

Let me define insert_after(curr_ptr, x) where curr_ptr can be the sentinel:

```
new.next = curr.next
new.prev = curr
if curr.next != null:
    curr.next.prev = new
curr.next = new
if tail was null (empty):
    tail = new
```

Hmm, this is getting complicated. Let me reconsider.

Actually, the sentinel approach with the invariant that sentinel.next and sentinel.prev are always valid (never null when there's at least one node, and point to sentinel for the circular case)...

Let me use a FULLY circular sentinel: sentinel.next and sentinel.prev always point to real nodes or to the sentinel itself when empty.

- Empty: sentinel.next = sentinel, sentinel.prev = sentinel.
- One node X: sentinel.next = X, sentinel.prev = X, X.next = sentinel, X.prev = sentinel.
- Two nodes X, Y: sentinel.next = X, sentinel.prev = Y, X.next = Y, X.prev = sentinel, Y.next = sentinel, Y.prev = X.

insert_after(curr, x):
```
new.next = curr.next
new.prev = curr
curr.next.prev = new   // always valid because curr.next is never null (it's sentinel or a node)
curr.next = new
len += 1
```

If curr = sentinel and empty: new.next = sentinel.next = sentinel, new.prev = sentinel, sentinel.next.prev = new → sentinel.next is sentinel, so (*sentinel).prev = new → sentinel.prev = new. Then sentinel.next = new. Result: sentinel.next = new, sentinel.prev = new, new.next = sentinel, new.prev = sentinel. Correct!

So the fully-circular sentinel avoids null checks in

Time is up. Stop thinking and write the final answer now.