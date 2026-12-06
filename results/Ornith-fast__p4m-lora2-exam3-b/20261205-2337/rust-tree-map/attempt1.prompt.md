# Task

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


# Editable files

src/lib.rs
```
use std::marker::PhantomData;

pub struct TreeMap<K, V> {
    _todo: PhantomData<(K, V)>,
}

impl<K: Ord, V> TreeMap<K, V> {
    pub fn new() -> Self {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        todo!()
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        todo!()
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        todo!()
    }

    pub fn contains_key(&self, key: &K) -> bool {
        todo!()
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        todo!()
    }

    pub fn first(&self) -> Option<(&K, &V)> {
        todo!()
    }

    pub fn last(&self) -> Option<(&K, &V)> {
        todo!()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        std::iter::empty() // replace with the real iterator
    }
}
```


# Read-only files (for reference, do not edit)

Cargo.toml
```
[package]
name = "tree-map"
version = "0.1.0"
edition = "2021"
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.