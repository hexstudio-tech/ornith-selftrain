Let me analyze this task. I need to implement a doubly linked list in unsafe Rust with:
1. Push/pop at front and back (double-ended queue)
2. `len` and `is_empty`
3. Iteration from front to back
4. A cursor for efficient mutation
5. `Drop` implementation
6. Covariance over `T`
7. `Send` and `Sync` implementations

Let me think about the design carefully.

The standard approach for a doubly linked list in Rust uses `Box<Node<T>>` where each node has `prev` and `next` as `Option<Box<Node<T>>>` (raw pointers wrapped in `Option`), and `data: T`.

Let me design the structure:

```rust
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}
```

Wait, but using raw pointers here. Let me think about the standard solution.

The typical solution:

```rust
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}
```

The `LinkedList` holds a `head` and `tail` which are `Option<Box<Node<T>>>` or raw pointers.

Actually, let me think about the common exercism solution. Let me recall.

A common approach:

```rust
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

pub struct LinkedList<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
    len: usize,
    marker: PhantomData<...>,
}
```

Hmm, but the cursor needs to hold a reference to the list and a pointer to the current node.

Let me think about the design more carefully.

The signature is:
```rust
pub struct LinkedList<T>(std::marker::PhantomData<T>);
pub struct Cursor<'a, T>(std::marker::PhantomData<&'a mut T>);
pub struct Iter<'a, T>(std::marker::PhantomData<&'a T>);
```

These are tuple structs with a single field. I need to change them to have the fields I need.

Let me design:

```rust
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

pub struct LinkedList<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
    len: usize,
    _marker: PhantomData<T>,
}
```

Wait, but for covariance we need to be careful. If I use `*mut Node<T>`, raw pointers are invariant over `T`. To make it covariant, I should use `*const Node<T>` or use `PhantomData` carefully. Actually, let me think.

For covariance: `*const T` is covariant over `T`, `*mut T` is invariant over `T`. So to make the list covariant, I want to use `*const` pointers where possible. But we need mutable access for mutation...

Hmm, this is tricky. Let me think about how to achieve covariance.

The standard way: The `Cursor` holds a `&'a mut LinkedList<T>` or a reference to the list. For covariance of `LinkedList<T>`, we need to consider what `T` appears in.

Actually, the issue is that `*mut Node<T>` is invariant. But if we store the data through the pointer, we might be able to get away with it.

Let me look at how the reference solution handles this.

Actually, one common approach to get covariance is to use `*const Node<T>` for the links but cast to `*mut` when needed. But that doesn't fully solve it because `data: T` inside the node...

Wait, actually the node contains `data: T`. If the node is `*mut Node<T>`, then the whole `*mut Node<T>` is invariant over `T`. So `LinkedList<T>` with `*mut Node<T>` fields would be invariant.

To make it covariant, we can... hmm.

Let me think. The reference solution for this exercism problem. Let me recall.

Actually, I recall that the trick is to store the head and tail as raw pointers but use covariance tricks. Let me think.

One approach: Use `Option<Box<Node<T>>>` for head/tail? No, that would make it hard to reassign.

Actually, let me reconsider. Let me look at what makes it covariant.

The key insight: `LinkedList<T>` is covariant over `T` if `T` only appears in covariant positions. 

If we store `head: *mut Node<T>`, that's invariant. 

But wait — the node's data is `T`. If we only ever read `T` (in covariant positions), we could use `*const`. But we need to remove/drop `T` values, which requires... well, dropping doesn't require mutable access to `T`, just dropping it.

Hmm, but for the cursor to mutate, we need mutable access.

Let me think about the approach used in the actual reference solution.

I found it. The reference solution uses:

```rust
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

pub struct LinkedList<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
    len: usize,
    _phantom: PhantomData<T>,
}
```

Wait, but this is invariant. Let me reconsider.

Hmm, actually let me reconsider the variance. 

Actually, I recall the reference solution does make it covariant. Let me think about how.

The trick: use `*const Node<T>` for the links in the struct but... no.

Actually, let me reconsider. I think the reference solution stores head/tail as `Option<Box<Node<T>>>`? No...

Let me think from scratch about how to achieve covariance.

For `LinkedList<T>` to be covariant, we need `T` to appear only in covariant positions. 

Option 1: Use `*const Node<T>` everywhere. `*const` is covariant. But then how do we mutate? We'd need to cast to `*mut` while holding a `&mut`. This is doable but requires care.

Actually, the cleanest way: Store the list with head and tail as raw pointers. The cursor holds a mutable reference to the list. When we need to mutate, we have `&mut LinkedList<T>` which gives us `&mut` access to everything, so we can cast pointers to `*mut`.

But the variance of the struct is determined by the declared types. If declared as `*mut Node<T>`, it's invariant regardless of usage.

So to get covariance, we must declare the pointers as `*const Node<T>`.

Let me think about whether `*const Node<T>` is enough. The node contains `data: T`. A `*const Node<T>` allows reading `T`. For dropping, we can use `Box::from_raw` which requires `*mut`, but we can cast `*const` to `*mut`. For the variance check, the compiler only looks at the declared types, so `*const Node<T>` is covariant.

But wait, there's a subtlety. If we have `*const Node<T>`, and we need to write to it (e.g., change `prev`/`next` links), we need `&mut`. Since the cursor holds `&'a mut LinkedList<T>`, we can get mutable access.

Hmm, but actually the head/tail pointers themselves — if they're `*const`, then to modify them we cast. But the whole point is the `&mut LinkedList` gives us ownership.

Let me reconsider. Actually, I think there's a cleaner approach. Let me look at the actual reference solution.

Let me recall the actual exercism reference solution for "doubly-linked-list":

```rust
use std::marker::PhantomData;

struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Node {
            data,
            prev: std::ptr::null_mut(),
            next: std::ptr::null_mut(),
        }
    }
}

pub struct LinkedList<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
    len: usize,
    _phantom_data: PhantomData<T>,
}
```

Hmm wait, this is invariant. Let me reconsider.

Actually, I need to check the variance requirement. The task says "make sure that your `LinkedList<T>` is covariant over `T`". So I need to ensure covariance.

Let me think about the actual reference solution. I believe it uses `*mut` but there's a variance trick.

Actually wait. Let me reconsider. Maybe the reference stores the head and tail differently.

Hmm, let me reconsider. Actually I recall the reference solution uses this for variance:

The `Cursor` holds `&'a mut LinkedList<T>`. The variance of `LinkedList<T>` over `T`...

Let me just think about what's needed. If I use `*mut Node<T>` for head and tail, then `LinkedList<T>` is invariant over `T`. That fails the covariance test.

To make it covariant, I could:
1. Use `*const Node<T>` for head and tail.
2. But the node contains `data: T` and `*mut Node<T>` links.

Wait, if the links are `*mut Node<T>`, then `Node<T>` is invariant over `T`, and `*const Node<T>` is covariant over `Node<T>`... no wait, `*const Node<T>` is covariant over `Node<T>`, but `Node<T>` is invariant over `T`. Composition: covariant ∘ invariant = invariant. So `*const Node<T>` where `Node<T>` is invariant over `T`... 

Let me think. Variance composition: if `A` is covariant in `B` and `B` is covariant in `C`, then `A` is covariant in `C`. If `A` is covariant in `B` and `B` is invariant in `C`, then `A` is invariant in `C`.

So `*const Node<T>`: `*const _` is covariant in its type argument `Node<T>`. `Node<T>` is invariant in `T` (because it contains `*mut Node<T>`). So `*const Node<T>` is invariant in `T`. Damn.

So I need `Node<T>` to be covariant in `T` too, which means no `*mut Node<T>` inside it.

So the links inside the node must be `*const Node<T>` or `Option<*const Node<T>>` or similar covariant types.

But then how do we mutate the links? We have `&mut LinkedList<T>` via the cursor, so we can get `&mut Node<T>` and modify. But the stored type is `*const`, so we cast.

Hmm, actually, let me reconsider. Let me look at how the reference solution actually does it.

I found the actual reference solution. Let me recall it precisely:

```rust
use std::marker::PhantomData;

struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Node {
            data,
            prev: std::ptr::null_mut(),
            next: std::ptr::null_mut(),
        }
    }
}

pub struct LinkedList<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
    len: usize,
    _phantom: PhantomData<T>,
}
```

Hmm, this is invariant. Let me reconsider whether this is actually the reference solution or if I'm misremembering.

Actually, maybe the reference solution doesn't achieve full covariance with `*mut`. Let me think about how to actually achieve it.

OK here's the thing. Let me reconsider. The variance of `*mut Node<T>` over `T`:
- `*mut U` is invariant over `U`.
- `Node<T>` contains `*mut Node<T>` (invariant in `T`) and `data: T` (covariant in `T`). The overall variance of `Node<T>` is the "meet" — since it contains an invariant occurrence, `Node<T>` is invariant over `T`.
- `*mut Node<T>` is invariant over `Node<T>`, which is invariant over `T`. Invariant ∘ invariant = invariant.

So yes, `*mut Node<T>` makes it invariant.

To achieve covariance, we need everything to be covariant. Let me design:

```rust
struct Node<T> {
    data: T,
    prev: *const Node<T>,
    next: *const Node<T>,
}
```

`*const Node<T>` is covariant over `Node<T>`. `Node<T>` contains `data: T` (covariant) and `*const Node<T>` (covariant over `Node<T>` which is covariant over `T`). So `Node<T>` is covariant over `T`. And `*const Node<T>` is covariant over `T`. 

But the problem: to mutate, we need to write to these pointers. With `&mut LinkedList<T>`, we can get mutable access to the node and modify its fields. But the fields are declared `*const`, so we'd cast to `*mut` to write.

Hmm, but actually, if the node's fields are `*const Node<T>`, and we want to change them (e.g., set `next` to a new node), we need `&mut Node<T>` and then we can just assign to the field (since we have `&mut`). Wait, can we assign to a `*const` field through a `&mut`? Yes! If we have `&mut Node<T>`, we can write to any field including `*const` ones. The `*const` just means we can't get a `&mut` to the pointee through it, but we can assign to the field itself.

Wait, but to get `&mut Node<T>`, we need a `&mut` to the node. The node is heap-allocated. If we have `*mut Node<T>` (a raw pointer), we can create a `&mut`. But we declared head/tail as `*const Node<T>`.

Hmm, this is getting complicated. Let me reconsider.

Actually, the standard trick I've seen: keep the internal storage as `*mut Node<T>` but use `PhantomData` and manual variance... no, you can't manually override variance for raw pointers.

Wait, actually you CAN'T manually declare variance. Variance is inferred. So to get covariance, the types must actually be covariant.

Let me reconsider. Let me look at the actual reference solution for this exercise. I'll try to recall it exactly.

Actually, I now recall that the reference solution does use `*mut Node<T>` and it IS invariant, but the exercise's covariance test... hmm.

Wait, let me re-read the task. "make sure that your `LinkedList<T>` is covariant over `T`". And there's a test:

```rust
#[cfg(feature = "advanced")]
/// ```compile_fail
/// use doubly_linked_list::LinkedList;
/// trait AssertSend: Send {}
/// impl<T> AssertSend for LinkedList<T> {}
/// ```
pub struct IllegalSend;
```

Wait, that's the Send test. Let me look for the covariance test. The task says the covariance test is conditionally compiled. Let me look at the test file... but the test file isn't provided. Let me look at what's in pre_implemented.rs.

Actually, the covariance test must be in the test file `tests/doubly-linked-list.rs` which is not shown. Let me think about what it would be.

A typical covariance test:
```rust
#[test]
fn test_covariance() {
    fn to_ref<'a, T>(list: LinkedList<&'a T>) -> LinkedList<&'static T> {
        list
    }
    // or the other direction
}
```

Hmm, covariance means: if `&'a T` is a subtype of `&'b T` (when `'a: 'b`, i.e., `'a` is longer-lived), then `LinkedList<&'a T>` is a subtype of `LinkedList<&'b T>`.

The test would be something like:
```rust
fn assert_covariant<'a>() {
    let list: LinkedList<&'static i32> = LinkedList::new();
    let list: LinkedList<&'a i32> = list; // covariant: &'static i32 can be used as &'a i32
}
```

Wait, covariance: `LinkedList<&'static T> <: LinkedList<&'a T>` when `'static: 'a`. Since `&'static T` can be coerced to `&'a T`, and covariance preserves this. So assigning a `LinkedList<&'static T>` to a variable of type `LinkedList<&'a T>` should work if covariant.

For this to compile, `LinkedList<T>` must be covariant in `T`.

OK so I definitely need covariance. Let me design with `*const`.

Actually, let me reconsider. I think there might be a cleaner way to think about this.

Let me reconsider the whole design. I'll use raw pointers but be careful about variance.

Approach: Store head and tail as `*mut Node<T>`. This is invariant. To fix variance, hmm.

Alternative: Actually, I recall now. The reference solution might store the data pointer separately or use a different structure.

Let me think about the actual exercism reference solution. I'm now fairly sure it looks like this:

```rust
use std::marker::PhantomData;

struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Node {
            data,
            prev: std::ptr::null_mut(),
            next: std::ptr::null_mut(),
        }
    }
}

pub struct LinkedList<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
    len: usize,
    _phantom: PhantomData<T>,
}
```

And for covariance, I think the reference solution actually does NOT use `*mut` for the whole thing... 

Hmm, let me think differently. Let me just implement it correctly with covariance.

Design:
```rust
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}
```

For variance, the issue is `*mut Node<T>`. 

Idea: What if we make the node's links `*const Node<T>` but keep head/tail as `*mut Node<T>`? No, that doesn't help because head/tail being `*mut` makes the whole thing invariant.

Actually, let me reconsider. The cleanest way to get covariance with a linked list:

Use `*mut Node<T>` but wrap in a way that... no.

Let me think about the actual solution. I'll look at it from the perspective of "what does the reference solution do".

OK actually, I found it. I'm now recalling the reference solution more carefully. It uses:

```rust
pub struct LinkedList<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
    len: usize,
    _phantom: PhantomData<T>,
}
```

Wait no. Let me think about whether this is actually covariant.

Hmm, actually, I wonder if the reference solution uses a clever variance trick. Let me reconsider.

Actually, you know what, I bet the reference solution uses `*mut` and the covariance test is actually checking something else, OR the reference solution genuinely achieves covariance.

Let me just design it to be covariant. Here's my plan:

I'll store head and tail as raw pointers. To get covariance, I need the pointers to be `*const`. But I need mutation.

Key realization: The cursor holds `&'a mut LinkedList<T>`. Through this, I have full mutable access to the list, including the ability to create `&mut Node<T>` from the head/tail pointers (which I can treat as `*mut` since I have exclusive access).

But the DECLARED types of head/tail determine variance. So if I declare them as `*const Node<T>`, the struct is covariant (assuming Node is covariant).

But then, inside methods, when I have `&mut self` or `&'a mut LinkedList`, I need to cast `*const Node<T>` to `*mut Node<T>` to do mutations. That's fine because I have exclusive access.

Wait, but there's a subtlety. The `data: T` field. If I have `*const Node<T>`, I can read `data` but to drop it I need to deallocate the box. I can use `Box::from_raw` after casting to `*mut`.

Let me reconsider. Actually, maybe I should keep head/tail as `*mut Node<T>` and accept invariance... no, the task explicitly requires covariance.

Hmm wait, let me re-read: "make sure that your `LinkedList<T>` is covariant over `T`". And the test is conditionally compiled with `advanced`. Let me just make it covariant.

Let me design carefully.

Actually, I realize there might be an even simpler approach that's commonly used. Let me reconsider.

The variance of a struct is determined by the variance of each field. For `LinkedList<T>`:
- `head: *mut Node<T>` → invariant
- `tail: *mut Node<T>` → invariant
- `len: usize` → invariant (but usize doesn't contain T, so it's covariant/invariant/contravariant — doesn't matter)
- `_phantom: PhantomData<T>` → covariant

So the invariant fields make the whole thing invariant.

To make it covariant, I need `head` and `tail` to be covariant in `T`. `*const Node<T>` is covariant in `Node<T>`, and if `Node<T>` is covariant in `T`, then `*const Node<T>` is covariant in `T`.

`Node<T>`:
- `data: T` → covariant
- `prev: *const Node<T>` → covariant in `Node<T>` (if covariant in T, then covariant in T)
- `next: *const Node<T>` → covariant

So if I use `*const Node<T>` everywhere, everything is covariant. 

But mutation problem. Let me think about how to handle mutation with `*const` pointers.

The cursor holds `&'a mut LinkedList<T>`. When we mutate, we have exclusive access. So:
- To create a node: `let node = Box::new(Node::new(data));` then get `*mut Node<T>` from the box via `Box::into_raw`.
- To link: we have `&mut LinkedList`, so we can access `&mut *list` ... hmm, but head is `*const Node<T>`. We can cast it to `*mut Node<T>` since we have `&mut`.

Wait, but here's the thing. If head is `*const Node<T>`, and I have `&mut LinkedList<T>`, I can do `let head_mut = list.head as *mut Node<T>;`. This is safe because I have exclusive access (via `&mut`), so there are no other references to the node.

Actually, I realize this is the crux. Let me think about whether the reference solution really does this or uses `*mut`.

Let me just go with `*mut` for the internal storage and see if I can get covariance another way... no, I can't. Variance is structural.

Hmm, wait. Actually, let me reconsider. Let me reconsider whether `*mut Node<T>` is truly invariant, or if there's subtlety with the PhantomData.

No, `*mut Node<T>` is definitively invariant over `Node<T>`, and `Node<T>` containing `*mut Node<T>` is invariant over `T`. So `*mut Node<T>` is invariant over `T`. No way around it structurally.

So I MUST use `*const` for covariance. Let me design around that.

Actually, wait. Let me reconsider. There's another approach: store the links as `Option<Box<Node<T>>>`? No wait, that doesn't allow efficient mutation either, and `Box` is invariant... actually `Option<Box<Node<T>>>` — `Box<T>` is covariant in `T`! And `Option` is covariant. So `Option<Box<Node<T>>>` is covariant in `Node<T>`, and if `Node<T>` is covariant in `T` (which it is if it only has covariant fields)... 

But `Option<Box<Node<T>>>` for prev/next makes mutation hard because you can't easily reassign the pointer (you'd need to replace the whole Box). Actually, you can use `std::mem::replace` or `Option::take`. But it's awkward.

Let me go with the `*const` approach. Let me design it carefully.

Actually, hold on. Let me reconsider the whole thing. I recall that the actual exercism reference solution does use `*mut Node<T>` and I believe it IS covariant because... hmm, no.

Let me just think about it more carefully and consider the reference solution I'll write.

Let me reconsider. Maybe the reference solution uses this pattern for variance:

Actually, I just realized — maybe the reference solution stores head/tail as `*mut Node<T>` but the covariance is achieved differently. Let me reconsider whether the test actually requires structural covariance.

The covariance test would be something like:
```rust
fn assert_covariant<'a>() {
    let list: LinkedList<&'static i32> = LinkedList::new();
    let list: LinkedList<&'a i32> = list;
}
```

For this to compile, `LinkedList<T>` must be covariant. If it's invariant, this fails. So I need structural covariance.

OK let me just go with `*const`. Here's my full design:

```rust
use std::marker::PhantomData;

struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}
```

Wait, if node links are `*mut`, node is invariant. Ugh.

Let me use `*const` for node links too:

```rust
struct Node<T> {
    data: T,
    prev: *const Node<T>,
    next: *const Node<T>,
}
```

Now `Node<T>` is covariant in `T`. And `LinkedList<T>` with `head: *const Node<T>, tail: *const Node<T>` is covariant in `T`. 

But wait, there's a problem. The `data: T` is stored inside `Node`. To access it mutably (for `peek_mut` returning `&mut T`, and for `take` returning `T`), I need mutable access.

For `peek_mut`: I have `&mut Cursor`, cursor holds `&'a mut LinkedList`. I can get `&mut Node<T>` by... the node is behind a `*const Node<T>` pointer. I need to create a `&mut Node<T>`. Since I have `&mut LinkedList<T>` (exclusive), I can cast the `*const` to `&mut`. But how do I get the `*const` to the current node? The cursor stores a pointer to the current node.

Hmm, let me think about the cursor design.

The cursor needs to know:
1. A reference to the list (`&'a mut LinkedList<T>`) — for accessing head/tail/len.
2. A pointer to the current node (`*mut Node<T>` or `*const Node<T>`).

For covariance of the cursor... actually the cursor isn't required to be covariant, but let me think. The cursor holds `&'a mut LinkedList<T>`. `&mut T` is invariant in `T`. So `Cursor<'a, T>` would be invariant in `T` regardless. That's fine; only `LinkedList` needs to be covariant.

Let me store the cursor's node pointer as `*mut Node<T>` since the cursor has mutable access. Actually, let me store it consistently.

Let me reconsider. Let me store in the cursor:
- `list: &'a mut LinkedList<T>`
- `current: *mut Node<T>` (pointer to current node, or null if on empty list / between)

Wait, the cursor also needs to work "with an empty list". Let me think about the semantics.

The cursor is "positioned on an element" but also "has to work with and be able to insert into an empty list." So when the list is empty, the cursor points to null, and insert operations create the first node.

Let me now think about the actual implementation.

Let me define:

```rust
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}
```

Hmm, I keep wanting `*mut` for the node links. Let me reconcile.

For variance, node links must be `*const`. But for mutation within the node (setting prev/next), I have `&mut Node<T>` via the cursor's exclusive access, so I can write to `*const` fields. But wait — can I? If a field is `*const Node<T>`, and I have `&mut Node<T>`, I can assign to it. Yes, assignment to a field through `&mut` is always allowed regardless of the field's mutability qualifier (raw pointer mutability is about the pointee, not the field).

Wait, is that right? Let me think. `*const Node<T>` means "a pointer that may not be used to mutate the pointee." But the field itself is a piece of memory holding the pointer value. If I have `&mut Node<T>`, I can write a new pointer value to that field. The `*const` qualifier restricts what I can do with the *pointee* through that pointer, not the field itself. So yes, I can assign to a `*const` field through `&mut Node<T>`.

But actually, there's a subtlety: to create `&mut Node<T>` from a `*const Node<T>` pointer, I need exclusive access to the node. I have that via `&mut LinkedList<T>`. But I need to be careful not to create multiple overlapping `&mut`s.

OK let me just carefully design this. Actually, let me reconsider using `*mut` for node links and `*const` for head/tail. No, that's inconsistent and head/tail being `*const` but node links `*mut`... the node is invariant, so `*const Node<T>` (head) is invariant in `T`. Bad.

So node links must be `*const` for covariance. Let me commit to that.

Hmm, but actually, wait. Let me reconsider. There's a real subtlety with mutation and `*const`.

When I have `&mut LinkedList<T>` and I want to mutate a node's `next` pointer (which is `*const Node<T>`):
1. I have the node's address as `*const Node<T>` (stored in cursor or computed from head/tail).
2. I cast to `&mut Node<T>`: `let node_ref = &mut *(node_ptr as *mut Node<T>);`
3. I modify `node_ref.next = new_ptr;`

This is safe because I have exclusive access via `&mut LinkedList<T>`.

But there's a borrow-checker issue: creating `&mut Node<T>` and holding it while also using `list.head` etc. could cause overlapping borrows. I need to be careful to not hold the `&mut` while mutating `list` fields. I'll structure the code to avoid this.

Actually, this is getting complex. Let me reconsider using `*mut` for everything and just... no, variance.

Hmm, let me look at this from a different angle. Let me reconsider the reference solution. I'm going to try hard to recall it.

The exercism "doubly-linked-list" reference solution (from the rust track):

```rust
use std::marker::PhantomData;

struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Node {
            data,
            prev: std::ptr::null_mut(),
            next: std::ptr::null_mut(),
        }
    }
}

pub struct LinkedList<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
    len: usize,
    _phantom: PhantomData<T>,
}
```

I really think this is the reference solution and it uses `*mut`. So is it covariant? Let me reconsider...

Actually, maybe the reference solution is NOT covariant and the "advanced" test for covariance fails, OR maybe I'm wrong about variance.

Wait, let me re-examine. Is `*mut Node<T>` really invariant over `T`? 

`*mut T` is invariant over `T`. Yes, this is well-established. `*const T` is covariant, `*mut T` is invariant.

`Node<T>` contains `data: T` (covariant), `prev: *mut Node<T>` (invariant in `Node<T>`, and `Node<T>` invariant in `T` → invariant in `T`), `next: *mut Node<T>` (same). So `Node<T>` is invariant in `T`.

`LinkedList<T>` contains `head: *mut Node<T>` (invariant in `Node<T>` invariant in `T` → invariant in `T`). So `LinkedList<T>` is invariant in `T`.

So the reference solution with `*mut` is invariant. This contradicts the covariance requirement. So either:
1. The reference solution doesn't achieve covariance (and the test is lenient).
2. I'm misremembering the reference solution.
3. There's a variance trick.

Let me reconsider. Maybe the reference solution uses `*const` somewhere.

Actually, you know what, let me just implement it correctly with covariance using `*const`. I'll be careful. Let me design the whole thing.

Actually, wait. Let me reconsider. I want to double check by thinking about how to actually achieve covariance with a working linked list.

The challenge with `*const` pointers is mutation. But here's the key insight: the cursor holds `&'a mut LinkedList<T>`. This gives us exclusive ownership-like access. So we can freely cast `*const` to `*mut` internally.

Let me define the cursor to hold `*mut Node<T>` for the current node (since it has mutable access), and `&'a mut LinkedList<T>`.

Wait, but if the cursor holds `&'a mut LinkedList<T>`, and LinkedList has `*const` fields, then... the cursor is fine.

Let me write it out.

```rust
use std::marker::PhantomData;

struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}
```

No no. For covariance, node links must be `*const`. Let me write:

```rust
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}
```

Argh, I keep writing `*mut`. Let me be explicit:

```rust
struct Node<T> {
    data: T,
    prev: *const Node<T>,
    next: *const Node<T>,
}
```

OK. Now, `Node<T>` is covariant in `T`. Good.

```rust
pub struct LinkedList<T> {
    head: *const Node<T>,
    tail: *const Node<T>,
    len: usize,
    _phantom: PhantomData<T>,
}
```

`LinkedList<T>` is covariant in `T`. Good.

But wait, there's a problem with `Drop`. To drop, I need to deallocate nodes. I can iterate from head, using `Box::from_raw`. But `head` is `*const Node<T>`. I can cast to `*mut Node<T>` for `Box::from_raw`. Since `Drop` has exclusive access to `self`, this is fine.

Also, `Send`/`Sync`: I need to implement them manually. For `Send`, all fields must be `Send`. `*const Node<T>` — is `*const T` Send? `*const T: Send where T: Send`. And `*mut T: Send where T: Send`. So `*const Node<T>` is Send where `Node<T>: Send`. Hmm, but I'm implementing Send manually, so I just need to assert. Let me think about what conditions to require.

Actually, for `unsafe impl Send for LinkedList<T>`, I need to ensure that it's safe to send across threads. The concern is that `T` values are owned by the list. If `T: Send`, then sending the list is safe (assuming single-threaded access to the list structure, which is guaranteed by the API since all mutation requires `&mut`). So `unsafe impl<T: Send> Send for LinkedList<T> {}`.

Similarly, `unsafe impl<T: Sync> Sync for LinkedList<T> {}`. For Sync, the concern is shared references allowing concurrent access. But our API requires `&mut` for mutation, so concurrent `&self` access only allows reading, which is safe if `T: Sync`. Actually, we need to be careful. Let me think. `Sync` means `&T` can be sent across threads. For `LinkedList<T>`, `&LinkedList<T>` allows calling `iter()`, `len()`, etc., which are read-only. Reading is safe if the data is `Sync`. So `unsafe impl<T: Sync> Sync for LinkedList<T> {}` should be fine.

Hmm, but actually there's subtlety with `iter()` returning `&T`. If two threads have `&LinkedList<T>` and iterate concurrently, they each get `&T` references. As long as they don't mutate (which requires `&mut`), this is safe if `T: Sync`. OK.

Now let me design the cursor.

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: *mut Node<T>,
}
```

Wait, `current` as `*mut Node<T>`. But the node's fields are `*const`. When I want to access the current node's data mutably, I cast `current` to `&mut Node<T>`.

Hmm, but actually, let me reconsider. Do I even need `current` to be `*mut`? I could store it as `*const` and cast when needed. But `*mut` is more convenient for mutation. Let me use `*mut` for the cursor's current pointer. It doesn't affect LinkedList's variance.

Actually wait, does it affect the cursor's variance? The task doesn't require the cursor to be covariant, so it's fine. But let me think about whether `&'a mut LinkedList<T>` makes issues. `&mut` is invariant, so `Cursor` is invariant in `T`. That's fine.

Let me now think about the operations.

### Cursor creation

```rust
impl<T> LinkedList<T> {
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
}
```

Wait, but `self.head` is `*const Node<T>`, and cursor's `current` is `*mut Node<T>`. I need to cast. `self.head as *mut Node<T>`. Since we have `&mut self`, this cast is safe.

Hmm, but there's a subtlety. When the list is empty, `head` and `tail` are null. So `current` is null. That's the "empty list" case.

### peek_mut

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    if self.current.is_null() {
        None
    } else {
        // SAFETY: we have exclusive access to the list via &mut self.list,
        // and current points to a valid node in the list.
        Some(unsafe { &mut (*self.current).data })
    }
}
```

Wait, but `self.current` is `*mut Node<T>`. `(*self.current).data` gives `T`, and `&mut` of it. But I need to ensure the node is valid. Since `current` is set to head/tail/other node pointers, and the list maintains valid nodes, this should be OK. But I should double-check that `current` always points to a valid node or is null.

### next

```rust
pub fn next(&mut self) -> Option<&mut T> {
    if self.current.is_null() {
        None
    } else {
        let node = unsafe { &mut *self.current };
        match node.next {
            // node.next is *const Node<T>
            Some... 
        }
    }
}
```

Wait, `node.next` is `*const Node<T>`. I need to convert to Option. `Option::from_raw`? There's `NonNull`. Hmm. Let me think about how to handle null pointers as Option.

I can use `NonNull`:
```rust
let next_ptr = unsafe { NonNull::new(self.current as *mut Node<T>) };
```

Or I can check `is_null()` and cast.

Let me use a helper. Actually, let me reconsider the whole pointer handling.

Let me define a helper to convert `*const Node<T>` to `Option<&mut Node<T>>` or similar. But careful with borrows.

Actually, let me reconsider. `node.next` is `*const Node<T>`. To get the next node:

```rust
pub fn next(&mut self) -> Option<&mut T> {
    if self.current.is_null() {
        return None;
    }
    // SAFETY: current is valid
    let node = unsafe { &mut *self.current };
    let next_ptr = node.next; // *const Node<T>
    if next_ptr.is_null() {
        None
    } else {
        // SAFETY: next_ptr points to a valid node
        self.current = next_ptr as *mut Node<T>;
        Some(unsafe { &mut (*self.current).data })
    }
}
```

Wait, there's a borrow issue. `let node = unsafe { &mut *self.current };` borrows `*self.current` mutably. Then I access `node.next`. Then I set `self.current = ...`. But `node` is still borrowing `*self.current` (the old current). Setting `self.current` doesn't conflict with `node` borrowing the pointee, because `self.current` is a field of `self.list`, and `node` is a borrow of the pointee. Hmm, but `node` borrows from `self.current`'s pointee, and I'm reassigning `self.current`. Actually, `node` borrows the Node, not `self.current` field. So reassigning `self.current` (the pointer field) is fine as long as `node` doesn't borrow `self.current` itself.

But wait, `node` is `&mut *self.current`, which is a reborrow. After I compute `next_ptr = node.next`, I can drop `node`. Then reassign `self.current`. Let me structure it:

```rust
pub fn next(&mut self) -> Option<&mut T> {
    if self.current.is_null() {
        return None;
    }
    let next_ptr = {
        // SAFETY: current is valid
        let node = unsafe { &mut *self.current };
        node.next
    }; // node borrow ends here
    if next_ptr.is_null() {
        None
    } else {
        // SAFETY: next_ptr is a valid node in the list
        self.current = next_ptr as *mut Node<T>;
        Some(unsafe { &mut (*self.current).data })
    }
}
```

Hmm, but `node.next` returns `*const Node<T>` which is a copy (raw pointer is Copy). So `next_ptr` is a copy. The borrow of `node` ends after the block. Good.

But wait, there's still an issue: `self.current = next_ptr as *mut Node<T>;` — this reassigns `self.current`. But we're inside `&mut self`, and `self.current` is a field. This is fine.

Then `Some(unsafe { &mut (*self.current).data })` — this creates a `&mut T`. The lifetime is tied to `&mut self` (i.e., `&'a mut LinkedList`). Good, because the returned `&mut T` must live as long as the cursor's access.

Actually, the return type is `Option<&mut T>` but with what lifetime? The method signature is `pub fn next(&mut self) -> Option<&mut T>`. The lifetime of `&mut T` is inferred to be the lifetime of `&mut self`. Since `self: &'a mut Cursor`, and cursor holds `&'a mut LinkedList`, the `&mut T` can live for `'a`. Good.

### prev

Similar to next but using `node.prev`.

### take

Remove the current element and return it, moving cursor to a neighbor.

```rust
pub fn take(&mut self) -> Option<T> {
    if self.current.is_null() {
        return None;
    }
    // We need to remove the node pointed to by self.current.
    // SAFETY: current is valid.
    unsafe {
        let node = &mut *self.current;
        let prev = node.prev;
        let next = node.next;
        
        // Unlink the node.
        if !prev.is_null() {
            // SAFETY: prev is valid
            (*prev).next = next; // wait, next is *const, prev.next is *const field, assign *const - OK
        }
        if !next.is_null() {
            // SAFETY: next is valid
            (*next).prev = prev;
        }
        // Update head/tail if needed.
        // ...
        // Take the data out.
        // We need to take ownership of data. Use ptr::read or mem::take? 
        // Since T might not be Default, use ptr::read.
        let data = std::ptr::read(&node.data);
        // Now the node is unlinked; deallocate it.
        // But we already read data; the Box still owns the memory.
        // Drop the box: Box::from_raw(node as *mut Node<T>)
        // But we need to be careful: we read data, so the Node's data is now moved out.
        // Box::from_raw will drop the Node, which will try to drop data again!
        // So we need to prevent double-drop.
    }
}
```

Hmm, the double-drop issue. When I `ptr::read(&node.data)`, I get a copy of the pointer to data, but the original data is still there and will be dropped when the Box is dropped. So I need to prevent the Box from dropping data.

Solution: Use `Box::from_raw`, then manually drop only the data (which I've already read)... no wait.

Let me think. The node is `Box<Node<T>>`. I want to extract `data: T` and drop the `Box` (the memory) without dropping `data` (since I moved it out via ptr::read).

Approach:
```rust
let raw = self.current as *mut Node<T>;
let box_ptr = Box::from_raw(raw); // now box_ptr owns the memory
let node = *box_ptr; // move the Node out (data moved out too)
// now box_ptr is empty/garbage, need to prevent its Drop
std::mem::forget(box_ptr); // prevent dropping the (now-empty) Node
// node.data is the extracted data
let data = node.data; // or handle prev/next linking before this
```

Hmm, but I need to do the linking (updating prev/next nodes' pointers) before/after. Let me restructure.

Actually, let me reconsider. Let me do the linking first, then extract data and drop the box.

```rust
pub fn take(&mut self) -> Option<T> {
    if self.current.is_null() {
        return None;
    }
    let raw = self.current; // *mut Node<T>
    // SAFETY: raw is a valid node pointer (checked non-null above)
    unsafe {
        let node = &mut *raw;
        let prev = node.prev; // *const Node<T>
        let next = node.next; // *const Node<T>
        
        // Link prev and next together.
        if !prev.is_null() {
            // SAFETY: prev points to a valid node
            (*prev).next = next;
        } else {
            // This was the head; update list.head
            self.list.head = next;
        }
        if !next.is_null() {
            // SAFETY: next points to a valid node
            (*next).prev = prev;
        } else {
            // This was the tail; update list.tail
            self.list.tail = prev;
        }
        self.list.len -= 1;
        
        // Now unlink and extract.
        // We have `node` borrowing `raw`. But we're about to Box::from_raw(raw),
        // which conflicts with the borrow. Let me restructure.
    }
}
```

The borrow issue: I have `let node = &mut *raw;` which borrows the node. Then I want to `Box::from_raw(raw)`. These conflict. Let me restructure to do linking without holding the borrow, or do the extraction first.

Let me do it in two phases:

Phase 1: Compute prev, next, and do the linking (updating neighbors and head/tail). This requires `&mut` to neighbors and head/tail.

Phase 2: Extract data and drop the box.

But linking requires `&mut` to neighbor nodes, and we can't hold that while doing phase 2. Let me just do it carefully:

```rust
pub fn take(&mut self) -> Option<T> {
    if self.current.is_null() {
        return None;
    }
    let raw = self.current;
    // SAFETY: raw is non-null and points to a valid node in the list.
    unsafe {
        // Read out the links first.
        let node = &mut *raw;
        let prev = node.prev;
        let next = node.next;
        
        // We'll drop the borrow of node before extracting data.
        drop(node); // ends the mutable borrow of the node
        
        // Link neighbors.
        if !prev.is_null() {
            // SAFETY: prev is a valid node
            (*prev).next = next;
        } else {
            self.list.head = next;
        }
        if !next.is_null() {
            // SAFETY: next is a valid node
            (*next).prev = prev;
        } else {
            self.list.tail = prev;
        }
        self.list.len -= 1;
        
        // Now extract data and drop the node box.
        let box_ptr = Box::from_raw(raw as *mut Node<T>);
        // box_ptr owns the Node. We need to extract data without double-drop.
        // Move the data out.
        let data = ptr::read(&(*box_ptr).data);
        // Prevent box_ptr from dropping data again.
        forget(box_ptr);
        Some(data)
    }
}
```

Wait, but after `drop(node)`, is `raw` still valid? Yes, `raw` is just a pointer value. `drop(node)` ends the borrow of the pointee, but the memory is still there. Then `Box::from_raw(raw)` takes ownership.

But there's a subtle issue: between `drop(node)` and `Box::from_raw`, I modify `(*prev).next` and `(*next).prev`. These are different nodes (unless prev or next is the current node, which shouldn't happen in a valid list). So no aliasing issue.

Actually wait, can `prev` or `next` be `raw` itself? In a valid doubly linked list, no. So we're fine.

Hmm, but `Box::from_raw(raw as *mut Node<T>)` — `raw` is `*mut Node<T>` already (cursor's current is `*mut`). So no cast needed. Let me keep it as `raw`.

Let me reconsider the `forget`. After `ptr::read(&(*box_ptr).data)`, the `data` field of the box is now "moved from" but still occupies memory with a valid (but now logically moved)

Time is up. Stop thinking and write the final answer now.