use rate_limiter::{Clock, Denied, Limiter};
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Default)]
struct Fake(Rc<Cell<u64>>);

impl Fake {
    fn at(&self, ms: u64) {
        self.0.set(ms);
    }
}

impl Clock for Fake {
    fn now_ms(&self) -> u64 {
        self.0.get()
    }
}

fn limiter(capacity: u64, per_second: u64) -> (Fake, Limiter<Fake>) {
    let clock = Fake::default();
    clock.at(1_000_000);
    (clock.clone(), Limiter::new(clock, capacity, per_second))
}

#[test]
fn starts_full_and_empties() {
    let (_, mut l) = limiter(3, 1);
    assert_eq!(l.tokens("a"), 3);
    assert_eq!(l.buckets(), 0);
    assert_eq!(l.try_acquire("a", 2), Ok(()));
    assert_eq!(l.try_acquire("a", 1), Ok(()));
    assert_eq!(l.try_acquire("a", 1), Err(Denied::RetryAfter(1000)));
    assert_eq!(l.tokens("a"), 0);
    assert_eq!(l.buckets(), 1);
}

#[test]
fn keys_have_separate_buckets() {
    let (_, mut l) = limiter(1, 1);
    assert_eq!(l.try_acquire("a", 1), Ok(()));
    assert_eq!(l.try_acquire("b", 1), Ok(()));
    assert!(l.try_acquire("a", 1).is_err());
    assert_eq!(l.buckets(), 2);
}

#[test]
fn refill_over_time_up_to_capacity() {
    let (clock, mut l) = limiter(5, 2);
    l.try_acquire("k", 5).unwrap();
    clock.at(1_000_499);
    assert_eq!(l.tokens("k"), 0);
    clock.at(1_000_500);
    assert_eq!(l.tokens("k"), 1);
    clock.at(1_001_000);
    assert_eq!(l.tokens("k"), 2);
    clock.at(1_100_000);
    assert_eq!(l.tokens("k"), 5);
    assert_eq!(l.try_acquire("k", 5), Ok(()));
}

#[test]
fn fractions_add_up() {
    let (clock, mut l) = limiter(10, 3);
    l.try_acquire("k", 10).unwrap();
    for t in 1..=3 {
        clock.at(1_000_000 + t * 111);
        assert!(l.try_acquire("k", 1).is_err());
    }
    clock.at(1_000_000 + 334);
    assert_eq!(l.try_acquire("k", 1), Ok(()));
    assert_eq!(l.try_acquire("k", 1), Err(Denied::RetryAfter(333)));
}

#[test]
fn retry_after_is_rounded_up() {
    let (clock, mut l) = limiter(10, 3);
    l.try_acquire("k", 10).unwrap();
    assert_eq!(l.try_acquire("k", 1), Err(Denied::RetryAfter(334)));
    assert_eq!(l.try_acquire("k", 2), Err(Denied::RetryAfter(667)));
    clock.at(1_000_000 + 667);
    assert_eq!(l.try_acquire("k", 2), Ok(()));
    let (_, mut fast) = limiter(1, 1000);
    fast.try_acquire("k", 1).unwrap();
    assert_eq!(fast.try_acquire("k", 1), Err(Denied::RetryAfter(1)));
}

#[test]
fn too_many_does_not_touch_the_bucket() {
    let (_, mut l) = limiter(4, 1);
    assert_eq!(l.try_acquire("k", 5), Err(Denied::TooMany));
    assert_eq!(l.buckets(), 0);
    assert_eq!(l.try_acquire("k", 4), Ok(()));
    assert_eq!(l.try_acquire("k", 5), Err(Denied::TooMany));
    assert_eq!(l.try_acquire("k", 0), Ok(()));
}

#[test]
fn a_denied_request_takes_nothing() {
    let (clock, mut l) = limiter(4, 1);
    l.try_acquire("k", 3).unwrap();
    assert_eq!(l.try_acquire("k", 2), Err(Denied::RetryAfter(1000)));
    clock.at(1_001_000);
    assert_eq!(l.try_acquire("k", 2), Ok(()));
}

#[test]
fn the_clock_going_back() {
    let (clock, mut l) = limiter(2, 1);
    l.try_acquire("k", 2).unwrap();
    clock.at(500_000);
    assert_eq!(l.tokens("k"), 0);
    assert_eq!(l.try_acquire("k", 1), Err(Denied::RetryAfter(1000)));
    clock.at(1_001_000);
    assert_eq!(l.try_acquire("k", 1), Ok(()));
}

#[test]
fn forget_only_the_full_buckets() {
    let (clock, mut l) = limiter(2, 1);
    l.try_acquire("a", 1).unwrap();
    l.try_acquire("b", 2).unwrap();
    l.try_acquire("c", 0).unwrap();
    assert_eq!(l.buckets(), 3);
    clock.at(1_001_000);
    l.forget_full();
    assert_eq!(l.buckets(), 1);
    assert_eq!(l.tokens("b"), 1);
    assert_eq!(l.tokens("a"), 2);
}

#[test]
fn large_rates_and_long_waits() {
    let (clock, mut l) = limiter(1_000_000, 1_000_000);
    l.try_acquire("k", 1_000_000).unwrap();
    clock.at(u64::MAX / 2);
    assert_eq!(l.tokens("k"), 1_000_000);
    assert_eq!(l.try_acquire("k", 1_000_000), Ok(()));
}
