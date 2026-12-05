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
