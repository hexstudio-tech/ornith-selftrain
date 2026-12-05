# Tree map

Implement `TreeMap<K, V>`, an ordered map stored as a binary search tree of boxed nodes (`Option<Box<Node>>`), for any
`K: Ord`. The tree does not need to be balanced.

- `TreeMap::new()`, `.len()`, `.is_empty()`;
- `.insert(key, value) -> Option<V>`: returns the old value if the key was there (the key stays the old one);
- `.get(&key)`, `.get_mut(&key)`, `.contains_key(&key)`;
- `.remove(&key) -> Option<V>`, also for a node with two children;
- `.first()` and `.last()`: the entries with the smallest and the largest key, as `Option<(&K, &V)>`;
- `.iter()` yields `(&K, &V)` by increasing key, and works on a tree of any shape; `for (k, v) in &map` does the same;
- `for (k, v) in map` consumes the map and yields `(K, V)` by increasing key;
- a map can be built with `collect()` from `(K, V)` pairs (a later pair replaces the value of an earlier one);
- `{:?}` prints like the standard maps: `{1: "a", 2: "b"}`.
