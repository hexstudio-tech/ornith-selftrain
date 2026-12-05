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
        F: Fn(T) -> bool + 'static,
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
        T: fmt::Display + Copy,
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
    T: Rem<Output = T> + PartialEq + fmt::Display + From<u8> + Copy + 'static,
{
    let three: T = 3u8.into();
    let five: T = 5u8.into();
    let zero: T = 0u8.into();
    Fizzy::new()
        .add_matcher(Matcher::new(move |n: T| n % three == zero, "fizz"))
        .add_matcher(Matcher::new(move |n: T| n % five == zero, "buzz"))
}
