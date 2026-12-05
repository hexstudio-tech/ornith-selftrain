Looking at this exercise, I need to implement list operations using custom iterator types (avoiding iterator methods and allocations). Let me implement each one carefully.

src/lib.rs
```rust
/// Yields each item of a and then each item of b
pub fn append<I, J>(a: I, b: J) -> impl Iterator<Item = I::Item>
where
    I: Iterator,
    J: Iterator<Item = I::Item>,
{
    Append {
        a: Some(a),
        b,
    }
}

pub struct Append<I, J> {
    a: Option<I>,
    b: J,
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
        }
        self.a = None;
        self.b.next()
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
            if let Some(inner) = self.current.as_mut() {
                if let Some(item) = inner.next() {
                    return Some(item);
                }
            }
            match self.outer.next() {
                Some(next_inner) => self.current = next_inner,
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
            if self.predicate(&item) {
                return Some(item);
            }
        }
    }
}

pub fn length<I: Iterator>(iter: I) -> usize {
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

Cargo.toml
```toml
[package]
name = "list_ops"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```

I implemented each operation using custom iterator structs that lazily delegate to the underlying iterators via `next()`/`next_back()` only—no iterator combinator methods, no extra allocations.

Key points:
- **`append`**: holds an `Option<I>` so it can switch to `b` once `a` is exhausted.
- **`concat`**: lazily pulls the next inner iterator from the outer one when the current inner is exhausted; correctly returns `None` when the outer is drained (avoiding an infinite loop).
- **`filter`/`map`**: standard lazy adapters.
- **`length`**: counts via `next()`.
- **`foldl`**: folds left using `next()`.
- **`foldr`**: folds right using `next_back()`, preserving the same `f(accumulator, item)` argument order as `foldl` but processing items from the end.
- **`reverse`**: simply delegates `next()` to `next_back()`.