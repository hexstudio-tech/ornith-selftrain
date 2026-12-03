// the PhantomData instances in this file are just to stop compiler complaints
// about missing generics; feel free to remove them

use std::marker::PhantomData;

/// A Matcher is a single rule of fizzbuzz: given a function on T, should
/// a word be substituted in? If yes, which word?
pub struct Matcher<T> {
    matcher: Box<dyn Fn(&T) -> bool>,
    subs: String,
    _pd: PhantomData<T>,
}

impl<T> Matcher<T> {
    pub fn new<F, S>(matcher: F, subs: S) -> Matcher<T>
    where
        F: Fn(&T) -> bool + 'static,
        S: Into<String>,
    {
        Matcher {
            matcher: Box::new(matcher),
            subs: subs.into(),
            _pd: PhantomData,
        }
    }

    /// Does this matcher fire for the given value?
    pub fn matches(&self, t: &T) -> bool {
        (self.matcher)(t)
    }

    /// The word to substitute in when this matcher fires.
    pub fn subs(&self) -> &str {
        &self.subs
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
    _pd: PhantomData<T>,
}

impl<T> Fizzy<T> {
    pub fn new() -> Self {
        Fizzy {
            matchers: Vec::new(),
            _pd: PhantomData,
        }
    }

    // feel free to change the signature to `mut self` if you like
    #[must_use]
    pub fn add_matcher(mut self, matcher: Matcher<T>) -> Self {
        self.matchers.push(matcher);
        self
    }

    /// map this fizzy onto every element of an iterator, returning a new iterator
    pub fn apply<I>(self, iter: I) -> impl Iterator<Item = String>
    where
        I: Iterator,
        I::Item: std::fmt::Display,
    {
        self.matchers.into_iter().fold(
            iter,
            |acc, matcher| {
                acc.map(move |item| {
                    let mut result = String::new();
                    for m in &self.matchers {
                        if m.matches(&item) {
                            result.push_str(m.subs());
                        }
                    }
                    if result.is_empty() {
                        item.to_string()
                    } else {
                        result
                    }
                })
            },
        )
    }
}

/// convenience function: return a Fizzy which applies the standard fizz-buzz rules
pub fn fizz_buzz<T>() -> Fizzy<T>
where
    T: std::ops::Rem<Output = T> + PartialEq + From<u8> + Copy,
{
    fn div_by_three<T>(n: &T) -> bool
    where
        T: std::ops::Rem<Output = T> + PartialEq + From<u8> + Copy,
    {
        let three: T = 3u8.into();
        *n % three == T::from(0u8)
    }

    fn div_by_five<T>(n: &T) -> bool
    where
        T: std::ops::Rem<Output = T> + PartialEq + From<u8> + Copy,
    {
        let five: T = 5u8.into();
        *n % five == T::from(0u8)
    }

    Fizzy::new()
        .add_matcher(Matcher::new(div_by_three, "fizz"))
        .add_matcher(Matcher::new(div_by_five, "buzz"))
}
