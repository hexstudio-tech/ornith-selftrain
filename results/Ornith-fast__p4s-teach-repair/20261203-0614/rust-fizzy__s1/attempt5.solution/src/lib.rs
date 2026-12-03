// the PhantomData instances in this file are just to stop compiler complaints
// about missing generics; feel free to remove them

/// A Matcher is a single rule of fizzbuzz: given a function on T, should
/// a word be substituted in? If yes, which word?
pub struct Matcher<T, F> {
    test: F,
    subs: String,
    _marker: std::marker::PhantomData<T>,
}

impl<T, F> Matcher<T, F>
where
    F: Fn(&T) -> bool + 'static,
{
    pub fn new<S>(test: F, subs: S) -> Matcher<T, F>
    where
        S: Into<String>,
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
    pub fn add_matcher<F>(mut self, matcher: Matcher<T, F>) -> Self
    where
        F: Fn(&T) -> bool + 'static,
    {
        let Matcher { test, subs, .. } = matcher;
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
        I: Iterator<Item = T>,
        T: std::fmt::Display,
    {
        let matchers = self.matchers;
        iter.map(move |value| {
            let mut result = String::new();
            for matcher in &matchers {
                result.push_str(&matcher(&value));
            }
            if result.is_empty() {
                result = format!("{}", value);
            }
            result
        })
    }
}

/// convenience function: return a Fizzy which applies the standard fizz-buzz rules
pub fn fizz_buzz<T>() -> Fizzy<T>
where
    T: std::ops::Rem<Output = T> + PartialEq + Copy + std::fmt::Display + From<u8>,
{
    let three = T::from(3u8);
    let five = T::from(5u8);
    let zero = T::from(0u8);
    Fizzy::new()
        .add_matcher(Matcher::new(move |n: &T| *n % three == zero, "fizz"))
        .add_matcher(Matcher::new(move |n: &T| *n % five == zero, "buzz"))
}
