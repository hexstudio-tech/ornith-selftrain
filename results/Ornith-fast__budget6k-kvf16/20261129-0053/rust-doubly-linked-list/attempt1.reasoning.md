Let me analyze this task. I need to implement a doubly linked list in unsafe Rust with an iterator and a cursor.

Let me think about the design carefully. This is a classic exercise that requires careful handling of unsafe Rust.

The tricky part is the lifetime management. Since we're using raw pointers to nodes, we need to be careful about how the `Cursor`, `Iter`, and `LinkedList` interact.

Let me think about the structure. A doubly linked list has nodes, each containing data and pointers to next and previous nodes.

The classic approach here (from the Rust track exercise) uses a boxed node approach with raw pointers.

Let me think about the design used in the reference solution.

The typical structure:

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

Wait, but the cursor needs to hold a reference to the list and a pointer to the current node.

Let me think about the lifetimes. The `Cursor<'a, T>` holds a `&'a mut LinkedList<T>` essentially, plus a pointer to the current node.

Actually, the standard solution uses a shared pointer approach. Let me recall.

Here's the classic solution structure:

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
}
```

For the cursor, we need a reference to the list. But the problem is that the cursor needs mutable access to the list's head/tail for insertions/removals, but also needs to hold a pointer to a node.

The standard approach:

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
}
```

Wait, but there's a subtlety. When we do `cursor_front`, we return a `Cursor` with lifetime tied to `&mut self`. That works.

But then the cursor methods like `next`, `prev`, `take`, `insert_after`, `insert_before` all need `&mut self` which gives access to `self.list`.

Hmm, but there's a problem. When we return a `&mut T` from `peek_mut`, we're borrowing from the node. The node is owned by the list. So we need to be careful that the borrow checker understands the node lives as long as `self.list`.

Let me think about this more carefully. The node pointer is `NonNull<Node<T>>`. To get a `&mut T` out of it, we dereference the pointer: `&mut (*ptr.as_ptr()).data`. The lifetime of this reference is tied to... well, raw pointers have no lifetime, so we can get a reference with any lifetime. But for safety, we need it tied to the `&mut self` borrow.

Actually, the issue is that `peek_mut(&mut self) -> Option<&mut T>` — the returned reference needs to live as long as the `&mut self`. If we use `ptr.as_mut()`, that gives `&mut Node<T>` with lifetime tied to `&mut self` (the borrow of self). That's correct.

Wait, `NonNull::as_mut(&mut self) -> Option<&mut T>` — yes, this ties the lifetime to the borrow of self. 

But there's a subtlety with the cursor holding `&'a mut LinkedList<T>`. When we return `&mut T` from `peek_mut`, the lifetime is tied to `&'a mut`. Good.

Hmm, but actually there might be an issue. Let me reconsider. The `Cursor` holds `list: &'a mut LinkedList<T>`. When we call `peek_mut(&mut self)`, we get `&mut self` which is `&mut Cursor<'a, T>`. Then `self.list` is `&'a mut LinkedList<T>`. Using `self.curr` which is `Option<NonNull<Node<T>>>`, we do `self.curr.as_mut()` giving `Option<&'a mut Node<T>>`. Then we map to `.data` giving `Option<&'a mut T>`. 

Now the tricky part is the unsafe operations. Let me think about the overall design and the invariants.

Let me recall the actual reference solution for this exercise. I'll reconstruct it.

Actually, let me use a well-known clean approach. I'll model it after the standard solution.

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
}
```

Now, the Cursor. There are two common approaches:

Approach 1: Cursor holds `&'a mut LinkedList<T>` and `Option<NonNull<Node<T>>>`.

Approach 2: Cursor holds just `Option<NonNull<Node<T>>>` and a raw pointer to the list head/tail... no, that's more complex.

Let me go with Approach 1.

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
}
```

Wait, but there's a variance issue. The task says `LinkedList<T>` should be covariant over `T`. With `NonNull<Node<T>>`, since `NonNull<T>` is covariant in `T`, and `Node<T>` is covariant in `T` (all fields are covariant: `Option<NonNull<Node<T>>>` is covariant, `T` is covariant), so `LinkedList<T>` is covariant. Good.

But wait, the given signature is `pub struct Cursor<'a, T>(std::marker::PhantomData<&'a mut T>);`. Hmm, that's the starter. But we can change the struct definitions since they're in lib.rs which is editable. Let me re-read.

"Editable files: src/lib.rs". Yes, lib.rs is editable, so I can change the struct definitions.

Wait, but actually there's a subtlety. The starter has `Cursor<'a, T>(std::marker::PhantomData<&'a mut T>)`. If I want covariance for the cursor... actually the cursor isn't required to be covariant, only the LinkedList. Let me just define the cursor properly.

Actually, let me reconsider. Let me look at what the tests might expect. The cursor is created via `cursor_front(&mut self) -> Cursor<'_, T>`. So the cursor lifetime is tied to the mutable borrow of the list.

Let me define:

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
}
```

Hmm wait, but there's a problem with variance here. If `Cursor<'a, T>` contains `&'a mut LinkedList<T>` and `LinkedList<T>` is covariant in `T`, then `&'a mut LinkedList<T>` is... invariant in the reference but covariant in `LinkedList<T>`? Actually `&mut T` is invariant over its pointee type. But that doesn't matter for the requirement, which is only about `LinkedList<T>`.

Actually wait, let me reconsider whether the cursor should hold a reference to the whole list or just enough. Holding `&'a mut LinkedList<T>` is fine and clean.

But there's a subtle issue: when we do operations, we might need to reborrow. Let me think about `insert_after`.

```rust
pub fn insert_after(&mut self, element: T) {
    let new_node = Box::new(Node {
        prev: self.curr.and_then(|c| c.prev),
        next: self.curr.map(|c| c.next).unwrap_or(None),
        data: element,
    });
    let new_node = Box::into_raw(new_node);
    
    // ... link it
}
```

Hmm, let me think about the linking. Let me be careful.

Actually, let me reconsider the whole design. There's a well-known reference solution. Let me reconstruct it carefully.

Here's my plan:

```rust
use std::ptr::NonNull;

struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
}

pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
}

pub struct Iter<'a, T> {
    head: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<&'a T>,
}
```

Wait, for `Iter`, we need a reference to the head and the length. But the length is stored in the list. Hmm. Let me think. The iterator needs to traverse from head to tail. It needs the head pointer and the current pointer. And it needs to know when to stop (length or null).

Actually, for iteration, we can just follow the `next` pointers until we hit `None`. But we need to know the length to stop. Alternatively, we store the head and current node, and stop when current is None. But since we have a reference `&'a T` to the list, and the list owns the nodes, we can just traverse.

Hmm, but the issue is: how does the iterator know when it's done? It could store the tail pointer and stop when it reaches tail. Or store the length. Let me store head, current, and length.

Actually, storing the length as `usize` is fine because the iterator is created with `&self` (immutable borrow), and while the iterator exists, the list isn't mutated (because we have `&'a` shared reference). Wait, but `Iter<'a, T>` holds `&'a T`-ish. Let me think about lifetimes.

`iter(&self) -> Iter<'_, T>` — the iterator lifetime is tied to `&self`. So while the iterator exists, the list can't be mutated. Good. So the length is stable. We can store `len`.

Actually, we don't even need to store len if we traverse to the tail. But storing len is simpler. Let me store head, current, len.

Hmm, actually, let me reconsider. Let me store `current: Option<NonNull<Node<T>>>` and `len: usize`. And `head` isn't needed if we just have current. Wait, we traverse forward, so we start at head and follow next. We need the starting head and then current. Actually current starts as head. So just `current` and `len`.

Let me write:

```rust
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<&'a T>,
}
```

`next()` returns `Option<&'a T>`:

```rust
fn next(&mut self) -> Option<&'a T> {
    if self.len == 0 {
        return None;
    }
    let node = self.next?;
    // safety: node is valid
    let data = unsafe { &(*node.as_ptr()).data };
    self.next = (*node.as_ptr()).next;
    self.len -= 1;
    Some(data)
}
```

Wait, but `data` has lifetime tied to... the node. The node is owned by the list, which lives as long as `&'a`. So `data` can have lifetime `'a`. But we're dereferencing a raw pointer `node.as_ptr()`. `NonNull::as_ptr(&self) -> *mut T` gives a raw pointer with no lifetime. To get `&'a T`, we need to construct it manually.

Hmm, this is where it gets tricky. `node.as_ref()` gives `Option<&T>` but with lifetime tied to `&self` (the borrow of the iterator), not `'a`. So we can't directly return `&'a T`.

We need to use `unsafe { &*(node.as_ptr() as *const T) }` but that gives a reference with an arbitrary lifetime, which is unsound unless we can prove the node lives as long as `'a`.

Actually, the safety argument: the iterator holds `&'a` access to the list (via `_marker: PhantomData<&'a T>` — wait, that's not quite right either).

Hmm, let me reconsider. The `Iter` struct doesn't actually hold a reference to the list. It holds raw pointers and a PhantomData. The PhantomData<&'a T> tells the compiler that Iter conceptually owns a `&'a T`, which gives it the `'a` lifetime for variance purposes but doesn't actually enforce that the list isn't mutated.

Wait, but the `iter()` method returns `Iter<'_, T>` tied to `&self`. So the compiler enforces that while Iter exists, `&self` is borrowed (immutable). So the list can't be mutated. And the nodes are owned by the list, so they live at least as long as `'a`. Therefore, dereferencing the raw pointers to get `&'a T` is sound.

But the PhantomData<&'a T> — does it actually create the borrow? Let me think. The `iter(&self) -> Iter<'_, T>` — the `'_` is elided to the lifetime of `&self`. So the returned Iter has lifetime tied to `&self`. This means the borrow of `self` lasts as long as the Iter. So yes, the list can't be mutated while Iter exists. Good.

So in `next()`, we can safely construct `&'a T` from the raw pointer because we know the node lives as long as `'a`.

But how do we get `&'a T`? We can use `unsafe { &*(node.as_ptr() as *const T) }`. But the compiler will infer the lifetime of this reference from context. Since the return type is `Option<&'a T>`, the reference will be constructed with lifetime `'a`. And it's sound because the node lives that long.

Wait, but there's a subtlety with `PhantomData<&'a T>`. Let me reconsider whether the reference actually gets the `'a` lifetime. The PhantomData<&'a T> is what makes Iter covariant in 'a and ties its lifetime. But the actual borrow enforcement comes from the `iter` method signature.

Hmm, let me reconsider. Actually, I realize the issue. Let me think about whether `Iter` needs to hold a real reference.

Let me look at the standard solution again. I recall the standard solution uses:

```rust
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    len: usize,
}
```

And it works because of the lifetime in the `iter` method. Let me just go with that. Actually, I need to double-check the variance and the soundness.

OK here's the thing. The `iter(&self) -> Iter<'_, T>` signature ties Iter's lifetime to `&self`. So the compiler requires that `self` (the list) is borrowed immutably for the entire lifetime of the Iter. During that time, no mutable access to the list is possible, so the nodes can't be moved or dropped. Thus the raw pointers in Iter remain valid. When we construct `&'a T` from a raw pointer, it's sound. 

Now, let me reconsider the PhantomData. The starter code has `pub struct Iter<'a, T>(std::marker::PhantomData<&'a T>);`. Do I need the PhantomData? For variance, Iter should be covariant in both 'a and T. Without PhantomData, Iter with raw pointers is still covariant in T (NonNull is covariant). And 'a... the struct has 'a as a parameter but if it's not used, we'd get an "unused lifetime" error. So we need PhantomData<&'a T> to use the lifetime 'a. Or we could just not have the 'a parameter... but the signature requires `Iter<'_, T>`. So we need 'a used. PhantomData<&'a T> is the cleanest.

Actually, wait. Let me reconsider. We could store the reference directly. But raw pointers are needed for the traversal. Let me keep PhantomData.

Hmm, but actually there's a subtlety. Let me reconsider the PhantomData<&'a T> vs PhantomData<&'a mut T> for the cursor.

For the cursor, the starter has `PhantomData<&'a mut T>`. Let me reconsider whether to use `&'a mut LinkedList<T>`.

Let me now write out the full implementation.

First, the Node and LinkedList:

```rust
use std::ptr::NonNull;

struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
}
```

Now, constructors and basic methods:

```rust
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
            len: self.len,
            _marker: PhantomData,
        }
    }
}
```

Wait, for `cursor_front`, `self.head` is the head pointer. But we need `&mut self` to create the cursor. `list: self` borrows self mutably. `curr: self.head` reads the head. But wait, we can't read `self.head` after borrowing `self` mutably... actually we can, in the same expression. Let me write it as:

```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    Cursor {
        list: self,
        curr: self.head,
    }
}
```

This should work because `self.head` is read (copied, since NonNull is Copy) before/as the borrow is established. Actually, field initialization order... `list: self` borrows self, then `curr: self.head`... hmm, can we access `self.head` after `list: self` has borrowed self? 

In Rust, `Cursor { list: self, curr: self.head }` — the fields are evaluated left to right. `list: self` takes a mutable borrow of self. Then `curr: self.head` tries to read from self, but self is already mutably borrowed. This would be an error.

Let me reorder or restructure:

```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    let curr = self.head;
    Cursor { list: self, curr }
}
```

That's cleaner. Similarly for cursor_back.

Actually, I realize we might want to reborrow. Let me think. When we do `list: self`, we get `&'a mut LinkedList<T>` where 'a is the lifetime elided. That's fine.

Now the Cursor methods:

```rust
impl<T> Cursor<'_, T> {
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.curr.as_mut().map(|ptr| &mut (*ptr.as_ptr()).data)
    }
    ...
}
```

Wait, `self.curr.as_mut()` — `self.curr` is `Option<NonNull<Node<T>>>`. `Option::as_mut(&mut self)` gives `Option<&mut NonNull<Node<T>>>`. Then `.map(|ptr| ...)` where ptr is `&mut NonNull<Node<T>>`. `ptr.as_ptr()` gives `*mut Node<T>`. Then `&mut (*ptr.as_ptr()).data`. The lifetime of this reference is tied to `&mut self` (the borrow that gives us `&mut self.curr`). 

Hold on, `NonNull::as_mut(&mut self) -> Option<&mut T>`. Yes. And `NonNull::as_ptr(&self) -> *mut T`. So `(*ptr.as_ptr())` dereferences to `Node<T>`, and `.data` is the field. `&mut ...data`. 

But wait, the lifetime. `ptr` has lifetime tied to `&mut self` (cursor). `ptr.as_ptr()` returns `*mut Node<T>` — raw pointer, no lifetime. `&mut (*ptr.as_ptr()).data` — this constructs a `&mut T`. The lifetime is inferred from context. Since return type is `Option<&mut T>` with the elided lifetime tied to `&mut self`, it should work. Actually, let me double check: does the compiler infer the right lifetime? The return type `Option<&mut T>` where the `&mut T` has the lifetime of `&mut self` (elided). So yes, the reference constructed will have that lifetime. And it's sound because the node is owned by the list which is borrowed for that lifetime.

Hmm wait, but there's a subtlety. `ptr.as_ptr()` — `ptr` is `&mut NonNull<Node<T>>`. `NonNull::as_ptr` takes `&self`, so we can call it on `&mut NonNull` (auto-ref). Returns `*mut Node<T>`. Fine.

Actually, let me simplify. I can do:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    match self.curr {
        Some(ptr) => unsafe { Some(&mut (*ptr.as_ptr()).data) },
        None => None,
    }
}
```

Hmm, but `ptr.as_ptr()` on a `NonNull` that's a Copy value... `self.curr` is `Option<NonNull<...>>`. If I match by value `Some(ptr)`, ptr is `NonNull` (Copy). Then `ptr.as_ptr()` gives raw pointer. Then unsafe deref. The lifetime of the resulting reference: tied to `&mut self`. Good.

Actually, I don't even need unsafe for peek_mut if I use `as_mut`/`as_ref`. Let me use the safe API:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.curr.as_mut().map(|ptr| unsafe { &mut (*ptr.as_ptr()).data })
}
```

Wait, `ptr.as_ptr()` where ptr is `&mut NonNull`. `NonNull::as_ptr(&self)`. Returns `*mut Node<T>`. `(*ptr.as_ptr()).data` is a place expression. `&mut` of it. This is technically a raw pointer dereference which is unsafe. So we need unsafe.

Hmm, actually `NonNull::as_mut(&mut self) -> Option<&mut T>` gives us `&mut NonNull<Node<T>>`. Then to get `&mut Node<T>` from `&mut NonNode<Node<T>>`... `NonNull` doesn't have `as_mut` returning `&mut Node`. We have `NonNull::as_ref(&self) -> Option<&T>` and `NonNull::as_mut(&mut self) -> Option<&mut T>`. 

Oh wait! `NonNull<T>` has `as_mut(&mut self) -> Option<&mut T>`? No. Let me recall. `NonNull<T>`:
- `as_ref(&self) -> Option<&T>`
- `as_mut(&mut self) -> Option<&mut T>`

Yes! `NonNull` implements these. So `ptr.as_mut()` where ptr is `NonNull<Node<T>>` gives `Option<&mut Node<T>>`. Then `.data` gives `&mut T`.

So:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.curr.as_mut().and_then(|ptr| ptr.as_mut().map(|node| &mut node.data))
}
```

Wait, `self.curr` is `Option<NonNull<Node<T>>>`. `Option::as_mut` gives `Option<&mut NonNull<Node<T>>>`. Then `.and_then(|ptr| ...)` where ptr is `&mut NonNull<Node<T>>`. `ptr.as_mut()` (NonNull::as_mut) gives `Option<&mut Node<T>>`. Then `.map(|node| &mut node.data)` gives `Option<&mut T>`.

This is all safe! No unsafe needed for peek_mut. 

But wait, does the lifetime work out? `ptr.as_mut()` returns `Option<&'b mut Node<T>>` where 'b is tied to `&mut self`. Then `&mut node.data` has lifetime 'b. And 'b is tied to `&mut self` (the cursor). Good. And it's sound because the node is owned by the list borrowed for 'b.

Great, peek_mut is safe.

Now `next`:

```rust
#[allow(clippy::should_implement_trait)]
pub fn next(&mut self) -> Option<&mut T> {
    let curr = self.curr?;
    let next = (*curr.as_ptr()).next;
    self.curr = next;
    match next {
        Some(ptr) => unsafe { Some(&mut (*ptr.as_ptr()).data) },
        None => None,
    }
}
```

Hmm, let me think. We get the current node, read its `next` pointer, update `self.curr` to point to next, then return a reference to the new current node's data.

Wait, but there's a borrow issue. `(*curr.as_ptr()).next` reads the next pointer. `curr` is `NonNull` (Copy), so no borrow conflict. Then `self.curr = next` updates. Then we return a reference to the data at `next`.

Let me write it more carefully:

```rust
pub fn next(&mut self) -> Option<&mut T> {
    let next_node = self.curr.and_then(|ptr| (*ptr.as_ptr()).next);
    self.curr = next_node;
    next_node.and_then(|ptr| unsafe { Some(&mut (*ptr.as_ptr()).data) })
}
```

Hmm, `self.curr.and_then(...)` — `self.curr`

Time is up. Stop thinking and write the final answer now.