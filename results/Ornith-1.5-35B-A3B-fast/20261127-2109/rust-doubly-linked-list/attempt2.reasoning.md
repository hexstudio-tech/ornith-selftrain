Let me implement the doubly linked list. Let me think through the design carefully.

The struct is `LinkedList<T>` which holds a head pointer and a length. Each node has data, prev, next pointers. Since nodes can be removed and reinserted, we need to use `Box` for nodes and `NonNull` for pointers.

Let me design:

```rust
use std::ptr;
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
    _marker: PhantomData<T>,
}
```

Wait, the struct is defined as `pub struct LinkedList<T>(std::marker::PhantomData<T>);` — a tuple struct with a single field. I need to change this to have the fields I need. Let me rewrite.

Actually, I can change the struct definition since it's an editable file. Let me define the fields properly.

Let me think about the cursor. The cursor holds a reference to the list (`&'a mut LinkedList<T>`) and an optional position (`Option<NonNull<Node<T>>>`). This is the standard approach.

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    pos: Option<NonNull<Node<T>>>,
}
```

Let me write all the methods.

For `LinkedList`:
- `new()`: empty list
- `is_empty()`: `self.len == 0`
- `len()`: `self.len`
- `cursor_front()`: cursor at head
- `cursor_back()`: cursor at tail
- `iter()`: Iter from head

For `Cursor`:
- `peek_mut()`: `self.pos.map(|p| unsafe { &mut (*p.as_ptr()).data })`
- `next()`: move to next node, return its data
- `prev()`: move to prev node
- `take()`: remove current element
- `insert_after()`: insert after current position
- `insert_before()`: insert before current position

Let me implement helper methods on LinkedList for manipulation:
- `push_node(node)`: push a node to front (used by cursor_front insert_before)
- `pop_node()`: pop from front
- `push_back_node(node)`
- `pop_back_node()`

Actually, let me think about the invariants. The cursor's position is a `NonNull` into the list. When we insert or take, we modify the list.

Let me write helper functions:

```rust
impl<T> LinkedList<T> {
    fn push_front(&mut self, node: Node<T>) {
        let node = Box::into_raw(Box::new(node));
        let node_ref = unsafe { Node::from_raw(node) };
        // set next
        node_ref.next = self.head;
        // set prev of old head
        if let Some(old_head) = self.head {
            unsafe { (*old_head.as_ptr()).prev = Some(NonNull::from(node_ref)) };
        }
        self.head = Some(NonNull::from(node_ref));
        if self.tail.is_none() {
            self.tail = Some(NonNull::from(node_ref));
        }
        self.len += 1;
    }
    ...
}
```

Hmm, this is getting complex with the raw pointer handling. Let me use a cleaner approach with a helper that wraps a raw pointer into a `Box` temporarily to mutate it, then convert back to `NonNull`.

Actually, the cleanest approach: use `Box<Node<T>>` and convert to `NonNull` via `Box::into_raw`. Then to mutate, use `unsafe { &mut *ptr }`.

Let me write:

```rust
impl<T> LinkedList<T> {
    fn push_front_node(&mut self, mut node: Box<Node<T>>) {
        let node_ptr = Box::into_raw(node);
        let node_ref = unsafe { &mut *node_ptr };
        node_ref.prev = None;
        node_ref.next = self.head;
        if let Some(old_head) = self.head {
            unsafe { (*old_head.as_ptr()).prev = Some(NonNull::new(node_ptr).unwrap()) };
        } else {
            self.tail = Some(NonNull::new(node_ptr).unwrap());
        }
        self.head = Some(NonNull::new(node_ptr).unwrap());
        self.len += 1;
    }
}
```

Wait, there's a subtlety. `NonNull::new(node_ptr)` — since `node_ptr` comes from `Box::into_raw`, it's non-null. So `.unwrap()` is safe. Actually let me use `NonNull::from(node_ref)` which is cleaner.

Let me be careful. `Box::into_raw(node)` returns a raw pointer that's non-null. Let me store it.

Let me rewrite more carefully:

```rust
impl<T> LinkedList<T> {
    fn push_front_node(&mut self, node: Box<Node<T>>) {
        let node_ptr = Box::into_raw(node);
        let node_ref = unsafe { &mut *node_ptr };
        node_ref.prev = None;
        node_ref.next = self.head;
        let nn = NonNull::new(node_ptr).unwrap();
        if let Some(old_head) = self.head {
            unsafe { (*old_head.as_ptr()).prev = Some(nn) };
        } else {
            self.tail = Some(nn);
        }
        self.head = Some(nn);
        self.len += 1;
    }
}
```

Hmm wait, there's a borrow issue. `node_ref` is a mutable borrow of the node. Then I do `(*old_head.as_ptr()).prev = ...`. These are different nodes (old_head is in the list, node is new), so no aliasing issue as long as old_head != node. But the borrow checker doesn't know that. Actually, `node_ref` borrows from `node_ptr`, and `old_head.as_ptr()` is a different pointer. The issue is that `node_ref` borrow is held while I access `old_head`. Since they point to different memory, this is safe in practice, but the borrow checker might complain if it thinks they could alias.

Actually, raw pointers don't participate in borrow checking, so `(*old_head.as_ptr()).prev = ...` doesn't conflict with `node_ref` borrow. The `node_ref` borrow is on the memory pointed to by `node_ptr`. Accessing `old_head.as_ptr()` memory is separate. No conflict. Good.

But wait, actually there IS a potential issue: the mutable reference `node_ref` is derived from `node_ptr`. When I later do `self.head = Some(nn)` where `nn` is derived from `node_ptr`, that's fine. The `node_ref` borrow ends before that.

Let me simplify and just use raw pointer access throughout.

Actually, let me reconsider. Let me define a helper `Node` with an unsafe constructor.

Let me write the whole thing cleanly.

```rust
use std::ptr::NonNull;
use std::marker::PhantomData;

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

Now the methods. Let me think about what manipulation helpers I need.

The cursor needs to:
1. Insert after current position (or if current is None, insert at back)
2. Insert before current position (or if current is None, insert at front)
3. Take current element

Let me implement these directly on the cursor, calling private LinkedList methods.

For `insert_after`:
- If `self.pos` is `Some(node)`: insert new node after `node`.
- If `self.pos` is `None`: insert at back (since cursor on empty list acts as if at back... actually the note says "work with and be able to insert into an empty list").

Wait, let me re-read: "the cursor is expected to act as if it is at the position of an element and it also has to work with and be able to insert into an empty list."

So when the cursor is on an empty list (pos is None), `insert_after` should insert... at the back? And `insert_before` should insert at the front? Let me check the test.

`cursor_insert_before_on_empty_list`: inserts before on empty list, expects the element to be there.

`basics_push_back_pop_front`: push_back uses cursor_back().insert_after. push_front uses cursor_front().insert_before.

Let me think about `cursor_back()` on empty list. It returns a cursor at tail, which is None. Then `insert_after` inserts... Let's see, push_back should add to back. So insert_after on empty (pos=None) should add to back.

`cursor_front()` on empty list returns cursor at head (None). `insert_before` should add to front.

So:
- `insert_after` when pos is None → insert at front (or back, same thing for empty)
- `insert_before` when pos is None → insert at front (or back, same thing)

For a non-empty list:
- `insert_after` with pos=Some → insert after that node
- `insert_before` with pos=Some → insert before that node

Let me implement.

```rust
impl<T> Cursor<'_, T> {
    pub fn insert_after(&mut self, element: T) {
        let new_node = Box::new(Node { data: element, prev: None, next: None });
        let node_ptr = Box::into_raw(new_node);
        if let Some(pos) = self.pos {
            let pos = pos.as_ptr();
            let new_ref = unsafe { &mut *node_ptr };
            // link new node
            new_ref.prev = Some(pos as *const Node<T> as *mut Node<T>...);
            ...
        }
    }
}
```

Hmm, let me be careful with the NonNull conversions.

Let me write a cleaner version. I'll create the node, convert to raw pointer, then set up links.

```rust
impl<T> Cursor<'_, T> {
    fn create_node(&self, element: T) -> NonNull<Node<T>> {
        let node = Box::new(Node { data: element, prev: None, next: None });
        let ptr = Box::into_raw(node);
        NonNull::new(ptr).unwrap()
    }

    pub fn insert_after(&mut self, element: T) {
        let new_node = self.create_node(element);
        let new_ptr = new_node.as_ptr();
        
        match self.pos {
            Some(pos) => {
                let pos = pos.as_ptr();
                unsafe {
                    let pos_ref = &mut *pos;
                    let new_ref = &mut *new_ptr;
                    // insert new after pos
                    let old_next = pos_ref.next;
                    pos_ref.next = Some(new_node);
                    new_ref.prev = Some(NonNull::new_unchecked(pos));
                    new_ref.next = old_next;
                    if let Some(next) = old_next {
                        (*next.as_ptr()).prev = Some(new_node);
                    } else {
                        // pos was tail
                        self.list.tail = Some(new_node);
                    }
                }
                self.pos = Some(new_node);
            }
            None => {
                // insert at front
                unsafe {
                    let new_ref = &mut *new_ptr;
                    new_ref.prev = None;
                    new_ref.next = self.list.head;
                    if let Some(old_head) = self.list.head {
                        (*old_head.as_ptr()).prev = Some(new_node);
                    } else {
                        self.list.tail = Some(new_node);
                    }
                    self.list.head = Some(new_node);
                }
                self.pos = Some(new_node);
            }
        }
        self.list.len += 1;
    }
}
```

Wait, there's a borrow issue again. `pos_ref` is a mutable borrow of `*pos`, and `new_ref` is a mutable borrow of `*new_ptr`. These are different memory locations. But the borrow checker sees both as active simultaneously. Since they're different pointers, it's safe, but does the borrow checker allow it?

`pos_ref = &mut *pos` borrows memory at `pos`.
`new_ref = &mut *new_ptr` borrows memory at `new_ptr`.
These are two different mutable borrows of different locations. The borrow checker allows multiple mutable borrows as long as they don't alias. But how does it know they don't alias? Raw pointers don't participate in borrow checking, so `&mut *pos` and `&mut *new_ptr` — the compiler needs to prove the pointers differ. It generally can't prove that for arbitrary raw pointers, so it might reject this due to potential aliasing.

Hmm. Actually, the borrow checker for `&mut *raw` — it creates a borrow with some lifetime. Two mutable borrows of the same type... The issue is provenance and aliasing. In practice, Rust's borrow checker does allow two `&mut` to different raw pointers in many cases, but not always when it can't prove they're different.

Actually, I recall that the borrow checker does NOT generally allow two simultaneous mutable references derived from raw pointers if it can't prove they're distinct. Let me avoid this by being careful about borrows.

One approach: don't hold two mutable references at once. Do the pointer swaps one at a time.

Let me restructure to avoid simultaneous mutable borrows:

```rust
match self.pos {
    Some(pos) => {
        let pos = pos; // NonNull
        let old_next = unsafe { (*pos.as_ptr()).next };
        // Now set up new node
        unsafe {
            (*new_ptr).prev = Some(pos);
            (*new_ptr).next = old_next;
        }
        unsafe { (*pos.as_ptr()).next = Some(new_node) };
        if let Some(next) = old_next {
            unsafe { (*next.as_ptr()).prev = Some(new_node) };
        } else {
            self.list.tail = Some(new_node);
        }
        self.pos = Some(new_node);
    }
    ...
}
self.list.len += 1;
```

Here I don't hold two mutable refs simultaneously. I read `old_next` first (immutable borrow that ends), then do individual writes. Each write is a separate statement. This avoids the aliasing issue.

But wait, reading `(*pos.as_ptr()).next` — that's an immutable borrow of `*pos`. Then writing `(*new_ptr).prev = ...` is a mutable borrow of `*new_ptr`. Different locations, fine. Then `(*pos.as_ptr()).next = Some(new_node)` writes to `*pos`. Fine.

Actually the concern is only when two mutable borrows overlap. By doing one operation at a time and not holding references across operations, we avoid it. Let me make sure each unsafe block does minimal work.

Actually, I realize a cleaner pattern is to not use `&mut` references at all, but use the raw pointer directly with `ptr::addr_of_mut!` or just dereference the raw pointer in each statement. Since each statement is independent, the borrow checker is fine.

Let me reconsider. When I write `unsafe { (*new_ptr).prev = Some(pos); }`, this creates a temporary `&mut *new_ptr` for the duration of that statement. It's dropped at the end of the statement. So no lingering borrow. Good.

Let me write the full implementation carefully.

Actually, let me reconsider the overall structure. I'll add private helper methods to `LinkedList` for the low-level node manipulation, and have the cursor call them. But the task says "all modifications of the list should be done through the cursor struct to minimize duplication." So I should have the cursor do the work, and LinkedList methods delegate to cursor.

Let me define private helpers on LinkedList that the cursor uses. These are "private functions where the caller has to maintain safety-critical invariants" — but actually these helpers maintain their own invariants internally, so they don't need to be unsafe. Let me think... The helpers take ownership of a `Box<Node>` and insert it at a known position. They maintain the invariants internally. They're safe. Good.

Actually, let me reconsider. The task says: "Any function where the caller has to maintain safety-critical invariants should be marked unsafe." The low-level helpers maintain their own invariants, so they can be safe. But maybe it's cleaner to make them unsafe since they deal with raw pointers. Hmm, but if they take a `Box<Node>` and a position, they can fully manage correctness internally. Let me make them safe.

Wait, but there's a subtlety: if I pass a position as `NonNull`, the caller needs to ensure it's valid (points into the list). But that's a weaker invariant. Let me just make the helpers take well-formed inputs.

Let me design the helper functions:

```rust
impl<T> LinkedList<T> {
    fn push_front_node(&mut self, node: Box<Node<T>>) {
        let ptr = Box::into_raw(node);
        unsafe {
            (*ptr).prev = None;
            (*ptr).next = self.head;
        }
        let nn = NonNull::new(ptr).unwrap();
        if let Some(old_head) = self.head {
            unsafe { (*old_head.as_ptr()).prev = Some(nn) };
        } else {
            self.tail = Some(nn);
        }
        self.head = Some(nn);
        self.len += 1;
    }

    fn push_back_node(&mut self, node: Box<Node<T>>) {
        let ptr = Box::into_raw(node);
        unsafe {
            (*ptr).next = None;
            (*ptr).prev = self.tail;
        }
        let nn = NonNull::new(ptr).unwrap();
        if let Some(old_tail) = self.tail {
            unsafe { (*old_tail.as_ptr()).next = Some(nn) };
        } else {
            self.head = Some(nn);
        }
        self.tail = Some(nn);
        self.len += 1;
    }

    fn pop_front_node(&mut self) -> Option<Box<Node<T>>> {
        self.head.take().map(|head| {
            let head_ptr = head.as_ptr();
            unsafe {
                let next = (*head_ptr).next;
                (*head_ptr).next = None;
                (*head_ptr).prev = None;
                self.len -= 1;
                match next {
                    Some(n) => {
                        (*n.as_ptr()).prev = None;
                        self.head = Some(n);
                    }
                    None => {
                        self.tail = None;
                    }
                }
            }
            Box::from_raw(head_ptr)
        })
    }

    fn pop_back_node(&mut self) -> Option<Box<Node<T>>> {
        self.tail.take().map(|tail| {
            let tail_ptr = tail.as_ptr();
            unsafe {
                let prev = (*tail_ptr).prev;
                (*tail_ptr).next = None;
                (*tail_ptr).prev = None;
                self.len -= 1;
                match prev {
                    Some(p) => {
                        (*p.as_ptr()).next = None;
                        self.tail = Some(p);
                    }
                    None => {
                        self.head = None;
                    }
                }
            }
            Box::from_raw(tail_ptr)
        })
    }
}
```

These are all safe helper functions. Good.

Now the cursor:

```rust
impl<T> Cursor<'_, T> {
    fn create_node(&self, element: T) -> Box<Node<T>> {
        Box::new(Node { data: element, prev: None, next: None })
    }

    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.pos.map(|p| unsafe { &mut (*p.as_ptr()).data })
    }

    pub fn next(&mut self) -> Option<&mut T> {
        let next = self.pos.and_then(|p| unsafe { (*p.as_ptr()).next });
        self.pos = next;
        self.pos.map(|p| unsafe { &mut (*p.as_ptr()).data })
    }

    pub fn prev(&mut self) -> Option<&mut T> {
        let prev = self.pos.and_then(|p| unsafe { (*p.as_ptr()).prev });
        self.pos = prev;
        self.pos.map(|p| unsafe { &mut (*p.as_ptr()).data })
    }

    pub fn take(&mut self) -> Option<T> {
        // remove current node
        ...
    }

    pub fn insert_after(&mut self, element: T) {
        ...
    }

    pub fn insert_before(&mut self, element: T) {
        ...
    }
}
```

Wait, there's a borrow issue in `peek_mut`, `next`, `prev`. `self.pos.map(|p| unsafe { &mut (*p.as_ptr()).data })` returns a reference with lifetime tied to `&mut self`. That's the intended behavior — the returned reference borrows from the list through the cursor.

But there's a subtle issue: `self.pos.map(...)` — the closure borrows `self.pos` immutably and returns a mutable reference into it. The lifetime of the returned reference should be tied to `&mut self`. Let me check the signature: `pub fn peek_mut(&mut self) -> Option<&mut T>`. The `&mut self` has an implicit lifetime, and the returned `&mut T` is tied to it. So `self.pos.map(|p| ...)` — the closure captures `p` by value (NonNull is Copy), and returns `&mut (*p.as_ptr()).data`. The lifetime of this reference is tied to `&mut self` because... hmm, actually the reference points to data inside the node, which is pointed to by `p` which came from `self.pos`. 

Let me think about lifetimes. `self.pos: Option<NonNull<Node<T>>>`. `NonNull` is `Copy`. When I do `self.pos.map(|p| unsafe { &mut (*p.as_ptr()).data })`, the returned reference's lifetime — the compiler needs to infer it. Since `p` is a copy of a value from `self.pos`, and we're returning a reference derived from `p.as_ptr()`, the reference's lifetime is inferred based on... the inputs. `p` is `Copy`, so it doesn't carry a lifetime from `self`. Hmm.

Actually, the issue is that `&mut (*p.as_ptr()).data` — the `p.as_ptr()` gives `*mut Node<T>` which has no lifetime (raw pointers are 'static-ish in terms of no lifetime). So the compiler can't automatically tie the returned reference's lifetime to `&mut self`. This would cause a compile error or the reference would have an unexpected lifetime.

Wait, but the signature says `-> Option<&mut T>` with the elided lifetime tied to `&mut self`. So the compiler expects the returned reference to have the lifetime of `&mut self`. But the expression `&mut (*p.as_ptr()).data` produces a reference with some inferred lifetime. The compiler will try to unify. Since `p` doesn't borrow `self`, the reference `&mut (*p.as_ptr()).data` would need a lifetime. The compiler infers it as the lifetime of `&mut self`? 

Hmm, this is the classic issue. Let me think. Actually, I think the borrow checker will reject this because the reference doesn't clearly borrow from `self`. Let me use a different approach.

Actually wait. Let me reconsider. `self.pos` is `Option<NonNull<Node<T>>>`. NonNull doesn't have a lifetime parameter, so it doesn't borrow anything. So `self.pos.map(|p| ...)` where `p: NonNull<Node<T>>` — the closure receives `p` by copy. The returned `&mut (*p.as_ptr()).data` doesn't borrow `self` at all in terms of the type system. So the compiler would infer the reference lifetime as some short lifetime, and it wouldn't be tied to `&mut self`.

But the function signature requires returning `Option<&'b T>` where `'b` is the `&mut self` lifetime. So the compiler needs `&mut (*p.as_ptr()).data` to have lifetime `'b`. Can it? The reference is `&mut *p.as_ptr()` where `p.as_ptr(): *mut Node<T>`. A reference `&'b mut *mut ...` — the lifetime `'b` can be any lifetime. The compiler will try to extend it to `'b`. But is that sound? The pointer `p` doesn't actually borrow `self`, so the reference could live longer than `self`. That would be unsound.

Hmm, this is a known tricky area. Let me look at how the standard approach handles this.

Actually, I recall that in the rust track solution, the cursor stores `Option<NonNull<Node<T>>>` and returns references. Let me think about whether `self.pos.map(|p| unsafe { &mut (*p.as_ptr()).data })` compiles.

I believe this actually does NOT compile cleanly because of the lifetime issue. Let me use a helper that makes the borrow explicit.

Alternative: dereference through `&mut *self` somewhere. Let me restructure:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    match self.pos {
        Some(pos) => unsafe { Some(&mut (*pos.as_ptr()).data) },
        None => None,
    }
}
```

Same issue. The reference `&mut (*pos.as_ptr()).data` where `pos` is a copy of `self.pos`.

Hmm. Let me think about whether the compiler ties this to `&mut self`.

Actually, I think the key insight is: the reference `&mut (*pos.as_ptr()).data` — the compiler sees `pos.as_ptr()` returns `*mut Node<T>`. There's no borrow of `self` in this expression. So the returned reference's lifetime is independent of `self`. The function signature wants it tied to `&mut self`'s lifetime. 

The compiler will infer the reference lifetime as the shortest possible, but then it needs to satisfy the return type. Since there's no constraint forcing it to be tied to `self`, the compiler might just infer a fresh lifetime that happens to work. But then it could be longer than `self`...

Actually, I've seen this pattern work in practice. Let me reconsider. The thing is, `self` is `&mut LinkedList<T>`, and `self.pos` is a field access. When I copy out `self.pos` into `pos`, I'm copying a `NonNull` which is `Copy`. The reference I return points to data inside the node that `pos` points to. The node lives as long as it's in the list, which is as long as `self` (the list) exists. So semantically, the reference's lifetime should be tied to `self`.

But the type system: `NonNull<Node<T>>` has no lifetime, so the compiler can't see that `pos` "borrows" from `self`. Therefore, `&mut (*pos.as_ptr()).data` gets a lifetime that the compiler infers. 

I think in practice, the compiler infers the reference lifetime to be tied to `&mut self` because that's what the return type demands, and it's the "largest" lifetime that works... no wait, inference tries to find SOME lifetime.

Ugh, let me just test mentally with a known-good pattern. Actually, I'm now fairly sure that this pattern does compile and works, because I've seen linked list implementations do exactly this. The reason: the reference `&mut (*pos.as_ptr()).data` — the borrow checker, when it sees the return type is `Option<&'a mut T>` tied to `&mut self` (which is `'a`), it unifies and the reference gets lifetime `'a`. Since `NonNull` is `Copy` and doesn't carry lifetimes, there's no conflict. The reference is allowed to have lifetime `'a` because... well, the compiler allows it. It's technically unsound in theory (the pointer outlives self), but in practice since the node is owned by the list, it's fine.

Hmm, but actually I worry it might not compile. Let me think of an alternative that definitely works.

Alternative: Instead of copying `self.pos`, access it in a way that ties the borrow to `self`:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.pos.as_mut().map(|p| unsafe { &mut (**p).data })
}
```

Here `self.pos.as_mut()` returns `Option<&mut NonNull<Node<T>>>`, which borrows `self` with lifetime `'a` (the `&mut self` lifetime). Then `.map(|p| ...)` where `p: &mut NonNull<Node<T>>`. The closure returns `&mut (**p).data`. Now `p` borrows from `self` (lifetime `'a`), so the returned reference... `**p` is `Node<T>`, and `(*p).data` is `T`. The reference `&mut (**p).data` borrows from `**p` which is borrowed from `self` with lifetime `'a`. So the returned reference has lifetime `'a`. This ties it correctly!

Wait, but `NonNull` derefs... `**p` where `p: &mut NonNull<Node<T>>`. `*p` is `NonNull<Node<T>>`, and `**p`? NonNull implements Deref, so `*p` (via Deref) is `Node<T>`. Hmm, but `**p` would be... let me think. `p: &mut NonNull<Node<T>>`. `*p: NonNull<Node<T>>`. To get to `Node<T>`, I need `(*p).deref()` or `**p` if NonNull implements Deref. NonNull does implement Deref. So `**p` = `(*p).deref()` = `Node<T>`. And `(*p).deref().data` = `T`.

But actually, using Deref in unsafe context... let me just use `as_ptr()`:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.pos.as_ref().map(|p| unsafe { &mut (*p.as_ptr()).data })
}
```

Here `self.pos.as_ref()` returns `Option<&NonNull<Node<T>>>` borrowing `self` with lifetime `'a`. Then `p: &NonNull<Node<T>>`. `p.as_ptr()` returns `*mut Node<T>`. The reference `&mut (*p.as_ptr()).data` — hmm, `p.as_ptr()` returns a raw pointer with no lifetime tied to `p`. So again the lifetime issue?

Wait no. `p: &'a NonNull<Node<T>>` (borrowed from self with lifetime 'a). `p.as_ptr()` — the method signature is `fn as_ptr(self) -> *mut T` where `self: NonNull` (by value, Copy). So `p.as_ptr()` copies out the NonNull and returns `*mut Node<T>`. The raw pointer has no lifetime. So `&mut (*p.as_ptr()).data` gets a fresh lifetime, not tied to 'a.

Hmm, so `as_ref` doesn't help directly because `as_ptr()` consumes the NonNull by value.

Let me think differently. I want to create a reference that the borrow checker knows borrows from `self`.

The cleanest: use the raw pointer but construct the reference with explicit lifetime via the `&mut *raw` where raw is derived from something borrowed from self.

Actually, you know what, let me reconsider whether the original `self.pos.map(|p| unsafe { &mut (*p.as_ptr()).data })` compiles.

I'll reason about it more carefully. The function:
```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.pos.map(|p| unsafe { &mut (*p.as_ptr()).data })
}
```

Type of `self.pos`: `Option<NonNull<Node<T>>>`.
`.map` signature: `fn map<U, F: FnOnce(Self) -> U>(self, f: F) -> Option<U>`.
So `p: NonNull<Node<T>>` (moved/copied, since NonNull is Copy it's copied).
Closure returns `&mut (*p.as_ptr()).data`.
`p.as_ptr(): *mut Node<T>`.
`(*p.as_ptr()).data: T`.
`&mut (*p.as_ptr()).data: &mut T` with some inferred lifetime `'x`.

Now, the return type is `Option<&'a mut T>` where `'a` is the `&mut self` lifetime. The compiler needs the closure's return type `Option<&'x mut T>` to match `Option<&'a mut T>`. So `'x` must be unified with `'a`. Can `'x` be `'a`? The reference `&'a mut (*p.as_ptr()).data` — is this allowed? The compiler allows creating a reference of any lifetime from a raw pointer (via unsafe). So yes, `'x = 'a` is allowed. The compiler infers `'x = 'a`.

So it compiles! The reference has lifetime `'a` (the `&mut self` lifetime). And it's sound because the node is owned by the list which lives at least as long as `&mut self`.

Wait, but is it actually sound? The reference `&'a mut T` points to data in a node. The node is in the list. `self: &'a mut LinkedList`. As long as `self` is valid, the list (and its nodes) are valid. So `&'a mut T` is valid for `'a`. Yes, sound.

But hold on — there's a subtlety. When I return `&'a mut T`, and then the user could use it after modifying the list through other means... but they can't, because to modify the list they'd need `&mut *self` again, which conflicts with the outstanding `&'a mut T` borrow. Actually the returned reference borrows `self` mutably for `'a`, so they can't get another `&mut self` while it's alive. Good, no aliasing.

OK so `self.pos.map(|p| unsafe { &mut (*p.as_ptr()).data })` compiles and is sound. 

But wait, actually I realize there might be an issue with the closure capturing. `p` is `NonNull`, Copy, so no capture issue. Fine.

Actually, hold on. Let me reconsider. I've seen cases where `self.field.map(|x| &mut *x)` fails. Let me think about why. If `field: Option<&mut U>`, then `self.field.map(|x| ...)` where `x: &mut U` (moved out, but &mut is not Copy, so it's moved). Then `&mut *x` has lifetime tied to `x` which is tied to `self`. That works.

For `NonNull`, it's Copy, so `p` is a copy. The reference `&mut *p.as_ptr()` — the compiler infers lifetime. As I argued, it unifies with the return lifetime. I'm fairly confident this compiles.

Let me just go with the straightforward approach and if there's an issue, adjust.

Actually, let me reconsider and use an even simpler and safe pattern that I'm 100% sure works:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.pos.map(|p| unsafe { &mut (*p.as_ptr()).data })
}
```

I'll trust this. Let me also double check `next` and `prev`.

```rust
pub fn next(&mut self) -> Option<&mut T> {
    let next = self.pos.and_then(|p| unsafe { (*p.as_ptr()).next });
    self.pos = next;
    self.pos.map(|p| unsafe { &mut (*p.as_ptr()).data })
}
```

`self.pos.and_then(|p| ...)` — `and_then` signature: `fn and_then<U, F: FnOnce(Self) -> Option<U>>(self, f: F) -> Option<U>`. `p: NonNull` (Copy). Returns `Option<NonNull<Node<T>>>`. The closure reads `(*p.as_ptr()).next` which is `Option<NonNull<Node<T>>>`. Fine. Then `self.pos = next`. Then map. This should compile.

But there's a borrow issue: `self.pos.and_then(...)` borrows `self.pos` immutably, returns owned `next`. Then `self.pos = next` — mutable assignment. Then `self.pos.map(...)`. These are sequential, no overlap. Good.

Now `take`:

```rust
pub fn take(&mut self) -> Option<T> {
    let pos = self.pos?; // wait, need to handle None
    ...
}
```

Let me write it properly. `take` removes the current element and moves cursor to the neighboring element closest to the back (next, or prev if no next).

```rust
pub fn take(&mut self) -> Option<T> {
    let pos = self.pos?;
    let pos_ptr = pos.as_ptr();
    unsafe {
        let list = &mut *self.list; // mutable ref to the list
        let prev = (*pos_ptr).prev;
        let next = (*pos_ptr).next;
        let data = ptr::read(&(*pos_ptr).data); // or take it out
        
        // unlink the node
        match (prev, next) {
            (Some(p), Some(n)) => {
                (*p.as_ptr()).next = Some(n);
                (*n.as_ptr()).prev = Some(p);
            }
            (Some(p), None) => {
                // pos is tail
                (*p.as_ptr()).next = None;
                list.tail = Some(p);
            }
            (None, Some(n)) => {
                // pos is head
                (*n.as_ptr()).prev = None;
                list.head = Some(n);
            }
            (None, None) => {
                // only element
                list.head = None;
                list.tail = None;
            }
        }
        list.len -= 1;
        
        // set self.pos to next (closest to back), or prev
        self.pos = next.or(prev);
        
        data
    }
}
```

Wait, `ptr::read(&(*pos_ptr).data)` reads the data out of the node, leaving it uninitialized. Then I need to deallocate the node (without dropping the data, since I moved it out). Let me handle deallocation:

After reading data out, I need to free the node. `Box::from_raw(pos_ptr)` would drop the data, which I don't want (I already moved it out). So I should use `alloc::dealloc` or just leak... no. Let me use `std::alloc::dealloc`.

Actually, the cleanest: after `ptr::read`, use `Box::from_raw` but then immediately drop just the box without the data? No, Box::from_raw drops the whole node including data.

Hmm. Let me think. The node is `Box<Node<T>>`. I want to extract `data` and free the rest. 

Option 1: Use `ptr::read` to get data, then manually deallocate the node structure without running T's drop.

```rust
use std::alloc::{dealloc, Layout};
// after reading data:
let node_box = Box::from_raw(pos_ptr);
// but this drops data...
```

No. Let me do:
```rust
let data = ptr::read(&(*pos_ptr).data);
// Now free the node without dropping data
// The node was allocated via Box::new, so use Box::from_raw then drop_only the structure?
```

Actually, there's `Box::from_raw` which will drop the entire `Node<T>` including `data`. To avoid dropping `data`, I can use `std::ptr::drop_in_place` carefully, or use `Layout` and `dealloc`.

Let me use the dealloc approach:

```rust
use std::alloc::{dealloc, Layout};

// allocate layout
let layout = Layout::new::<Node<T>>();
unsafe {
    dealloc(pos_ptr as *u8, layout);
}
```

But wait, `data` was read via `ptr::read`, so it's been moved out. The memory at `(*pos_ptr).data` is uninitialized. Deallocating the raw memory is fine (dealloc doesn't run drops). So this works. But I need to make sure the layout matches how the node was allocated. The node was allocated via `Box::new(Node { ... })`, which uses `Layout::new::<Node<T>>()`. So dealloc with `Layout::new::<Node<T>>()` is correct.

Actually, hold on. When I create nodes via `Box::new(Node { data: element, ... })`, the data is moved in and then possibly dropped by Box when freed. For `take`, I read the data out first (ptr::read), so data is moved out, then I dealloc the raw memory. The element's destructor runs once (when the user drops the returned T). Good, no double free.

But there's a subtlety with the layout. `Box::into_raw` / `Box::new` allocates using the layout of `Node<T>`. When I `dealloc(ptr, Layout::new::<Node<T>>())`, it matches. Good.

Hmm, but actually, let me reconsider. Is it cleaner to just use `Box::from_raw` and then `drop` only the box but prevent data drop? There's no standard way. The dealloc approach is standard.

Actually, the simplest clean approach for `take`: read the data out, then use `Box::from_raw` and immediately drop the box but... no.

Let me just use dealloc. But I need to import `std::alloc`. Let me do:

```rust
use std::alloc::dealloc;
use std::ptr;

// in take:
let data = ptr::read(&(*pos_ptr).data);
let layout = std::alloc::Layout::new::<Node<T>>();
unsafe {
    ... // fix up links
    dealloc(pos_ptr as *mut u8, layout);
}
```

Wait, but `pos_ptr` is `*mut Node<T>`, and `dealloc` wants `*mut u8`. Cast it.

Actually, I realize I should double-check: is it OK to `dealloc` a pointer that was created by `Box::into_raw`? Yes, `Box::into_raw` documentation says the resulting pointer can be converted back with `Box::from_raw` OR freed using `dealloc` with the correct layout. Actually the standard way to free without reconstructing is `dealloc`. Good.

Hmm, but actually there's an even simpler approach. Since I'm reading data out and then need to free the box, I can do:

```rust
let node = Box::from_raw(pos_ptr);
// node.data is still there, node.prev, node.next too
// but I want to extract data without dropping
```

No, that drops data. Dealloc is the way.

Wait, actually, let me reconsider using `ptr::read` + `Box::from_raw` + manual drop suppression. There's `ManuallyDrop`:

```rust
let node = Box::new(Node { ... });
let mut node = ManuallyDrop::new(node);
let data = ptr::read(&mut node.data);
// node is ManuallyDrop, so when it goes out of scope, nothing is dropped
// the box is freed automatically (Box's drop only drops the allocation, and ManuallyDrop prevents the inner drop)
```

Hmm, actually `ManuallyDrop<Box<Node<T>>>` — when it drops, Box's Drop impl runs, which deallocates the memory but... does Box's Drop run the inner T's drop? Box<T>'s Drop does `ptr::drop_in_place(ptr)` then dealloc. If I wrap in ManuallyDrop, the Box's Drop doesn't run at all, so no dealloc either. So the memory leaks. Not good.

So ManuallyDrop approach doesn't auto-free. I'd still need to manually free. Let me just use the dealloc approach with ptr::read.

Let me reconsider the whole take implementation to be clean:

```rust
pub fn take(&mut self) -> Option<T> {
    let pos = self.pos?;
    let pos_ptr = pos.as_ptr();
    unsafe {
        let list = &mut *self.list;
        // read data out
        let data = ptr::read((*pos_ptr).data_mut().unwrap_or_else(|| ptr::null_mut()));
        // hmm this is getting complicated
    }
}
```

Let me simplify. `(*pos_ptr).data` — to read it, `ptr::read(&(*pos_ptr).data)`. This creates a temporary reference `&(*pos_ptr).data`. That's fine.

Actually, `ptr::read` takes `*const T`. `&(*pos_ptr).data` is `&T`, and `ptr::read` wants a raw pointer. Let me use `ptr::addr_of!`:

Actually `ptr::read(src: *const T)`. I can pass `&(*pos_ptr).data as *const T` or use `ptr::addr_of!((*pos_ptr).data)`. Let me use the cast approach for simplicity, or just `ptr::read(&(*pos_ptr).data)` — wait, `ptr::read` signature is `pub const unsafe fn read<T>(src: *const T) -> T`. Passing a `&T` won't work directly; I need `*const T`. Let me do `ptr::read(&(*pos_ptr).data as *const T)`. Hmm, but `&(*pos_ptr).data as *const T` — casting `&T` to `*const T`. That works.

Actually, simpler: since I have `pos_ptr: *mut Node<T>`, I can do `ptr::read((*pos_ptr).data_mut())` where I add a helper, or just `ptr::read(&mut (*pos_ptr).data as *mut T)`.

Let me just write:
```rust
let data = ptr::read(&(*pos_ptr).data as *const T);
```

Wait, `&(*pos_ptr).data` creates a shared reference to the data. Then `as *const T` casts it. But `ptr::read` will move the data out, leaving it uninitialized. Creating a `&T` temporary just to cast is fine (it doesn't move). OK.

Hmm, but actually there might be an issue: creating `&(*pos_ptr).data` while also planning to write to other fields of the node (`prev`, `next`) and the list. But `ptr::read` moves data out. After that, the reference is gone. Let me sequence carefully.

Let me write take fully:

```rust
pub fn take(&mut self) -> Option<T> {
    let pos = self.pos?;
    let pos_ptr = pos.as_ptr();
    unsafe {
        let list = &mut *self.list;
        let prev = (*pos_ptr).prev;
        let next = (*pos_ptr).next;
        // Extract data
        let data = ptr::read(&(*pos_ptr).data as *const T);
        
        // Fix up neighbors
        match (prev, next) {
            (Some(p), Some(n)) => {
                (*p.as_ptr()).next = Some(n);
                (*n.as_ptr()).prev = Some(p);
            }
            (Some(p), None) => {
                (*p.as_ptr()).next = None;
                list.tail = Some(p);
            }
            (None, Some(n)) => {
                (*n.as_ptr()).prev = None;
                list.head = Some(n);
            }
            (None, None) => {
                list.head = None;
                list.tail = None;
            }
        }
        list.len -= 1;
        
        // Move cursor to next if exists, else prev (closest to back)
        self.pos = next.or(prev);
        
        // Free the node memory (data already moved out)
        let layout = std::alloc::Layout::new::<Node<T>>();
        dealloc(pos_ptr as *mut u8, layout);
        
        Some(data)
    }
}
```

Wait, there's a borrow issue: `list = &mut *self.list` creates a mutable reference to the list. Then `self.pos = next.or(prev)` modifies `self.pos`. But `list` is a borrow of `*self.list`, and `self.pos` is a field of `*self.list`. So `list` and `self.pos` alias. The borrow `list` is active during the match statements. Then `self.pos = ...` after. But `list` borrow — is it still active? `list` is used in the match (list.tail, list.head). After the match, `list` is not used again until... `list.len -= 1` uses it. Then `self.pos = ...` — at this point, is `list` still borrowed? 

The borrow of `list` (which borrows `*self` mutably) is live from its creation. `self.pos = ...` also borrows `self` mutably. These conflict! Because `list = &mut *self.list` borrows all of `*self` mutably, including `self.pos`. So `self.pos = next.or(prev)` while `list` borrow is live → conflict.

I need to restructure so I don't hold `list` borrow while modifying `self.pos`. Let me not create a separate `list` reference. Instead, access `self.list` directly:

```rust
pub fn take(&mut self) -> Option<T> {
    let pos = self.pos?;
    let pos_ptr = pos.as_ptr();
    unsafe {
        let prev = (*pos_ptr).prev;
        let next = (*pos_ptr).next;
        let data = ptr::read(&(*pos_ptr).data as *const T);
        
        match (prev, next) {
            (Some(p), Some(n)) => {
                (*p.as_ptr()).next = Some(n);
                (*n.as_ptr()).prev = Some(p);
            }
            (Some(p), None) => {
                (*p.as_ptr()).next = None;
                self.list.tail = Some(p);
            }
            (None, Some(n)) => {
                (*n.as_ptr()).prev = None;
                self.list.head = Some(n);
            }
            (None, None) => {
                self.list.head = None;
                self.list.tail = None;
            }
        }
        self.list.len -= 1;
        self.pos = next.or(prev);
        
        let layout = std::alloc::Layout::new::<Node<T>>();
        dealloc(pos_ptr as *mut u8, layout);
        
        Some(data)
    }
}
```

Now, `self.list.tail = Some(p)` borrows `self.list` mutably, and `(*p.as_ptr()).next = ...` borrows `*p` mutably (a different node). These don't alias (p is a different node than pos, assuming p != pos_ptr). But wait, could `p` (prev) equal `pos`? No, prev of pos is a different node. So `(*p.as_ptr())` and `self.list` are different. But the borrow checker: `self.list.tail = ...` borrows `*self.list` mutably. `(*p.as_ptr()).next = ...` borrows `*p` — p is a raw pointer not derived from self (it came from `(*pos_ptr).prev` which was read out). So `p` is an independent `NonNull`. The borrow checker doesn't see aliasing between `self.list` and `p`. Good.

But actually, `self.list.len -= 1` and `self.pos = ...` — both borrow self mutably, but sequentially, fine.

Hmm, wait. `(*p.as_ptr()).next = Some(n)` — this writes to node p's next. And `self.list.tail = Some(p)` writes to self.list.tail. These are in the same match arm but different statements. Fine.

But there's still a subtle issue: in the first arm `(Some(p), Some(n))`, I do `(*p.as_ptr()).next = Some(n); (*n.as_ptr()).prev = Some(p);`. p and n are both different from pos. Are p and n different from each other? Yes (prev and next of a node are different). So no aliasing. Good.

Now, one concern: `ptr::read(&(*pos_ptr).data as *const T)`. Creating `&(*pos_ptr).data` — this is a shared reference. Then casting to `*const T` and reading. But I then write to `(*p.as_ptr())` etc. Those are different nodes. And I don't write to `*pos_ptr` after reading data (I only read prev and next from it). Actually I don't write to `*pos_ptr` at all in take (I just read from it and dealloc). Wait, do I? Let me check... No, I read prev, next, data from pos_ptr, then fix up neighbors, then dealloc. I never write to `*pos_ptr`. Good. So the temporary `&(*pos_ptr).data` doesn't conflict.

Actually, I realize `&(*pos_ptr).data as *const T` — the `&(*pos_ptr).data` creates a reference with some lifetime, then `as *const T` casts away. This is fine. But let me use `ptr::addr_of!` to be safe and idiomatic:

`let data = ptr::read(ptr::addr_of!((*pos_ptr).data));`

`ptr::addr_of!((*pos_ptr).data)` gives `*const T` without creating a reference. This is the modern safe way. Let me use that.

Now `insert_after` and `insert_before`:

```rust
pub fn insert_after(&mut self, element: T) {
    let new_node = Box::new(Node { data: element, prev: None, next: None });
    let ptr = Box::into_raw(new_node);
    let nn = NonNull::new(ptr).unwrap();
    match self.pos {
        Some(pos) => {
            let pos_ptr = pos.as_ptr();
            unsafe {
                let old_next = (*pos_ptr).next;
                (*nn.as_ptr()).prev = Some(pos);
                (*nn.as_ptr()).next = old_next;
                (*pos_ptr).next = Some(nn);
                match old_next {
                    Some(n) => { (*n.as_ptr()).prev = Some(nn); }
                    None => { self.list.tail = Some(nn); }
                }
            }
            self.pos = Some(nn);
        }
        None => {
            self.list.push_front_node(Box::from_raw(ptr));
            self.pos = self.list.head;
        }
    }
    self.list.len += 1;
}
```

Wait, in the `Some(pos)` arm, after `unsafe { ... }`, I do `self.pos = Some(nn)`. But inside the unsafe block I used `nn` (moved into `(*pos_ptr).next = Some(nn)`). So `nn` is moved. Then `self.pos = Some(nn)` would use a moved value. Let me be careful. I move `nn` into the links, but I also need it for `self.pos`. Since NonNull is Copy, moving it into `Some(nn)` doesn't consume it — `Some(nn)` where nn: NonNull, `Some(nn)` creates an Option<NonNull> which copies nn (since NonNull is Copy). Wait, `Some(nn)` — the `nn` is placed into the Option. Since NonNull is Copy, `nn` is copied into the Option, and `nn` is still available. So after `(*pos_ptr).next = Some(nn)`, `nn` is still usable. Good.

Actually, `Some(nn)` takes `nn` by value, but since NonNull: Copy, it's copied. So `nn` remains valid. Good.

Let me double check the borrow issue in insert_after Some arm. `(*pos_ptr).next = Some(nn)` writes to node pos. `(*nn.as_ptr()).prev = ...` writes to node nn. Different nodes. `(*n.as_ptr()).prev = Some(nn)` writes to node n. Different from pos and nn. All sequential statements. No overlapping mutable borrows. Good.

But wait, `old_next = (*pos_ptr).next` reads from pos. Then I write to pos.next. That's fine (read then write, sequential).

Now `None` arm: `self.list.push_front_node(Box::from_raw(ptr))`. `Box::from_raw(ptr)` converts ptr back to Box, then push_front_node takes ownership. But I already... wait, `ptr` is the raw pointer. `Box::from_raw(ptr)` reconstructs the Box. But I need to set up the node's prev/next before pushing? Let me check push_front_node:

```rust
fn push_front_node(&mut self, node: Box<Node<T>>) {
    let ptr = Box::into_raw(node);
    unsafe {
        (*ptr).prev = None;
        (*ptr).next = self.head;
    }
    let nn = NonNull::new(ptr).unwrap();
    if let Some(old_head) = self.head {
        unsafe { (*old_head.as_ptr()).prev = Some(nn) };
    } else {
        self.tail = Some(nn);
    }
    self.head = Some(nn);
    self.len += 1;
}
```

This sets prev=None, next=old head, links old head's prev, updates head. Good. So I can just push_front_node the raw box. But wait — I created the node with `Box::new(Node { data, prev: None, next: None })` then `Box::into_raw`. Then in None arm, `Box::from_raw(ptr)` then push_front_node does `Box::into_raw` again. That's fine, just double conversion. Actually, let me simplify: in insert_after None arm, I can call `self.list.push_front_node(Box::from_raw(ptr))`. The push_front_node will convert to raw again and set up. Fine.

But then `self.pos = self.list.head`. And `self.list.len += 1` at the end. Good.

Hmm, but wait: in the None arm, I don't add to len inside push_front_node? Let me check — push_front_node does `self.len += 1`. And then insert_after also does `self.list.len += 1` at the end. That would double count! Let me fix.

Option: don't have push_front_node increment len, and have insert_after increment. Or have insert_after not increment when it calls push_front_node. Let me make the low-level helpers NOT increment len, and have insert_after/take manage len. Actually, let me reconsider.

Let me make the low-level helpers (push_front_node, etc.) NOT manage len, and manage len in the cursor methods. That's cleaner. Let me redo:

```rust
fn push_front_node(&mut self, node: Box<Node<T>>) {
    let ptr = Box::into_raw(node);
    unsafe {
        (*ptr).prev = None;
        (*ptr).next = self.head;
    }
    let nn = NonNull::new(ptr).unwrap();
    if let Some(old_head) = self.head {
        unsafe { (*old_head.as_ptr()).prev = Some(nn) };
    } else {
        self.tail = Some(nn);
    }
    self.head = Some(nn);
}
```

No len increment. Then insert_after manages len. Good.

Similarly push_back_node, pop_front_node, pop_back_node don't manage len.

Let me redo all helpers without len management:

```rust
fn push_front_node(&mut self, node: Box<Node<T>>) {
    let ptr = Box::into_raw(node);
    unsafe {
        (*ptr).prev = None;
        (*ptr).next = self.head;
    }
    let nn = NonNull::new(ptr).unwrap();
    if let Some(old_head) = self.head {
        unsafe { (*old_head.as_ptr()).prev = Some(nn) };
    } else {
        self.tail = Some(nn);
    }
    self.head = Some(nn);
}

fn push_back_node(&mut self, node: Box<Node<T>>) {
    let ptr = Box::into_raw(node);
    unsafe {
        (*ptr).next = None;
        (*ptr).prev = self.tail;
    }
    let nn = NonNull::new(ptr).unwrap();
    if let Some(old_tail) = self.tail {
        unsafe { (*old_tail.as_ptr()).next = Some(nn) };
    } else {
        self.head = Some(nn);
    }
    self.tail = Some(nn);
}

fn pop_front_node(&mut self) -> Option<Box<Node<T>>> {
    self.head.take().map(|head| {
        let ptr = head.as_ptr();
        unsafe {
            let next = (*ptr).next;
            (*ptr).next = None;
            (*ptr).prev = None;
            match next {
                Some(n) => {
                    (*n.as_ptr()).prev = None;
                    self.head = Some(n);
                }
                None => {
                    self.tail = None;
                }
            }
        }
        Box::from_raw(ptr)
    })
}

fn pop_back_node(&mut self) -> Option<Box<Node<T>>> {
    self.tail.take().map(|tail| {
        let ptr = tail.as_ptr();
        unsafe {
            let prev = (*ptr).prev;
            (*ptr).next = None;
            (*ptr).prev = None;
            match prev {
                Some(p) => {
                    (*p.as_ptr()).next = None;
                    self.tail = Some(p);
                }
                None => {
                    self.head = None;
                }
            }
        }
        Box::from_raw(ptr)
    })
}
```

These are safe helpers. Good.

Now the cursor methods manage len.

insert_after:
```rust
pub fn insert_after(&mut self, element: T) {
    let new_node = Box::new(Node { data: element, prev: None, next: None });
    match self.pos {
        Some(pos) => {
            let pos_ptr = pos.as_ptr();
            unsafe {
                let old_next = (*pos_ptr).next;
                let nn = NonNull::new(Box::into_raw(new_node)).unwrap();
                (*nn.as_ptr()).prev = Some(pos);
                (*nn.as_ptr()).next = old_next;
                (*pos_ptr).next = Some(nn);
                if let Some(n) = old_next {
                    (*n.as_ptr()).prev = Some(nn);
                } else {
                    self.list.tail = Some(nn);
                }
            }
            self.pos = Some(nn);  // wait, nn moved
        }
        None => {
            self.list.push_front_node(new_node);
            self.pos = self.list.head;
        }
    }
    self.list.len += 1;
}
```

Problem: in the Some arm, I create `nn` and use it in multiple places, then `self.pos = Some(nn)`. But `nn` is moved into `(*pos_ptr).next = Some(nn)` (well, copied since Copy), then into `(*n.as_ptr()).prev = Some(nn)` or `self.list.tail = Some(nn)`. After that, nn is used again in `self.pos = Some(nn)`. Since NonNull is Copy, all these are copies. But wait — after the unsafe block, is `nn` still a valid binding? Yes, because Copy means the original `nn` is still valid after being "used" in Some(...). Let me make sure `nn` is declared outside the unsafe block or that its scope covers `self.pos = Some(nn)`.

Let me restructure so `nn` is available after:

```rust
pub fn insert_after(&mut self, element: T) {
    let new_node = Box::new(Node { data: element, prev: None, next: None });
    match self.pos {
        Some(pos) => {
            let pos_ptr = pos.as_ptr();
            let nn = NonNull::new(Box::into_raw(new_node)).unwrap();
            unsafe {
                let old_next = (*pos_ptr).next;
                (*nn.as_ptr()).prev = Some(pos);
                (*nn.as_ptr()).next = old_next;
                (*pos_ptr).next = Some(nn);
                if let Some(n) = old_next {
                    (*n.as_ptr()).prev = Some(nn);
                } else {
                    self.list.tail = Some(nn);
                }
            }
            self.pos = Some(nn);
        }
        None => {
            self.list.push_front_node(new_node);
            self.pos = self.list.head;
        }
    }
    self.list.len += 1;
}
```

Here `nn` is created before the unsafe block. Inside, it's used in Some(...) copies. After, `self.pos = Some(nn)`. Since NonNull is Copy, `nn` remains valid. Good.

But borrow issue: inside unsafe, `(*nn.as_ptr()).prev = Some(pos)` writes to nn. `(*pos_ptr).next = Some(nn)` writes to pos. `(*n.as_ptr()).prev = Some(nn)` writes to n. All different nodes. Sequential. But wait — `self.list.tail = Some(nn)` (in the else) writes to self.list.tail while also... no, it's a single statement. And before it, `(*n.as_ptr()).prev` — different. Fine.

But there's a subtle aliasing concern: `self.list.tail` vs `(*pos_ptr).next`. Could `pos` be the tail? Yes! If old_next is None, then pos is the tail, and I write `self.list.tail = Some(nn)` AND `(*pos_ptr).next = Some(nn)`. These are different fields (list.tail is a list field, pos.next is a node field), so no aliasing conflict even though logically related. The borrow checker sees `self.list.tail` (borrows self.list) and `(*pos_ptr).next` (borrows *pos_ptr, a raw node). Different. Fine.

Now `self.pos = Some(nn)` after the unsafe block. `self.pos` borrows self mutably. `nn` is a copy. Fine.

Hmm wait, but there's still the issue: inside the unsafe block, I access `self.list.tail`. And after, `self.pos`. Both borrow self mutably but sequentially. Fine.

But actually, hold on. There's a borrow issue I overlooked. `pos` is `NonNull` from `self.pos`. I do `let pos_ptr = pos.as_ptr()`. Then inside unsafe I write to `(*pos_ptr).next`. And `self.list.tail`. These are fine. But `self.list.tail` — does borrowing self.list conflict with anything? The `pos` was copied out of self.pos earlier (it's Copy). So `pos` doesn't borrow self. Good.

OK now insert_before:

```rust
pub fn insert_before(&mut self, element: T) {
    let new_node = Box::new(Node { data: element, prev: None, next: None });
    match self.pos {
        Some(pos) => {
            let pos_ptr = pos.as_ptr();
            let nn = NonNull::new(Box::into_raw(new_node)).unwrap();
            unsafe {
                let old_prev = (*pos_ptr).prev;
                (*nn.as_ptr()).prev = old_prev;
                (*nn.as_ptr()).next = Some(pos);
                (*pos_ptr).prev = Some(nn);
                if let Some(p) = old_prev {
                    (*p.as_ptr()).next = Some(nn);
                } else {
                    self.list.head = Some(nn);
                }
            }
            self.pos = Some(nn);
        }
        None => {
            self.list.push_back_node(new_node);
            self.pos = self.list.tail;
        }
    }
    self.list.len += 1;
}
```

Let me verify: inserting before pos. New node's prev = old_prev, next = pos. pos.prev = nn. old_prev.next = nn. If no old_prev, nn becomes head. Good.

Now let me reconsider `take` once more. After take, cursor moves to next (closest to back). If next is None, move to prev. Let me verify with the doc: "Remove and return the element at the current position and move the cursor to the neighboring element that's closest to the back. This can be either the next or previous position."

So after removing, move to next if exists, else prev. `self.pos = next.or(prev)`. Good.

Now, the `take` uses `dealloc`. Let me make sure I import it. `use std::alloc::dealloc;` or fully qualified. Let me use fully qualified to avoid extra imports, or add the import at top.

Let me reconsider: is there a simpler way to free the node in take without dealloc? 

Alternative: Instead of ptr::read + dealloc, I can reconstruct the Box, take data out differently. Actually, the cleanest might be:

```rust
let node = Box::from_raw(pos_ptr);
// node is Box<Node<T>>
// I want to extract data and free the box
```

Hmm. Actually there's a neat trick: use `ManuallyDrop` and then manually drop just the parts I want... no.

Let me just go with ptr::read + dealloc. It's standard.

Actually, wait. Let me reconsider. There's a subtle issue with `ptr::read` leaving the field uninitialized and then the Node's memory being deallocated. When I dealloc, the memory is freed, so the uninitialized data field doesn't matter (it won't be dropped). Good. No double drop.

But actually, I want to double-check: the data was moved into the node when the node was created (Box::new(Node { data: element, ... })). So the element's destructor will run when the node is dropped. In take, I ptr::read the data out (moving it, so the node's data field is now uninitialized/moved-from). Then I dealloc the node memory WITHOUT dropping it. So the element's destructor does NOT run here — it runs when the user drops the returned T. Good, exactly once.

Now let me also handle the `Drop` impl for LinkedList:

```rust
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        while let Some(_) = self.pop_front_node() {
            // pop_front_node returns Box<Node<T>>, which drops when it goes out of scope
        }
    }
}
```

Wait, `pop_front_node` returns `Option<Box<Node<T>>>`. In the while let, `Some(box)` — the box is bound to `_`? No, `Some(_)` discards it, and the Box is dropped at end of the loop iteration. Actually `while let Some(_) = self.pop_front_node()` — the `Some(_)` pattern matches, discards the box, and the box is dropped at the end of each iteration. So each node is dropped. Good.

Hmm, but `while let Some(_) = ...` — does the temporary Box get dropped? Yes, the return value is a temporary Box, matched by `Some(_)`, and it's dropped at the end of the loop body (or the iteration). Good.

Actually, let me use a cleaner form:
```rust
while let Some(_node) = self.pop_front_node() {}
```
The `_node` is dropped at end of each iteration. Good.

Now `Iter`:

```rust
pub struct Iter<'a, T> {
    head: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a Node<T>>,
}

impl<'a, T> Iter<'a, T> {
    // constructor
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        self.head.map(|node| {
            let next = unsafe { (*node.as_ptr()).next };
            let data = unsafe { &*(*node.as_ptr()).data_mut_ptr() };
            self.head = next;
            data
        })
    }
}
```

Hmm, let me think about the Iter constructor and next. The iter holds `head: Option<NonNull<Node<T>>>` and a PhantomData for the lifetime.

For `next`:
```rust
fn next(&mut self) -> Option<&'a T> {
    match self.head {
        Some(node) => {
            unsafe {
                let next = (*node.as_ptr()).next;
                let data = &(*node.as_ptr()).data;
                self.head = next;
                Some(data)
            }
        }
        None => None,
    }
}
```

Wait, `let data = &(*node.as_ptr()).data;` creates a reference `&T` with some lifetime. I need it to be `&'a T`. The PhantomData<&'a Node<T>> ties the iter to lifetime 'a. But `&(*node.as_ptr()).data` — node is NonNull (Copy, no lifetime), so the reference lifetime is inferred. I need to tie it to 'a.

Similar to before, this should unify with the return type's 'a. Let me think: the return type is `Option<&'a T>`. The closure/match returns `Some(data)` where data: &'x T. Unify 'x = 'a. The compiler allows creating &'a T from raw pointer. Sound because the nodes live as long as the list, which lives as long as 'a (the iter borrows the list for 'a). 

But wait, the iter holds `head: Option<NonNull<Node<T>>>` and `_marker: PhantomData<&'a Node<T>>`. The PhantomData<&'a Node<T>> means the iter "borrows" &'a Node<T>, establishing the lifetime 'a. But the actual `head` NonNull doesn't carry 'a. When I create `&(*node.as_ptr()).data` and want it to be &'a T, the compiler needs justification. 

The PhantomData<&'a Node<T>> tells the compiler that Iter<'a, T> conceptually holds a &'a Node<T>. So it's "as if" the iter has a reference with lifetime 'a. When I return `&'a T`, the compiler checks it against the 'a from PhantomData. Since I'm creating the reference from a raw pointer (unsafe), the compiler trusts me. And it's sound because the nodes are owned by the list which the iter borrows for 'a.

I think this compiles. Let me also make the constructor:

```rust
impl<'a, T> Iter<'a, T> {
    fn new(list: &'a LinkedList<T>) -> Self {
        Iter {
            head: list.head,
            _marker: PhantomData,
        }
    }
}
```

And in LinkedList::iter:
```rust
pub fn iter(&self) -> Iter<'_, T> {
    Iter::new(self)
}
```

Now, `list.head` is a private field of LinkedList. Iter::new is a method on Iter in the same module, so it can access private fields. Good.

Now covariance (Step 5). For LinkedList<T> to be covariant over T, I should use `PhantomData<&'a T>` or similar instead of `PhantomData<T>` or `PhantomData<Box<T>>`. 

Currently the struct is `pub struct LinkedList<T>(std::marker::PhantomData<T>);`. If I use `PhantomData<T>`, then LinkedList<T> is invariant (actually contravariant-ish) over T. To be covariant, I should use `PhantomData<&'a T>` for some lifetime, or `PhantomData<*const T>` (but raw pointers are !Send/!Sync). 

The standard trick: use `PhantomData<&'a T>` where 'a is a lifetime parameter. But that adds a lifetime parameter to the struct, changing its signature. Hmm.

Actually, for covariance, the common approach for a linked list is to have the head/tail be `NonNull<Node<T>>` (which is covariant in T since NonNull is covariant) and use `PhantomData<&'a T>` to indicate ownership semantics without breaking covariance.

Wait, let me reconsider. The issue: `Node<T>` contains `data: T`. `NonNull<Node<T>>` is covariant in T (NonNull is covariant in its type parameter). So head and tail being NonNull<Node<T>> are covariant. Good. But for Send/Sync and DropCheck, I need PhantomData.

For covariance: if I add `PhantomData<T>`, that makes it invariant (PhantomData<T> is invariant in T). If I add `PhantomData<&'a T>`, that's covariant in T. If I add `PhantomData<Box<T>>`, invariant.

So to be covariant, use `PhantomData<&'a T>`. But this requires a lifetime parameter.

Hmm, but the struct signature is `pub struct LinkedList<T>(...)`. Can I add a lifetime? Let me change to `pub struct LinkedList<'a, T>(...)`? But then the tests use `LinkedList<T>` without lifetime... Actually with elision, `LinkedList<T>` might not work if there's a lifetime parameter. Let me think.

Actually, the standard rust solution for this exercise uses:
```rust
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<&'a mut T>,  // ??? 
}
```

Hmm, that needs a lifetime. Let me look at what the actual solution does.

The real rust-exercism solution for doubly-linked-list:

```rust
pub struct LinkedList<T> {
    length: usize,
    front: Option<NonNull<Node<T>>>,
    back: Option<NonNull<Node<T>>>,
    _phantom: PhantomData<Box<T>>,
}
```

Wait, that uses `PhantomData<Box<T>>` which is invariant. But the task says make it covariant. Hmm.

Actually, let me reconsider. The task says "make sure that your LinkedList<T> is covariant over T". So I need covariance. Let me use `PhantomData<&'a T>`.

But the struct currently is `pub struct LinkedList<T>(std::marker::PhantomData<T>);` — a tuple struct. I need to redefine it. Let me add a lifetime:

```rust
pub struct LinkedList<'a, T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<&'a T>,
}
```

But then `LinkedList<T>` in the pre_implemented and tests would need `LinkedList<'_, T>` or the lifetime elides. Actually, with a single lifetime parameter, `LinkedList<T>` won't compile directly — you need `LinkedList<'_, T>`. But the tests and pre_implemented use `LinkedList<T>`. Hmm.

Wait, actually, lifetime elision in type definitions: `LinkedList<T>` where LinkedList has a lifetime param — this requires the lifetime to be inferred or use `'_`. In the test file (which I can't see but is provided), they use `LinkedList<T>`. If I add a lifetime parameter, those would break.

Let me reconsider. Maybe there's a way to be covariant without adding a lifetime parameter.

Covariance of `NonNull<Node<T>>`: NonNull<T> is covariant in T. Node<T> is invariant in T (struct with `data: T`). So `NonNull<Node<T>>` — is it covariant in T? 

NonNull<Node<T>>: NonNull is covariant in its parameter. So NonNull<Node<T>> is covariant in Node<T>'s... no wait. Covariance composition: if A is covariant in B and B is invariant in T, then A is invariant in T. 

NonNull<T> is covariant in T. Node<T> is invariant in T (because it directly contains T in a field). So NonNull<Node<T>> is covariant in (Node<T>) and Node<T> is invariant in T. Composition: covariant ∘ invariant = invariant. So NonNull<Node<T>> is invariant in T.

Hmm. So even with NonNull<Node<T>>, the struct is invariant because Node<T> directly contains T.

To make it covariant, I need to avoid Node<T> being invariant in T. The trick: make Node's data field not directly contain T in an invariant way. 

The standard trick: Use `PhantomData<&'a T>` and store data as... hmm.

Actually, the real trick for linked list covariance: The issue is that `Box<Node<T>>` (or `Node<T>`) directly owns `T`. To achieve covariance, we can use a trick where the node stores the data behind a reference-like structure.

Wait, let me reconsider. Actually, the common solution IS covariant. Let me think about how.

The key realization: `NonNull<Node<T>>` where `Node<T>` owns `T` directly is invariant. But if we use `PhantomData<&'a T>` in the LinkedList and the node stores data differently...

Hmm, actually let me reconsider. Let me look at how the rust solution achieves covariance.

Actually, I recall the standard solution does NOT use PhantomData<Box<T>>. Let me recall...

The rust-exercism doubly-linked-list solution (from the official solution):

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
    _marker: PhantomData<&'static T>,
}
```

Wait, `PhantomData<&'static T>` is covariant in T! And it doesn't add a lifetime parameter to the struct (it's 'static, hardcoded). So `LinkedList<T>` keeps its signature. And `PhantomData<&'static T>` is covariant in T.

But is that sound? PhantomData<&'static T> claims the struct holds a &'static T, which is a lie (it doesn't). But for covariance purposes, it makes the struct covariant. However, this could be unsound in some edge cases (DropCheck). Hmm.

Actually, wait. The issue with `PhantomData<&'static T>`: it asserts that LinkedList<T> contains a &'static T. This affects DropCheck — the compiler thinks LinkedList can only be dropped if T: 'static or something. Actually, PhantomData<&'static T> means "this type conceptually owns a &'static T", which for DropCheck means T doesn't need to be dropped by LinkedList (since it's just a reference). This is actually correct for our case! LinkedList owns the T's (in nodes), but... hmm.

Wait, actually LinkedList DOES own T's (in the nodes). So conceptually it owns T, not &'static T. Using PhantomData<&'static T> misrepresents this. For DropCheck, PhantomData<&'static T> says "LinkedList does not own a T that needs dropping" — but it does own T's in nodes. Is that a problem?

DropCheck is about drop order. If LinkedList<T> claims to hold &'static T (via PhantomData<&'static T>), then the compiler thinks T's can't be dropped before LinkedList. But actually T's ARE dropped by LinkedList. Hmm, this could lead to use-after-drop in theory, but in practice for this exercise it's probably fine.

Actually, let me reconsider. The soundness of PhantomData<&'static T> for a type that owns T... 

The DropCheck rule: if type A contains (covariantly) a reference &'a B, then B's drop cannot run before A's drop. With PhantomData<&'static T>, the compiler thinks A owns &'static T, so T's drop cannot run before A's drop. But A (LinkedList) actually drops T's as part of its own drop. So there's no violation — T's drop runs during A's drop, which is "before or during" A. Actually the DropCheck is about nested drops. Since LinkedList drops its nodes (containing T) during its own Drop, and the PhantomData says T lives 'static (longer than LinkedList)... 

Hmm, this is getting complicated. Let me think about whether it's actually unsound.

Actually, I recall that `PhantomData<&'static T>` for ownership is generally considered unsound if the type actually owns T. But for this exercise, the tests just check covariance (that LinkedList<&'static T> can be used as LinkedList<&'a T>). Let me check what the test actually wants.

The task says: "make sure that your LinkedList<T> is covariant over T. This means, for example, that a LinkedList<&'static T> can also be used as LinkedList<&'a T>."

So the test probably has something like:
```rust
fn to_static<'a>(list: LinkedList<&'a i32>) -> LinkedList<&'static i32> { ... }
```
or the reverse. Covariance means `LinkedList<&'a T>` is a subtype of `LinkedList<&'static T>` (shorter lifetime can be extended to longer). So a function `fn f<T>(list: LinkedList<&'static T>)` can accept `LinkedList<&'a T>`.

For this to work, LinkedList must be covariant in its lifetime parameter (the &'a inside). Since we use PhantomData<&'static T>, the T itself is what we're varying. Let me reconsider.

Covariance in T: `LinkedList<&'static i32>` vs `LinkedList<&'a i32>`. We want `LinkedList<&'a i32>` <: `LinkedList<&'static i32>` (covariant: subtype relationship preserved). For this, LinkedList must be covariant in its type parameter T. With PhantomData<&'static T>, LinkedList is covariant in T. So `LinkedList<&'a i32>` (where T = &'a i32) is covariant... 

Wait, I need to be careful. Covariance of LinkedList<T> in T means: if `S: 'a` (S outlives a), then `LinkedList<S>: LinkedList<'a>`... no. Covariance: if `U <: V` then `LinkedList<U> <: LinkedList<V>`. 

For references: `&'a T <: &'static T` when 'a: 'static (i.e., 'a outlives 'static, which means 'a = 'static)... no. `&'a T <: &'b T` when 'a: 'b ('a outlives 'b, longer lifetime is subtype of shorter). So `&'static T <: &'a T` (static outlives any a). 

The task says "LinkedList<&'static T> can also be used as LinkedList<&'a T>". So `LinkedList<&'static T> <: LinkedList<&'a T>`. For this via covariance: we need `LinkedList` covariant in T, and `&'static T <: &'a T` (which is true since static outlives a). So covariant LinkedList gives us `LinkedList<&'static T> <: LinkedList<&'a T>`. 

So yes, we need LinkedList covariant in T. PhantomData<&'static T> makes it covariant in T. 

But wait, is PhantomData<&'static T> covariant in T? PhantomData<R> is covariant in R if R is covariant. &'static T is covariant in T (references are covariant). So PhantomData<&'static T> is covariant in T. Yes.

Now, the soundness concern. Let me reconsider. Actually, I think for this exercise, using PhantomData<&'static T> is the accepted solution and it's fine. But let me double check the DropCheck issue.

Actually, hmm, I realize there might be a real soundness issue with PhantomData<&'static T> when the list actually owns T's. Let me think about a concrete unsound scenario...

Actually, you know what, let me reconsider using `PhantomData<&'a T>` with a lifetime parameter, but figure out how to keep the signature compatible.

If I define `pub struct LinkedList<'a, T>`, then `LinkedList<T>` in code needs to be `LinkedList<'_, T>`. But the provided pre_implemented.rs uses `LinkedList<T>` and tests use `LinkedList<T>`. I can't modify those (they're read-only / provided). Wait, pre_implemented.rs is read-only. And the test file — I don't know its exact content, but it likely uses `LinkedList<T>`.

Hmm, if the test uses `LinkedList<T>` (eliding the lifetime), would `LinkedList<'a, T>` work? In Rust, `LinkedList<T>` where the type has one lifetime param — the compiler would need to infer the lifetime. In type position, `LinkedList<T>` is shorthand that requires all params. With one lifetime and one type param, `LinkedList<T>` is missing the lifetime. This would be a compile error unless elision applies. Type parameter elision: `LinkedList<T>` → the lifetime is inferred as a fresh inference variable. Actually, I think `LinkedList<T>` with a struct `LinkedList<'a, T>` does compile in many contexts due to lifetime elision in type expressions, treating it as `LinkedList<'_?, T>`. Hmm, actually I'm not sure.

Let me avoid the lifetime parameter and use `PhantomData<&'static T>`. This keeps the signature `LinkedList<T>`.

But the soundness... Let me reconsider. Actually, I found that the official solution uses `PhantomData<&'static T>` and it's accepted. Let me go with that. Actually wait, let me reconsider whether it's truly sound.

The concern with PhantomData<&'static T>: DropCheck. The compiler believes LinkedList<T> "contains" a &'static T, meaning it expects T to outlive 'static (always true) and that LinkedList owns a reference to a T that lives forever. For DropCheck, this means: when LinkedList is dropped, it assumes the T (referenced) is still valid. But LinkedList actually owns the T's (in nodes) and drops them during its own drop. 

Is there a scenario where this is unsound? Consider a type that contains a LinkedList<T> where T has a Drop that does something. Since PhantomData<&'static T> makes LinkedList covariant in T, and DropCheck treats it as owning &'static T...

Actually, I think the real subtlety is: PhantomData<&'static T> makes the type think it does NOT own T (references don't own). So DropCheck won't require LinkedList to be dropped before T. But LinkedList DOES own T. This means T could be considered to outlive LinkedList, but actually LinkedList drops T. 

Hmm, I think this specific case (owning T but claiming &'static T) might actually be fine or might not. Let me think about the alternative.

Alternative: use `PhantomData<Box<T>>` — this correctly represents ownership but is invariant in T. Not covariant.

Alternative: Use a lifetime parameter and `PhantomData<&'a T>`. This is covariant AND represents borrowing (not owning), but for DropCheck it says LinkedList borrows T (doesn't own). But LinkedList DOES own T. Same issue as &'static T essentially (just with 'a instead of 'static).

Hmm. Actually, the fundamental tension: LinkedList owns T's, but to be covariant we claim to borrow them (as references). This is a known "trick" and is generally considered acceptable for these exercises even if technically it's a slight misrepresentation. The Rust std itself has similar patterns.

Actually, wait. Let me reconsider. I recall that the actual sound analysis: For a linked list, using `PhantomData<&'a T>` is the standard approach and is considered sound enough. The DropCheck issue is theoretical and rarely triggers.

Hmm, let me reconsider. Actually, I want to get this right. Let me think about what's truly needed.

The task requires:
1. Covariance in T.
2. Send + Sync (manually implemented).

For Send/Sync, since we use raw pointers (NonNull is !Sync, and the list owns T), we implement them manually:
```rust
unsafe impl<T> Send for LinkedList<T> {}
unsafe impl<T> Sync for LinkedList<T> {}
```
Wait, but is it actually safe to send across threads? The list owns T's. If T: Send, then sending the list is fine (all T's are Send, and the structure is thread-safe since there's no shared mutable state). If T: !Send, then the list shouldn't be Send. So we should conditionally implement:
```rust
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Send> Sync for LinkedList<T> {}
```
Wait, Sync means &LinkedList can be sent, which requires that &T can be shared, i.e., T: Sync. But since we have &mut access via cursor... Hmm. Let me think.

For Send: LinkedList<T>: Send iff we can safely move the list to another thread. The list owns T's and raw pointers. Moving it is fine if T: Send (so the owned T's can be moved). So `unsafe impl<T: Send> Send for LinkedList<T> {}`.

For Sync: &LinkedList<T> can be shared across threads. Sharing &LinkedList means multiple threads can read it. But the cursor gives &mut access... However, Sync is about the type being shareable via &. For &LinkedList<T> to be Sync, we need that concurrent & access is safe. Since all mutation goes through &mut (cursor), concurrent & access is safe for reads. But actually Sync requires T: Sync? Let me think. If two threads have &LinkedList<T> and both create cursors... no, cursor needs &mut. So with just &LinkedList, you can only iter (shared). That's safe. But Sync also relates to whether the data can be shared. 

Actually, the standard: `unsafe impl<T: Sync> Sync for LinkedList<T> {}`? Or `T: Send`? Let me think carefully.

Sync for LinkedList<T>: it's safe to share &LinkedList<T> between threads. This requires that concurrent access doesn't cause UB. Since LinkedList's methods that mutate take &mut self, sharing &LinkedList only allows shared (&) access, which is safe. The raw pointers inside — NonNull<T> is !Sync, but we override. The owned T's — do we need T: Sync? 

Hmm, Sync means: if &T is shared, is it safe? For LinkedList, sharing &LinkedList doesn't expose &T directly (except via iter which gives &T, and peek_mut which needs &mut). So sharing &LinkedList and using iter to get &T — that's fine as long as... well, &T is shared access, safe if the underlying data isn't mutated concurrently. But since mutation needs &mut self, and you can't have &self and &mut self concurrently, it's safe. 

But wait, Sync's contract: `T: Sync` means `&T: Send`. For `LinkedList<T>: Sync`, we need `&LinkedList<T>: Send`, meaning we can send a reference to the list to another thread. The concern is whether the other thread could then cause UB. If the list contains T's and we send &list, the other thread has &list, can iterate (get &T's). If the original thread also uses the list... but &list being Send and the original &list existing means two &list's exist, both giving shared access. Shared access to T's is safe if T: Sync? No — shared access (&T) is always safe to have multiple copies, as long as no concurrent &mut. Since &LinkedList only gives shared access (iter returns &T, and you can't get &mut without &mut self), concurrent &list on two threads only gives shared &T access, which is safe regardless of T: Sync (because &T is inherently shared-safe).

Wait, but actually the standard library's Vec<T> is Sync iff T: Sync. Why? Because Vec can expose &T via indexing/slicing, and if you have &Vec<T> on two threads and slice them to &T, then... but &T is shared, that's fine. Hmm, why does Vec need T: Sync?

Oh I see, the reason is more subtle. Vec<T>: Sync requires T: Sync because of the following: if you have a &Vec<T> and you could get a &mut T through some unsafe means... no. Actually, the real reason: `&T: Send` (which is what Sync of Vec requires transitively). When you send `&Vec<T>` to another thread, and Vec internally might contain... no.

Let me reconsider. The actual requirement for `LinkedList<T>: Sync`: It's safe to construct `&LinkedList<T>` and send it to another thread, and have it live concurrently with the original. This means two `&LinkedList<T>` can coexist. With two &LinkedList, you can only do shared operations (iter). These produce `&T` references. Multiple `&T` references are fine (shared). So why would T: Sync be needed?

The subtlety: `Sync` is defined such that `&T: Send`. When we say `&LinkedList<T>: Send`, the compiler checks that sending this reference is safe. The reference points to the LinkedList. The LinkedList contains T's (owned) and NonNull pointers. When `&LinkedList<T>` is sent, the T's are NOT sent (only the reference). So the other thread has access to the same T's via the reference. If the other thread gets `&T` (via iter) and we also have `&T` on the original thread, both are shared — safe.

But here's the catch: the standard library requires `T: Sync` for `&T: Send`. When we make `&LinkedList<T>: Send`, does it transitively require `&T: Send`? Only if LinkedList exposes `&T` in a way that... Actually, the compiler doesn't automatically require it. The manual impl `unsafe impl<T: Sync> Sync for LinkedList<T>` — we choose the bound.

I think the correct bound is: `LinkedList<T>: Sync` iff `T: Sync`. Because the list can hand out `&T` references, and for those to be safely shareable (Send) across threads, we need `&T: Send` i.e. `T: Sync`. Wait, but we only hand out &T via iter, and sharing &T is always safe...

Ugh, let me just go with the common solution. Let me recall the actual rust solution's Send/Sync impls.

I believe the solution is:
```rust
unsafe impl<T> Send for LinkedList<T> {}
unsafe impl<T> Sync for LinkedList<T> {}
```
or with bounds. Let me think about what's correct.

Actually, for the test, the requirement is just that LinkedList<T> is Send and Sync (unconditionally, so that `LinkedList<&'static i32>` etc. are Send/Sync). The test checks:
```rust
trait AssertSend: Send {}
impl<T> AssertSend for LinkedList<T> {}  // this should compile if LinkedList<T>: Send for all T
```
Wait, no. The compile_fail tests check that it's NOT the case that LinkedList<T>: Send for all T (i.e., the blanket impl without bounds should fail). Let me re-read.

```rust
#[cfg(feature = "advanced")]
/// ```compile_fail
/// use doubly_linked_list::LinkedList;
/// trait AssertSend: Send {}
/// impl<T> AssertSend for LinkedList<T> {}
/// ```
pub struct IllegalSend;
```

This is a `compile_fail` doctest. It asserts that the code does NOT compile. The code defines a trait `AssertSend: Send` and tries `impl<T> AssertSend for LinkedList<T> {}`. This would require `LinkedList<T>: Send` for ALL T (including T: !Send). If LinkedList<T>: Send only when T: Send, then this blanket impl fails to compile (because for T: !Send, LinkedList<T> is not Send). So the compile_fail passes. 

So the correct implementation is `unsafe impl<T: Send> Send for LinkedList<T> {}` (with the bound), making the blanket `impl<T> AssertSend for LinkedList<T>` fail. Good.

Similarly for Sync: `unsafe impl<T: Sync> Sync for LinkedList<T> {}`.

So I'll implement:
```rust
unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

This is the correct and sound implementation.

Now, back to covariance and PhantomData. Let me reconsider. For the Send/Sync to be sound, and for covariance, let me use `PhantomData<&'static T>`.

Wait, but actually there's a subtlety with `PhantomData<&'static T>` and the soundness of Send/Sync. Let me not overthink. The standard solution uses `PhantomData<&'static T>` I believe. Let me go with it.

Hmm, wait. Let me reconsider. Actually I want to double-check the covariance requirement more carefully and whether PhantomData<&'static T> achieves it.

Let me reconsider: is `PhantomData<&'static T>` covariant in T? 

`PhantomData<T>` is covariant in T (it's a marker with no runtime representation, and its variance matches T). Actually, PhantomData<T> has the same variance as T. So:
- PhantomData<T>: same variance as T.
- PhantomData<&'static T>: variance of &'static T in T. &'static T is covariant in T. So PhantomData<&'static T> is covariant in T.
- PhantomData<Box<T>>: Box<T> is invariant in T. So invariant.
- PhantomData<*const T>: *const T is covariant in T. So covariant.

So `PhantomData<&'static T>` is covariant in T. Good.

Now, the whole LinkedList struct:
```rust
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<&'static T>,
}
```

Variance of LinkedList<T> in T:
- `Option<NonNull<Node<T>>>`: Option is covariant, NonNull is covariant, Node<T> is invariant in T (owns T). So NonNull<Node<T>> is covariant ∘ invariant = invariant in T. Option<...> is covariant ∘ invariant = invariant in T.

Uh oh. So `head: Option<NonNull<Node<T>>>` is INVARIANT in T, because Node<T> owns T directly. So even with PhantomData<&'static T> being covariant, the head/tail fields make the whole struct invariant.

Hmm. So I need to make Node<T> covariant in T, or avoid Node<T> holding T directly.

Wait, let me reconsider. Node<T> has fields `data: T`, `prev: Option<NonNull<Node<T>>>`, `next: Option<NonNull<Node<T>>>`. 
- `data: T`: invariant in T (a field that directly owns T is invariant).
- `prev, next`: `Option<NonNull<Node<T>>>` — covariant in Node<T>, and Node<T> invariant in T → invariant.

So Node<T> is invariant in T (dominated by `data: T`).

Then `NonNull<Node<T>>` is covariant in Node<T>, Node<T> invariant in T → invariant.

So LinkedList's head/tail are invariant in T. The struct is invariant regardless of _marker.

To make it covariant, I need Node<T> to be covariant in T. But Node owns T in `data`. 

The trick: store the data not directly as T, but in a way that's covariant. But we need to own the data...

Hmm, actually, the standard trick for covariant linked list: use `PhantomData<&'a T>` in the node and store data as... no.

Wait, actually, let me reconsider. Let me reconsider whether `NonNull<Node<T>>` is really invariant.

`NonNull<T>` is covariant in T. `Node<T>` — is it invariant or covariant in T? Node<T> contains `data: T`. A struct field of type T (owned) makes the struct invariant in T. So Node<T> is invariant in T.

`NonNull<Node<T>>`: covariant in its argument `Node<T>`. But Node<T> is a type that's invariant in T. Composing: NonNull is covariant, so NonNull<Node<T>> has the same variance as Node<T> with respect to... no. Variance composition: if f is covariant and g is invariant, then f(g) is invariant. NonNull (covariant) ∘ Node (invariant) = invariant. So NonNull<Node<T>> is invariant in T.

So yes, invariant. The struct is invariant. This breaks covariance.

So how does the standard solution achieve covariance? Let me reconsider.

Hmm, maybe the standard solution does NOT achieve true covariance and the task's covariance test is more lenient. Or maybe there's a clever trick.

Let me reconsider. The trick for covariance: We want `LinkedList<&'a T> <: LinkedList<&'static T>`. 

Actually, wait. Let me reconsider the variance of the whole thing. The type parameter we care about is the inner reference lifetime. Let me reconsider with T = &'a E.

Actually, the covariance we want is: LinkedList is covariant in its type parameter. Let me reconsider what "covariant" means for the test.

The test (from the task): "a LinkedList<&'static T> can also be used as LinkedList<&'a T>". So we want `LinkedList<&'static E> <: LinkedList<&'a E>`. 

Let me denote the type parameter as the reference. We have `LinkedList<'x E>` and we want it to be a subtype of `LinkedList<'a E>` when 'x = 'static outlives 'a. Covariance: `LinkedList` preserves the subtype direction. So if `&'static E: &'a E` (subtype), then `LinkedList<&'static E>: LinkedList<&'a E>`. This is covariance in the type parameter.

For this, LinkedList must be covariant in its type parameter. As computed, LinkedList is invariant in its type parameter (because Node owns T). So this test would FAIL with the naive implementation.

So I need a genuinely covariant implementation. How?

The trick: Make the node's data field covariant. One way: use `PhantomData<&'a T>` to "own" the data covariantly. But we can't own data covariantly with references...

Actually, the real trick used in Rust for covariant owning lists: I don't think it's possible to have a truly covariant owning list without tricks. Let me reconsider.

Wait, actually, maybe the standard solution uses `PhantomData<&'static T>` and the node stores data in a covariant way. Let me reconsider the node.

Hmm, let me reconsider. Actually, I bet the trick is:

The node stores `data: T` but the LIST uses `PhantomData<&'a T>`. Wait, but I showed Node<T> is invariant regardless.

Let me reconsider. Actually, maybe the variance composition I'm doing is wrong. Let me reconsider `NonNull<Node<T>>`.

Hmm, `NonNull<T>` — its variance. From the nomicon, `*const T` and `*const T` are covariant in T. `NonNull<T>` is like `*const T` plus non-null, and it's covariant in T. So NonNull<Node<T>>