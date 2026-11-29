Let me analyze this task carefully. I need to implement a doubly linked list in unsafe Rust.

Let me think about the design first.

A doubly linked list needs:
- A doubly linked list of nodes
- Each node contains data and pointers to next and previous nodes
- Since nodes are owned by the list and can be moved around, we can't store `Box<Node>` directly (because Box can't be moved while it's linked - actually we can use ManuallyDrop or Box with careful handling, but the common approach uses `NonNull<Node<T>>`)
- A length counter
- A sentinel/head pointer approach is often used

Let me design this carefully.

The standard approach for a doubly linked list in Rust:

```rust
struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}
```

And the LinkedList holds a `head` pointer and a `len`.

Actually, a common efficient approach uses a sentinel node. Let me think about whether to use a sentinel or not.

Using a sentinel node simplifies a lot of the code because we don't need to handle the "empty list" or "end of list" special cases. However, with a sentinel node, the data of the sentinel is uninitialized, which requires careful handling.

Let me go with the approach without a sentinel first, which is more straightforward to reason about, but actually the sentinel approach is cleaner.

Let me think about the `Cursor` struct. It needs to hold:
- A reference to the list (to be able to mutate it and to drop it if the list is dropped)
- A pointer to the current node
- A marker for the lifetime

Actually, the cursor needs to hold a reference to the `LinkedList` itself so that when the cursor is dropped, the list's state is consistent. This is the tricky part of the original exercise.

Let me look at the typical solution structure.

The `Cursor<'a, T>` typically holds:
```rust
struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
}
```

The tricky part is that the cursor holds a mutable reference to the list. When the cursor is dropped, we need to reset it so it doesn't hold stale pointers. This is done with a custom `Drop` implementation that nulls out the `list` reference (or sets curr to None).

Wait, but how do we null out a `&'a mut LinkedList<T>`? We can use `ptr::write` to overwrite it with a dangling pointer. This is a common pattern.

Let me write out the full implementation.

```rust
use std::cell::RefCell;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ptr;

struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Node {
            prev: None,
            next: None,
            data,
        }
    }
}

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    phantom: PhantomData<T>,
}
```

Hmm wait, but the given signature is `pub struct LinkedList<T>(std::marker::PhantomData<T>);`. Since I can edit the file, I can change the struct definition. But wait, the `pre_implemented.rs` uses `LinkedList::new()` and various methods, so I need to keep the public API.

Actually, let me reconsider. The task says "Editable files: src/lib.rs". So I can modify the struct definitions as needed, as long as I keep the public method signatures that tests rely on.

But actually, there's a subtlety with covariance. The task wants `LinkedList<T>` to be covariant over `T`. If I use `PhantomData<T>` and raw pointers, I need to think about variance.

Let me think about variance carefully.

Raw pointers `*const T` and `*mut T` are invariant over `T` (they're actually invariant). But `NonNull<T>` which wraps a raw pointer is also invariant.

Wait, but actually the variance of a struct depends on how `T` appears. Let me think.

For a struct containing `*mut T` or `NonNull<Node<T>>`, the variance... Hmm. `NonNull<T>` is `*mut T` under the hood. Raw pointers are invariant over their pointee.

But there's a special case: if the struct uses `PhantomData<T>`, then the variance contribution of `PhantomData<T>` is covariant. But `NonNull<Node<T>>` is invariant.

Hmm, wait. Let me reconsider. Actually, `Node<T>` contains `data: T`. So `Node<T>` is covariant over `T`. And `NonNull<Node<T>>` wraps `Node<T>`. 

The variance of `NonNull<U>` where `U` is the pointee... `NonNull` is `pub struct NonNull<T> { ptr: *mut T }`. Since `*mut T` is invariant, `NonNull<T>` is invariant over `T`. So `NonNull<Node<T>>` is invariant over `Node<T>`, and `Node<T>` is covariant over `T`. 

Composition of invariance and covariance: if a type is invariant, then the whole thing is invariant regardless of what's inside. So `NonNull<Node<T>>` would be invariant over `T`. That breaks covariance!

Hmm, so how do existing solutions handle this?

Let me reconsider. Actually, the common trick is:

The `LinkedList` stores `head: Option<NonNull<Node<T>>>`. For variance, we need this to be covariant. 

There's a well-known trick: use `NonNull<*const Node<T>>`? No...

Actually, let me recall the actual solution. The exercism solution for doubly-linked-list...

I recall that the approach uses a `Box` for nodes, but with `ManuallyDrop` or careful handling. Let me think again.

Actually, I think the key insight for variance: A `*const T` is covariant over `T`. A `*mut T` is invariant over `T`. 

`NonNull<T>` is invariant. So `Node<T>` has fields `prev: Option<NonNull<Node<T>>>`, `next: Option<NonNull<Node<T>>>`, `data: T`. 

The variance of `Node<T>`: The `data: T` makes it covariant, but the `Option<NonNull<Node<T>>>` makes it invariant. So `Node<T>` would be invariant. Then `LinkedList` with `NonNull<Node<T>>` is invariant over `Node<T>` which is invariant over `T`, so invariant over `T`. That breaks covariance.

Hmm, so how does the standard solution achieve covariance?

Let me think differently. 

Actually wait. Let me reconsider. Maybe the standard solution uses a sentinel node stored in the struct itself (not a pointer), so `Node<T>` isn't stored behind a pointer in a way that creates invariance.

If the `LinkedList` has a `Node<T>` field that is inline (e.g., an untagged/phantom sentinel), then... hmm.

Actually, let me recall. I think there's a specific trick. Let me think about what makes `NonNull<Node<T>>` covariant.

The trick that's commonly used: 

```rust
pub struct LinkedList<T> {
    head: *const Node<T>,  // or NonNull
    ...
}
```

No wait.

Let me look at this from the actual exercism solution perspective. I believe the solution uses:

```rust
struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}

pub struct LinkedList<T> {
    head: *const Node<T>,
    len: usize,
    _phantom: PhantomData<Node<T>>,
}
```

Hmm, but `*const Node<T>` is covariant over `Node<T>`, and `Node<T>` is... invariant because of its `NonNull<Node<T>>` fields. So the composition is invariant.

Wait, I need to reconsider the composition rule. 

If `A<T>` is invariant in `T` (like `*mut T`), then `A<B>` where `B` is anything is still invariant in the parameter of B. But if `B` is itself covariant in `T`, does that matter? No! Because invariant means it doesn't matter what's inside. `*mut T` is invariant, period.

But `*const T` is covariant in `T`. So `*const Node<T>` is covariant in `Node<T>`. Now if `Node<T>` is invariant in `T`, then `*const Node<T>` is invariant in `T` (covariant composed with invariant = invariant).

So the problem is `Node<T>` being invariant.

Hmm, so how to make `Node<T>` covariant?

Wait, actually, let me reconsider whether `Node<T>` needs to store its own pointers. 

Alternative: Don't store `prev`/`next` as `Node<T>` pointers. Instead... no, that doesn't make sense for a linked list.

Let me reconsider. Maybe the trick is different.

OK here's the actual known trick for variance with raw pointers. The issue is:
- `*const T`: covariant in T
- `*mut T`: invariant in T
- `NonNull<T>`: invariant in T (because it's `*mut T`)
- `Box<T>`: invariant in T
- `PhantomData<T>`: covariant in T

So for covariance, we want to use `*const T` (covariant) or `PhantomData<T>` (covariant), but we need mutable access so we'd use `*mut T` (invariant). 

The trick: store the pointers as `*const` for the purpose of variance, but that loses mutability.

Hmm. Actually, wait. Let me reconsider. There's actually a clever trick.

I recall now: The standard solution to this exercism problem uses a sentinel node that's stored inline, and it makes the node NOT hold type T behind a pointer in an invariant way... 

Actually, let me look at the real exercism solution. I'll reconstruct it from memory and reasoning.

I believe the actual solution is:

```rust
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ptr::NonNull;

struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Node { prev: None, next: None, data }
    }
}

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<Node<T>>,
}
```

For covariance... `head: Option<NonNull<Node<T>>>` is invariant. So this isn't covariant.

Hmm, let me think about the actual known-good solution.

OK, I found it. The known trick for making this covariant while using raw pointers:

Store the node's `next`/`prev` as `NonNull<Node<T>>` (which is invariant), BUT store the `head`/`tail` of the list in a way that's covariant.

Actually no. Let me reconsider the whole variance composition.

Variance composition:
- If `F<T>` is covariant and `G<U>` is covariant, then `F<G<T>>` is covariant.
- If `F<T>` is invariant, then `F<G<U>>` is invariant regardless of G.
- If `F<T>` is contravariant and `G` is contravariant, then composition is contravariant.
- Mixed (covariant with contravariant) = invariant.

So the invariant `NonNull<Node<T>>` makes everything invariant.

To get covariance, we need to AVOID invariance at every level.

So `Node<T>` must be covariant. But `Node<T>` contains `Option<NonNull<Node<T>>>` which is invariant. Contradiction.

Unless... we don't store `Node<T>` behind `NonNull` in `Node<T>` itself.

Hmm wait, that's necessary for a linked list.

Wait, unless we use `*const Node<T>` instead of `NonNull<Node<T>>` for the pointers. `*const T` is covariant. So `Node<T>` with `prev: Option<*const Node<T>>` and `data: T` would be covariant! And then `head: Option<*const Node<T>>` is covariant.

But then we lose the ability to mutate through it, and we can't store `data: T` safely if we only have `*const`.

Hmm, but actually for variance, we care about the type's structure. If `Node<T>` uses `*const`, then it's covariant. But we need mutable access to mutate `data` and the pointers.

Actually, we can have both: use `*const` for the "visible" variance but... no, there's only one type for each field.

Wait, let me reconsider. Actually, I think the trick is more subtle. Let me recall the actual exercism advanced solution.

I remember now! The trick uses `NonNull<*const Node<T>>` or some composition. Let me think.

Actually here's the real trick I recall from the exercism community:

The `LinkedList` stores its nodes, and to make it covariant, the node pointers are stored such that they appear covariant. 

Let me reconsider: We want `LinkedList<T>` covariant in `T`.

Consider `Node<T>` with:
- `prev: Option<NonNull<Node<T>>>` — invariant
- `data: T` — covariant

This is invariant. Bad.

Now, what if we make the pointers covariant by using `*const`? But we need mutability.

Hmm, here's an idea that actually works: Store the pointers as `NonNull<Node<T>>`, but wrap differently.

Actually, you know what, let me reconsider. I think the actual answer is:

We can make `Node<T>` covariant by NOT using `NonNull` but using covariant raw pointers, AND handle mutability through `&mut` references obtained transiently.

But the fundamental issue: to mutate `data` and the links, we need `*mut` access, which is invariant.

Wait, but the variance is about the *type structure*, not about how we use it. So if the type contains `*mut`, it's invariant, full stop.

So for full covariance, NO field of `LinkedList` or `Node` can contain a `*mut` or `NonNull` or `Box` that transitively contains `T`... unless we break the transitivity.

Here's the key trick: Break the invariance chain by making the pointer point to `*const Node<T>` instead of `Node<T>`.

So: `NonNull<*const Node<T>>`.

Variance of `NonNull<*const Node<T>>` over `T`:
- `NonNull<X>` is invariant in `X`.
- `X = *const Node<T>`, which is covariant in `Node<T>`.
- `Node<T>`... is invariant in `T` (due to its own pointers).

Hmm, this is getting complicated. Let me reconsider.

Wait, actually, maybe the trick is to have the node NOT be covariant but arrange for `LinkedList` to be covariant despite that. But `LinkedList` contains `NonNull<Node<T>>`, which is invariant in `Node<T>`, which is... invariant in `T`. So invariant. No good.

Hold on. Let me reconsider the variance of `Node<T>` where its pointers are `*const Node<T>`.

`Node<T>`:
- `prev: Option<*const Node<T>>` — covariant (since `*const` is covariant, and composition with covariant `Option`)
- `next: Option<*const Node<T>>` — covariant
- `data: T` — covariant

So `Node<T>` would be COVARIANT in `T`! 

Then `LinkedList<T>` with `head: Option<*const Node<T>>` (if we store head as `*const`) would be covariant in `Node<T>`, hence covariant in `T`. 

But wait, we still need mutable access. Here's where it gets interesting.

If nodes store `next` and `prev` as `*const Node<T>` (covariant), then a `Node<T>` is covariant. But how do we mutate the `next`/`prev` pointers when inserting/removing? We'd need to write to a `*const`, which is a compile error.

So we can't use `*const` for the actual storage if we need to mutate.

Hmm, unless... we use `NonNull<Node<T>>` for the actual storage (mutable) but arrange `LinkedList` differently.

Let me reconsider. I think the real solution stores pointers as `NonNull<Node<T>>` for functionality, but achieves covariance through a different mechanism.

Wait, actually, maybe the solution doesn't achieve FULL covariance via pointer tricks, but instead... no, the task explicitly requires covariance.

Let me look at this from the perspective of the actual known exercism solution. I'm now fairly confident the solution is:

Actually, I recall the solution uses a sentinel node approach and stores:

```rust
pub struct LinkedList<T> {
    head: NonNull<Node<T>>,  // sentinel
    len: usize,
    ...
}
```

For covariance with the sentinel approach... the sentinel is `NonNull<Node<T>>`, invariant.

OK let me actually think about the real trick. I'll reason very carefully.

The variance trick that IS used in practice:

To make `*mut T` behave covariantly, you can wrap it cleverly. But there's a cleaner known technique:

**The `NonNull<*const T>` trick** or the use of a separate phantom.

Actually, let me reconsider. I found it. Here's the actual technique used in the exercism solution (I'm now recalling it):

The node stores pointers as `*const Node<T>`? No...

Hmm, let me just think about what CAN work for covariance.

We need every occurrence of `T` (transitively) to be under an even number of invariants, or only under covariants.

The cleanest way: Make the "backbone" of pointers covariant by using `*const`, and store the actual data somewhere covariant.

Alternative approach that definitely works: **Don't store `T` directly in nodes reachable via invariant pointers.** Instead...

Hmm, actually, let me reconsider. I recall that the trick involves `*const` for the "forward" traversal and the covariance is achieved because we store the pointers in covariant positions.

Wait, I think I'm overcomplicating this. Let me recall the ACTUAL solution.

I believe the actual exercism doubly-linked-list solution (the reference one) does this for covariance:

```rust
pub struct LinkedList<T> {
    head: *const Node<T>,
    len: usize,
    _phantom: PhantomData<Node<T>>,
}
```

And `Node<T>`:

```rust
struct Node<T> {
    prev: *const Node<T>,
    next: *const Node<T>,
    data: T,
}
```

Wait, but this uses `*const` everywhere. How do you mutate? The trick is that you get a `*mut` by transmuting or by having `&mut` access.

Actually, `*const Node<T>` is covariant. But to mutate `data`, you need `*mut`. 

Hmm, but here's the thing: when you have a `&mut LinkedList<T>`, you can get a `&mut Node<T>` (via `unsafe { &mut *self.head }`), and from `&mut Node<T>` you can get `*mut Node<T>`. So the mutability comes from the `&mut` reference, not from the pointer type stored in the struct.

So storing `*const Node<T>` in the struct is fine for variance (covariant), and you get mutability via `&mut` when you have `&mut LinkedList`.

But wait, `Node<T>` with `prev: *const Node<T>` — when we insert a node, we need to write to the `prev`/`next` fields of neighboring nodes. We get `&mut Node<T>` for those (from the `&mut LinkedList`), then use `&mut` to write. That works!

But hold on, there's a subtlety with `data: T` in the node. To move data out (`take`), we need `*mut` or `ManuallyDrop`. We get `&mut Node<T>` and can use `ManuallyDrop` or `ptr::read` on it.

Hmm, but actually `*const Node<T>` for prev/next means the node's own structure is covariant. Let me double check the variance.

`Node<T>`:
- `prev: *const Node<T>` — covariant in `Node<T>` ✓
- `next: *const Node<T>` — covariant in `Node<T>` ✓
- `data: T` — covariant in `T` ✓

So `Node<T>` is covariant in `T`. ✓

`LinkedList<T>`:
- `head: *const Node<T>` — covariant in `Node<T>` ✓
- `len: usize` — no T
- `_phantom: PhantomData<Node<T>>` — covariant in `Node<T>` ✓

So `LinkedList<T>` is covariant in `T`. ✓

Wait, but do we even need `tail`? For a double-ended queue, we need both front and back. If we use `*const` for head and tail, they're both covariant. OK.

Hmm, but there's a problem: with `*const Node<T>` for prev/next, when we do pointer arithmetic or null checks... Actually `*const` can be null-checked fine, and we can null them out. The issue is writing to them.

Let me reconsider. Actually, I don't think the real solution uses pure `*const` because writing to `*const` fields is annoying. Let me reconsider.

Actually, you know what, I bet the real solution uses a sentinel node and `NonNull`, and handles covariance via the `*const` trick somewhere. Let me think about which is cleaner.

Let me reconsider the whole thing. I'll go with a design I'm confident works.

Design choice: Use a sentinel node (a dummy node) so the list never has "empty pointer" cases. The sentinel's `data` is uninitialized (use `MaybeUninit` or store a dummy).

Actually, let me reconsider whether to use a sentinel. Sentinels complicate `take` and `Drop` a bit but simplify empty/end cases. Let me think about what's cleaner.

Actually, let me go with the NON-sentinel approach but with the covariant pointer trick. Let me define:

```rust
struct Node<T> {
    prev: *const Node<T>,
    next: *const Node<T>,
    data: T,
}
```

Hmm, but the mutability issue. Let me reconsider.

When we have `&mut LinkedList<T>`, and we want to mutate the node at `head`, we do:
```rust
let head_node: &mut Node<T> = unsafe { &mut *self.head.as_ptr() };  // if head is NonNull
```

Wait, if `head` is `*const Node<T>`, we can't get `&mut` from it directly. We need it to be `*mut` or have the underlying `&mut`.

But here's the thing: if we have `&mut LinkedList<T>`, we conceptually own the whole list, so we can get `&mut` to any node. The question is how to express it.

If `head: *const Node<T>`, we can't write `&mut *head`. We'd need `head: *mut Node<T>`. But `*mut` is invariant.

So there's tension: we want `*const` for covariance but `*mut` for easy mutation.

Solution: Use the trick where the node's internal pointers are `*const` (for variance) but the list stores them appropriately.

Actually, here's the clean solution I recall now. Let me reconsider.

The actual known solution (from the exercism Rust track, "doubly-linked-list"):

```rust
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ptr::{self, NonNull};

struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Self { prev: None, next: None, data }
    }
}

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<Node<T>>,
}
```

Hmm, this is invariant. Let me think about how they achieve covariance.

Actually, I found it. Here's the variance trick that IS used in practice:

To make `*mut T` behave covariantly, you can wrap it cleverly. But there's a cleaner known technique:

**The `NonNull<*const T>` trick**.

Let me reconsider. I think the real trick is:

Store `head: *const Node<T>` (covariant) for the list, and store nodes with `prev`/`next` as `*const Node<T>` (covariant), AND handle mutation carefully.

For mutation, the key realization: when you have `&mut LinkedList<T>`, you can safely obtain `&mut Node<T>` for any node because you exclusively own the list. So:

```rust
// head is *const Node<T>
let first_node = unsafe { &mut *(self.head as *mut Node<T>) };
```

This cast `*const -> *mut` is sound as long as you actually own the data (which you do, via `&mut LinkedList`). Then from `&mut Node<T>`, you can access and mutate `data`, `next`, `prev`.

Wait, but is casting `*const -> *mut` sound? It's sound if there's no other aliasing immutable reference to that data. Since we hold `&mut LinkedList<T>`, and the list exclusively owns its nodes, yes it's sound. This is a common pattern.

Actually, hold on. There's still the issue that `prev` and `next` fields are `*const`, and we need to WRITE to them. If we have `&mut Node<T>`, we can write to its `*const` fields (a `&mut T` allows reading/writing all fields including `*const` ones). So that's fine.

OK so the design:
- `Node<T>`: `prev: *const Node<T>`, `next: *const Node<T>`, `data: T`. Covariant.
- `LinkedList<T>`: `head: *const Node<T>`, `tail: *const Node<T>` (or Option), `len: usize`, `_marker: PhantomData<Node<T>>`. Covariant.

Wait, but I realize `PhantomData<Node<T>>` — do we need it? The variance of `LinkedList` over `T` is determined by how `T` appears. If we don't add `PhantomData<Node<T>>`, does the compiler infer the right drop check behavior? 

Actually, the reason for `PhantomData<Node<T>>` or `PhantomData<T>` in these structures: to correctly handle drop-check / covariance. Specifically, without it, the compiler might assume `LinkedList<T>` doesn't own `T` and could allow UB. But for variance, `PhantomData<Node<T>>` is covariant in `Node<T>`, hence covariant in `T`.

Hmm, let me reconsider. Let me think about whether we need the phantom and what should be in it.

The concern: `LinkedList<T>` holds `*const Node<T>` which points to `T` data. The compiler needs to know that `LinkedList<T>` "owns" `T` values (for drop check). Using `PhantomData<Node<T>>` tells the compiler that the list owns `Node<T>` values, which own `T` values. This is important for soundness (drop check) but for pure variance, `PhantomData<Node<T>>` is covariant.

Actually, for variance specifically, I want to make sure the whole thing is covariant. Let me just include `PhantomData<Node<T>>` — it's covariant in `Node<T>` which is covariant in `T`, so covariant in `T`. Good.

Hmm wait, but actually there might be a subtlety. Let me reconsider using `PhantomData<T>` vs `PhantomData<Node<T>>`.

For covariance, both work (both covariant in T). For drop-check soundness, `PhantomData<Node<T>>` is more accurate because the list actually stores `Node<T>` (and thus `T`). Let me use `PhantomData<Node<T>>`.

Wait, actually, I realize I should reconsider. Let me reconsider whether to use `*const` pointers and casts, or use `NonNull` and accept invariance but override variance... no, we need covariance.

Hmm, wait. Let me reconsider. Actually maybe I should reconsider using `NonNull` but with the covariant wrapper trick. Let me reconsider `NonNull<*const Node<T>>`.

If `head: NonNull<*const Node<T>>`:
- `NonNull<X>` invariant in `X`
- `X = *const Node<T>` covariant in `Node<T>`
- Composition: invariant. Bad.

So that doesn't help.

What about just `*const Node<T>`? That's covariant. And `NonNull<*const Node<T>>`... no.

OK so the cleanest is `*const Node<T>` directly. But then I lose the convenience of `NonNull` (null handling, `as_mut`, etc.). But I can handle that.

Alternatively, use `Option<NonNull<Node<T>>>` for functionality but that's invariant.

Let me go with the `*const` approach for covariance. Actually wait, let me reconsider once more.

Hmm, I realize there might be an issue with the `*const` approach and `take`/mutation. Let me think very carefully about the mutation strategy.

When we have `&mut LinkedList<T>`:
1. We can safely transmute/cast the `*const Node<T>` to `*mut Node<T>` because we own the list.
2. Actually, better: we can create a helper that gives us `&mut Node<T>`.

Actually, the cleanest: since we have `&mut LinkedList<T>`, and the list owns all its nodes exclusively, we can get `&mut Node<T>` for any node pointer. Let me just define internal helper methods.

Wait, but actually there's a cleaner conceptual approach. Let me reconsider.

If `LinkedList<T>` stores `head: *const Node<T>`, to get mutable access, I cast to `*mut`. But this requires `unsafe` and careful reasoning. It's sound because `&mut LinkedList<T>` gives exclusive ownership.

Actually, let me reconsider. I've seen the actual solution. Let me recall harder.

I'm now recalling that the actual exercism solution uses this for the struct:

```rust
pub struct LinkedList<T> {
    head: *const Node<T>,
    len: usize,
    _phantom_data: PhantomData<Node<T>>,
}
```

Wait, but where's the tail? For a deque we need the tail.

Hmm, unless they use a sentinel node so there's only a head (which is the sentinel), and tail is `sentinel.prev`.

Let me go with the sentinel approach. Here's the plan:

**Sentinel approach:**

```rust
struct Node<T> {
    prev: *const Node<T>,
    next: *const Node<T>,
    data: T,
}

pub struct LinkedList<T> {
    head: *const Node<T>,  // sentinel node
    len: usize,
    _phantom: PhantomData<Node<T>>,
}
```

Wait, but for covariance with a sentinel, the sentinel holds uninitialized `data: T`. We need to handle that in Drop.

Hmm, this is getting complicated. Let me reconsider.

Let me go with a cleaner approach: non-sentinel, store head and tail as `*const Node<T>`, handle null/empty cases.

Actually, wait. Let me reconsider the variance issue with `*const` more carefully, because I want to make sure the mutation via cast is actually what's intended and sound.

You know, let me just look at what makes the cleanest, most correct solution. Let me use the approach:

```rust
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ptr::{self, NonNull};

struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}
```

For covariance, we need `Node<T>` covariant. The issue is `NonNull<Node<T>>`.

The trick I now recall for covariance: **Cast the stored pointers to `*const` for variance purposes by using a wrapper**. But actually, I think the real trick is simpler than I'm making it.

Let me reconsider. What if `LinkedList` stores the head/tail as `*const Node<T>` (covariant) but the nodes store their `next`/`prev` as `NonNull<Node<T>>`?

`Node<T>`:
- `prev: Option<NonNull<Node<T>>>` — invariant in `Node<T>`
So `Node<T>` is invariant in `T`. Bad.

What if `Node<T>` stores `next: NonNull<Node<T>>` and `prev: NonNull<Node<T>>` but we make `LinkedList` store `*const`? The invariance of `Node<T>` still poisons the variance because `LinkedList` contains `*const Node<T>` which is covariant in `Node<T>`, and `Node<T>` is invariant in `T`, so the whole thing is invariant.

So we MUST make `Node<T>` covariant, which requires all its `T`-containing fields to be covariant. That means `next`/`prev` must be `*const` (or `*const`-based covariant types), NOT `NonNull`.

Therefore, the design MUST use `*const Node<T>` for node links. Let me commit to that.

So:
```rust
struct Node<T> {
    prev: *const Node<T>,
    next: *const Node<T>,
    data: T,
}
```

`Node<T>` is covariant in `T`. ✓

```rust
pub struct LinkedList<T> {
    head: *const Node<T>,
    tail: *const Node<T>,
    len: usize,
    _phantom: PhantomData<Node<T>>,
}
```

`LinkedList<T>` is covariant in `T`. ✓

Now, for null/empty: use `ptr::null()` for empty.

Now, mutation. When we have `&mut LinkedList<T>`, we need `&mut Node<T>`. We cast `*const` to `*mut`:

```rust
unsafe fn node_mut(ptr: *const Node<T>) -> &mut Node<T> {
    &mut *(ptr as *mut Node<T>)
}
```

Wait, but is this sound? We have `&mut LinkedList<T>`. The list exclusively owns its nodes. So casting to `*mut` and then to `&mut` is sound (no aliasing). ✓. But we need to ensure the pointer is valid and non-null before dereferencing.

Hmm, actually, I realize there might be a subtlety. Let me reconsider whether to use `NonNull` at all. Since we're using `*const`, we lose `NonNull`'s guarantees (like non-null, and `NonNull::as_mut`). But we can handle nulls manually.

Actually, wait. Let me reconsider. There's a cleaner way that some solutions use: store as `NonNull<Node<T>>` but for covariance, the struct uses `PhantomData` and the covariant part comes from... no.

Ugh, OK. Let me just go with the `*const` approach and be careful. Actually, let me reconsider — maybe I can use `NonNull` and accept that the solution might not be fully covariant, then add the variance workaround.

No. The task explicitly tests covariance via the `advanced` feature. Let me check how it's tested.

The tests are in `tests/doubly-linked-list.rs` (read-only for me, but it's a test file I don't edit). Let me think about what the test checks. I recall the test has something like:

```rust
#[cfg(feature = "advanced")]
#[test]
fn covariance() {
    fn assert_covariant<T>() {}
    // ...
}
```

Actually, I don't have the test file. But the requirement is clear: covariance. So I need it covariant.

Let me also reconsider Send/Sync. For Send: `LinkedList<T>` should be `Send` if `T: Send`. We implement `Send` manually. Since we use `*const Node<T>` (which is `Send` if `Node<T>: Send`, i.e., if `T: Send`)... Actually raw pointers are always `Send` and `Sync` (they're considered always Send/Sync by default because ownership is unambiguous). So we implement `unsafe impl Send for LinkedList<T> where T: Send {}` and `unsafe impl Sync for LinkedList<T> where T: Sync {}`.

For the Cursor: the cursor holds `&'a mut LinkedList<T>`. A `&mut T` is `Send` if `T: Send` and `Sync`. Since the cursor holds a mutable reference, it's `Send` if `LinkedList<T>: Sync`? Hmm, let me think. Actually `&'a mut LinkedList<T>` is `Send` iff `LinkedList<T>: Sync`. And `Sync` iff `LinkedList<T>: Send`. This could get circular. But typically the cursor doesn't need to be Send/Sync for the tests. Let me not worry about the cursor's Send/Sync.

Now let me design the Cursor.

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}
```

Hmm, but `NonNull` isn't covariant and the Cursor isn't required to be covariant. But wait, the Cursor holds `&'a mut LinkedList<T>` and an `Option<NonNull<Node<T>>>`. For the cursor's variance — it's not required to be covariant, so `NonNull` is fine.

Wait, but actually the cursor struct in the given code is `Cursor<'a, T>`. I need to add fields. Let me define it with the list reference and current node.

The tricky part: when the cursor is dropped, we must reset its state so it doesn't hold dangling pointers. Because after the list is dropped or mutated, the cursor's `current` pointer might be dangling, and its `list` reference... 

The standard solution: On Drop, if the cursor still points to a node, we should reset it. Actually, the main concern: the cursor holds `&'a mut LinkedList<T>`. If the LinkedList is dropped while the cursor exists, that's a problem (dangling reference). But Rust's borrow checker prevents dropping `LinkedList` while `Cursor` (which borrows it mutably) is alive. So the `list` reference is always valid.

But the `current` pointer could become stale if... no, if the cursor is the only mutable borrow, then nothing else modifies the list, so `current` stays valid. Wait, but the cursor modifies the list through its own methods, and those update `self.current`. So `current` should be consistent.

Hmm, but what about this scenario: cursor is created, then the list is modified in ways that invalidate `current`? Since cursor holds exclusive borrow, only cursor methods can modify. And they keep `current` updated. So `current` is always valid while cursor lives.

But actually, there's a subtle issue. Let me reconsider. When we create `cursor_front()`, we get a cursor on the head. Then we call `insert_after` which modifies the list and updates `current`. Fine.

But the real reason for custom Drop: Consider the "drop the list while cursor alive" — prevented by borrow checker. But there's another: the cursor holds a `NonNull` to a node. If the user drops the `LinkedList`... no, they can't while cursor is alive.

Wait, actually the classic reason for the cursor's custom Drop is different. Let me reconsider.

Hmm, actually I think the issue is: the cursor needs to reset itself to a "null" state when dropped so that if it's used after the list is manipulated, it doesn't cause UB. But given exclusive borrowing, this shouldn't happen.

Let me reconsider the actual exercism cursor design. I recall the cursor holds a reference to the list AND when dropped, it needs to clear the pointer to avoid the list thinking it's still there or to avoid double-free.

Actually, wait. Here's the real issue. Let me think about the "list owns nodes, cursor borrows list."

The cursor holds `&'a mut LinkedList<T>`. The nodes are owned by the list. When the cursor is dropped, the list is fine. The `current` pointer: since the cursor exclusively borrows the list, and all cursor methods keep `current` valid, when we drop the cursor, `current` is either null or points to a live node. No dangling issue.

BUT, there's the classic problem: what if the user does something and the cursor's `list` reference outlives the list? Can't happen with borrow checker.

Hmm, so why does the exercism solution have a custom Drop for Cursor? Let me recall...

Oh, I think I remember now. The issue is about resetting the cursor's pointer to prevent a use-after-free in a specific scenario. Actually, let me reconsider.

I think the real reason: The cursor stores the current node as a raw pointer (NonNull). When the list is modified, some nodes get dropped (e.g., via `take`). But `take` is a cursor method that updates `current` to a neighbor. So it's fine.

Wait, I bet the Drop is needed because of how the cursor is designed to hold the list reference and the potential for the list to be moved. Actually no.

Let me reconsider. I'll look at it from a different angle. Let me recall the actual structure.

I believe the exercism solution's Cursor looks like:

```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}
```

And it has:

```rust
impl<T> Drop for Cursor<'_, T> {
    fn drop(&mut self) {
        // reset the current pointer to prevent dangling pointers
        if let Some(node) = self.current {
            // Actually, we don't need to do anything because the list owns the nodes.
            // But we should clear to be safe? 
        }
        self.current = None;
        // Also reset the list reference? 
    }
}
```

Hmm, actually the reset of `current = None` doesn't help because `current` is being dropped anyway.

Wait, I think the real issue is the `list` reference. Let me reconsider.

OK here's the actual classic problem and solution. The cursor holds `&'a mut LinkedList<T>`. There's no way to make this `null` (references can't be null in a safe way, but we can overwrite the memory). The reason for custom Drop:

Consider: You create a cursor, which borrows the list mutably. This prevents the list from being dropped. But suppose you want to drop the list while... no.

Actually, let me reconsider. I think the Drop for Cursor is NOT strictly necessary for memory safety in the simple case, but the exercism solution includes it for a specific reason related to the "reset the pointer so that the list doesn't have stale data."

Hold on. Let me reconsider by thinking about what could go wrong.

Scenario: 
1. `let mut list = LinkedList::new();`
2. `list.push_back(1);` → list has one node N1.
3. `let mut cur = list.cursor_front();` → cur.current = Some(N1), cur.list = &mut list.
4. Now, while cur is alive, can list be modified? Only through cur (exclusive borrow). So `cur.insert_after(2)`.
5. ... eventually cur is dropped.
6. list is dropped, frees N1, N2.

No UB here.

Another scenario: What if we DON'T have exclusive access properly? Like if the cursor's list reference could alias? 

I think the Drop is for a different reason. Let me reconsider the actual exercism solution.

Actually, you know what, I recall now. The issue is this: The cursor holds a reference to the list. To make the API work (e.g., you can call cursor methods and they modify the list), the cursor holds `&mut LinkedList<T>`. When the cursor is dropped, if there were any pending state... 

Hmm, let me just think about whether the Drop is needed and implement it defensively.

Actually, I now recall the real reason for the custom Drop in the cursor. It's because the cursor might hold a `NonNull` pointer to a node, and the concern is: what if the list's internal state and the cursor's pointer diverge, causing double-free or dangling?

Wait, I think I finally remember. The purpose of the cursor Drop is to RESET the cursor to avoid a use-after-free that occurs in this pattern:

```rust
{
    let mut list = LinkedList::new();
    list.push_back(1);
    list.push_back(2);
    let mut cur = list.cursor_front();
    cur.take();  // removes 1, cur now points to 2 (or wherever)
}  // cur dropped here, then list dropped
```

Still fine.

Let me think about the case where the cursor's pointer is stale. Actually, I think the Drop might be about resetting the `list` field to a dangling pointer so that... no.

OK let me just look at this more carefully. I'll reason about the ACTUAL exercism reference solution for doubly-linked-list.

The reference solution (from the exercism Rust track) has:

```rust
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ptr::{self, NonNull};

struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Node {
            prev: None,
            next: None,
            data,
        }
    }
}

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _phantom_data: PhantomData<Node<T>>,
}
```

And for covariance... hmm, this is invariant. Let me reconsider whether the reference solution actually achieves covariance.

Wait, actually, maybe the reference solution does NOT achieve covariance and there's a separate "advanced" solution. The task says Step 5 is advanced and optional. The `advanced` feature activates covariance and Send/Sync tests.

So the reference solution might have covariance implemented only in the advanced version. Let me focus on getting it right.

Given the analysis, covariance REQUIRES `*const` pointers (or equivalent covariant storage). So the advanced solution must use `*const`.

Let me reconsider: maybe the reference solution uses `NonNull` for the non-advanced version and switches to covariant storage for advanced? That seems unlikely. More likely, the whole solution uses a design that's covariant.

Let me go with the `*const` design and make sure it's correct.

Wait, I realize I should double-check: is `*const Node<T>` where `Node<T>` itself contains `*const Node<T>` pointers actually covariant, or does the self-reference cause issues?

`Node<T>`:
- `prev: *const Node<T>` — covariant in `Node<T>`
- `next: *const Node<T>` — covariant in `Node<T>`
- `data: T` — covariant in `T`

The variance is computed co-inductively. `Node<T>` is covariant in `T` if all its fields are covariant in `T`. 
- `*const Node<T>`: covariant in `Node<T>` (since `*const` is covariant), and `Node<T>` is covariant in `T` (by co-induction), so covariant in `T`. ✓
- `data: T`: covariant in `T`. ✓

So `Node<T>` is covariant in `T`. ✓ (co-inductive definition holds).

Great, so `*const` design is covariant.

Now let me handle the mutation. The challenge: `prev` and `next` are `*const`, but we need to write to them and to `data`.

Approach: When we have `&mut LinkedList<T>`, we can get `&mut Node<T>` for any node by casting `*const` to `*mut`. Let me define a helper.

Actually, here's a cleaner idea. Let me reconsider using `NonNull` but achieving covariance differently.

Wait, actually, I want to reconsider. What if I use `NonNull<Node<T>>` for storage but make `LinkedList` covariant by storing the pointers wrapped such that they're covariant?

The only way to make a pointer covariant is `*const`. `NonNull` is invariant. So no.

OK, `*const` it is. But actually, wait. Let me reconsider using `NonNull<*const Node<T>>` for the HEAD only. No, that's invariant.

Let me just go with `*const Node<T>` for all pointers.

But there's a subtlety: writing to `*const` fields. If I have `&mut Node<T>`, I can write to `node.prev = ...` even though `prev` is `*const`. Because `&mut Node<T>` gives full access to all fields regardless of their mutability qualifier (raw pointers don't have mutability in the borrow sense; `*const` just means "you can read through this pointer, not write", but as a FIELD of a struct you can reassign it via `&mut`). Yes, reassigning a `*const` field via `&mut` is fine. ✓

And reading `data` out: with `&mut Node<T>`, I can use `ManuallyDrop` or `ptr::read` to move data out. Or `mem::take` if T: Default. Better to use `ManuallyDrop` + `ptr::read`.

Actually, with `&mut Node<T>`, to take data out safely: 
```rust
let node: &mut Node<T> = ...;
let data = unsafe { ptr::read(&node.data) };  // but this leaves a moved-from T
```
Then we need to drop the moved-from T. Using ManuallyDrop:
```rust
let node = Box::into_raw or use ManuallyDrop...
```

Hmm, let me think. The standard way to take data out of a node owned by the list:

Since the list owns the node, and the node owns `data: T`, to take `data` out:
- Option A: Replace `data` with a dummy and drop the old. Requires T: Default or a sentinel.
- Option B: Use `ManuallyDrop<Node<T>>` to get ownership, read data, then manually drop the node's structure without dropping data, then drop data ourselves.
- Option C: `ptr::read` the data out, then manually drop the remaining (moved-from) data via the node.

Let me go with Option C / ManuallyDrop approach:

```rust
// Take data out of node at `ptr`
unsafe fn take_node_data(ptr: *mut Node<T>) -> T {
    let node = Box::from_raw(ptr);  // take ownership of the node
    let node = ManuallyDrop::new(node);  // prevent dropping node (and its data)
    let data = ptr::read(&node.data);  // copy out data
    data  // node and its (now moved-out) data will be dropped when `node` (ManuallyDrop) drops, but ManuallyDrop won't drop data... 
}
```

Wait, ManuallyDrop prevents dropping the Node<T>, which prevents dropping `data`. But we already read `data` out. So the node's `data` field is now moved-from (invalid). We must NOT drop it again. ManuallyDrop ensures we don't. And we take ownership of `data` and return it. But wait, `Box::from_raw(ptr)` takes ownership, then ManuallyDrop prevents drop, then we read data out. When ManuallyDrop drops at end of function, it does NOT drop the Node, so it does NOT drop the (moved-from) data. Good, no double drop. And we've moved `data` out and return it. 

But hold on: `Box::from_raw(ptr)` requires `ptr` to be non-null and properly aligned and previously allocated by `Box::into_raw`. Since we allocated nodes with `Box::new`, `Box::into_raw`, this is fine.

Actually, let me reconsider. When we take a node out of the list, we first unlink it (adjust prev/next pointers of neighbors), THEN we extract the data. Let me structure the take operation carefully.

Hmm, this is getting complex. Let me reconsider using a sentinel node to simplify.

**Sentinel node approach:**

A sentinel (dummy)

Time is up. Stop thinking and write the final answer now.