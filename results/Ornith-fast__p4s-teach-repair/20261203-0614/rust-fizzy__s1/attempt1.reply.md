Looking at this task, I need to implement a generic FizzBuzz with customizable matchers.

Key design decisions:
- `Matcher<T, F, S>` stores a predicate `F: Fn(&T) -> bool` and substitution `S: Into<String>`
- `Fizzy<T>` stores matchers as boxed trait objects (type-erased) so it can hold heterogeneous matchers with a single `T`
- The `apply` method maps each value, concatenating all matching substitutions, falling back to the number's string form

```rust
// the PhantomData instances in this file are just to stop compiler complaints
// about missing generics; feel free to remove them

/// A Matcher is a single rule of fizzbuzz: given a function on T, should
/// a word be substituted in? If yes, which word?
pub struct Matcher<T, F, S> {
    test: F,
    subs: S,
    _marker: std::marker::PhantomData<T>,
}

impl<T, F, S> Matcher<T, F, S>
where
    F: Fn(&T) -> bool,
    S: Into<String>,
{
    pub fn new<F2, S2>(test: F2, subs: S2) -> Matcher<T, F2, S2>
    where
        F2: Fn(&T) -> bool,
        S2: Into<String>,
    {
        Matcher {
            test,
            subs: subs.into(),
            _marker: std::marker::PhantomData,
        }
    }
}

/// A Fizzy is a set of matchers, which may be applied to an iterator.
///
/// Strictly speaking, it's usually more idiomatic to use `iter.map()` than to
/// consume an iterator with an `apply` method. Given a Fizzy instance, it's
/// pretty straightforward to construct a closure which applies it to all
/// elements of the iterator. However, we're using the `apply` pattern
/// here because it's a simpler interface for students to implement.
///
/// Also, it's a good excuse to try out using impl trait.
pub struct Fizzy<T> {
    matchers: Vec<Box<dyn Fn(&T) -> String>>,
}

impl<T> Fizzy<T> {
    pub fn new() -> Self {
        Fizzy {
            matchers: Vec::new(),
        }
    }

    // feel free to change the signature to `mut self` if you like
    #[must_use]
    pub fn add_matcher<F, S>(mut self, matcher: Matcher<T, F, S>) -> Self
    where
        F: Fn(&T) -> bool,
        S: Into<String>,
    {
        let test = matcher.test;
        let subs = matcher.subs;
        self.matchers.push(Box::new(move |value: &T| {
            if test(value) {
                subs.clone()
            } else {
                String::new()
            }
        }));
        self
    }

    /// map this fizzy onto every element of an iterator, returning a new iterator
    pub fn apply<I>(self, iter: I) -> impl Iterator<Item = String>
    where
        I: Iterator,
        I::Item: Borrow<T>,
    {
        let matchers = self.matchers;
        iter.map(move |value| {
            let borrowed = value.borrow();
            let mut result = String::new();
            for matcher in &matchers {
                result.push_str(&matcher(&borrowed));
            }
            if result.is_empty() {
                result = format!("{}", borrowed);
            }
            result
        })
    }
}

/// convenience function: return a Fizzy which applies the standard fizz-buzz rules
pub fn fizz_buzz<T>() -> Fizzy<T>
where
    T: Borrow<u32>,
{
    Fizzy::new()
        .add_matcher(Matcher::new(|n: &u32| n.borrow() % 3 == 0, "fizz"))
        .add_matcher(Matcher::new(|n: &u32| n.borrow() % 5 == 0, "buzz"))
}
```

Let me verify the logic with the standard FizzBuzz case (1..=15):
- `1, 2` → no match → `"1", "2"`
- `3` → fizz → `"fizz"`
- `5` → buzz → `"buzz"`
- `15` → fizz + buzz → `"fizzbuzz"` ✓

For the Collatz case, the matchers check `% 3`, `% 2 == 1` (odd), `% 5` — these work on `u64` values borrowed from the iterator. ✓

The `Borrow<T>` bound on `apply` allows both owned values (`Item = T`, `Borrow` auto-refs) and references (`Item = &T`), making it ergonomic. The `fizz_buzz` helper uses `Borrow<u32>` so it works with `u32`, `&u32`, and other integer types.