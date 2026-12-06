use ring_buffer::Ring;

fn ring(cap: usize, xs: &[i32]) -> Ring<i32> {
    let mut r = Ring::with_capacity(cap);
    for &x in xs {
        r.push(x);
    }
    r
}

#[test]
fn push_and_pop_in_order() {
    let mut r = Ring::with_capacity(3);
    assert!(r.is_empty());
    assert_eq!(r.push(1), None);
    assert_eq!(r.push(2), None);
    assert_eq!((r.len(), r.capacity(), r.is_full()), (2, 3, false));
    assert_eq!(r.pop(), Some(1));
    assert_eq!(r.pop(), Some(2));
    assert_eq!(r.pop(), None);
}

#[test]
fn full_ring_overwrites_the_oldest() {
    let mut r = ring(3, &[1, 2, 3]);
    assert!(r.is_full());
    assert_eq!(r.push(4), Some(1));
    assert_eq!(r.push(5), Some(2));
    assert_eq!(r.iter().copied().collect::<Vec<_>>(), vec![3, 4, 5]);
    assert_eq!((r.peek(), r.peek_back()), (Some(&3), Some(&5)));
}

#[test]
fn indexing_from_the_oldest() {
    let mut r = ring(3, &[1, 2, 3, 4]);
    assert_eq!((r[0], r[1], r[2]), (2, 3, 4));
    r[1] = 30;
    assert_eq!(r.get(1), Some(&30));
    assert_eq!(r.get(3), None);
}

#[test]
#[should_panic]
fn index_past_len_panics() {
    let r = ring(4, &[1, 2]);
    let _ = r[2];
}

#[test]
#[should_panic(expected = "capacity must be positive")]
fn zero_capacity_panics() {
    let _ = Ring::<i32>::with_capacity(0);
}

#[test]
fn iterators() {
    let mut r = ring(4, &[1, 2, 3, 4, 5, 6]);
    assert_eq!(r.iter().len(), 4);
    assert_eq!(r.iter().rev().copied().collect::<Vec<_>>(), vec![6, 5, 4, 3]);
    let mut it = r.iter();
    assert_eq!((it.next(), it.next_back(), it.len()), (Some(&3), Some(&6), 2));
    for x in &mut r {
        *x *= 10;
    }
    let mut seen = vec![];
    for x in &r {
        seen.push(*x);
    }
    assert_eq!(seen, vec![30, 40, 50, 60]);
    assert_eq!(r.into_iter().collect::<Vec<_>>(), vec![30, 40, 50, 60]);
}

#[test]
fn owned_values_are_not_cloned() {
    let mut r: Ring<String> = Ring::with_capacity(2);
    r.push("a".to_string());
    r.push("b".to_string());
    assert_eq!(r.push("c".to_string()), Some("a".to_string()));
    let v: Vec<String> = r.into_iter().collect();
    assert_eq!(v, ["b", "c"]);
}

#[test]
fn clear_clone_debug_eq() {
    let r = ring(3, &[1, 2, 3, 4]);
    let s = ring(3, &[2, 3, 4]);
    assert_eq!(r, s);
    assert_ne!(r, ring(4, &[2, 3, 4]));
    assert_ne!(r, ring(3, &[2, 4, 3]));
    let mut c = r.clone();
    assert_eq!(format!("{c:?}"), "[2, 3, 4]");
    c.clear();
    assert!(c.is_empty());
    assert_eq!(format!("{c:?}"), "[]");
    c.push(9);
    assert_eq!(c.peek(), Some(&9));
    assert_eq!(r.len(), 3);
}
