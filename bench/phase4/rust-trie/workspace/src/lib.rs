use std::collections::BTreeMap;

pub struct Trie<V> {
    value: Option<V>,
    children: BTreeMap<char, Trie<V>>,
}

impl<V> Trie<V> {
    pub fn new() -> Self {
        todo!()
    }

    pub fn insert(&mut self, key: &str, value: V) -> Option<V> {
        todo!("{key}")
    }

    pub fn get(&self, key: &str) -> Option<&V> {
        todo!("{key}")
    }

    pub fn remove(&mut self, key: &str) -> Option<V> {
        todo!("{key}")
    }

    pub fn node_count(&self) -> usize {
        todo!()
    }
}
