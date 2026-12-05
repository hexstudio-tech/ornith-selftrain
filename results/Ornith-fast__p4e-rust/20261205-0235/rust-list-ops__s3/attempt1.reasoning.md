Let me implement these list operations in Rust without using existing iterator methods like `map()`, `flatten()`, `filter()`, `count()`, `fold()`, `chain()`, `rev()`. The `next()` and `next_back()` methods are allowed.

The task also suggests creating my own iterator type instead of creating an iterator from a collection (avoiding allocations).

Let me think about how to implement each function.

The key hint is: "See if you can create your own iterator type instead of creating an iterator from a collection." and "The `next()` and `next_back()` methods do not count."

So I should implement custom iterator types that wrap the underlying iterators and delegate to their `next()`/`next_back()` methods.

Let me create custom iterator structs for:
- `append`
- `concat`
- `filter`
- `map`
- `reverse`

And for `length`, `foldl`, `foldr`, I can just use `next()` in a loop.

Let me design each:

### append

```rust
pub struct Append<I, J> {
    a: I,
    b: J,
}

impl<I, J> Iterator for Append<I, J>
where
    I: Iterator,
    J: Iterator<Item = I::Item>,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        match self.a.next() {
            Some(item) => Some(item),
            None => self.b.next(),
        }
    }
}
```

And the function:
```rust
pub fn append<I, J>(_a: I, _b: J) -> impl Iterator<Item = I::Item>
where
    I: Iterator,
    J: Iterator<Item = I::Item>,
{
    Append { a: _a, b: _b }
}
```

### concat

```rust
pub struct Concat<I>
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
            if let Some(current) = &mut self.current {
                if let Some(item) = current.next() {
                    return Some(item);
                }
            }
            match self.outer.next() {
                Some(next_inner) => {
                    self.current = Some(next_inner);
                }
                None => return None,
            }
        }
    }
}
```

### filter

```rust
pub struct Filter<I, F> {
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
            let item = self.iter.next()?;
            if (self.predicate)(&item) {
                return Some(item);
            }
        }
    }
}
```

### length

```rust
pub fn length<I: Iterator>(_iter: I) -> usize {
    let mut count = 0;
    let mut iter = _iter;
    while let Some(_) = iter.next() {
        count += 1;
    }
    count
}
```

### map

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

### foldl

```rust
pub fn foldl<I, F, U>(mut _iter: I, _initial: U, _function: F) -> U
where
    I: Iterator,
    F: Fn(U, I::Item) -> U,
{
    let mut acc = _initial;
    while let Some(item) = _iter.next() {
        acc = _function(acc, item);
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
    let mut acc = _initial;
    while let Some(item) = _iter.next_back() {
        acc = _function(acc, item);
    }
    acc
}
```

### reverse

```rust
pub struct Reverse<I> {
    iter: I,
}

impl<I: DoubleEndedIterator> Iterator for Reverse<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next_back()
    }
}
```

Now let me put it all together. I need to be careful with the struct definitions and generics.

Let me write the complete file.

Actually, let me reconsider the `reverse` function signature. The original has `pub fn reverse<I: DoubleEndedIterator>(_iter: I) -> impl Iterator<Item = I::Item>`.

Let me write everything out.

For the `Concat` struct, I need to make sure the bounds are correct. Let me think about the where clause placement.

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

This should work.

Let me finalize.

Actually, I want to double-check the `filter` function. The predicate takes `&I::Item` and returns `bool`. When I call `self.predicate(&item)`, `item` is `I::Item` (owned), so `&item` is `&I::Item`. Good.

Let me also verify the `map` function. The function takes `I::Item` by value and returns `U`. Good.

Let me write the complete lib.rs.

One thing to note: the original code has comments about `std::iter::from_fn(|| todo!())`. I'll replace those with my implementations.

Let me also make sure I keep the same function signatures.

Here's the complete file:

```rust
/// Yields each item of a and then each item of b
pub fn append<I, J>(_a: I, _b: J) -> impl Iterator<Item = I::Item>
where
    I: Iterator,
    J: Iterator<Item = I::Item>,
{
    Append { a: _a, b: _b }
}

pub struct Append<I, J> {
    a: I,
    b: J,
}

impl<I, J> Iterator for Append<I, J>
where
    I: Iterator,
    J: Iterator<Item = I::Item>,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        match self.a.next() {
            Some(item) => Some(item),
            None => self.b.next(),
        }
    }
}

/// Combines all items in all nested iterators inside into one flattened iterator
pub fn concat<I>(_nested_iter: I) -> impl Iterator<Item = <I::Item as Iterator>::Item>
where
    I: Iterator,
    I::Item: Iterator,
{
    Concat {
        outer: _nested_iter,
        current: None,
    }
}

pub struct Concat<I>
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
            if let Some(current) = &mut self.current {
                if let Some(item) = current.next() {
                    return Some(item);
                }
            }
            match self.outer.next() {
                Some(next_inner) => {
                    self.current = Some(next_inner);
                }
                None => return None,
            }
        }
    }
}

/// Returns an iterator of all items in iter for which `predicate(item)` is true
pub fn filter<I, F>(_iter: I, _predicate: F) -> impl Iterator<Item = I::Item>
where
    I: Iterator,
    F: Fn(&I::Item) -> bool,
{
    Filter {
        iter: _iter,
        predicate: _predicate,
    }
}

pub struct Filter<I, F> {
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
            let item = self.iter.next()?;
            if (self.predicate)(&item) {
                return Some(item);
            }
        }
    }
}

pub fn length<I: Iterator>(_iter: I) -> usize {
    let mut count = 0;
    let mut iter = _iter;
    while iter.next().is_some() {
        count += 1;
    }
    count
}

/// Returns an iterator of the results of applying `function(item)` on all iter items
pub fn map<I, F, U>(_iter: I, _function: F) -> impl Iterator<Item = U>
where
    I: Iterator,
    F: Fn(I::Item) -> U,
{
    Map {
        iter: _iter,
        function: _function,
    }
}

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

pub fn foldl<I, F, U>(mut _iter: I, _initial: U, _function: F) -> U
where
    I: Iterator,
    F: Fn(U, I::Item) -> U,
{
    let mut acc = _initial;
    while let Some(item) = _iter.next() {
        acc = _function(acc, item);
    }
    acc
}

pub fn foldr<I, F, U>(mut _iter: I, _initial: U, _function: F) -> U
where
    I: DoubleEndedIterator,
    F: Fn(U, I::Item) -> U,
{
    let mut acc = _initial;
    while let Some(item) = _iter.next_back() {
        acc = _function(acc, item);
    }
    acc
}

/// Returns an iterator with all the original items, but in reverse order
pub fn reverse<I: DoubleEndedIterator>(_iter: I) -> impl Iterator<Item = I::Item> {
    Reverse { iter: _iter }
}

pub struct Reverse<I> {
    iter: I,
}

impl<I: DoubleEndedIterator> Iterator for Reverse<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next_back()
    }
}
```

This looks complete. Let me double-check all the implementations.

- `append`: iterates through `a` first, then `b`. Correct.
- `concat`: iterates through outer, for each inner iterator yields all its items. Correct.
- `filter`: skips items where predicate is false. Correct.
- `length`: counts items. Correct.
- `map`: applies function to each item. Correct.
- `foldl`: folds from left. Correct.
- `foldr`: folds from right using next_back. Correct.
- `reverse`: yields items from the back. Correct.

All good. No allocations are introduced. Only `next()` and `next_back()` are used.

I didn't change Cargo.toml, so I don't need to include it.

Let me finalize the answer.