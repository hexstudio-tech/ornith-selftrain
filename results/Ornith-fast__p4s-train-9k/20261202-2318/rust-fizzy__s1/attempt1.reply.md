Looking at this task, I need to implement a generic FizzBuzz with customizable matchers. Let me analyze the design:

- `Matcher<T>` stores a predicate `Fn(T) -> bool` and a substitution string
- `Fizzy<T>` holds a `Vec<Matcher<T>>` and applies them in order
- `apply` collects matching words, falling back to the number's display
- `fizz_buzz` needs `Rem`/`PartialEq` for divisibility and `Display` for output

The key subtlety is that the standard matchers need to construct divisor constants generically. Using `From<u32>` handles construction, and each closure captures only its own divisor (the zero comparison uses `T::default()` so no shared-capture issues).

src/lib.rs
```rust
use std::fmt;
use std::marker::PhantomData;
use std::ops::Rem;

/// A Matcher is a single rule of fizzbuzz: given a function on T, should
/// a word be substituted in? If yes, which word?
pub struct Matcher<T> {
    matches: Box<dyn Fn(T) -> bool>,
    subs: String,
    _phantom: PhantomData<T>,
}

impl<T> Matcher<T> {
    pub fn new<F, S>(matcher: F, subs: S) -> Matcher<T>
    where
        F: Fn(T) -> bool,
        S: Into<String>,
    {
        Matcher {
            matches: Box::new(matcher),
            subs: subs.into(),
            _phantom: PhantomData,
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
    matchers: Vec<Matcher<T>>,
    _phantom: PhantomData<T>,
}

impl<T> Fizzy<T> {
    pub fn new() -> Self {
        Fizzy {
            matchers: Vec::new(),
            _phantom: PhantomData,
        }
    }

    // feel free to change the signature to `mut self` if you like
    #[must_use]
    pub fn add_matcher(self, matcher: Matcher<T>) -> Self {
        let mut matchers = self.matchers;
        matchers.push(matcher);
        Fizzy {
            matchers,
            _phantom: PhantomData,
        }
    }

    /// map this fizzy onto every element of an iterator, returning a new iterator
    pub fn apply<I>(self, iter: I) -> impl Iterator<Item = String>
    where
        I: IntoIterator<Item = T>,
        T: fmt::Display,
    {
        let matchers = self.matchers;
        iter.into_iter().map(move |n| {
            let mut result = String::new();
            for matcher in &matchers {
                if (matcher.matches)(n) {
                    result.push_str(&matcher.subs);
                }
            }
            if result.is_empty() {
                result.push_str(&n.to_string());
            }
            result
        })
    }
}

/// convenience function: return a Fizzy which applies the standard fizz-buzz rules
pub fn fizz_buzz<T>() -> Fizzy<T>
where
    T: Rem<Output = T> + PartialEq + fmt::Display + From<u32>,
{
    let three = 3u32.into();
    let five = 5u32.into();
    Fizzy::new()
        .add_matcher(Matcher::new(move |n: T| n % three == T::default(), "fizz"))
        .add_matcher(Matcher::new(move |n: T| n % five == T::default(), "buzz"))
}
```

Cargo.toml
```toml
[package]
name = "fizzy"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]

[lints.clippy]
new_without_default = "allow"
```