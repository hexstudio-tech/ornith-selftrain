use iter_runs::IterRuns;
use std::cell::{Cell, RefCell};
use std::ops::{Add, Sub};

#[test]
fn runs_of_equal_items() {
    assert_eq!([1, 1, 2, 1].into_iter().runs().collect::<Vec<_>>(), vec![(1, 2), (2, 1), (1, 1)]);
    assert_eq!(Vec::<i32>::new().into_iter().runs().next(), None);
    assert_eq!("aaab".chars().runs().map(|(c, n)| format!("{n}{c}")).collect::<String>(), "3a1b");
}

#[derive(Debug)]
struct Word(&'static str, u32); // equal when the text is equal; not Clone
impl PartialEq for Word {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

#[test]
fn runs_keep_the_first_item_and_need_only_partial_eq() {
    let got: Vec<_> = vec![Word("a", 1), Word("a", 2), Word("b", 3)].into_iter().runs().map(|(w, n)| (w.1, n)).collect();
    assert_eq!(got, vec![(1, 2), (3, 1)]);
}

#[test]
fn runs_read_at_most_one_item_ahead() {
    let read = Cell::new(0);
    let mut it = (0..).inspect(|_| read.set(read.get() + 1)).map(|n| n / 3).runs();
    assert_eq!(read.get(), 0);
    assert_eq!(it.next(), Some((0, 3)));
    assert_eq!(read.get(), 4);
    assert_eq!(it.next(), Some((1, 3)));
    assert_eq!(read.get(), 7);
}

#[test]
fn split_when_groups_neighbours() {
    let up: Vec<Vec<i32>> = [1, 2, 5, 3, 4, 0].into_iter().split_when(|a, b| b < a).collect();
    assert_eq!(up, vec![vec![1, 2, 5], vec![3, 4], vec![0]]);
    assert_eq!(std::iter::empty::<i32>().split_when(|_, _| true).count(), 0);
    assert_eq!([7].into_iter().split_when(|_, _| true).collect::<Vec<_>>(), vec![vec![7]]);
}

struct Opaque(i32);

#[test]
fn split_when_has_no_bounds_and_calls_once_per_pair() {
    let seen = RefCell::new(Vec::new());
    let groups: Vec<usize> = (0..5)
        .map(Opaque)
        .split_when(|a, b| {
            seen.borrow_mut().push((a.0, b.0));
            b.0 % 2 == 0
        })
        .map(|g| g.len())
        .collect();
    assert_eq!(groups, vec![2, 2, 1]);
    assert_eq!(*seen.borrow(), vec![(0, 1), (1, 2), (2, 3), (3, 4)]);
}

#[test]
fn split_when_is_lazy_and_accepts_fn_mut() {
    let read = Cell::new(0);
    let mut calls = 0;
    let mut it = (1..).inspect(|_| read.set(read.get() + 1)).split_when(|_, _| {
        calls += 1;
        calls % 2 == 0
    });
    assert_eq!(read.get(), 0);
    assert_eq!(it.next(), Some(vec![1, 2]));
    assert_eq!(read.get(), 3);
    assert_eq!(it.next(), Some(vec![3, 4]));
    assert_eq!(read.get(), 5);
}

#[test]
fn moving_sum_windows() {
    assert_eq!([1, 2, 3, 4].into_iter().moving_sum(2).collect::<Vec<_>>(), vec![3, 5, 7]);
    assert_eq!([1, 2, 3].into_iter().moving_sum(1).collect::<Vec<_>>(), vec![1, 2, 3]);
    assert_eq!([1, 2, 3].into_iter().moving_sum(3).collect::<Vec<_>>(), vec![6]);
    assert_eq!([1, 2, 3].into_iter().moving_sum(4).next(), None);
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Money(i64); // no Default, no Sum
impl Add for Money {
    type Output = Money;
    fn add(self, o: Money) -> Money {
        Money(self.0 + o.0)
    }
}
impl Sub for Money {
    type Output = Money;
    fn sub(self, o: Money) -> Money {
        Money(self.0 - o.0)
    }
}

#[test]
fn moving_sum_on_a_type_without_zero_and_lazy() {
    let read = Cell::new(0);
    let mut it = (1..).map(Money).inspect(|_| read.set(read.get() + 1)).moving_sum(3);
    assert_eq!(read.get(), 0);
    assert_eq!(it.next(), Some(Money(6)));
    assert_eq!(read.get(), 3);
    assert_eq!(it.next(), Some(Money(9)));
    assert_eq!(read.get(), 4);
}

#[test]
#[should_panic(expected = "width must be positive")]
fn moving_sum_of_zero_panics_at_once() {
    let _ = [1, 2].into_iter().moving_sum(0);
}

#[test]
fn works_on_borrowed_items_and_chains() {
    let words = vec![String::from("a"), String::from("a"), String::from("c")];
    assert_eq!(words.iter().runs().collect::<Vec<_>>(), vec![(&words[0], 2), (&words[2], 1)]);
    assert_eq!([1, 1, 5, 5, 5].iter().runs().map(|(_, n)| n as i32).moving_sum(2).collect::<Vec<_>>(), vec![5]);
}
