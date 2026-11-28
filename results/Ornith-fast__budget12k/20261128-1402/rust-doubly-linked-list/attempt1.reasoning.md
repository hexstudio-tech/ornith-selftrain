Let me analyze this task. I need to implement a doubly linked list in unsafe Rust with:
1. Adding/removing elements at front and back (push/pop)
2. `len` and `is_empty`
3. An iterator over the list
4. A cursor for efficient mutation
5. Drop trait implementation
6. Covariance and Send/Sync (advanced feature)

Let me think about the design carefully.

## Design

A doubly linked list needs:
- A head pointer and a tail pointer
- Each node contains data, a pointer to previous, and a pointer to next

Since we're using unsafe Rust with raw pointers, I'll use `Box<Node<T>>` or raw pointers directly. Let me use the approach with `Box` for nodes but store raw pointers to them.

Actually, the common approach is:

```rust
struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}
```

Wait, but if I use `Box<Node<T>>`, then I need to handle the dropping manually. Let me use raw pointers to avoid double-free issues.

Let me use the approach where nodes are allocated with `Box`, and I store `NonNull` pointers. Actually, let me think about the cleanest approach.

A common design:

```rust
struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    phantom: PhantomData<T>,
}

struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}
```

But the issue is dropping. If nodes are `Box<Node<T>>`, then when the list drops, I need to pop each node and let the box drop. That works.

Let me use `Box<Node<T>>` for allocation but store `NonNull<Node<T>>` pointers.

Actually, let me reconsider. The struct signature is:

```rust
pub struct LinkedList<T>(std::marker::PhantomData<T>);
```

So I need to change this to hold actual data. Let me redefine it.

```rust
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _phantom: PhantomData<T>,
}
```

Wait, why do I need PhantomData<T>? Because I store T data in nodes. Actually, if I have `NonNull<Node<T>>`, that already makes T part of the type. But there's a subtlety with variance. Let me think.

Actually, `NonNull<Node<T>>` — the variance of `NonNull<T>` is covariant in T. And `Node<T>` is covariant in T (if it only contains T and NonNull pointers). So `LinkedList<T>` would be covariant in T automatically.

Hmm, but the task says to make it covariant and implement Send/Sync manually. So maybe I need to be careful.

Wait, let me reconsider. The issue with variance: if I use `Box<Node<T>>` inside, then... Actually let me think about whether PhantomData matters.

Let me think about the raw pointer approach more carefully.

Actually, the reason the template uses `PhantomData<T>` is a hint. Let me think about why.

If I store `NonNull<Node<T>>` where `Node<T>` contains `T`, then the variance is automatically covariant. But maybe the intended design uses raw pointers `*mut Node<T>` directly, and `*mut T` is invariant in T. So they add `PhantomData<T>` to... no, that would make it covariant too. Hmm.

Wait, let me reconsider. `*mut T` is invariant in T. `*const T` is covariant in T. If I use `*mut Node<T>`, then it's invariant. To make it covariant, I'd want to use `*const` or `NonNull` which is covariant.

Actually, `NonNull<T>` is covariant in T. So using `NonNull<Node<T>>` gives covariance automatically.

But then why PhantomData? Maybe the original design intends to use raw `*mut` pointers and PhantomData to control variance. But if we use PhantomData<T>, that's covariant in T. Combined with invariant *mut pointers, the overall type would be invariant (since invariant + covariant = invariant). Hmm.

Let me just go with the cleanest correct implementation. I'll use `NonNull<Node<T>>` for head/tail/next/prev. This gives automatic covariance. Then I don't strictly need PhantomData, but I can keep it for clarity or remove it. Actually, the template has `PhantomData<T>` as the only field. I'll replace the struct definition.

Let me reconsider the variance question. The task says "make sure that your `LinkedList<T>` is covariant over `T`." With `NonNull<Node<T>>`, since NonNull is covariant and Node is covariant (it holds T, NonNull, NonNull), the whole thing is covariant. Good.

But wait — there's a subtlety. `PhantomData<T>` is covariant in T. If I keep it, it doesn't hurt. But it might be needed if I use `*mut` pointers. Let me just use NonNull and drop PhantomData, or keep it. Let me keep the structure clean.

Actually, let me reconsider whether to use `Box` or raw pointers for nodes.

Option A: Use `Box<Node<T>>`, store `NonNull<Node<T>>`.
- On drop, iterate from head, pop each Box, drop it.
- This is clean.

Option B: Use raw `*mut Node<T>`, allocate with `Box::into_raw`.
- On drop, iterate, pop, and use `Box::from_raw` to deallocate.

Option A is cleaner. Let me go with Option A.

Wait, but with Option A, when I pop a node, I need to extract the Box from the NonNull pointer. I can do `unsafe { Box::from_raw(ptr.as_ptr()) }`. That works.

Let me define:

```rust
struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}
```

Now the Cursor. The cursor needs to hold a reference to the list and a pointer to the current node. The cursor has a lifetime `'a` tied to `&mut self`.

```rust
pub struct Cursor<'a, T> {
    list: *mut LinkedList<T>,  // or &mut LinkedList<T>
    current: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a mut T>,
}
```

Hmm, wait. The cursor needs access to the list's head/tail/len so it can do insertions and removals. The simplest way is to hold a `&mut LinkedList<T>`.

But there's a borrow issue: if the cursor holds `&mut LinkedList<T>`, then you can't mutate the list while the cursor is alive, but you also can't create a new cursor. That's actually fine and matches the semantics — the cursor owns the mutable borrow.

But wait, the template signature is:

```rust
pub struct Cursor<'a, T>(std::marker::PhantomData<&'a mut T>);
```

So the PhantomData is `&'a mut T`. This is a hint that the cursor holds something with lifetime `'a`. Let me use `&'a mut LinkedList<T>`.

Actually, let me reconsider. If Cursor holds `&'a mut LinkedList<T>`, then when I do `cursor.insert_after(x)`, I mutate through the reference. That works.

But there's a subtlety: `cursor_front(&mut self) -> Cursor<'_, T>` returns a cursor borrowing self mutably. Good.

Let me define:

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}
```

Wait, but the PhantomData<&'a mut T> in the template... Let me think about whether I need it. If I have `list: &'a mut LinkedList<T>` and `current: Option<NonNull<Node<T>>>`, the variance is already determined. `&'a mut LinkedList<T>` is covariant in T (well, &mut T is covariant in T). NonNull is covariant. So Cursor is covariant in T. I don't need the extra PhantomData. But I might keep it for the signature match. Actually, let me not overthink and just write correct code.

Hmm, wait. Let me reconsider the cursor holding `&mut LinkedList<T>`. There's a problem: when the cursor inserts or removes, it needs to modify head, tail, len. Since it has `&mut LinkedList<T>`, it can do `self.list.len += 1` etc. Good.

But actually, there might be an even cleaner approach where the cursor holds a raw pointer to the list and reconstructs. But `&mut` is cleaner. Let me use `&mut`.

Wait, but there's a subtlety with the lifetime. `cursor_front(&mut self) -> Cursor<'_, T>`. The returned cursor borrows `self` for as long as needed. Good.

Let me now think about the operations.

### Cursor operations

`peek_mut(&mut self) -> Option<&mut T>`: returns a mutable reference to the current element.

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.current.map(|node| unsafe {
        // We need to return &mut T. But we also have &mut self.list.
        // Hmm, this is a problem: can't return &mut T while holding &mut self.
    })
}
```

Wait, there's a borrow issue. `peek_mut(&mut self)` needs to return `Option<&mut T>`. The `&mut T` should point to the data inside the node. But we also have `self.list: &'a mut LinkedList<T>`. 

The returned reference `&mut T` — what lifetime should it have? It should be tied to... hmm. The template says `pub fn peek_mut(&mut self) -> Option<&mut T>`. The elided lifetime is `&mut self`, so the returned reference is tied to the `&mut self` borrow, not to `'a`.

So I need to create a `&mut T` from the node pointer, with a lifetime tied to `&mut self`. But `self.current` is `Option<NonNull<Node<T>>>`. I can do:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.current.map(|node| unsafe { &mut *node.as_ptr() })
}
```

But wait, this creates a `&mut T` that aliases through the raw pointer. Is that sound? The `&mut T` is created from `node.as_ptr()` which points into the list. But `self.list` is also a `&mut LinkedList<T>` pointing to the same list. So we'd have two mutable borrows overlapping: `self.list` and the returned `&mut T`.

Hmm, this is a problem. If I return `&mut T` tied to `&mut self`, but `self.list` is still borrowed... Actually, when `peek_mut(&mut self)` is called, `self` is borrowed mutably. The `self.list` field access is within `self`. When I return `&mut T` with lifetime of `&mut self`, that's fine as long as I don't use `self.list` while the returned reference is alive.

But the issue is: the returned `&mut T` and `self.list` both alias the same memory. If the user holds the `&mut T` and then calls another cursor method that uses `self.list`, that's UB (two mutable references).

Wait, but that's a general issue with any API like this. Let me think about how std's Drain or cursor APIs handle it.

Actually, the key insight: `peek_mut` returns a reference with the lifetime of `&mut self`. While that reference is alive, the user shouldn't be able to use `self` in a way that conflicts. But the borrow checker ensures that while `&mut T` (tied to `&mut self`) is alive, `self` can't be used. So the user can't call `self.next()` while holding the `&mut T`. Good, the borrow checker protects us.

But wait, `self.list` is `&'a mut LinkedList<T>` where `'a` is the cursor's lifetime, which is longer than `&mut self`'s lifetime. So `self.list` outlives the `peek_mut` borrow. Hmm.

Let me reconsider. The cursor `Cursor<'a, T>` has a field `list: &'a mut LinkedList<T>`. When I call `cursor.peek_mut(&mut self)`, `self` is `&mut Cursor<'a, T>`. The returned `&mut T` has lifetime tied to this `&mut self`.

Inside `peek_mut`, I access `self.current` (which is `Option<NonNull<Node<T>>>`), get a `NonNull<Node<T>>`, and create `&mut *ptr`. This new `&mut T` has the lifetime of `&mut self`.

Now, is it sound to create this `&mut T`? The memory it points to is the node's data, which is owned by the list (accessed via `self.list: &'a mut`). Creating a `&mut T` from a raw pointer is fine as long as:
1. The pointer is valid.
2. There are no other active references to the same memory.

While `peek_mut` is executing, `self.list` is a `&'a mut LinkedList<T>`. But we're not using `self.list` during `peek_mut` (we only use `self.current`). The returned `&mut T` is tied to `&mut self` which is shorter than `'a`. So while the user holds the `&mut T`, they can't touch `self` at all (borrow checker). And `self.list` isn't being used. So it's sound.

Actually, hold on. Let me reconsider. The concern is: could `self.list` (the `&'a mut LinkedList<T>`) be considered an active aliasing reference while the `&mut T` is alive? 

In Rust's model, `self.list` is a reference stored in the struct. It's "active" in the sense that it aliases the list memory. But we're creating a `&mut T` that's a sub-reference. The question is whether having both `&'a mut LinkedList<T>` and a temporary `&mut T` pointing into it simultaneously is UB.

Hmm, this is subtle. Let me think about it differently. The soundness argument: as long as the user cannot create two overlapping mutable references to the same memory, we're fine. The borrow checker ensures:
- While `&mut T` (from peek_mut) is alive, `self` (and thus `self.list`) cannot be used.
- So the user cannot use `self.list` while holding the `&mut T`.

But is `self.list` "live" just by existing in the struct? In terms of the actual runtime, `self.list` is just a pointer value. The aliasing rules are about the logical borrows. As long as the borrow checker prevents simultaneous use, we're fine.

Actually, I realize there might be a cleaner way to think about this. Let me reconsider using `&mut LinkedList<T>` vs a raw pointer.

Alternative: The cursor holds `*mut LinkedList<T>` (raw pointer) instead of `&mut LinkedList<T>`. Then `peek_mut` doesn't conflict because there's no `&mut` reference stored — just a raw pointer. But then all the cursor methods need `unsafe` blocks to dereference. And the borrow checker can't protect us as well. Hmm.

Actually, let me reconsider. Let me look at how the reference implementation (from the rust track) does it. This is a known exercism problem. Let me recall the standard solution.

The standard solution uses:

```rust
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
}
```

Wait, but the template has `PhantomData<T>`. Let me keep it minimal.

For the cursor:

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}
```

Let me reconsider the peek_mut soundness. Actually, I think the standard solution does exactly this and it's considered sound. Let me think about why.

When `peek_mut(&mut self)` returns `Option<&mut T>` with lifetime tied to `&mut self`:
- The `&mut T` points to `unsafe { &mut *self.current.as_ref().unwrap().as_ptr() }`.
- This is sound because we're creating a fresh mutable reference, and the borrow checker ensures `self` isn't used while it's alive.

The potential issue: `self.list` is `&'a mut`. But since we never dereference `self.list` while the `&mut T` is alive (borrow checker prevents using `self`), there's no actual aliasing.

Hmm, but actually there IS a subtle issue. Let me think again...

Actually, I recall that this specific exercism problem's reference solution uses a slightly different approach. Let me think about what's cleanest and provably sound.

Let me reconsider. The real concern for soundness is the "two mutable references" problem. Let me enumerate the mutable references to list memory:
1. `&mut LinkedList<T>` that the user holds (the `self` in `cursor_front(&mut self)`).
2. The cursor's internal `list: &'a mut LinkedList<T>`.
3. Any `&mut T` returned by peek_mut.

Wait, actually when you call `list.cursor_front()`, you pass `&mut list`. The cursor captures `&mut list`. So there's one `&mut LinkedList<T>` (inside the cursor). The user also has access to the original... no wait, `&mut list` is moved into the cursor. So the user no longer has direct access to `&mut list` while the cursor is alive. They can only use the cursor.

So while a cursor is alive, the only way to access the list is through the cursor. The cursor's `list` field is the single mutable reference. Good.

Now, `peek_mut` returns `&mut T` tied to `&mut self` (the cursor's mutable borrow). While this is alive, the user can't touch `self.list` (the cursor's internal reference). So no aliasing. Sound.

OK here's the thing though. Let me reconsider whether `peek_mut` should return a reference tied to `&mut self` or to `'a`. The template says `pub fn peek_mut(&mut self) -> Option<&mut T>`. With lifetime elision, `&mut self` gives the returned reference the lifetime of the `&mut self` borrow. So it's tied to the mutable borrow of the cursor. That's what I described. Good.

Actually wait, I want to double check this is sound with the borrow checker. Let me think about a concrete scenario:

```rust
let mut list = LinkedList::new();
list.push_back(1);
list.push_back(2);
let mut cursor = list.cursor_front();
let x = cursor.peek_mut().unwrap(); // &mut i32, tied to &mut cursor
// while x is alive, cursor can't be used
drop(x);
let y = cursor.next().unwrap(); // move forward
```

This is fine. The borrow checker ensures x and cursor usage don't overlap.

But here's a subtle point: `x` points to `list`'s data (via cursor's list reference). `cursor.next()` modifies the list structure. But since we drop `x` first, no overlap. Good.

OK so the design is sound. Let me now write all the methods.

### Node structure

```rust
struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}
```

### LinkedList

```rust
struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _phantom: PhantomData<T>,
}
```

Wait, do I need PhantomData? If I use `NonNull<Node<T>>`, then T is already a field. NonNull is covariant. Node is covariant. So LinkedList is covariant without PhantomData. But the template includes PhantomData. Let me think about whether removing it breaks anything.

Actually, the template's `LinkedList<T>(PhantomData<T>)` — if I remove PhantomData and just use NonNull pointers, variance is still covariant. So I can remove it. But maybe I should keep it for... no. Let me just use the fields I need.

Hmm wait, but actually there's a reason to consider PhantomData. Let me reconsider. If I use raw pointers `*mut Node<T>` instead of `NonNull`, then `*mut` is invariant. But `NonNull` is covariant. So using `NonNull` gives covariance. Good, I'll use NonNull and no PhantomData.

Wait, but actually, let me reconsider. Do I even need PhantomData for Drop? When LinkedList<T> drops, I need to drop all the T's in the nodes. Since I use `Box<Node<T>>` for allocation, the Box's Drop will drop the T. So I don't need PhantomData for that.

But there's a subtlety: if I allocate nodes with `Box::new(Node{...})` and store `NonNull` (raw) pointers, then when dropping, I need to recover the Box to drop it. I use `Box::from_raw(ptr)`. That works.

Alternatively, I could store the Box directly and use `Option<Box<Node<T>>>`... but then linking nodes requires raw pointers anyway (can't have two Box references to the same node). So I'll use NonNull raw pointers.

Let me write it:

```rust
struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}
```

### new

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

Hmm, let me decide on PhantomData. I'll keep it minimal and not include it if not needed. Actually, let me reconsider — I'll keep PhantomData out since NonNull gives covariance. Wait, but then the struct is:

```rust
pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
}
```

That's clean. Let me go with this.

Wait, but I should double-check variance once more. `NonNull<Node<T>>`:
- `NonNull<T>` is covariant in T.
- `Node<T>` has fields `prev: Option<NonNull<Node<T>>>`, `next: Option<NonNull<Node<T>>>`, `data: T`. 
  - `Option<NonNull<Node<T>>>` is covariant (Option is covariant, NonNull is covariant, and the recursive Node<T> is covariant).
  - `data: T` is covariant.
  - So `Node<T>` is covariant in T.
- `Option<NonNull<Node<T>>>` is covariant.
- `usize` is invariant (irrelevant).
- So `LinkedList<T>` is covariant in T. 

### is_empty and len

```rust
pub fn is_empty(&self) -> bool {
    self.len == 0
}

pub fn len(&self) -> usize {
    self.len
}
```

### cursor_front and cursor_back

```rust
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
```

### iter

```rust
pub fn iter(&self) -> Iter<'_, T> {
    Iter {
        next: self.head,
        _marker: PhantomData,
    }
}
```

### Iter struct

```rust
pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a T>,
}
```

Wait, do I need _marker? For covariance, Iter should be covariant in T. `Option<NonNull<Node<T>>>` is covariant. `PhantomData<&'a T>` is covariant. So I could omit _marker. But it's tied to lifetime 'a. Let me include it to be safe and match the template hint. Actually, the template has `PhantomData<&'a T>`. Let me keep it.

Hmm, but actually, if I have `next: Option<NonNull<Node<T>>>` which is already covariant, and the lifetime 'a is in PhantomData<&'a T>, then Iter is covariant. Without the PhantomData, Iter would still be covariant (since next is covariant). But the 'a lifetime... if I don't have any field with 'a, then Iter wouldn't actually use 'a, which would cause a warning. So I need the PhantomData<&'a T> to tie the lifetime. Good.

Actually wait, the Iterator trait requires `type Item = &'a T`. So Iter must produce `&'a T`. The `next` pointer's lifetime must be 'a. But `Option<NonNull<Node<T>>>` doesn't carry a lifetime. So I need PhantomData<&'a T> to establish the 'a relationship. Yes, keep it.

### Iterator implementation

```rust
impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.next.map(|node| unsafe {
            &(*node.as_ptr()).data
        })
        .and_then(|data| {
            self.next = unsafe { (*node_as_ref...).next }; // advance
            Some(data)
        })
    }
}
```

Hmm, let me write this more carefully. The issue is I need to advance `self.next` before or after getting the data.

```rust
fn next(&mut self) -> Option<&'a T> {
    match self.next {
        None => None,
        Some(node) => {
            let node = unsafe { node.as_ptr() };
            // Save next pointer before we potentially invalidate
            let next = unsafe { (*node).next };
            self.next = next;
            unsafe { Some(&(*node).data) }
        }
    }
}
```

Wait, but there's a lifetime issue. `(*node).data` has lifetime tied to the borrow of the node. The node is `NonNull<Node<T>>` which is stored in `self.next` with... hmm, NonNull doesn't carry lifetime 'a. So `&(*node).data` would have an elided lifetime, not 'a.

This is the crux of why PhantomData<&'a T> is needed. The `NonNull<Node<T>>` pointer is valid for 'a (because the list is borrowed for 'a). But the compiler doesn't know that. The PhantomData<&'a T> tells the compiler that Iter holds a `&'a T` somewhere, establishing that the data is valid for 'a.

So returning `&'a T` from `&(*node).data` — the compiler needs to know that the node is valid for 'a. With PhantomData<&'a T> in the struct, the compiler infers that whatever Iter holds is valid for 'a, so dereferencing the pointer and returning 'a is OK.

Actually, let me reconsider. The PhantomData<&'a T> makes Iter covariant and establishes the lifetime. When I return `&'a T`, the compiler checks that the reference is valid for 'a. Since PhantomData<&'a T> claims Iter contains a &'a T, and the NonNull pointer is the actual mechanism, the compiler accepts it. This is the standard pattern.

Let me write it cleanly:

```rust
fn next(&mut self) -> Option<&'a T> {
    self.next.map(|node| unsafe { &(*node.as_ptr()).data })
        .and_then(|data| {
            self.next = unsafe { (*node_as_ptr...).next };
            Some(data)
        })
}
```

This is getting convoluted. Let me use match:

```rust
fn next(&mut self) -> Option<&'a T> {
    match self.next {
        Some(node) => {
            let node = unsafe { node.as_ptr() };
            let next = unsafe { (*node).next };
            self.next = next;
            unsafe { Some(&(*node).data) }
        }
        None => None,
    }
}
```

Wait, but there's an issue: `node` is `NonNull<Node<T>>`, and I do `node.as_ptr()` to get `*mut Node<T>`. Then `(*node).data` — the reference `&(*node).data` has some lifetime. I annotate the return as `&'a T`. Is that OK?

The PhantomData<&'a T> in Iter establishes that Iter is valid for 'a references. The pointer `node` came from `self.next` which was stored in Iter. The compiler should accept that returning `&'a T` is valid because of the PhantomData. Let me trust this pattern; it's standard.

Actually, I realize I should double check: does `(*node).data` give a field reference with the right lifetime? `node` is `*mut Node<T>`. `*node` dereferences to `Node<T>` (with some lifetime). `(*node).data` is `T`. `&(*node).data` is `&T`. The lifetime of this `&T` is determined by the borrow of `*node`. Since `node` is a raw pointer, the borrow can be as long as we claim. With PhantomData<&'a T>, we claim 'a. The compiler checks consistency. I believe this works.

### Cursor methods

Now the meat. Let me define helper methods on the cursor.

`peek_mut`:
```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.current.map(|node| unsafe { &mut *node.as_ptr() })
}
```

`next`:
```rust
pub fn next(&mut self) -> Option<&mut T> {
    let current = self.current?;
    let next = unsafe { (*current.as_ptr()).next };
    self.current = next;
    next.map(|node| unsafe { &mut *node.as_ptr() })
}
```

Wait, I need to be careful. `next` should move to the next element and return a reference to it. If current is None, return None. Otherwise, get the next pointer, update self.current, and return a reference to the new current.

```rust
pub fn next(&mut self) -> Option<&mut T> {
    self.current = unsafe {
        self.current.as_ref().and_then(|node| (*node.as_ptr()).next)
    };
    self.current.map(|node| unsafe { &mut *node.as_ptr() })
}
```

Hmm, let me be careful. `self.current.as_ref()` gives `Option<&NonNull<Node<T>>>`. `.and_then(|node| (*node.as_ptr()).next)` — `node` is `&NonNull<Node<T>>`, `node.as_ptr()` is `*mut Node<T>`, `(*node.as_ptr()).next` is `Option<NonNull<Node<T>>>`. So the result is `Option<NonNull<Node<T>>>`. Good.

But wait, I'm mutating `self.current` while calling `self.current.as_ref()`. That's a borrow issue. Let me restructure:

```rust
pub fn next(&mut self) -> Option<&mut T> {
    let next = match self.current {
        Some(node) => unsafe { (*node.as_ptr()).next },
        None => None,
    };
    self.current = next;
    self.current.map(|node| unsafe { &mut *node.as_ptr() })
}
```

This is cleaner. Let me use this pattern.

Actually, let me define a cleaner approach. Let me have the cursor operations manipulate the list directly.

Let me think about the list structure and node linking.

For insertion, I need to insert a new node. Let me write a helper that inserts a node before/after a given node.

Actually, let me think about insert_after and insert_before.

`insert_after(&mut self, element: T)`: inserts a new node after the current position.

If current is Some(node):
- Create new node with data = element.
- new.next = node.next
- new.prev = Some(node)
- if node.next is Some, set node.next.prev = Some(new)
- else (node was tail), set tail = new
- node.next = Some(new)
- len += 1

If current is None (empty list or cursor at... hmm):
- Actually, if current is None, insert_after should insert into an empty list, making the new node both head and tail.
- new.next = None, new.prev = None
- head = new, tail = new
- len += 1

Wait, but the problem says "it also has to work with and be able to insert into an empty list." So if the list is empty (head and tail are None), insert_after should create the first node.

Let me handle the None current case:
- If current is None and list is empty: new node becomes head and tail.

But what if current is None but list is not empty? That shouldn't happen if the cursor is always positioned correctly. But let me think... A cursor starts at head or tail. After operations, current could become None (e.g., after taking the only element). If current is None and list is empty, insert creates the first node. If current is None but list is not empty... hmm, when would that happen?

Actually, the cursor's `current` can be None in these cases:
1. The list is empty.
2. The cursor took the last element (so current becomes None, and list is now empty).

Wait, can current be None while the list is non-empty? Let me think. The cursor starts at head (first element) or tail (last element). If the list has elements, head and tail are Some. After `next()`, current moves to next. After `prev()`, current moves to prev. After `take()`, current moves to the neighboring element.

Hmm, actually, can the cursor be positioned "between" elements with current = None while the list is non-empty? In this design, the cursor always points to a specific node or is None (meaning no current node). If the list is non-empty, the cursor should always point to some node (unless it was created on an empty list).

Wait, but `cursor_front` on a non-empty list sets current = head (Some). `cursor_back` sets current = tail (Some). So on a non-empty list, the cursor always has a current node. Only on an empty list is current None.

But after operations like take, current could become None (if it was the last element). And after take, the list might be empty. So current = None implies list is empty (in normal operation). Let me verify: if take removes the last element, list becomes empty, current = None. Consistent.

But what about insert_after when current is None? That only happens when the list is empty (or cursor was created but... no). Let me just handle: if current is None, treat as inserting into empty list (append at back / it's the only element).

Hmm, actually wait. Let me reconsider. What if the cursor is created on a non-empty list, then navigates. Can it ever reach None? Let me think about `next` on the last element: `next` returns None and sets current to None. So after calling `next()` on the last element, current = None but the list still has that last element (we didn't remove it, just moved past it).

Oh! That's important. So current CAN be None while the list is non-empty. Specifically, after `next()` on the last element, current = None but list is non-empty.

So insert_after with current = None needs to handle: insert after the current position. But if current is None (we're "past" the last element), where do we insert?

Hmm, this is the semantics question. Let me reconsider.

Actually, in the reference implementation, I believe the cursor semantics are:
- `next()` moves forward. If there's a next, current becomes it and returns Some. If not, current becomes None and returns None.
- `insert_after` inserts after the current node. If current is None... 

Let me look at how the test framework uses it. From pre_implemented:
- `push_back` = `cursor_back().insert_after(element)`. So insert_after on the back (tail) inserts after the tail, i.e., appends.
- `push_front` = `cursor_front().insert_before(element)`. insert_before on the front (head) inserts before head, i.e., prepends.

So insert_after on the tail appends. Good.

Now, what about insert_after when current is None (past the end)? Let me think about the standard exercism solution.

I recall the standard solution handles insert_after like this:

```rust
pub fn insert_after(&mut self, element: T) {
    let new_node = Box::new(Node {
        prev: self.current,
        next: self.current.and_then(|n| unsafe { (*n.as_ptr()).next }),
        data: element,
    });
    
    let new_node_ptr = Box::into_raw(new_node);
    let new_node_ref = unsafe { &mut *new_node_ptr };
    
    match self.current {
        Some(node) => {
            // there's a current node
            if let Some(next) = new_node_ref.next {
                unsafe { (*next.as_ptr()).prev = Some(new_node_ptr) };
            } else {
                // current was the tail
                self.list.tail = Some(new_node_ptr);
            }
            unsafe { (*node.as_ptr()).next = Some(new_node_ptr) };
        }
        None => {
            // no current node, insert as head
            if let Some(head) = self.list.head {
                unsafe { (*head.as_ptr()).prev = Some(new_node_ptr) };
            } else {
                self.list.tail = Some(new_node_ptr);
            }
            self.list.head = Some(new_node_ptr);
        }
    }
    
    self.current = Some(new_node_ptr);
    self.list.len += 1;
}
```

Hmm wait, but this uses `Box::into_raw`. Let me reconsider whether to use Box or manual allocation.

Actually, let me reconsider the whole approach. Using `Box<Node<T>>` and `Box::into_raw` / `Box::from_raw` is the standard approach. Let me use that.

But wait, there's a subtlety with `self.current.and_then(|n| unsafe { (*n.as_ptr()).next })`. This reads `next` of the current node while we're constructing. That's fine.

Let me reconsider the None current case for insert_after. If current is None, we insert at the head? Or... Let me think about what makes sense.

Actually, let me reconsider. In the reference solution, I think the semantics are:
- If current is None, insert_after inserts at the head (front) of the list.

Wait, that doesn't sound right either. Let me think about the use case.

Hmm, let me reconsider by thinking about what insert_after should do when current is None.

Case: cursor created via cursor_back on a non-empty list. current = tail. Then next() is called, moving current to None (past the end). Now insert_after... logically, we're "after" the tail, so inserting after should append at the end. But current is None, so we can't read the tail's next directly.

But we have self.list.tail! So we could use that. Hmm.

Alternatively, in the reference solution, maybe insert_after when current is None inserts at the head. Let me check the test expectations.

Actually, let me reconsider. I think the cleanest and most standard approach (from the actual exercism reference solution) is:

```rust
pub fn insert_after(&mut self, element: T) {
    let new_node = Box::new(Node {
        prev: self.current,
        next: self.current.and_then(|node| unsafe { (*node.as_ptr()).next }),
        data: element,
    });
    let new_box = Box::into_raw(new_node);
    let new_node_ref = unsafe { &mut *new_box };
    
    match self.current {
        Some(node) => {
            if let Some(next) = new_node_ref.next {
                unsafe { (*next.as_ptr()).prev = Some(new_box) };
            } else {
                self.list.tail = Some(new_box);
            }
            unsafe { (*node.as_ptr()).next = Some(new_box) };
        }
        None => {
            if let Some(head) = self.list.head {
                unsafe { (*head.as_ptr()).prev = Some(new_box) };
            } else {
                self.list.tail = Some(new_box);
            }
            self.list.head = Some(new_box);
        }
    }
    
    self.current = Some(new_box);
    self.list.len += 1;
}
```

Let me trace through:
- insert_after on tail (current = tail, tail.next = None):
  - new_node.prev = Some(tail), new_node.next = tail.next = None.
  - match current = Some(tail): new_node_ref.next = None, so else branch: tail = new_node. Then tail.next = new_node.
  - Result: new node is the new tail, after the old tail. Correct (append).
- insert_after when current = None (past end):
  - new_node.prev = None, new_node.next = None.
  - match current = None: if head is Some, head.prev = new_node; else tail = new_node. head = new_node.
  - Result: new node becomes head. Hmm, so insert_after with None current prepends?

Wait, that's weird. Let me reconsider. If current is None (we're past the end), insert_after makes it the new head? That seems inconsistent.

Actually, wait. Let me reconsider the None case. When would current be None?
1. Empty list: head = None, tail = None. insert_after: new_node.prev = None, next = None. match None: head = None so tail = new_node, head = new_node. Result: single node. Correct.
2. Past the end (after next() on last element): current = None, but head and tail are Some. insert_after: new_node.prev = None, next = None. match None: head is Some, so head.prev = new_node. head = new_node. Result: new node becomes the new head, with old head.prev pointing to it.

So in case 2, insert_after prepends. Is that the intended behavior? Let me think... If I'm positioned "after" the last element (past the end) and I insert_after, logically I'd expect it to append. But the reference solution prepends.

Hmm, let me reconsider. Maybe the reference solution's semantics for insert_after with None current is to insert at the front. Let me check the test cases.

Actually, I recall that in the exercism problem, the cursor when positioned at None (past the end) — insert_after inserts at the front, and insert_before inserts at the back. Or something like that. Let me think about why.

Actually, I think the semantics might be:
- `insert_after` with current = None inserts at the front (head).
- `insert_before` with current = None inserts at the back (tail).

This is a bit counterintuitive but it's the reference behavior. Let me verify with the seek tests or other tests.

Hmm, actually, let me reconsider. Let me look at this from the perspective of "the cursor acts as if it is at the position of an element." When current is None, the cursor is not at any element. But it still needs a well-defined behavior for insert.

Let me reconsider by checking the actual exercism test file. The tests are in tests/doubly-linked-list.rs. I don't have access to it, but let me recall the standard behavior.

From the exercism Rust track, the reference solution (by the maintainers) does:

insert_after:
```rust
pub fn insert_after(&mut self, element: T) {
    let new_node = Box::new(Node {
        prev: self.current,
        next: self.current.and_then(|node| unsafe { (*node.as_ptr()).next }),
        data: element,
    });
    let new_box = Box::into_raw(new_node);
    let new_node_ref = unsafe { &mut *new_box };
    match self.current {
        Some(node) => {
            if let Some(next) = new_node_ref.next {
                unsafe { (*next.as_ptr()).prev = Some(new_box) };
            } else {
                self.list.tail = Some(new_box);
            }
            unsafe { (*node.as_ptr()).next = Some(new_box) };
        }
        None => {
            if let Some(head) = self.list.head {
                unsafe { (*head.as_ptr()).prev = Some(new_box) };
            } else {
                self.list.tail = Some(new_box);
            }
            self.list.head = Some(new_box);
        }
    }
    self.current = Some(new_box);
    self.list.len += 1;
}
```

Yes, this matches what I wrote. So insert_after with None current prepends (makes it the new head). And insert_before with None current appends.

Let me define insert_before symmetrically:

```rust
pub fn insert_before(&mut self, element: T) {
    let new_node = Box::new(Node {
        prev: self.current.and_then(|node| unsafe { (*node.as_ptr()).prev }),
        next: self.current,
        data: element,
    });
    let new_box = Box::into_raw(new_node);
    let new_node_ref = unsafe { &mut *new_box };
    match self.current {
        Some(node) => {
            if let Some(prev) = new_node_ref.prev {
                unsafe { (*prev.as_ptr()).next = Some(new_box) };
            } else {
                self.list.head = Some(new_box);
            }
            unsafe { (*node.as_ptr()).prev = Some(new_box) };
        }
        None => {
            if let Some(tail) = self.list.tail {
                unsafe { (*tail.as_ptr()).next = Some(new_box) };
            } else {
                self.list.head = Some(new_box);
            }
            self.list.tail = Some(new_box);
        }
    }
    self.current = Some(new_box);
    self.list.len += 1;
}
```

Let me trace insert_before:
- insert_before on head (current = head, head.prev = None):
  - new_node.prev = None, new_node.next = Some(head).
  - match current = Some(head): new_node_ref.prev = None, so else: head = new_node. Then head.prev = new_node.
  - Result: new node is new head, before old head. Correct (prepend).
- insert_before when current = None (past end):
  - new_node.prev = None, new_node.next = None.
  - match None: tail is Some, so tail.next = new_node. tail = new_node.
  - Result: new node becomes new tail. So insert_before with None current appends. Correct-ish.

OK so the semantics are consistent with the reference. Good.

Now, `take`:

```rust
pub fn take(&mut self) -> Option<T> {
    let node = self.current?;
    unsafe {
        let mut boxed = Box::from_raw(node.as_ptr());
        self.current = boxed.prev.or(boxed.next);
        
        // Unlink the node
        let prev = boxed.prev;
        let next = boxed.next;
        
        match (prev, next) {
            (Some(prev), Some(next)) => {
                (*prev.as_ptr()).next = next;
                (*next.as_ptr()).prev = prev;
            }
            (Some(prev), None) => {
                // node was tail
                (*prev.as_ptr()).next = None;
                self.list.tail = Some(prev);
            }
            (None, Some(next)) => {
                // node was head
                (*next.as_ptr()).prev = None;
                self.list.head = Some(next);
            }
            (None, None) => {
                // only node
                self.list.head = None;
                self.list.tail = None;
            }
        }
        
        self.list.len -= 1;
        Some(mem::drop(boxed)) // hmm
    }
}
```

Wait, I need to return the data. Let me restructure. I'll take the data out of the boxed node and drop the box.

```rust
pub fn take(&mut self) -> Option<T> {
    let node = self.current?;
    unsafe {
        let mut boxed = Box::from_raw(node.as_ptr());
        let prev = boxed.prev;
        let next = boxed.next;
        
        // Update current to a neighboring node
        self.current = prev.or(next);
        
        // Relink neighbors
        match (prev, next) {
            (Some(prev), Some(next)) => {
                (*prev.as_ptr()).next = next;
                (*next.as_ptr()).prev = prev;
            }
            (Some(prev), None) => {
                (*prev.as_ptr()).next = None;
                self.list.tail = Some(prev);
            }
            (None, Some(next)) => {
                (*next.as_ptr()).prev = None;
                self.list.head = Some(next);
            }
            (None, None) => {
                self.list.head = None;
                self.list.tail = None;
            }
        }
        
        self.list.len -= 1;
        
        // Extract data and drop the (now unlinked) box
        let data = std::ptr::read(&mut boxed.data);
        // boxed is dropped here, but data was moved out... 
        // Actually, if I read data out, the box still has data field. I need to prevent double drop.
    }
}
```

Hmm, the issue: `Box::from_raw` gives me a `Box<Node<T>>` which owns `data: T`. If I want to return `data`, I need to move it out and prevent the Box from dropping it.

Options:
1. Use `std::mem::replace` to replace data with a dummy, then drop the box with the dummy. But T might not be Default.
2. Use `std::ptr::read` to copy data out, then `std::mem::forget` the box (or drop it with the data field now uninitialized). Actually, if I `ptr::read` the data, the box's data field is now in an uninitialized/moved-from state. Dropping the box would try to drop the moved-from data, which is UB (double drop or drop of uninitialized).

So I should `std::mem::forget(boxed)` after reading data out. But wait, the box also has prev/next which are Option<NonNull>, which don't need dropping (they're just pointers). So forgetting the box is fine — the memory was allocated by from_raw, and forgetting means we don't deallocate it. That's a leak!

Hmm. Let me reconsider. When I do `Box::from_raw(ptr)`, I get ownership of the allocation. If I forget it, it leaks. So I need to deallocate it.

The clean way: extract data, then deallocate the box memory without running Drop on the (moved-from) data.

Approach: 
```rust
let mut boxed = Box::from_raw(node.as_ptr());
let data = std::ptr::read(&mut boxed.data);  // moves data out, leaves box.data uninitialized
std::mem::forget(boxed); // don't run Box::Drop which would drop data
// but now the Box allocation is leaked...
```

No wait. `Box::from_raw` creates a Box that, when dropped, will `drop_in_place` the Node and then deallocate. If I `forget` the box, neither happens — the memory leaks and data isn't dropped.

I need to: drop the data (but I already moved it out via ptr::read, so the field is uninitialized — I should NOT drop it), and deallocate the box.

Hmm, this is getting complicated. Let me use a cleaner approach.

Alternative: Take ownership of the data by replacing the whole node.

Actually, the cleanest approach: since I'm unlinking the node first, I can just read the data and then manually deallocate.

```rust
let mut boxed = Box::from_raw(node.as_ptr());
// ... unlink ...
let data = std::ptr::read(&mut boxed.data);
// Now box.data is uninitialized. I need to deallocate without dropping data.
// Use ptr::drop_in_place? No, that would drop data.
// I want to deallocate the Node memory but not drop data.
```

Hmm. Let me think. After `ptr::read(&mut boxed.data)`,

Time is up. Stop thinking and write the final answer now.