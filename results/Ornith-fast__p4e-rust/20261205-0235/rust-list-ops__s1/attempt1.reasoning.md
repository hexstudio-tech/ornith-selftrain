Let me analyze this task. I need to implement basic list operations in Rust without using existing iterator methods like `map()`, `flatten()`, `filter()`, `count()`, `fold()`, `chain()`, `rev()`. However, `next()` and `next_back()` methods do count (i.e., they are allowed).

The instructions also suggest creating my own iterator type instead of creating an iterator from a collection to avoid allocations.

Let me implement each function:

1. `append` - given two iterators, yield each item of `a` then each item of `b`.
2. `concat` - combines all items in all nested iterators into one flattened iterator.
3. `filter` - returns items where predicate is true.
4. `length` - returns total number of items.
5. `map` - applies function on all items.
6. `foldl` - folds from the left.
7. `foldr` - folds from the right.
8. `reverse` - reverses the iterator.

Let me implement these by creating custom iterator types.

### append

```rust
pub fn append<I, J>(_a: I, _b: J) -> impl Iterator<Item = I::Item>
where
    I: Iterator,
    J: Iterator<Item = I::Item>,
{
    // ...
}
```

I'll create a custom iterator type that holds two iterators.

```rust
pub struct Append<I, J> {
    a: Option<I>,
    b: Option<J>,
}

impl<I, J> Append<I, J>
where
    I: Iterator,
    J: Iterator<Item = I::Item>,
{
    pub fn new(a: I, b: J) -> Self {
        Append { a: Some(a), b: Some(b) }
    }
}

impl<I, J> Iterator for Append<I, J>
where
    I: Iterator,
    J: Iterator<Item = I::Item>,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(a) = &mut self.a {
            if let Some(item) = a.next() {
                return Some(item);
            }
            self.a = None;
        }
        if let Some(b) = &mut self.b {
            return b.next();
        }
        None
    }
}
```

Wait, there's a subtle issue. If `a.next()` returns `None`, we set `self.a = None` and then fall through to `b`. That works.

### concat

```rust
pub fn concat<I>(_nested_iter: I) -> impl Iterator<Item = <I::Item as Iterator>::Item>
where
    I: Iterator,
    I::Item: Iterator,
{
    // ...
}
```

I'll create a custom iterator type that holds an iterator of iterators.

```rust
pub struct Concat<I>
where
    I: Iterator,
    I::Item: Iterator,
{
    outer: I,
    current: Option<I::Item>,
}
```

Actually, let me think about this more carefully. The outer iterator yields inner iterators. I need to consume them one at a time.

```rust
impl<I> Iterator for Concat<I>
where
    I: Iterator,
    I::Item: Iterator,
{
    type Item = <I::Item as Iterator>::Item;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(current) = &mut self.current {
                if let Some(item) = current.next() {
                    return Some(item);
                }
                self.current = None;
            }
            match self.outer.next() {
                Some(inner) => {
                    self.current = Some(inner);
                }
                None => return None,
            }
        }
    }
}
```

Wait, there's a borrow issue. `self.current` is `Option<I::Item>`. When I do `if let Some(current) = &mut self.current`, and then `self.current = None`, there might be a borrow conflict. Let me use `std::mem` or restructure.

Actually, let me use `take`:

```rust
impl<I> Iterator for Concat<I>
where
    I: Iterator,
    I::Item: Iterator,
{
    type Item = <I::Item as Iterator>::Item;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(current) = self.current.as_mut() {
                if let Some(item) = current.next() {
                    return Some(item);
                }
            }
            self.current = self.current.take();
            match self.outer.next() {
                Some(inner) => {
                    self.current = Some(inner);
                }
                None => return None,
            }
        }
    }
}
```

Hmm, `self.current.take()` sets it to None and returns the old value. But since we already checked it returned None, it's fine. Actually `take` isn't needed here since we know it's None. But let me keep it clean.

Actually, let me reconsider. When `current.next()` returns `None`, we want to move to the next inner iterator. Let me write:

```rust
fn next(&mut self) -> Option<Self::Item> {
    loop {
        if let Some(current) = self.current.as_mut() {
            if let Some(item) = current.next() {
                return Some(item);
            }
        }
        // current is exhausted or None, get next inner
        match self.outer.next() {
            Some(inner) => self.current = Some(inner),
            None => return None,
        }
    }
}
```

Wait, there's still a potential borrow issue. `self.current.as_mut()` borrows `self.current` mutably. Inside the loop body, when `current.next()` returns `None`, the borrow ends. Then we do `self.outer.next()`. That should be fine because the borrow of `self.current` has ended.

Actually, let me trace through. `if let Some(current) = self.current.as_mut()` - this creates a mutable borrow `current` that lasts for the duration of the `if let` block. When we `return Some(item)` inside, the borrow ends. When `current.next()` returns `None`, we exit the `if let` block (the pattern doesn't match... wait, it does match `Some`, so we enter the block, `current.next()` returns `None`, so we don't return, and we exit the block). The borrow ends. Then we proceed to `match self.outer.next()`.

Hmm, but actually `self.current = Some(inner)` after that. That's fine.

Let me double check the borrow checker. `self.current.as_mut()` returns `Option<&mut I::Item>`. The `if let Some(current) = ...` binds `current: &mut I::Item`. This borrow is tied to `self.current`. After the block, the borrow is released. Then `self.outer.next()` borrows `self.outer`. No conflict. Then `self.current = Some(inner)` - this is a write to `self.current`. No active borrow. Good.

### filter

```rust
pub fn filter<I, F>(_iter: I, _predicate: F) -> impl Iterator<Item = I::Item>
where
    I: Iterator,
    F: Fn(&I::Item) -> bool,
{
    // ...
}
```

```rust
pub struct Filter<I, F> {
    iter: I,
    predicate: F,
}

impl<I, F> Filter<I, F>
where
    I: Iterator,
    F: Fn(&I::Item) -> bool,
{
    pub fn new(iter: I, predicate: F) -> Self {
        Filter { iter, predicate }
    }
}

impl<I, F> Iterator for Filter<I, F>
where
    I: Iterator,
    F: Fn(&I::Item) -> bool,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let item = self.iter.next();
            match item {
                Some(val) if self.predicate(&val) => return Some(val),
                Some(_) => continue,
                None => return None,
            }
        }
    }
}
```

### length

```rust
pub fn length<I: Iterator>(_iter: I) -> usize {
    // ...
}
```

```rust
pub fn length<I: Iterator>(mut iter: I) -> usize {
    let mut count = 0;
    while let Some(_) = iter.next() {
        count += 1;
    }
    count
}
```

### map

```rust
pub fn map<I, F, U>(_iter: I, _function: F) -> impl Iterator<Item = U>
where
    I: Iterator,
    F: Fn(I::Item) -> U,
{
    // ...
}
```

```rust
pub struct Map<I, F> {
    iter: I,
    function: F,
}

impl<I, F> Map<I, F>
where
    I: Iterator,
    F: Fn(I::Item) -> U,  // need U
{
    ...
}
```

Let me write it with a generic U:

```rust
pub struct Map<I, F, U> {
    iter: I,
    function: F,
    _marker: std::marker::PhantomData<U>,
}
```

Hmm, that's a bit awkward. Let me think. Actually, I can infer U from F. But the function returns U which is a type parameter. Let me just add the PhantomData or make U a type parameter of the struct.

Actually, a cleaner approach:

```rust
pub struct Map<I, F> {
    iter: I,
    function: F,
}

impl<I, F, U> Iterator for Map<I, F>
where
    I: Iterator,
    F: Fn(I::Item) -> U,
{
    type Item = U;

    fn next(&mut self) -> Option<Self::Item> {
        match self.iter.next() {
            Some(item) => Some((self.function)(item)),
            None => None,
        }
    }
}
```

This works because U is determined by F.

### foldl

```rust
pub fn foldl<I, F, U>(mut _iter: I, _initial: U, _function: F) -> U
where
    I: Iterator,
    F: Fn(U, I::Item) -> U,
{
    // ...
}
```

```rust
pub fn foldl<I, F, U>(mut iter: I, initial: U, function: F) -> U
where
    I: Iterator,
    F: Fn(U, I::Item) -> U,
{
    let mut acc = initial;
    while let Some(item) = iter.next() {
        acc = function(acc, item);
    }
    acc
}
```

### foldr

```rust
pub fn foldr<I, F, U>(mut _iter: I, _initial: U, _function: F) -> U
where
    I: DoubleEndedIterator,
    F: Fn(U, I::Item) -> U,
{
    // ...
}
```

```rust
pub fn foldr<I, F, U>(mut iter: I, initial: U, function: F) -> U
where
    I: DoubleEndedIterator,
    F: Fn(U, I::Item) -> U,
{
    let mut acc = initial;
    while let Some(item) = iter.next_back() {
        acc = function(acc, item);
    }
    acc
}
```

### reverse

```rust
pub fn reverse<I: DoubleEndedIterator>(_iter: I) -> impl Iterator<Item = I::Item> {
    // ...
}
```

I can use a custom iterator that wraps a DoubleEndedIterator.

```rust
pub struct Reverse<I> {
    iter: I,
}

impl<I> Reverse<I> {
    pub fn new(iter: I) -> Self {
        Reverse { iter }
    }
}

impl<I: DoubleEndedIterator> Iterator for Reverse<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next_back()
    }
}
```

Now let me put it all together. I need to make sure the struct definitions and implementations are correct.

Let me reconsider the naming. The functions use `_a`, `_b`, etc. as parameters, indicating they're unused currently. I'll remove the underscores since I'm using them.

Let me also think about whether I need to export the structs. The return type is `impl Iterator`, so the structs don't need to be public necessarily, but it's fine to make them pub. Actually, since the return type is `impl Iterator`, callers can't name the type, so the structs can be private. But making them pub doesn't hurt. Let me keep them private to be clean, or pub - either works. I'll make them pub for potential reuse, but actually private is cleaner. Let me make them private (no `pub`).

Wait, but if I make them private and the function returns `impl Iterator`, that's fine.

Let me write the complete file.

```rust
/// Yields each item of a and then each item of b
pub fn append<I, J>(a: I, b: J) -> impl Iterator<Item = I::Item>
where
    I: Iterator,
    J: Iterator<Item = I::Item>,
{
    Append::new(a, b)
}

pub struct Append<I, J> {
    a: Option<I>,
    b: Option<J>,
}

impl<I, J> Append<I, J>
where
    I: Iterator,
    J: Iterator<Item = I::Item>,
{
    fn new(a: I, b: J) -> Self {
        Append { a: Some(a), b: Some(b) }
    }
}

impl<I, J> Iterator for Append<I, J>
where
    I: Iterator,
    J: Iterator<Item = I::Item>,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(a) = self.a.as_mut() {
            if let Some(item) = a.next() {
                return Some(item);
            }
            self.a = None;
        }
        self.b.as_mut().and_then(|b| b.next())
    }
}
```

Hmm, wait, there's an issue with the borrow in `Append`. Let me trace through.

`if let Some(a) = self.a.as_mut()` - this borrows `self.a` mutably. If we return, the borrow ends. If `a.next()` returns `None`, we set `self.a = None`. But wait, `a` is a mutable borrow of `self.a`, and we're assigning to `self.a`. This is a conflict!

Let me restructure:

```rust
fn next(&mut self) -> Option<Self::Item> {
    loop {
        if let Some(a) = self.a.as_mut() {
            if let Some(item) = a.next() {
                return Some(item);
            }
        }
        self.a = None;
        if let Some(b) = self.b.as_mut() {
            if let Some(item) = b.next() {
                return Some(item);
            }
        }
        return None;
    }
}
```

Hmm, this is getting messy. Let me think differently.

Actually, the issue with `self.a = None` while `a` borrows `self.a` - the borrow checker should be able to handle it because after `a.next()` returns None, we exit the `if let` block, releasing the borrow. Then `self.a = None` is fine.

Wait, let me re-examine. In:

```rust
if let Some(a) = self.a.as_mut() {
    if let Some(item) = a.next() {
        return Some(item);
    }
    self.a = None;  // <-- is this OK?
}
```

Here, `a` is a borrow of `self.a`. Inside the block, after the inner `if let` doesn't match, we try to assign to `self.a`. But `a` is still in scope (it's the binding of the outer `if let`). So `self.a = None` conflicts with the active borrow `a`.

Hmm, actually the borrow checker might complain. Let me restructure to avoid this.

```rust
fn next(&mut self) -> Option<Self::Item> {
    if let Some(item) = self.a.as_mut().and_then(|a| a.next()) {
        return Some(item);
    }
    self.a = None;
    if let Some(item) = self.b.as_mut().and_then(|b| b.next()) {
        return Some(item);
    }
    None
}
```

Wait, but if `self.a` is already None (exhausted), then `self.a.as_mut()` returns None, `and_then` returns None, and we set `self.a = None` (no-op), then check `b`. Good.

If `self.a` has items, `as_mut()` returns `Some(&mut a)`, `and_then(|a| a.next())` returns the item or None. If it returns Some, we return it. If None, we set `self.a = None` and check `b`. Good.

This is cleaner. Let me use this approach.

Actually wait, there's still a subtle issue. `self.a.as_mut().and_then(|a| a.next())` - the closure captures `a` by... well `and_then` takes a closure `FnOnce(Option<T>) -> Option<U>`. Here `T = &mut I`, `U = I::Item`. The closure `|a| a.next()` where `a: &mut I`. `a.next()` consumes... no, `a.next()` takes `&mut self`, so `a` is `&mut I`, `a.next()` works. The closure returns `Option<I::Item>`. Good.

But there's a borrow duration issue: the `and_then` closure borrows `self.a` mutably via `as_mut()`. The returned `Option<I::Item>` is owned (moved out), so the borrow ends. Then `self.a = None` is fine. 

Let me verify: `self.a.as_mut()` borrows `self.a` mutably and returns `Option<&mut I>`. `and_then` consumes this and returns `Option<I::Item>` (owned). The temporary borrow ends when `and_then` returns. So after the `if let`, `self.a` is free to assign. Good.

Let me also double check `concat` for the same issue.

```rust
fn next(&mut self) -> Option<Self::Item> {
    loop {
        if let Some(item) = self.current.as_mut().and_then(|c| c.next()) {
            return Some(item);
        }
        match self.outer.next() {
            Some(inner) => self.current = Some(inner),
            None => return None,
        }
    }
}
```

Here, `self.current.as_mut().and_then(|c| c.next())` - if `self.current` is None, returns None. If it has an item, we try `c.next()`. If Some, return. If None, we exit the `if let` block. Then `match self.outer.next()`. If Some(inner), `self.current = Some(inner)`. Good. If None, return None.

Wait, but there's a subtle issue. When `self.current` has an inner iterator that's exhausted (`c.next()` returns None), we don't return, we go to `match self.outer.next()`. Good. This correctly moves to the next inner iterator.

But wait, what if `self.current` is None initially and `self.outer` is also None? Then `self.current.as_mut()` returns None, `and_then` returns None, we go to `match self.outer.next()` which returns None, we return None. Good.

Let me trace through a normal case. Outer = [iter1, iter2], iter1 = [1, 2], iter2 = [3].
- Initially current = None.
- `next()`: `self.current.as_mut()` = None, `and_then` = None. `match self.outer.next()` = Some(iter1), `self.current = Some(iter1)`. Loop.
- `next()`: `self.current.as_mut()` = Some(&mut iter1), `and_then(|c| c.next())` = Some(1). Return 1.
- `next()`: `self.current.as_mut()` = Some(&mut iter1), `and_then` = Some(2). Return 2.
- `next()`: `self.current.as_mut()` = Some(&mut iter1), `and_then` = None (iter1 exhausted). Exit block. `match self.outer.next()` = Some(iter2), `self.current = Some(iter2)`. Loop.
- `next()`: `self.current.as_mut()` = Some(&mut iter2), `and_then` = Some(3). Return 3.
- `next()`: `self.current.as_mut()` = Some(&mut iter2), `and_then` = None. Exit block. `match self.outer.next()` = None. Return None.

Result: [1, 2, 3]. Correct!

Now for `filter`:

```rust
pub struct Filter<I, F> {
    iter: I,
    predicate: F,
}

impl<I, F> Filter<I, F>
where
    I: Iterator,
    F: Fn(&I::Item) -> bool,
{
    fn new(iter: I, predicate: F) -> Self {
        Filter { iter, predicate }
    }
}

impl<I, F> Iterator for Filter<I, F>
where
    I: Iterator,
    F: Fn(&I::Item) -> bool,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.iter.next() {
                Some(val) if self.predicate(&val) => return Some(val),
                Some(_) => continue,
                None => return None,
            }
        }
    }
}
```

This is fine. The guard `if self.predicate(&val)` - `val` is bound and we check predicate before returning. Good.

For `map`:

```rust
pub struct Map<I, F> {
    iter: I,
    function: F,
}

impl<I, F> Map<I, F> {
    fn new(iter: I, function: F) -> Self {
        Map { iter, function }
    }
}

impl<I, F, U> Iterator for Map<I, F>
where
    I: Iterator,
    F: Fn(I::Item) -> U,
{
    type Item = U;

    fn next(&mut self) -> Option<Self::Item> {
        match self.iter.next() {
            Some(item) => Some((self.function)(item)),
            None => None,
        }
    }
}
```

Good.

For `length`:

```rust
pub fn length<I: Iterator>(mut iter: I) -> usize {
    let mut count = 0;
    while let Some(_) = iter.next() {
        count += 1;
    }
    count
}
```

For `foldl`:

```rust
pub fn foldl<I, F, U>(mut iter: I, initial: U, function: F) -> U
where
    I: Iterator,
    F: Fn(U, I::Item) -> U,
{
    let mut acc = initial;
    while let Some(item) = iter.next() {
        acc = function(acc, item);
    }
    acc
}
```

For `foldr`:

```rust
pub fn foldr<I, F, U>(mut iter: I, initial: U, function: F) -> U
where
    I: DoubleEndedIterator,
    F: Fn(U, I::Item) -> U,
{
    let mut acc = initial;
    while let Some(item) = iter.next_back() {
        acc = function(acc, item);
    }
    acc
}
```

For `reverse`:

```rust
pub struct Reverse<I> {
    iter: I,
}

impl<I> Reverse<I> {
    fn new(iter: I) -> Self {
        Reverse { iter }
    }
}

impl<I: DoubleEndedIterator> Iterator for Reverse<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next_back()
    }
}
```

Now let me assemble the complete file. I'll keep the structs private (no `pub`) since the return types are `impl Iterator`.

Actually, wait. Let me reconsider the `Append::new` and similar. Since the structs are private, the `new` functions can be private too. But actually, I could just inline the construction. Let me use private constructors.

Actually, let me reconsider whether to make the structs pub. The test file might reference them? No, the tests use the functions `append`, `concat`, etc. and consume the returned iterators. They don't need to name the struct types. So private is fine.

Let me write the final version.

Actually, let me reconsider the `append` implementation once more. There's an even simpler way using a state enum, but the Option approach works. Let me keep it.

Let me also reconsider: the problem says "without using existing functions" and "without reaching for iterator methods like map(), flatten(), filter(), count(), fold(), chain(), rev()". So I need to implement these manually, which I'm doing with custom iterators. Good.

Let me also double-check: "The next() and next_back() methods do not count." This means I'm allowed to use `next()` and `next_back()`. Good, I'm using them.

Let me finalize.

One more consideration: for the `Append` struct, I want to make sure the bounds are correct. Let me write it out fully.

```rust
/// Yields each item of a and then each item of b
pub fn append<I, J>(a: I, b: J) -> impl Iterator<Item = I::Item>
where
    I: Iterator,
    J: Iterator<Item = I::Item>,
{
    Append { a: Some(a), b: Some(b) }
}

struct Append<I, J> {
    a: Option<I>,
    b: Option<J>,
}

impl<I, J> Iterator for Append<I, J>
where
    I: Iterator,
    J: Iterator<Item = I::Item>,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(item) = self.a.as_mut().and_then(|a| a.next()) {
            return Some(item);
        }
        self.a = None;
        self.b.as_mut().and_then(|b| b.next())
    }
}
```

Wait, I need to double check the borrow issue once more. `self.a.as_mut().and_then(|a| a.next())`. The `as_mut()` creates a mutable borrow of `self.a`. `and_then` returns an owned `Option<I::Item>`. After this expression, the borrow is released. Then `self.a = None` - no conflict. Good.

But actually, is there a subtle issue with `and_then` and the closure capturing? `and_then` signature: `fn and_then<U, F: FnOnce(Option<T>) -> Option<U>>(self, op: F) -> Option<U>`. Here `self` is `Option<&mut I>`, so `T = &mut I`. The closure `|a| a.next()` takes `a: &mut I` and returns `Option<I::Item>`. So `U = I::Item`. The result is `Option<I::Item>`. Good.

Hmm, but wait: `a.next()` where `a: &mut I`. `I: Iterator`, so `(*a).next()` takes `&mut *a = &mut I`... Actually `Iterator::next(&mut self)`. So `a.next()` where `a: &mut I` - method call auto-derefs, calling `I::next(a)` essentially. Wait, `a` is `&mut I`, and `next` takes `&mut self`. So we need `&mut I` to be passed. `a.next()` auto-references... `a` is already `&mut I`, so `a.next()` calls `Iterator::next` on `*a`? Let me think.

Method resolution: `a.next()`. `a: &mut I`. Rust looks for a method `next`. `Iterator::next(&mut self)`. For this to apply, we need `self: I` and the receiver to be `&mut I`. Since `a` is `&mut I`, calling `a.next()` works directly (the receiver is `&mut I` which matches `&mut self` where `self: I`). Yes, this works.

OK so the code is correct.

Let me reconsider `concat` once more for the borrow issue.

```rust
pub fn concat<I>(nested_iter: I) -> impl Iterator<Item = <I::Item as Iterator>::Item>
where
    I: Iterator,
    I::Item: Iterator,
{
    Concat {
        outer: nested_iter,
        current: None,
    }
}

struct Concat<I>
where
    I: Iterator,
    I::Item: Iterator,
{
    outer: I,
    current: Option<I::Item>,
}

impl<I> Iterator for Concat<I>
where
    I: Iterator,
    I::Item: Iterator,
{
    type Item = <I::Item as Iterator>::Item;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(item) = self.current.as_mut().and_then(|c| c.next()) {
                return Some(item);
            }
            match self.outer.next() {
                Some(inner) => self.current = Some(inner),
                None => return None,
            }
        }
    }
}
```

The `type Item` uses `<I::Item as Iterator>::Item`. This is valid syntax. Good.

Let me trace through once more (already did above, it's correct).

Now let me write the full file.

Actually, I realize I should double-check: does the `Concat` struct need bounds on the struct definition? In Rust, you can put bounds on struct definitions, but it's often cleaner to not. Let me put them on the struct to be safe, or actually, it's fine to leave them off and just put bounds on the impl. Let me leave bounds off the struct and put them on the impl. Actually, if I leave bounds off the struct, then `current: Option<I::Item>` where `I::Item: Iterator` - I don't strictly need the bound on the struct since I'm just storing it. Let me leave the struct bounds off for flexibility.

Hmm, but actually there might be an issue. Let me just put the bounds on the impl block only.

Let me write everything out now.

Final file:

```rust
/// Yields each item of a and then each item of b
pub fn append<I, J>(a: I, b: J) -> impl Iterator<Item = I::Item>
where
    I: Iterator,
    J: Iterator<Item = I::Item>,
{
    Append { a: Some(a), b: Some(b) }
}

struct Append<I, J> {
    a: Option<I>,
    b: Option<J>,
}

impl<I, J> Iterator for Append<I, J>
where
    I: Iterator,
    J: Iterator<Item = I::Item>,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(item) = self.a.as_mut().and_then(|a| a.next()) {
            return Some(item);
        }
        self.a = None;
        self.b.as_mut().and_then(|b| b.next())
    }
}

/// Combines all items in all nested iterators inside into one flattened iterator
pub fn concat<I>(nested_iter: I) -> impl Iterator<Item = <I::Item as Iterator>::Item>
where
    I: Iterator,
    I::Item: Iterator,
{
    Concat {
        outer: nested_iter,
        current: None,
    }
}

struct Concat<I> {
    outer: I,
    current: Option<I::Item>,
}

impl<I> Iterator for Concat<I>
where
    I: Iterator,
    I::Item: Iterator,
{
    type Item = <I::Item as Iterator>::Item;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(item) = self.current.as_mut().and_then(|c| c.next()) {
                return Some(item);
            }
            match self.outer.next() {
                Some(inner) => self.current = Some(inner),
                None => return None,
            }
        }
    }
}

/// Returns an iterator of all items in iter for which `predicate(item)` is true
pub fn filter<I, F>(iter: I, predicate: F) -> impl Iterator<Item = I::Item>
where
    I: Iterator,
    F: Fn(&I::Item) -> bool,
{
    Filter { iter, predicate }
}

struct Filter<I, F> {
    iter: I,
    predicate: F,
}

impl<I, F> Iterator for Filter<I, F>
where
    I: Iterator,
    F: Fn(&I::Item) -> bool,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.iter.next() {
                Some(val) if self.predicate(&val) => return Some(val),
                Some(_) => continue,
                None => return None,
            }
        }
    }
}

pub fn length<I: Iterator>(mut iter: I) -> usize {
    let mut count = 0;
    while let Some(_) = iter.next() {
        count += 1;
    }
    count
}

/// Returns an iterator of the results of applying `function(item)` on all iter items
pub fn map<I, F, U>(iter: I, function: F) -> impl Iterator<Item = U>
where
    I: Iterator,
    F: Fn(I::Item) -> U,
{
    Map { iter, function }
}

struct Map<I, F> {
    iter: I,
    function: F,
}

impl<I, F, U> Iterator for Map<I, F>
where
    I: Iterator,
    F: Fn(I::Item) -> U,
{
    type Item = U;

    fn next(&mut self) -> Option<Self::Item> {
        match self.iter.next() {
            Some(item) => Some((self.function)(item)),
            None => None,
        }
    }
}

pub fn foldl<I, F, U>(mut iter: I, initial: U, function: F) -> U
where
    I: Iterator,
    F: Fn(U, I::Item) -> U,
{
    let mut acc = initial;
    while let Some(item) = iter.next() {
        acc = function(acc, item);
    }
    acc
}

pub fn foldr<I, F, U>(mut iter: I, initial: U, function: F) -> U
where
    I: DoubleEndedIterator,
    F: Fn(U, I::Item) -> U,
{
    let mut acc = initial;
    while let Some(item) = iter.next_back() {
        acc = function(acc, item);
    }
    acc
}

/// Returns an iterator with all the original items, but in reverse order
pub fn reverse<I: DoubleEndedIterator>(iter: I) -> impl Iterator<Item = I::Item> {
    Reverse { iter }
}

struct Reverse<I> {
    iter: I,
}

impl<I> Iterator for Reverse<I>
where
    I: DoubleEndedIterator,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next_back()
    }
}
```

Wait, I need to double-check the `map` function. The original signature has `map<I, F, U>(_iter: I, _function: F)`. My implementation uses `Map { iter, function }` and the impl has `impl<I, F, U> Iterator for Map<I, F>`. This is fine because U is inferred from F.

But wait, there's a potential issue with the return type `impl Iterator<Item = U>`. The compiler needs to know U. Since `Map<I, F>` implements `Iterator<Item = U>` for the specific U that F produces, and the function returns `impl Iterator<Item = U>`, this should work. The `U` is a type parameter of the function, so it's generic. Good.

Let me reconsider the `append` borrow issue one more time, very carefully, because this is the trickiest.

```rust
fn next(&mut self) -> Option<Self::Item> {
    if let Some(item) = self.a.as_mut().and_then(|a| a.next()) {
        return Some(item);
    }
    self.a = None;
    self.b.as_mut().and_then(|b| b.next())
}
```

Line 1: `self.a.as_mut()` - mutable borrow of `self.a`. Returns `Option<&mut I>`.
Line 1: `.and_then(|a| a.next())` - `and_then` consumes the `Option<&mut I>`, calls closure with `a: &mut I`, returns `Option<I::Item>`. The closure doesn't capture anything (it just uses its argument). So no borrow is captured. The result is `Option<I::Item>` (owned). The mutable borrow of `self.a` ends when `and_then` returns (the temporary `Option<&mut I>` is dropped).

Line 3: `self.a = None` - assignment to `self.a`. No active borrow. OK.

Line 4: `self.b.as_mut().and_then(|b| b.next())` - similar, returns `Option<I::Item>`.

This compiles. 

Actually, hold on. Let me reconsider whether `and_then`'s borrow truly ends. `and_then` is:
```rust
fn and_then<U, F: FnOnce(Option<T>) -> Option<U>>(self, op: F) -> Option<U>
```
`self` here is `Option<&mut I>` by value (moved). So the `Option<&mut I>` is moved into `and_then`. Inside, `op` is called with the `Option<T>` (which is `Option<&mut I>`), producing `Option<U>` = `Option<I::Item>`. The `&mut I` references are temporary and dropped when `and_then` returns. So yes, the borrow ends.

Great, the code is correct.

Now, let me reconsider `filter`. The guard `if self.predicate(&val)` - `val` is bound in the pattern `Some(val)`. `self.predicate(&val)` takes `&val`. The predicate signature is `Fn(&I::Item) -> bool`. So `&val` is `&I::Item`. Good. And we return `Some(val)` which moves `val` out. But wait

Time is up. Stop thinking and write the final answer now.