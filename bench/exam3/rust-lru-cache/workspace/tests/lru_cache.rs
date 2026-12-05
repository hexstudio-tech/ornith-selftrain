use lru_cache::LruCache;

fn order<V: Clone>(c: &LruCache<&'static str, V>) -> Vec<(&'static str, V)> {
    c.iter().map(|(k, v)| (*k, v.clone())).collect()
}

#[test]
fn evicts_the_least_recently_used() {
    let mut c = LruCache::new(2);
    assert!(c.is_empty());
    assert_eq!(c.put("a", 1), None);
    assert_eq!(c.put("b", 2), None);
    assert_eq!(c.get(&"a"), Some(&1));
    assert_eq!(c.put("c", 3), Some(("b", 2)));
    assert_eq!(c.peek(&"b"), None);
    assert_eq!(c.len(), 2);
    assert_eq!(c.capacity(), 2);
    assert_eq!(order(&c), [("c", 3), ("a", 1)]);
}

#[test]
fn replacing_a_value_refreshes_it_and_evicts_nothing() {
    let mut c = LruCache::new(2);
    c.put("a", 1);
    c.put("b", 2);
    assert_eq!(c.put("a", 10), None);
    assert_eq!(c.len(), 2);
    assert_eq!(c.put("c", 3), Some(("b", 2)));
    assert_eq!(order(&c), [("c", 3), ("a", 10)]);
}

#[test]
fn peek_contains_and_iter_do_not_refresh() {
    let mut c = LruCache::new(2);
    c.put("a", 1);
    c.put("b", 2);
    assert_eq!(c.peek(&"a"), Some(&1));
    assert!(c.contains_key(&"a"));
    assert_eq!(order(&c), [("b", 2), ("a", 1)]);
    assert_eq!(c.put("c", 3), Some(("a", 1)));
}

#[test]
fn get_mut_changes_the_value_and_refreshes() {
    let mut c = LruCache::new(2);
    c.put("a", vec![1]);
    c.put("b", vec![2]);
    c.get_mut(&"a").unwrap().push(5);
    assert_eq!(c.get_mut(&"x"), None);
    assert_eq!(c.put("c", vec![3]), Some(("b", vec![2])));
    assert_eq!(c.peek(&"a"), Some(&vec![1, 5]));
}

#[test]
fn remove_frees_a_place() {
    let mut c = LruCache::new(2);
    c.put("a", 1);
    c.put("b", 2);
    assert_eq!(c.remove(&"a"), Some(1));
    assert_eq!(c.remove(&"a"), None);
    assert_eq!(c.put("c", 3), None);
    assert_eq!(c.put("d", 4), Some(("b", 2)));
    assert_eq!(order(&c), [("d", 4), ("c", 3)]);
}

#[test]
fn remove_the_most_and_least_recent() {
    let mut c = LruCache::new(3);
    for (k, v) in [("a", 1), ("b", 2), ("c", 3)] {
        c.put(k, v);
    }
    assert_eq!(c.remove(&"c"), Some(3));
    assert_eq!(c.remove(&"a"), Some(1));
    assert_eq!(order(&c), [("b", 2)]);
    c.put("d", 4);
    c.put("e", 5);
    assert_eq!(c.put("f", 6), Some(("b", 2)));
    assert_eq!(order(&c), [("f", 6), ("e", 5), ("d", 4)]);
}

#[test]
fn capacity_zero_stores_nothing() {
    let mut c = LruCache::new(0);
    assert_eq!(c.put("a", 1), Some(("a", 1)));
    assert_eq!(c.len(), 0);
    assert_eq!(c.get(&"a"), None);
}

#[test]
fn capacity_one() {
    let mut c = LruCache::new(1);
    c.put("a", 1);
    assert_eq!(c.put("b", 2), Some(("a", 1)));
    assert_eq!(c.get(&"b"), Some(&2));
    assert_eq!(order(&c), [("b", 2)]);
}

#[test]
fn clear_keeps_the_capacity() {
    let mut c = LruCache::new(2);
    c.put("a", 1);
    c.put("b", 2);
    c.clear();
    assert!(c.is_empty());
    assert_eq!(c.capacity(), 2);
    assert_eq!(c.iter().count(), 0);
    c.put("c", 3);
    c.put("d", 4);
    assert_eq!(c.put("e", 5), Some(("c", 3)));
}

#[test]
fn owned_keys_and_values_that_cannot_be_copied() {
    let mut c: LruCache<String, Vec<String>> = LruCache::new(2);
    c.put("x".to_string(), vec!["1".to_string()]);
    c.put("y".to_string(), vec![]);
    assert_eq!(c.get(&"x".to_string()).map(|v| v.len()), Some(1));
    let (k, v) = c.put("z".to_string(), vec![]).unwrap();
    assert_eq!((k.as_str(), v.len()), ("y", 0));
}

#[test]
fn many_entries_in_constant_time() {
    let n = 50_000u64;
    let mut c = LruCache::new(n as usize);
    for i in 0..4 * n {
        let evicted = c.put(i, i * 2);
        assert_eq!(evicted, if i < n { None } else { Some((i - n, (i - n) * 2)) });
        if i % 3 == 0 {
            assert_eq!(c.get(&i), Some(&(i * 2)));
        }
    }
    for i in (3 * n..4 * n).rev() {
        assert_eq!(c.get(&i), Some(&(i * 2)));
    }
    assert_eq!(c.put(0, 0), Some((4 * n - 1, (4 * n - 1) * 2)));
    assert_eq!(c.len(), n as usize);
    assert_eq!(c.iter().next(), Some((&0, &0)));
}
