use priority_queue::Heap;
use std::cmp::Ordering;

#[test]
fn max_and_min() {
    let mut h = Heap::max();
    for x in [3, 1, 4, 1, 5, 9, 2, 6] {
        h.push(x);
    }
    assert_eq!((h.len(), h.peek()), (8, Some(&9)));
    assert_eq!(h.pop(), Some(9));
    assert_eq!(h.into_sorted_vec(), vec![6, 5, 4, 3, 2, 1, 1]);
    let mut m = Heap::min();
    m.extend(vec![3, 1, 2]);
    assert_eq!((m.pop(), m.pop(), m.pop(), m.pop()), (Some(1), Some(2), Some(3), None));
    assert!(m.is_empty());
}

#[test]
fn custom_order_and_ties_in_push_order() {
    let mut h = Heap::with_cmp(|a: &(u32, &str), b: &(u32, &str)| a.0.cmp(&b.0));
    for job in [(1, "low-a"), (5, "high-a"), (1, "low-b"), (5, "high-b"), (3, "mid"), (5, "high-c")] {
        h.push(job);
    }
    let names: Vec<&str> = h.into_sorted_vec().into_iter().map(|j| j.1).collect();
    assert_eq!(names, ["high-a", "high-b", "high-c", "mid", "low-a", "low-b"]);
}

#[test]
fn closure_can_capture() {
    let weight = vec![10, 30, 20];
    let mut h = Heap::with_cmp(|a: &usize, b: &usize| weight[*a].cmp(&weight[*b]));
    h.extend(0..3);
    assert_eq!(h.into_sorted_vec(), vec![1, 2, 0]);
}

#[test]
fn many_items() {
    let mut h = Heap::min();
    for i in (0..1000).rev() {
        h.push((i * 7919) % 1000);
    }
    let v = h.into_sorted_vec();
    assert_eq!(v, (0..1000).collect::<Vec<_>>());
}

#[test]
fn peek_mut_restores_order() {
    let mut h: Heap<i32, fn(&i32, &i32) -> Ordering> = vec![5, 8, 3].into_iter().collect();
    {
        let mut top = h.peek_mut().unwrap();
        assert_eq!(*top, 8);
        *top = 1;
    }
    assert_eq!(h.peek(), Some(&5));
    if let Some(mut t) = h.peek_mut() {
        *t += 100;
    }
    assert_eq!(h.into_sorted_vec(), vec![105, 3, 1]);
    let mut e = Heap::<i32, _>::max();
    assert!(e.peek_mut().is_none());
}

#[test]
fn non_copy_items() {
    #[derive(Debug, PartialEq)]
    struct Task {
        pri: u8,
        name: String,
    }
    let mut h = Heap::with_cmp(|a: &Task, b: &Task| a.pri.cmp(&b.pri));
    h.push(Task { pri: 2, name: "b".into() });
    h.push(Task { pri: 9, name: "a".into() });
    h.peek_mut().unwrap().pri = 0;
    assert_eq!(h.pop().unwrap().name, "b");
    assert_eq!(h.pop(), Some(Task { pri: 0, name: "a".into() }));
}
