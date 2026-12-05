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
