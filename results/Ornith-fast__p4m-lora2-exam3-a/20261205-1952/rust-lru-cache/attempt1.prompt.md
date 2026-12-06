# Task

# LRU cache

Implement `LruCache<K, V>`, a map with a fixed capacity that forgets the **least recently used** entry when it is full.
Keys are `K: Eq + Hash + Clone`; values can be any type.

- `LruCache::new(capacity)` and `.capacity()`, `.len()`, `.is_empty()`, `.clear()`;
- `.put(key, value) -> Option<(K, V)>`:
  - if the key is already there, its value is replaced, the entry becomes the most recently used, and the result is `None`;
  - otherwise the entry is added as the most recently used. If the cache was full, the least recently used entry is removed
    first and returned. With capacity 0 nothing is stored and the result is `Some((key, value))`;
- `.get(&key) -> Option<&V>` and `.get_mut(&key) -> Option<&mut V>` make the entry the most recently used;
- `.peek(&key) -> Option<&V>` and `.contains_key(&key) -> bool` do not change the order;
- `.remove(&key) -> Option<V>`;
- `.iter()` yields `(&K, &V)` from the most to the least recently used, without changing the order.

Every operation except `iter` and `clear` must take constant time on average: the tests use a cache with 50,000 entries.


# Editable files

src/lib.rs
```
use std::hash::Hash;

pub struct LruCache<K, V> {
    _todo: std::marker::PhantomData<(K, V)>,
}

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        todo!("a cache for {capacity} entries")
    }

    pub fn capacity(&self) -> usize {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    pub fn clear(&mut self) {
        todo!()
    }

    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        todo!()
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        todo!()
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        todo!()
    }

    pub fn peek(&self, key: &K) -> Option<&V> {
        todo!()
    }

    pub fn contains_key(&self, key: &K) -> bool {
        todo!()
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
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
name = "lru-cache"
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