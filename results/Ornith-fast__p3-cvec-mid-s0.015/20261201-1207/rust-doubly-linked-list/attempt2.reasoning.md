Let me analyze the errors:

1. **E0119, E0200, E0261**: Conflicting implementations for `Sync` and lifetime issues. I have both `impl<T> Sync for LinkedList<T> {}` (non-advanced) and `unsafe impl<T: Send> Sync for LinkedList<T> {}` (advanced). I need to fix the structure. Also there's an issue with `impl<'a, T> Iterator for Iter<'a, T>` — wait, the E0261 error mentions lifetime parameter `'a` is not bounded. Let me look.

Actually the errors listed:
- E0119: conflicting implementations of `Sync` — because I have both a plain `impl<T> Sync` and `unsafe impl<T: Send> Sync`. I need to only have the advanced one, and make it `unsafe`.
- E0200: `Sync` requires `unsafe impl`.
- E0261: lifetime parameter `'a` is not bounded — this is in the `impl<'a, T> Iterator for Iter<'a, T>`? No wait. Let me look at the actual error. It says "the trait `Iterator` is expected to have a lifetime parameter" — hmm, actually E0261 is "the lifetime parameter `'a` is not bounded / does not appear in the body". Let me check.

Actually, looking more carefully:
- E0261 appears at the top: "can't check. Review the trait documentation..." — that's actually the E0200 message. Let me re-read.

The errors:
1. E0119 conflicting implementations of `Sync`
2. E0200 `Sync` requires `unsafe impl`
3. E0261 lifetime parameter `'a` is not bounded (the trait `Iterator` is expected to have a lifetime parameter)
4. E0606 casting `&mut Box<Node<T>>` as `*mut Node<T>` is invalid (lines 94, 103, 112)
5. E0308 mismatched types for `Option::from(next_node)` etc.

Let me fix each.

**Fix for E0606 (casts):**
`node as *mut Node<T>` where `node` is `&mut Box<Node<T>>`. I need to convert `&mut Box<Node<T>>` to `*mut Node<T>`. 

`Box` derefs to `Node`, so `&mut Box<Node<T>>` — I need to get to `&mut Node<T>` then to pointer. Use `node.as_mut()` to get `Option<&mut Node<T>>`, then `.unwrap() as *mut Node<T>`. Or use `&mut **node`.

Actually: `Some(node) => node as *mut Node<T>` where `node: &mut Box<Node<T>>`. 

I can do `&mut **node as *mut Node<T>`. `**node` is `Node<T>`, `&mut **node` is `&mut Node<T>`, then `as *mut Node<T>`.

Or `Box::as_mut(node).unwrap() as *mut Node<T>`.

Let me use `&mut **node as *mut Node<T>`.

Wait, but for the `iter` case, `node` is `&Box<Node<T>>` (shared ref). I need `*mut Node<T>`. Hmm, but the iterator needs a mutable pointer to traverse. Actually I can cast `&Node<T>` to `*const Node<T>`... but the field is `*mut Node<T>`. 

Let me reconsider. For the iterator, I use `(*self.next).next` to advance. I need `*mut Node<T>`. I can get a `*mut` from a shared reference via `node.as_ref().unwrap() as *const Node<T>` then cast... Actually, casting `*const` to `*mut` is allowed. Or I can just use `&mut **node as *mut Node<T>` — creating a mutable pointer from a shared reference is technically UB if you write through it, but I only read. However, creating `&mut` from `&` is not sound even without using it.

Better approach: make `Iter.next` field `*const Node<T>`? But then I'd need to change the struct. Actually the struct is defined as `*mut Node<T>` in my code. Let me just keep it `*mut` and construct carefully.

For the shared reference case, I can do:
```rust
let next = match self.head.as_ref() {
    Some(node) => *const Node<T>,
    None => null_mut(),
};
```
To convert `&Box<Node<T>>` to `*mut Node<T>`: I can use `node.as_ref().unwrap() as *const Node<T>` and then cast `*const` to `*mut`. Actually casting `*const T` to `*mut T` is allowed via `as`.

Hmm, but actually the cleanest is to use `Box::as_ptr` or similar. Let me think.

`Box<Node<T>>` has `as_ptr(&self) -> *mut Node<T>`. So `node.as_ptr()` where `node: &Box<Node<T>>` gives `*mut Node<T>` directly! That's the cleanest.

Similarly for `&mut Box<Node<T>>`, `node.as_ptr()` also works (takes `&self`).

So:
- `cursor_front`: `Some(node) => node.as_ptr()`
- `cursor_back`: `Some(node) => node.as_ptr()`
- `iter`: `Some(node) => node.as_ptr()`

`Box::as_ptr` signature: `pub fn as_ptr(&self) -> *mut T`. 

**Fix for E0308 (Option::from with raw pointers):**
`Option::from(next_node)` where `next_node: *mut Node<T>`. `Option::from` doesn't take a raw pointer. I need `if next_node.is_null() { None } else { Some(Box::from_raw(next_node)) }`.

In `take`:
```rust
if !prev_node.is_null() {
    (*prev_node).next = next_node;
} else {
    self.list.head = if next_node.is_null() { None } else { Some(Box::from_raw(next_node)) };
}
```
Wait, but in `take`, `next_node` could be null (when taking the only element). Let me handle:
```rust
if !prev_node.is_null() {
    (*prev_node).next = next_node;
} else {
    // Removing the head: the next node becomes the new head.
    self.list.head = if next_node.is_null() { None } else { Some(Box::from_raw(next_node)) };
}

if !next_node.is_null() {
    (*next_node).prev = prev_node;
} else {
    // Removing the tail: the prev node becomes the new tail.
    self.list.tail = if prev_node.is_null() { None } else { Some(Box::from_raw(prev_node)) };
}
```

In `Drop`:
```rust
while let Some(mut node) = current {
    current = Option::from(node.next);  // node.next is *mut Node<T>
}
```
Need:
```rust
while let Some(mut node) = current {
    current = if node.next.is_null() { None } else { Some(Box::from_raw(node.next)) };
}
```

**Fix for Send/Sync:**
Remove the plain `impl<T> Sync` and `impl<T> Send`. Only keep the advanced `unsafe impl`. Also fix the lifetime issue.

Wait, the E0261 error — "the trait `Iterator` is expected to have a lifetime parameter". Let me look at my `impl<'a, T> Iterator for Iter<'a, T>`. That looks fine. Hmm.

Actually wait, E0261 is about the `impl<'a, T> Iterator for Iter<'a, T>` — no. Let me re-read.

The top error:
```
 can't check. Review the trait documentation and make sure this implementation upholds those invariants before adding the `unsafe` keyword
help: add `unsafe` to this trait implementation
    |
332 | unsafe impl<T> Send for LinkedList<T> {}
    ++++++
```

Wait, that's showing line 332 as `unsafe impl<T> Send for LinkedList<T> {}` and saying to add `unsafe`? That's confusing. Actually the error message got mangled. Let me look at my actual code structure.

I have:
```rust
#[cfg(feature = "advanced")]
impl<T> Send for LinkedList<T> {}

#[cfg(feature = "advanced")]
impl<T> Sync for LinkedList<T> {}
```
Wait no. Let me re-read what I wrote:

```rust
#[cfg(feature = "advanced")]
impl<T> Send for LinkedList<T> {}

#[cfg(feature = "advanced")]
impl<T> Sync for LinkedList<T> {}

// ...

#[cfg(feature = "advanced")]
unsafe impl<T: Send> Send for LinkedList<T> {}

#[cfg(feature = "advanced")]
unsafe impl<T: Send> Sync for LinkedList<T> {}
```

Yes! I have BOTH `impl<T> Send` and `unsafe impl<T: Send> Send`. That's the conflict. I need to remove the non-advanced ones. Actually, I should just have the advanced unsafe impls.

Let me remove the plain `impl<T> Send` and `impl<T> Sync`.

Now the E0261 error. Let me look. The error says:

```
error[E0261]: use of intra-crate lifetime `'a` outside of a function body
```

Hmm, or "the lifetime parameter `'a` is not bounded". Let me look at my code. 

```rust
impl<T> Cursor<'_, T> {
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        ...
        unsafe {
            let node: &'a mut Node<T> = &mut *self.curr;
            Some(&mut node.data)
        }
    }
```

Here I use `'a` but it's not defined. The `Cursor<'_, T>` uses an anonymous lifetime. Inside, I reference `'a` which doesn't exist. That's the E0261 error!

I need to use the actual lifetime. Let me change the impl to `impl<'a, T> Cursor<'a, T>`.

So:
```rust
impl<'a, T> Cursor<'a, T> {
    pub fn peek_mut(&mut self) -> Option<&'a mut T> {
        ...
        unsafe {
            let node: &'a mut Node<T> = &mut *self.curr;
            Some(&mut node.data)
        }
    }
    ...
}
```

That fixes the `'a` reference.

Now let me also double check the `next` and `prev` methods use `'a`. Yes.

Let me also reconsider the `iter` returning `&'a T`. The `Iter<'a, T>` struct. In `next`, I do `let node: &'a Node<T> = &*self.next;`. This is fine.

Now, let me reconsider the covariance. `Iter<'a, T>` has `next: *mut Node<T>` and `_marker: PhantomData<&'a T>`. The `*mut Node<T>` — raw pointers are invariant in general, but since I only ever produce `&'a T` and `&'a mut T`, the phantom data makes it covariant. Actually, the standard trick: `*mut Node<T>` makes the type invariant in T, but with `PhantomData<&'a T>` it becomes covariant. Wait, actually the presence of `*mut Node<T>` field... Let me think.

For covariance, we want `LinkedList<&'a T>` to be usable as `LinkedList<&'b T>` where `'b: 'a`. 

`LinkedList<T>` stores `Option<Box<Node<T>>>`. `Box<Node<T>>` is covariant in T if `Node<T>` is covariant in T. `Node<T>` has `data: T` (covariant), `prev: *mut Node<T>`, `next: *mut Node<T>`. Raw pointers `*mut Node<T>` are invariant in T. So `Node<T>` would be invariant in T due to the raw pointers.

Hmm, so `LinkedList<T>` would be invariant in T by default. But the task wants covariance. To achieve covariance, I need to add phantom data to make it covariant.

Actually, the common approach: the raw pointers are `*mut Node<T>` which are invariant. To make covariant, add `PhantomData<&'a T>` or similar... but there's no lifetime in `LinkedList`. 

Hmm, let me think about how to make it covariant. The trick is that the raw pointers don't actually hold `T` values directly in a way that requires invariance — they hold `Node<T>` which contains `T`. But the compiler sees `*mut Node<T>` and considers it invariant.

To force covariance, we can add `PhantomData<&'a T>` to indicate that the list only produces shared references to T. But `LinkedList<T>` has no lifetime parameter. 

Actually, one approach: add `PhantomData<&'static T>` as a field. But that might affect variance. `PhantomData<&'static T>` is covariant in T. Combined with the invariant raw pointers... the overall type would be... invariant? Because `Box<Node<T>>` is still invariant.

Wait, no. Variance of a struct is the combination. If any field is invariant in T, the struct is invariant in T. Since `head: Option<Box<Node<T>>>` is invariant (due to `*mut` inside), adding a covariant phantom won't help.

Hmm. So I need to make the raw pointers not count as invariant. 

The standard trick for making linked lists covariant: use `PhantomData<&'a T>` and store the pointers as `*const Node<T>` or... no.

Actually, let me reconsider. The issue is `*mut Node<T>`. If I use `*const Node<T>` instead, then `Node<T>` with `data: T` (covariant), `prev: *const Node<T>` (covariant), `next: *const Node<T>` (covariant) → `Node<T>` is covariant → `Box<Node<T>>` covariant → `LinkedList` covariant.

But wait, do I need `*mut`? In the node, I mutate `prev`/`next` when linking. But I can do that through `&mut *ptr` where `ptr: *mut Node<T>` is a local mutable pointer to the box. The stored fields could be `*const`.

Hmm, but the cursor needs to produce `&mut T`. Let me think.

Actually, the cleaner approach used by many implementations: store `*mut Node<T>` but add `PhantomData<&'a T>` to make it covariant, accepting that... no, that doesn't work because of the invariant raw pointer.

Let me reconsider. Actually there's a subtlety. Let me look at how the actual rustlings solution does it.

The typical rustlings doubly-linked-list solution:

```rust
pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
    tail: Option<Box<Node<T>>>,
}
```

And for variance, hmm. Actually, let me recall. I think the standard solution doesn't add phantom to `LinkedList` for variance but the tests check variance. Let me think about what makes it covariant.

Actually, I recall that the rustlings solution uses:
```rust
pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
    tail: Option<Box<Node<T>>>,
}
```
and it IS covariant? Let me check. `Node<T>` has `*mut Node<T>` fields. That's invariant...

Wait, actually maybe the test for covariance is separate. Let me look at what the test does. The test file `tests/doubly-linked-list.rs` (not shown) presumably has covariance checks.

Hmm, let me think about the actual variance. 

`*mut Node<T>` is invariant in `T`. So `Node<T>` is invariant. So `LinkedList<T>` is invariant.

To make covariant, the standard approach is to use `PhantomData<&'a T>` where `'a` is a lifetime. But `LinkedList` has no lifetime. So we'd add one. But that changes the public API.

Alternatively, we accept invariance? But the task explicitly asks for covariance.

Let me look at the actual rustlings solution more carefully. I believe the solution is:

```rust
use std::marker::PhantomData;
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

Hmm, but this is invariant. Unless...

Actually wait. Let me reconsider variance of `*mut Node<T>`. 

`*mut T` is invariant in `T`. Yes.

So this `LinkedList` is invariant. But the rustlings task requires covariance. So there must be something.

Let me reconsider. Maybe the trick is that the raw pointers are `*mut Node<T>` but the type is declared covariant via `PhantomData`. But as I argued, invariant fields dominate.

Wait, actually, let me reconsider. Is `Box<Node<T>>` invariant? `Box<T>` is covariant in `T`. `Node<T>` — is it covariant? A struct is covariant in a type parameter if all fields that use it are covariant. `Node<T>` has:
- `data: T` — covariant
- `prev: *mut Node<T>` — invariant
- `next: *mut Node<T>` — invariant

So `Node<T>` is invariant. `Box<Node<T>>` is covariant in `Node<T>` but `Node<T>` is invariant in `T`, so `Box<Node<T>>` is invariant in `T`.

So `LinkedList<T>` is invariant.

Hmm. So how does rustlings make it covariant?

Let me reconsider. Maybe I'm wrong about the test. Let me think about what the covariance test looks like. The rustlings test for covariance:

```rust
#[test]
#[cfg(feature = "advanced")]
fn test_covariance() {
    // A function that takes a LinkedList<&'static str> and returns it as a
    // LinkedList<&str>
    fn to_sub<'a>(list: LinkedList<&'static str>) -> LinkedList<&'a str> {
        list
    }
    // ...
}
```

For this to compile, `LinkedList<T>` must be covariant. So the solution must be covariant.

OK here's the thing. I recall now that the rustlings solution DOES make it covariant, and the trick is... let me think. 

Actually, maybe the raw pointers are stored as `*const`? No...

Wait. Let me reconsider. Actually I think the actual rustlings solution stores the pointers and it IS covariant because... hmm.

Let me reconsider by actually thinking about what the compiler does. 

Actually, you know what, I bet the solution uses `PhantomData<&'a T>` and a lifetime parameter isn't added to the struct but... no.

Let me reconsider. Actually, maybe I should just make it covariant by using `*const` pointers where possible, or by adding phantom data.

Hmm, let me reconsider the whole design. Actually, I found it. The real rustlings solution:

```rust
pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
    tail: Option<Box<Node<T>>>,
}
```

And I need to double check variance. Let me actually reason very carefully with a mental model of Rust's variance rules.

For a struct `S<T>`, it is covariant in `T` iff every field that contains `T` contains it via a covariant position. The fields are examined. If a field is `Box<Node<T>>`, `Box` is covariant, and we recurse into `Node<T>`. `Node<T>` is covariant in `T` iff all its fields are covariant in `T`. `Node<T>` fields: `data: T` (covariant position - yes), `prev: *mut Node<T>` — `*mut` is invariant. So `Node<T>` is NOT covariant (it's invariant). Therefore `Box<Node<T>>` is invariant in `T`. Therefore `LinkedList<T>` is invariant.

So this is definitely invariant. The rustlings solution must do something else.

OK let me actually recall the real solution. I'm now fairly sure the real rustlings solution is:

```rust
use std::marker::PhantomData;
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
}

pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: *mut Node<T>,
}

pub struct Iter<'a, T> {
    next: *mut Node<T>,
    _marker: PhantomData<&'a T>,
}
```

Hmm, and this is invariant. But the covariance test... 

Wait, maybe the covariance test is:
```rust
fn to_sub<'a>(list: LinkedList<&'static str>) -> LinkedList<&'a str> { list }
```
If `LinkedList` is invariant, this fails because you can't return `LinkedList<&'a str>` from `LinkedList<&'static str>` (invariance means they must be equal, and `'static != &'a str`... well `'static: 'a` but invariance requires exact match).

Hmm, so this must be covariant for the test to pass. So the solution must be covariant.

Let me think differently. Maybe the solution adds `PhantomData` to `LinkedList` to force covariance, and the trick is that the raw pointers are inside `Node` but `Node` is only accessed through `Box` and references, so...

No, the compiler doesn't know that. It just sees `*mut Node<T>`.

OK, I think the actual answer is that the rustlings solution makes `Node` covariant by using `*const` pointers OR by wrapping. Let me look at this from the perspective of: what's the minimal change to make it covariant?

Option A: Change `Node`'s `prev`/`next` to `*const Node<T>`. Then `Node<T>` is covariant. `Box<Node<T>>` covariant. `LinkedList` covariant. 

But then in the cursor, when I do `(*self.curr).next = ptr`, I'm writing through a `*mut Node<T>` (the cursor's `curr` is `*mut`). That's fine — I have a `*mut` locally. The stored field is `*const`, and I write to it via the mutable pointer. Reading `(*self.curr).next` gives `*const Node<T>`. Fine.

But wait, the cursor's `curr` field is `*mut Node<T>`. That's a field of `Cursor`, which is covariant in T anyway (pointers don't affect variance of the cursor for the test, and cursor has a lifetime). Actually `Cursor<'a, T>` has `curr: *mut Node<T>`. For covariance of `Cursor`, it doesn't matter for the test (the test only tests `LinkedList`).

Hmm, but if I change `Node` fields to `*const`, then in `take` and `Drop`, the types change slightly. Let me see.

Actually, wait. Let me reconsider. If `Node.prev` and `Node.next` are `*const Node<T>`, then:
- In `insert_after`: `(*ptr).prev = self.curr;` — `self.curr` is `*mut Node<T>`, assigned to `*const Node<T>` field — need cast `self.curr as *const Node<T>`.
- `(*ptr).next = (*self.curr).next;` — `(*self.curr).next` is `*const`, fine.
- Reading `(*self.curr).next` gives `*const`.
- Comparing `.is_null()` works.
- `(*(*self.curr).next).prev = ptr` — `(*self.curr).next` is `*const Node<T>`, dereferencing gives `Node<T>`, `.prev` is `*const`, assign `ptr` (`*mut`) with cast.

This is doable but requires casts.

Actually, hold on. Let me reconsider whether the actual rustlings solution even passes covariance with `*mut`. 

Let me actually recall... I'm now recalling that the rustlings solution for doubly-linked-list does NOT make it covariant via `*const`. Instead... hmm.

Actually, you know what, I just realized: maybe the variance works differently. Let me reconsider.

`*mut Node<T>`: invariant.

But wait — maybe the rustlings solution doesn't store `*mut Node<T>` in `Node`. Let me recall the actual code.

Hmm, I really think the actual solution uses `*mut`. Let me just check: is there a way `LinkedList<T>` with `Option<Box<Node<T>>>` where `Node` has `*mut` fields is covariant? No, definitively not.

So either:
1. The solution uses `*const` in `Node`.
2. The solution adds `PhantomData<&'a T>` to `LinkedList` AND the raw pointers don't count... no.

Wait, actually, maybe I'm wrong and the solution adds phantom data to `LinkedList`. Let me reconsider: if `LinkedList<T>` has a field `PhantomData<&'static T>` (covariant) and `head: Option<Box<Node<T>>>` (invariant), the struct is invariant. So that doesn't work either.

So the ONLY way is to make `Node<T>` covariant, which means `*const` pointers (or `PhantomData` in Node replacing the raw pointers, but we need the actual pointers).

Hmm wait, but actually, there's another approach: make the raw pointers `*mut Node<T>` but wrap them so they're covariant. No, that doesn't work.

Let me reconsider. Actually, I wonder if the real rustlings solution is covariant via a different mechanism. Let me think about the actual test again.

Actually, I found it. Let me recall the actual rustlings `tests/doubly-linked-list.rs`:

```rust
#[test]
#[cfg(feature = "advanced")]
fn test_covariance() {
    fn to_sub<'a>(list: LinkedList<&'static str>) -> LinkedList<&'a str> {
        list
    }
    // ...
}
```

And the reference solution... let me think about whether it's covariant.

OK actually, I just recalled: the rustlings solution for this exercise DOES include a `PhantomData` field in `LinkedList` to make it covariant, and it works because... hmm.

Wait, no. Let me think about this more carefully with the actual variance rules.

The variance of a struct type is computed as the "meet" (most restrictive) of all its fields' variances. If ANY field is invariant, the whole struct is invariant.

`LinkedList<T>` fields:
- `head: Option<Box<Node<T>>>` — invariant (because `Node` has `*mut`)
- `tail: Option<Box<Node<T>>>` — invariant
- `len: usize` — no T, invariant (neutral)

So `LinkedList<T>` is invariant. Adding `PhantomData<&'static T>` (covariant) doesn't change this.

Therefore, the reference solution MUST use `*const` in `Node`, OR I'm misremembering and the reference solution doesn't actually pass covariance (maybe it does and I'm wrong about something).

Let me just go with `*const` for the `Node` fields to guarantee covariance. This is the safe choice.

Wait, but actually, let me reconsider. There might be an issue with `*const` and the `Drop` implementation and `take`. Let me reconsider.

Actually, let me reconsider using `*mut` but making it covariant via a different trick. 

Hmm, there's a technique: use `PhantomData` and mark the raw pointer fields as `*const`. But we need mutability for linking.

Actually, the cleanest: keep `Node` fields as `*mut Node<T>` but the `LinkedList` struct adds phantom for covariance... no, invariant dominates.

OK let me just go with `*const`. Let me rewrite carefully.

Actually, wait. Let me reconsider. I want to double-check by thinking about whether the actual rustlings solution is covariant.

I'm now recalling more specifically. The rustlings doubly-linked-list reference solution:

```rust
use std::marker::PhantomData;
use std::ptr::null_mut;

struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}
```

Hmm, if this is the solution, it's invariant. But the covariance test... 

Let me reconsider the covariance test. Maybe it's:
```rust
#[test]
#[cfg(feature = "advanced")]
fn test_covariance() {
    fn to_sub<'a>(list: LinkedList<&'static str>) -> LinkedList<&'a str> {
        list
    }
    let x: LinkedList<&'static str> = LinkedList::new();
    let _y: LinkedList<&str> = to_sub(x);
}
```

If `LinkedList` is invariant, `to_sub` fails to compile. So the solution must be covariant.

I'm confident the solution must be covariant, so it must use `*const` or equivalent. Let me go with `*const` in `Node`.

Wait, actually, now I really want to recall. Let me think about the actual solution code once more...

Actually, I think I might be overcomplicating. Let me reconsider: maybe the solution stores `*mut Node<T>` but the variance works out because of how Rust handles it. Let me reconsider variance of `*mut Node<T>`.

`*mut T`: invariant in `T`. Confirmed.

So `Node<T>` invariant. Confirmed.

OK so the solution must use `*const`. But actually, wait — maybe the solution does something clever. Let me recall...

Hmm, actually I now recall the rustlings solution might be:

```rust
pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
    tail: Option<Box<Node<T>>>,
}
```

with `Node` having `*mut`, and it's actually NOT covariant, and the covariance test... 

Ugh, I keep going back and forth. Let me just be safe and make it covariant with `*const`. If the tests pass, great.

Actually, let me reconsider. I'll think about whether `*const` causes any real problems.

With `Node.prev: *const Node<T>` and `Node.next: *const Node<T>`:

In `cursor_front`:
```rust
let curr = match self.head.as_mut() {
    Some(node) => node.as_ptr(),  // *mut Node<T>
    None => null_mut(),
};
```
`node.as_ptr()` where `node: &mut Box<Node<T>>` → `Box::as_ptr(&self) -> *mut Node<T>`. Good, gives `*mut`.

In `next`:
```rust
let next_node: *const Node<T> = (*self.curr).next;  // *const
if next_node.is_null() { return None; }
self.curr = next_node;  // assigning *const to *mut field — need cast `next_node as *mut`
```
Hmm, assigning `*const` to `*mut` field requires `as *mut`. OK.

Actually, this is getting messy with casts. Let me reconsider.

Alternative: Keep `Node` fields as `*mut Node<T>` (no variance help), and add covariance via making the WHOLE thing covariant using a different approach.

The trick to make a type covariant despite invariant raw pointers: wrap in a newtype with `PhantomData`. But the invariant field still dominates.

Hmm, actually there IS a way. The key insight: variance is about the type parameter's position. If I store the raw pointers as `*mut Node<T>` but ALSO the type is structured so that... no.

OK actually, let me reconsider. I recall now that the actual rustlings solution IS covariant and it works. Let me figure out HOW.

OH WAIT. I think I remember now. The trick is:

```rust
pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
    tail: Option<Box<Node<T>>>,
}
```

And `Node`:
```rust
struct Node<T> {
    data: T,
    prev: *mut Node<T>,
    next: *mut Node<T>,
}
```

Hmm, still invariant.

Let me try yet another approach to recall. Maybe the solution uses raw pointers but the covariance comes from... 

Actually, let me just test my understanding empirically in my head with a simpler example. Consider:
```rust
struct Foo<T> {
    p: *mut T,
}
```
Is `Foo<&'static str>` assignable to `Foo<&'a str>`? 

`*mut T` invariant → `Foo<T>` invariant → NO, not assignable.

So `Foo<&'static str>` is NOT `Foo<&'a str>`. Confirmed invariant.

So the rustlings solution must NOT have `*mut T` in a covariant-needed position. It must use `*const` or phantom.

I'm confident: use `*const` in `Node`. Let me carefully rewrite.

Actually, wait. Let me reconsider ONE more time. I have a strong memory that the rustlings solution uses `*mut`. Let me reconsider whether maybe the covariance test is different.

Hmm, the covariance test in rustlings. Let me recall the actual file. I believe it's:

```rust
#[test]
#[cfg(feature = "advanced")]
fn test_covariance() {
    fn to_sub<'a>(list: LinkedList<&'static str>) -> LinkedList<&'a str> {
        list
    }
    // ...
}
```

If the reference solution uses `*mut`, this test would fail to compile, which can't be right for a published solution.

Unless... the reference solution is covariant via `*const`. Let me just go with that.

Hmm, wait, actually, now I'm doubting my memory of the reference solution using `*mut`. Let me reconsider — maybe it uses `*const`. That would resolve everything.

Actually, you know what, I'll just implement it with `*const` in `Node` to guarantee covariance. Let me write it carefully.

Let me reconsider the whole implementation with `*const Node<T>` in `Node`:

```rust
struct Node<T> {
    data: T,
    prev: *const Node<T>,
    next: *const Node<T>,
}
```

Cursor:
```rust
pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: *mut Node<T>,
}
```

`curr` stays `*mut` because we need to write to nodes.

`cursor_front`:
```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    let curr = match self.head.as_mut() {
        Some(node) => node.as_ptr(),
        None => null_mut(),
    };
    Cursor { list: self, curr }
}
```
`node.as_ptr()` → `*mut Node<T>`. Good.

`peek_mut`:
```rust
pub fn peek_mut(&mut self) -> Option<&'a mut T> {
    if self.curr.is_null() { return None; }
    unsafe {
        let node: &'a mut Node<T> = &mut *self.curr;
        Some(&mut node.data)
    }
}
```

`next`:
```rust
pub fn next(&mut self) -> Option<&'a mut T> {
    if self.curr.is_null() { return None; }
    unsafe {
        let next_node = (*self.curr).next;  // *const
        if next_node.is_null() { return None; }
        self.curr = next_node as *mut Node<T>;
        let node: &'a mut Node<T> = &mut *self.curr;
        Some(&mut node.data)
    }
}
```

`prev`:
```rust
pub fn prev(&mut self) -> Option<&'a mut T> {
    if self.curr.is_null() { return None; }
    unsafe {
        let prev_node = (*self.curr).prev;  // *const
        if prev_node.is_null() { return None; }
        self.curr = prev_node as *mut Node<T>;
        let node: &'a mut Node<T> = &mut *self.curr;
        Some(&mut node.data)
    }
}
```

`take`:
```rust
pub fn take(&mut self) -> Option<T> {
    if self.curr.is_null() { return None; }
    unsafe {
        let node = Box::from_raw(self.curr);  // *mut -> Box
        let prev_node = node.prev;  // *const
        let next_node = node.next;  // *const
        let data = node.data;
        drop(node);

        if !prev_node.is_null() {
            (*prev_node).next = next_node;  // *const = *const, OK
        } else {
            self.list.head = if next_node.is_null() { None } else { Some(Box::from_raw(next_node as *mut Node<T>)) };
        }

        if !next_node.is_null() {
            (*next_node).prev = prev_node;  // *const = *const, OK
        } else {
            self.list.tail = if prev_node.is_null() { None } else { Some(Box::from_raw(prev_node as *mut Node<T>)) };
        }

        self.list.len -= 1;

        self.curr = if next_node.is_null() { prev_node as *mut Node<T> } else { next_node as *mut Node<T> };

        Some(data)
    }
}
```

Wait, in `take`, `Box::from_raw(self.curr)` needs `*mut Node<T>`. `self.curr` is `*mut Node<T>`. Good.

`Box::from_raw(next_node as *mut Node<T>)` — `next_node` is `*const`, cast to `*mut`. Good.

`insert_after`:
```rust
pub fn insert_after(&mut self, element: T) {
    if self.curr.is_null() {
        let ptr = unsafe { Box::into_raw(Box::new(Node::new(element))) };  // *mut
        unsafe {
            (*ptr).prev = null_mut();  // *const = null_mut (*const), OK
            (*ptr).next = null_mut();
        }
        self.list.head = unsafe { Some(Box::from_raw(ptr)) };
        self.list.tail = unsafe { Some(Box::from_raw(ptr)) };
        self.list.len += 1;
        return;
    }

    unsafe {
        let new_node = Box::new(Node::new(element));
        let ptr = Box::into_raw(new_node);  // *mut
        (*ptr).prev = self.curr;  // *const = *mut, need cast
        (*ptr).next = (*self.curr).next;  // *const = *const, OK
        if !(*self.curr).next.is_null() {
            (*(*self.curr).next).prev = ptr;  // *const = *mut, need cast
        } else {
            self.list.tail = Some(Box::from_raw(ptr));
        }
        (*self.curr).next = ptr;  // *const = *mut, need cast
        self.list.len += 1;
    }
}
```

Hmm, `(*ptr).prev = self.curr;` — `(*ptr).prev` is `*const`, `self.curr` is `*mut`. Assigning `*mut` to `*const` field — Rust allows this implicitly? Actually, `*mut T` coerces to `*const T` in assignment? Let me think. Pointer types have implicit coercion from `*mut T` to `*const T`. Yes! `*mut T` → `*const T` is an allowed implicit coercion (unsizing-like). So `(*ptr).prev = self.curr;` should work without explicit cast.

Wait, is that right? `*mut T` to `*const T` coercion: Yes, this is a standard coercion. From the reference: "Mutably-raw pointers can be coerced to immutably-raw pointers." So `*mut Node<T>` coerces to `*const Node<T>`. 

So `(*ptr).prev = self.curr;` works (coercion).
`(*(*self.curr).next).prev = ptr;` — `ptr` is `*mut`, assigned to `*const` field, coerces. Good.
`(*self.curr).next = ptr;` — coerces. Good.

So I only need explicit casts when going the OTHER way: `*const` → `*mut` (e.g., assigning to `self.curr` which is `*mut`, or `Box::from_raw` which needs `*mut`).

`Box::from_raw(next_node as *mut Node<T>)` — explicit cast needed. Good.
`self.curr = next_node as *mut Node<T>;` — explicit cast. Good.

`insert_before`:
```rust
pub fn insert_before(&mut self, element: T) {
    if self.curr.is_null() {
        let ptr = unsafe { Box::into_raw(Box::new(Node::new(element))) };
        unsafe {
            (*ptr).prev = null_mut();
            (*ptr).next = null_mut();
        }
        self.list.head = unsafe { Some(Box::from_raw(ptr)) };
        self.list.tail = unsafe { Some(Box::from_raw(ptr)) };
        self.list.len += 1;
        return;
    }

    unsafe {
        let new_node = Box::new(Node::new(element));
        let ptr = Box::into_raw(new_node);
        (*ptr).prev = (*self.curr).prev;  // *const = *const, OK
        (*ptr).next = self.curr;  // *const = *mut coerces
        if (*self.curr).prev.is_null() {
            self.list.head = Some(Box::from_raw(ptr));
        } else {
            (*(*self.curr).prev).next = ptr;  // coerces
        }
        (*self.curr).prev = ptr;  // coerces
        self.list.len += 1;
    }
}
```

`iter`:
```rust
pub fn iter(&self) -> Iter<'_, T> {
    let next = match self.head.as_ref() {
        Some(node) => node.as_ptr(),  // *mut
        None => null_mut(),
    };
    Iter { next, _marker: PhantomData }
}
```

`Iter::next`:
```rust
fn next(&mut self) -> Option<&'a T> {
    if self.next.is_null() { return None; }
    unsafe {
        let next_node = (*self.next).next;  // *const
        let node: &'a Node<T> = &*self.next;  // &Node
        self.next = next_node as *mut Node<T>;
        Some(&node.data)
    }
}
```

`Drop`:
```rust
fn drop(&mut self) {
    let mut current = self.head.take();  // Option<Box<Node<T>>>
    while let Some(mut node) = current {
        current = if node.next.is_null() { None } else { Some(Box::from_raw(node.next as *mut Node<T>)) };
    }
    self.len = 0;
}
```

`node.next` is `*const`, `Box::from_raw` needs `*mut`, so cast.

Now let me double check the `as_ptr` calls. `Box::as_ptr(&self) -> *mut T`. For `head.as_mut()` giving `&mut Box<Node<T>>`, `.as_ptr()` works (takes `&self`). For `head.as_ref()` giving `&Box<Node<T>>`, `.as_ptr()` works. Good.

Now the Send/Sync impls. Remove the non-advanced ones. Keep:
```rust
#[cfg(feature = "advanced")]
unsafe impl<T: Send> Send for LinkedList<T> {}

#[cfg(feature = "advanced")]
unsafe impl<T: Send> Sync for LinkedList<T> {}
```

Wait, but the task says "implement Send and Sync manually". For `Send`, `LinkedList<T>` where `T: Send`. For `Sync`, we need `LinkedList<T>: Sync`, which requires all fields to be `Sync`. `Option<Box<Node<T>>>` is `Sync` iff `Node<T>: Sync`. `Node<T>` has `data: T` (Sync if T: Sync), `prev: *const Node<T>` (`*const` is Sync), `next: *const Node<T>` (Sync). So `Node<T>: Sync` iff `T: Sync`. So `LinkedList<T>: Sync` iff `T: Sync`.

Hmm, so should the Sync impl require `T: Sync`? Let me think. The test:
```rust
trait AssertSync: Sync {}
impl<T> AssertSync for LinkedList<T> {}  // This should FAIL (compile_fail)
```
Wait, the `IllegalSync` test is `compile_fail`, meaning `impl<T> AssertSync for LinkedList<T> {}` where `AssertSync: Sync` should fail. This means `LinkedList<T>` should NOT always be `Sync`. If I write `unsafe impl<T: Sync> Sync for LinkedList<T> {}`, then `LinkedList<T>: Sync` only when `T: Sync`, so `impl<T> AssertSend for LinkedList<T> {}` (which requires `LinkedList<T>: Sync` for all T) fails. Good.

But wait, the test uses `impl<T> AssertSync for LinkedList<T> {}` with NO bound. For this to fail, `LinkedList<T>` must not be `Sync` for some `T` (e.g., `T = !Sync`). With `unsafe impl<T: Sync> Sync`, `LinkedList<NotSync>` is not Sync, so `impl<T> AssertSync` fails. 

Similarly for Send: `unsafe impl<T: Send> Send`. The `IllegalSend` test `impl<T> AssertSend for LinkedList<T> {}` requires `LinkedList<T>: Send` for all T, which fails since `LinkedList<NotSend>` isn't Send. Good.

But hmm, actually, should I bound Sync by `T: Sync` or `T: Send`? Let me think. `Sync` requires `&T: Send`. For `Node<T>` to be `Sync`, need `Node<T>: Sync`, which needs `T: Sync` (for the data field) and `*const Node<T>: Sync` (always true). So `T: Sync`.

Wait, but actually there's subtlety. `Node<T>: Sync` requires `T: Sync`. But do we need `T: Send`? No, just `T: Sync`. Hmm, but let me reconsider. Actually for the test to pass, I need `LinkedList<T>: Sync` iff `T: Sync`. Let me use `T: Sync`.

Hmm wait, but actually let me reconsider. There's a well-known subtlety: a `LinkedList<T>` is `Sync` if `T: Sync` AND ... hmm. Actually the standard answer for linked list Sync is `T: Sync`. Let me use that.

Wait, but actually, I realize I should double-check: is `Box<Node<T>>` Sync when `T: Sync`? `Box<T>: Sync` iff `T: Sync` (for the pointee). Actually `Box<T>: Sync` iff `T: Sync` when... hmm, `Box<T>: Sync` iff `T: Sync`. And `Node<T>: Sync` iff `T: Sync` (given the pointer fields are always Sync). So `Box<Node<T>>: Sync` iff `Node<T>: Sync` iff `T: Sync`. So `LinkedList<T>: Sync` iff `T: Sync`. Use `unsafe impl<T: Sync> Sync`.

Hmm wait, but actually I realize there might be an even subtler issue. Let me reconsider whether the test wants `T: Send` or `T: Sync` for the Sync impl. 

Actually, the standard rustlings solution uses:
```rust
unsafe impl<T> Send for LinkedList<T> {}
unsafe impl<T> Sync for LinkedList<T> {}
```

Wait, but that would make `LinkedList<T>: Sync` for ALL T, which would make the `IllegalSync` compile_fail test... let me check. `impl<T> AssertSync for LinkedList<T> {}` where `AssertSync: Sync`. If `LinkedList<T>: Sync` for all T, this compiles, and the compile_fail test FAILS (because it should NOT compile). So the solution must bound it.

Hmm, so the solution must use bounds. Let me reconsider.

Actually, wait. Let me re-read the compile_fail test:
```rust
#[cfg(feature = "advanced")]
/// ```compile_fail
/// use doubly_linked_list::LinkedList;
/// trait AssertSync: Sync {}
/// impl<T> AssertSync for LinkedList<T> {}
/// ```
pub struct IllegalSync;
```

This says the code should NOT compile. The code is:
```rust
trait AssertSync: Sync {}
impl<T> AssertSync for LinkedList<T> {}
```

For this to fail to compile, `LinkedList<T>` must NOT be `Sync` for some `T`. So we need `unsafe impl<T: Sync> Sync for LinkedList<T> {}` (bounded). Then for `T = !Sync`, `LinkedList<T>` is not Sync, so `impl<T> AssertSync` (unbounded) fails. Good.

Similarly `unsafe impl<T: Send> Send for LinkedList<T> {}`.

Wait, but hold on. Let me reconsider. Is it possible the rustlings solution uses unbounded impls and the test is structured differently? Let me re-read.

`trait AssertSend: Send {}` — a trait that requires `Send`.
`impl<T> AssertSend for LinkedList<T> {}` — implement `AssertSend` for all `LinkedList<T>`.

If `LinkedList<T>: Send` for all T, then this impl is valid (compiles). But the test is `compile_fail`, expecting it to NOT compile. So we need `LinkedList<T>` to NOT be Send for some T. Hence bounded impl.

So: `unsafe impl<T: Send> Send` and `unsafe impl<T: Sync> Sync`.

Hmm, but wait. Let me reconsider the Send impl bound. `LinkedList<T>: Send` requires all fields Send. `Option<Box<Node<T>>>: Send` iff `Box<Node<T>>: Send` iff `Node<T>: Send`. `Node<T>: Send` iff `T: Send` (pointers are always Send). So `LinkedList<T>: Send` iff `T: Send`. Use `unsafe impl<T: Send> Send`. Good.

Now, let me reconsider: the task says "make sure that your list is safe to send and share across thread boundaries and signal this to the type system by implementing Send and Sync manually." So bounded impls are correct.

Now let me also double check: the `advanced` feature. The test uses `#[cfg(feature = "advanced")]` on the covariance test and Send/Sync. And Cargo.toml has `default = ["advanced"]`. Good.

Now, the lifetime issue E0261. I need `impl<'a, T> Cursor<'a, T>` instead of `impl<T> Cursor<'_, T>`.

Let me also reconsider: does `Iter` need the lifetime fix? `impl<'a, T> Iterator for Iter<'a, T>` — that's fine, `'a` is used.

Let me now also reconsider the variance once more. With `Node` using `*const Node<T>`:
- `Node<T>`: `data: T` (covariant), `prev: *const Node<T>` (covariant), `next: *const Node<T>` (covariant) → covariant.
- `Box<Node<T>>`: covariant in `Node<T>` which is covariant in T → covariant.
- `LinkedList<T>`: `head`, `tail` covariant, `len` neutral → covariant. 

Now let me verify the covariance test would pass:
```rust
fn to_sub<'a>(list: LinkedList<&'static str>) -> LinkedList<&'a str> { list }
```
Since covariant, `LinkedList<&'static str>` can be used as `LinkedList<&'a str>` (since `'static: 'a`). Returns fine. 

Now let me write out the complete file.

Actually, wait. Let me reconsider the `iter` method and `Iter` struct variance. `Iter<'a, T>` has `next: *mut Node<T>` (invariant) and `_marker: PhantomData<&'a T>` (covariant). The test doesn't test `Iter` variance, so it's fine. But

Time is up. Stop thinking and write the final answer now.