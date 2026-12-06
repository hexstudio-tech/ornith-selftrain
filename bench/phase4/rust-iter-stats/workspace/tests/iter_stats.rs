use iter_stats::Stats;

#[test]
fn mean_and_variance() {
    assert_eq!([2, 4, 4, 4, 5, 5, 7, 9].iter().copied().mean(), Some(5.0));
    assert_eq!([2, 4, 4, 4, 5, 5, 7, 9].into_iter().variance(), Some(4.0));
    assert_eq!(vec![1.5f32, 2.5].into_iter().mean(), Some(2.0));
    assert_eq!((1u32..=4).mean(), Some(2.5));
    assert_eq!(Vec::<f64>::new().into_iter().mean(), None);
    assert_eq!(std::iter::empty::<i32>().variance(), None);
}

#[test]
fn min_max_first_wins() {
    assert_eq!([3, 1, 4, 1, 5].iter().min_max(), Some((&1, &5)));
    assert_eq!(["b", "a", "c"].into_iter().min_max(), Some(("a", "c")));
    assert_eq!(std::iter::once(7).min_max(), Some((7, 7)));
    assert_eq!(std::iter::empty::<u8>().min_max(), None);
    let v = [(1, 'x'), (0, 'a'), (2, 'p'), (0, 'b'), (2, 'q')];
    let by_key: Vec<Key> = v.iter().map(|&(k, c)| Key(k, c)).collect();
    let (lo, hi) = by_key.into_iter().min_max().unwrap();
    assert_eq!((lo.1, hi.1), ('a', 'p'));
}

#[derive(Clone, Debug)]
struct Key(i32, char);
impl PartialEq for Key {
    fn eq(&self, o: &Key) -> bool {
        self.0 == o.0
    }
}
impl PartialOrd for Key {
    fn partial_cmp(&self, o: &Key) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(&o.0)
    }
}

#[test]
fn mode_tie_goes_to_first_reaching_the_count() {
    assert_eq!("abracadabra".chars().mode(), Some('a'));
    assert_eq!([1, 2, 2, 1].into_iter().mode(), Some(2));
    assert_eq!(["x", "y"].into_iter().mode(), Some("x"));
    assert_eq!(std::iter::empty::<i32>().mode(), None);
}

#[test]
fn runs_is_lazy() {
    let r: Vec<(i32, usize)> = [1, 1, 2, 1, 3, 3, 3].into_iter().runs().collect();
    assert_eq!(r, vec![(1, 2), (2, 1), (1, 1), (3, 3)]);
    let endless = (0..).map(|i| i / 3);
    let first: Vec<(i32, usize)> = endless.runs().take(3).collect();
    assert_eq!(first, vec![(0, 3), (1, 3), (2, 3)]);
    assert_eq!("".chars().runs().count(), 0);
    let words: Vec<(String, usize)> = vec!["a".to_string(), "a".to_string()].into_iter().runs().collect();
    assert_eq!(words, vec![("a".to_string(), 2)]);
}

#[test]
fn top_k() {
    assert_eq!([5, 1, 9, 3, 9, 7].into_iter().top_k(3), vec![9, 9, 7]);
    assert_eq!([2, 1].into_iter().top_k(5), vec![2, 1]);
    assert_eq!([2, 1].into_iter().top_k(0), Vec::<i32>::new());
    assert_eq!((0..1_000_000).top_k(2), vec![999_999, 999_998]);
}

#[test]
fn histogram() {
    assert_eq!([0.5, 1.0, 1.5, 9.9, -0.1].into_iter().histogram(1.0), vec![(-1.0, 1), (0.0, 1), (1.0, 2), (9.0, 1)]);
    assert_eq!([10, 12, 25].into_iter().histogram(10.0), vec![(10.0, 2), (20.0, 1)]);
    assert_eq!(std::iter::empty::<f64>().histogram(2.0), vec![]);
}

#[test]
#[should_panic(expected = "width must be positive")]
fn histogram_width_must_be_positive() {
    let _ = [1.0].into_iter().histogram(0.0);
}
