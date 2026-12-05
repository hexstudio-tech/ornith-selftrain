use bit_set::BitSet;

fn set(v: &[usize]) -> BitSet {
    v.iter().copied().collect()
}

fn values(s: &BitSet) -> Vec<usize> {
    s.iter().collect()
}

#[test]
fn insert_remove_contains() {
    let mut s = BitSet::new();
    assert!(s.is_empty());
    assert!(s.insert(3));
    assert!(!s.insert(3));
    assert!(s.insert(64));
    assert!(s.insert(1000));
    assert!(s.contains(64) && s.contains(1000) && !s.contains(63) && !s.contains(5000));
    assert_eq!(s.len(), 3);
    assert!(s.remove(64));
    assert!(!s.remove(64));
    assert!(!s.remove(100_000));
    assert_eq!(values(&s), [3, 1000]);
    assert!(BitSet::default().is_empty());
}

#[test]
fn word_edges() {
    let s = set(&[0, 63, 64, 127, 128, 191]);
    assert_eq!(values(&s), [0, 63, 64, 127, 128, 191]);
    assert_eq!(s.len(), 6);
    assert_eq!((s.min(), s.max()), (Some(0), Some(191)));
    assert_eq!((BitSet::new().min(), BitSet::new().max()), (None, None));
}

#[test]
fn empty_after_removing_everything() {
    let mut s = set(&[5, 700]);
    s.remove(700);
    s.remove(5);
    assert!(s.is_empty());
    assert_eq!(s.len(), 0);
    assert_eq!(s.max(), None);
    assert_eq!(s, BitSet::new());
}

#[test]
fn equality_ignores_history() {
    let mut a = set(&[1, 2]);
    a.insert(10_000);
    a.remove(10_000);
    assert_eq!(a, set(&[2, 1]));
    assert_ne!(a, set(&[1]));
    assert_ne!(set(&[1]), set(&[1, 640]));
    assert_eq!(a.clone(), a);
}

#[test]
fn for_loops_extend_and_debug() {
    let mut s = set(&[9, 2]);
    s.extend([70, 2, 0]);
    let mut seen = vec![];
    for n in &s {
        seen.push(n);
    }
    assert_eq!(seen, [0, 2, 9, 70]);
    assert_eq!(format!("{s:?}"), "{0, 2, 9, 70}");
    assert_eq!(format!("{:?}", BitSet::new()), "{}");
}

#[test]
fn operators_on_references() {
    let a = set(&[1, 2, 3, 200]);
    let b = set(&[2, 3, 4]);
    assert_eq!(values(&(&a | &b)), [1, 2, 3, 4, 200]);
    assert_eq!(values(&(&a & &b)), [2, 3]);
    assert_eq!(values(&(&a - &b)), [1, 200]);
    assert_eq!(values(&(&b - &a)), [4]);
    assert_eq!(values(&(&a ^ &b)), [1, 4, 200]);
    assert_eq!(&b & &set(&[900]), BitSet::new());
    assert_eq!((a.len(), b.len()), (4, 3));
}

#[test]
fn assigning_operators() {
    let b = set(&[2, 3, 4]);
    let mut a = set(&[1, 2, 3, 200]);
    a |= &b;
    assert_eq!(values(&a), [1, 2, 3, 4, 200]);
    a &= &set(&[1, 4, 200, 300]);
    assert_eq!(values(&a), [1, 4, 200]);
    a -= &set(&[200]);
    assert_eq!(values(&a), [1, 4]);
    assert_eq!(a.max(), Some(4));
    a ^= &set(&[4, 5]);
    assert_eq!(values(&a), [1, 5]);
}

#[test]
fn subsets() {
    assert!(set(&[1, 2]).is_subset(&set(&[1, 2, 3])));
    assert!(!set(&[1, 2, 300]).is_subset(&set(&[1, 2, 3])));
    assert!(BitSet::new().is_subset(&BitSet::new()));
    assert!(set(&[5]).is_subset(&set(&[5])));
    let mut shrunk = set(&[5, 900]);
    shrunk.remove(900);
    assert!(shrunk.is_subset(&set(&[5])));
}
