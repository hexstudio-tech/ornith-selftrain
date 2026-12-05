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
