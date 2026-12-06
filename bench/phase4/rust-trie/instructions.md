# Trie

Implement `Trie<V>`, a map from string keys to values of any type `V`, built as a tree of characters.

- `Trie::new()` (also `Default`, for every `V`: values need no traits at all), `.insert(key, value) -> Option<V>` (returns the old value), `.get(key) -> Option<&V>`,
  `.get_mut(key) -> Option<&mut V>`, `.remove(key) -> Option<V>`, `.len()` (number of keys), `.is_empty()`.
- Keys are `&str` and may contain any Unicode characters; the empty string is a valid key.
- `.with_prefix(prefix) -> Vec<(String, &V)>`: every key starting with `prefix` (the prefix itself included, if it is a
  key) with its value, sorted by key (ordinary `String` order).
- `.longest_prefix_of(text) -> Option<(&str, &V)>`: the longest key that is a prefix of `text`; the returned `&str` is a
  slice of `text`.
- `.remove` must not leave empty branches behind: after removing every key, the trie has no nodes left except its root
  (`.node_count()` is 1; a trie with only key `"ab"` has 3 nodes).
- `Trie<V>` builds from an iterator of `(&str, V)` pairs with `collect()`.
