use std::marker::PhantomData;

/// A Matcher is a single rule of fizzbuzz: given a function on T, should
/// a word be substituted in? If yes, which word?
///
/// The predicate is fully generic over any `Fn(&T) -> bool`, so `T` itself
/// requires no trait bounds. This is what lets the same machinery operate on
/// steadily-increasing integers as well as, say, the Collatz sequence.
pub struct Matcher<T, F> {
    predicate: F,
    subs: String,
    _marker: PhantomData<T>,
}

impl<T, F> Matcher<T, F>
where
    F: Fn(&T) -> bool,
{
    pub fn new(matcher: F, subs: impl AsRef<str>) -> Matcher<T, F> {
        Matcher {
            predicate: matcher,
            subs: subs.as_ref().to_owned(),
            _marker: PhantomData,
        }
    }

    /// Returns `true` if this rule applies to the given value.
    fn is_match(&self, value: &T) -> bool {
        (self.predicate)(value)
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
    matchers: Vec<Matcher<T, dyn Fn(&T) -> bool>>,
    _marker: PhantomData<T>,
}

impl<T> Fizzy<T> {
    pub fn new() -> Self {
        Fizzy {
            matchers: Vec::new(),
            _marker: PhantomData,
        }
    }

    // feel free to change the signature to `mut self` if you like
    #[must_use]
    pub fn add_matcher(self, matcher: Matcher<T>) -> Self {
        let Matcher {
            predicate,
            subs,
            _marker,
        } = matcher;

        self.matchers.push(Matcher {
            predicate,
            subs,
            _marker,
        });

        self
    }

    /// map this fizzy onto every element of an iterator, returning a new iterator
    pub fn apply<I>(self, iter: I) -> impl Iterator<Item = String>
    where
        I: Iterator<Item = T>,
    {
        let matchers = self.matchers;
        iter.map(move |value| {
            let mut result = String::new();
            for matcher in &matchers {
                if matcher.is_match(&value) {
                    result.push_str(&matcher.subs);
                }
            }
            if result.is_empty() {
                value.to_string()
            } else {
                result
            }
        })
    }
}

/// convenience function: return a Fizzy which applies the standard fizz-buzz rules
pub fn fizz_buzz<T>() -> Fizzy<T> {
    Fizzy::<T>::new()
        .add_matcher(Matcher::new(|x: &T| is_divisible_by(x, 3), "fizz"))
        .add_matcher(Matcher::new(|x: &T| is_divisible_by(x, 5), "buzz"))
}

/// Standard divisibility helper used by [`fizz_buzz`].
///
/// `T` is bounded here (not in the generic machinery) because this helper is
/// only ever used for the conventional rules.
fn is_divisible_by<T: std::ops::Rem<Output = T> + PartialEq + From<u8>>(
    value: &T,
    divisor: u8,
) -> bool {
    *value % T::from(divisor) == T::from(0)
}
