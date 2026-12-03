use interval_set::IntervalSet;

fn set(r: &[(i64, i64)]) -> IntervalSet {
    IntervalSet::from_ranges(r)
}

#[test]
fn merges_overlapping_touching_and_unsorted() {
    assert_eq!(set(&[(6, 9), (1, 3), (3, 5), (8, 12), (2, 4)]).ranges(), vec![(1, 5), (6, 12)]);
}

#[test]
fn a_range_inside_another_does_not_shorten_it() {
    assert_eq!(set(&[(0, 10), (2, 3), (9, 11)]).ranges(), vec![(0, 11)]);
}

#[test]
fn empty_and_reversed_ranges_are_ignored() {
    assert_eq!(set(&[(4, 4), (9, 2)]).ranges(), vec![]);
    assert_eq!(set(&[(4, 4), (9, 2)]), IntervalSet::default());
}

#[test]
fn contains_is_half_open() {
    let s = set(&[(-2, 1), (5, 6)]);
    let got: Vec<i64> = (-4..8).filter(|&x| s.contains(x)).collect();
    assert_eq!(got, vec![-2, -1, 0, 5]);
}

#[test]
fn count_of_the_largest_range() {
    assert_eq!(set(&[(i64::MIN, i64::MAX)]).count(), u64::MAX);
    assert_eq!(set(&[(1, 4), (6, 9)]).count(), 6);
    assert_eq!(IntervalSet::default().count(), 0);
}

#[test]
fn union_keeps_operands_usable() {
    let (a, b) = (set(&[(1, 3)]), set(&[(3, 4), (8, 9)]));
    assert_eq!(&a | &b, set(&[(1, 4), (8, 9)]));
    assert_eq!(a.ranges(), vec![(1, 3)]);
    assert_eq!(b.count(), 2);
}

#[test]
fn intersection() {
    let (a, b) = (set(&[(0, 5), (10, 20)]), set(&[(3, 12), (15, 16), (19, 30)]));
    assert_eq!((&a & &b).ranges(), vec![(3, 5), (10, 12), (15, 16), (19, 20)]);
    assert_eq!(&a & &IntervalSet::default(), IntervalSet::default());
}

#[test]
fn difference() {
    let a = set(&[(0, 10), (20, 30)]);
    assert_eq!((&a - &set(&[(2, 4), (6, 22), (29, 40)])).ranges(), vec![(0, 2), (4, 6), (22, 29)]);
    assert_eq!(&a - &a, IntervalSet::default());
    assert_eq!(&a - &set(&[(12, 15)]), a);
}

#[test]
fn operators_agree_with_contains() {
    let (a, b) = (set(&[(0, 4), (7, 9), (11, 18)]), set(&[(3, 8), (9, 12), (14, 15)]));
    let (u, i, d) = (&a | &b, &a & &b, &a - &b);
    for x in -2..20 {
        assert_eq!(u.contains(x), a.contains(x) || b.contains(x), "union {x}");
        assert_eq!(i.contains(x), a.contains(x) && b.contains(x), "intersection {x}");
        assert_eq!(d.contains(x), a.contains(x) && !b.contains(x), "difference {x}");
    }
}

#[test]
fn collect_clone_and_print() {
    let s: IntervalSet = vec![(6, 9), (1, 4)].into_iter().collect();
    assert_eq!(s.clone().to_string(), "{[1, 4), [6, 9)}");
    assert_eq!(IntervalSet::default().to_string(), "{}");
    assert!(!format!("{s:?}").is_empty());
}
