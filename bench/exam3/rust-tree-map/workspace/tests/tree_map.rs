use tree_map::TreeMap;

fn keys<V>(m: &TreeMap<i32, V>) -> Vec<i32> {
    m.iter().map(|(k, _)| *k).collect()
}

fn sample() -> TreeMap<i32, String> {
    [50, 30, 70, 20, 40, 60, 80, 35, 45, 65].into_iter().map(|k| (k, format!("v{k}"))).collect()
}

#[test]
fn insert_get_and_replace() {
    let mut m = TreeMap::new();
    assert!(m.is_empty());
    assert_eq!(m.insert(5, "a"), None);
    assert_eq!(m.insert(2, "b"), None);
    assert_eq!(m.insert(5, "c"), Some("a"));
    assert_eq!(m.len(), 2);
    assert_eq!(m.get(&5), Some(&"c"));
    assert_eq!(m.get(&9), None);
    assert!(m.contains_key(&2) && !m.contains_key(&3));
    *m.get_mut(&2).unwrap() = "z";
    assert_eq!(m.get(&2), Some(&"z"));
    assert_eq!(m.get_mut(&7), None);
}

#[test]
fn iteration_is_sorted() {
    let m = sample();
    assert_eq!(keys(&m), [20, 30, 35, 40, 45, 50, 60, 65, 70, 80]);
    let mut seen = vec![];
    for (k, v) in &m {
        seen.push(format!("{k}={v}"));
    }
    assert_eq!(seen[0], "20=v20");
    assert_eq!(m.first(), Some((&20, &"v20".to_string())));
    assert_eq!(m.last(), Some((&80, &"v80".to_string())));
    assert_eq!(TreeMap::<i32, i32>::new().first(), None);
    assert_eq!(TreeMap::<i32, i32>::new().last(), None);
}

#[test]
fn remove_leaf_single_child_and_two_children() {
    let mut m = sample();
    assert_eq!(m.remove(&20).as_deref(), Some("v20"));
    assert_eq!(m.remove(&60).as_deref(), Some("v60"));
    assert_eq!(m.remove(&30).as_deref(), Some("v30"));
    assert_eq!(m.remove(&30), None);
    assert_eq!(m.remove(&99), None);
    assert_eq!(keys(&m), [35, 40, 45, 50, 65, 70, 80]);
    assert_eq!(m.len(), 7);
    assert_eq!(m.get(&45).map(|s| s.as_str()), Some("v45"));
}

#[test]
fn remove_in_any_order_until_empty() {
    let mut m = sample();
    let mut left = keys(&m);
    for k in [50, 60, 65, 40, 30, 70, 20, 35, 45, 80] {
        assert_eq!(m.remove(&k), Some(format!("v{k}")));
        left.retain(|&x| x != k);
        assert_eq!(keys(&m), left);
        assert!(left.iter().all(|x| m.get(x) == Some(&format!("v{x}"))));
        assert_eq!(m.len(), left.len());
    }
    assert!(m.is_empty());
    assert_eq!(m.insert(1, String::new()), None);
    assert_eq!(m.len(), 1);
}

#[test]
fn consuming_iteration_gives_owned_pairs() {
    let m = sample();
    let pairs: Vec<(i32, String)> = m.into_iter().collect();
    assert_eq!(pairs.len(), 10);
    assert_eq!(pairs[0], (20, "v20".to_string()));
    assert_eq!(pairs[9], (80, "v80".to_string()));
    assert!(pairs.windows(2).all(|w| w[0].0 < w[1].0));
}

#[test]
fn collect_keeps_the_last_value_and_debug() {
    let m: TreeMap<&str, i32> = [("b", 1), ("a", 2), ("b", 3)].into_iter().collect();
    assert_eq!(m.len(), 2);
    assert_eq!(format!("{m:?}"), r#"{"a": 2, "b": 3}"#);
    assert_eq!(format!("{:?}", TreeMap::<i32, i32>::new()), "{}");
}

#[test]
fn a_tall_tree() {
    let mut m = TreeMap::new();
    for k in 0..20_000 {
        m.insert(k, k);
    }
    assert_eq!(m.iter().count(), 20_000);
    assert_eq!(m.last(), Some((&19_999, &19_999)));
    assert_eq!(m.remove(&0), Some(0));
    assert_eq!(m.first(), Some((&1, &1)));
    let all: Vec<_> = m.into_iter().collect();
    assert_eq!(all.len(), 19_999);
}

#[test]
fn many_keys_in_mixed_order() {
    let mut m = TreeMap::new();
    let mut x: u64 = 7;
    let mut model = std::collections::BTreeMap::new();
    for _ in 0..20_000 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let k = (x >> 33) % 5000;
        if x % 3 == 0 {
            assert_eq!(m.remove(&k), model.remove(&k));
        } else {
            assert_eq!(m.insert(k, x), model.insert(k, x));
        }
    }
    assert_eq!(m.len(), model.len());
    assert!(m.iter().map(|(k, v)| (*k, *v)).eq(model.into_iter()));
}
