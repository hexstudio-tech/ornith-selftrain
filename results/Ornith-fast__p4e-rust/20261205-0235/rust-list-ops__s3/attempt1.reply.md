Looking at this task, I need to implement list operations using custom iterator types that wrap underlying iterators and delegate to their `next()`/`next_back()` methods, avoiding allocations and built-in iterator methods.

src/lib.rs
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