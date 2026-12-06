use trie::Trie;

#[test]
fn insert_get_replace() {
    let mut t = Trie::new();
    assert!(t.is_empty());
    assert_eq!(t.insert("car", 1), None);
    assert_eq!(t.insert("cart", 2), None);
    assert_eq!(t.insert("car", 3), Some(1));
    assert_eq!((t.get("car"), t.get("cart"), t.get("ca"), t.get("carts")), (Some(&3), Some(&2), None, None));
    assert_eq!(t.len(), 2);
    *t.get_mut("cart").unwrap() += 10;
    assert_eq!(t.get("cart"), Some(&12));
    assert_eq!(t.get_mut("c"), None);
}

#[test]
fn empty_and_unicode_keys() {
    let mut t = Trie::new();
    t.insert("", "root");
    t.insert("città", "city");
    t.insert("日本", "japan");
    assert_eq!((t.get(""), t.get("città"), t.get("日本"), t.get("日")), (Some(&"root"), Some(&"city"), Some(&"japan"), None));
    assert_eq!(t.len(), 3);
}

#[test]
fn prefix_listing_is_sorted() {
    let t: Trie<i32> = [("tea", 1), ("ten", 2), ("to", 3), ("te", 4), ("inn", 5)].into_iter().collect();
    assert_eq!(t.with_prefix("te"), vec![("te".to_string(), &4), ("tea".to_string(), &1), ("ten".to_string(), &2)]);
    assert_eq!(t.with_prefix("").len(), 5);
    assert_eq!(t.with_prefix("x"), vec![]);
    assert_eq!(t.with_prefix("i")[0].0, "inn");
}

#[test]
fn longest_prefix() {
    let t: Trie<u8> = [("a", 1), ("ab", 2), ("abcd", 4)].into_iter().collect();
    assert_eq!(t.longest_prefix_of("abcx"), Some(("ab", &2)));
    assert_eq!(t.longest_prefix_of("abcde"), Some(("abcd", &4)));
    assert_eq!(t.longest_prefix_of("b"), None);
    let text = String::from("àbc");
    let u: Trie<u8> = [("à", 7)].into_iter().collect();
    let (k, _) = u.longest_prefix_of(&text).unwrap();
    assert_eq!(k, "à");
    assert!(std::ptr::eq(k.as_ptr(), text.as_ptr()));
    let r: Trie<u8> = [("", 0)].into_iter().collect();
    assert_eq!(r.longest_prefix_of("zz"), Some(("", &0)));
}

#[test]
fn remove_prunes_branches() {
    let mut t = Trie::new();
    t.insert("ab", 1);
    assert_eq!(t.node_count(), 3);
    t.insert("abc", 2);
    t.insert("x", 3);
    assert_eq!(t.remove("a"), None);
    assert_eq!(t.remove("abc"), Some(2));
    assert_eq!(t.node_count(), 4);
    assert_eq!(t.get("ab"), Some(&1));
    assert_eq!(t.remove("ab"), Some(1));
    assert_eq!(t.remove("ab"), None);
    assert_eq!(t.remove("x"), Some(3));
    assert_eq!(t.node_count(), 1);
    assert!(t.is_empty());
}

#[test]
fn values_need_no_traits() {
    struct Opaque(u8);
    let mut t = Trie::default();
    t.insert("k", Opaque(5));
    assert_eq!(t.get("k").map(|o| o.0), Some(5));
    assert_eq!(t.remove("k").map(|o| o.0), Some(5));
}
