use std::collections::HashMap;
use std::hash::Hash;

const NIL: usize = usize::MAX;

struct Node<K, V> {
    key: K,
    value: V,
    prev: usize,
    next: usize,
}

/// Slots in a Vec, linked from the most (head) to the least (tail) recently used.
pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, usize>,
    slots: Vec<Option<Node<K, V>>>,
    free: Vec<usize>,
    head: usize,
    tail: usize,
}

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        LruCache { capacity, map: HashMap::new(), slots: Vec::new(), free: Vec::new(), head: NIL, tail: NIL }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn clear(&mut self) {
        *self = Self::new(self.capacity);
    }

    fn node(&self, i: usize) -> &Node<K, V> {
        self.slots[i].as_ref().unwrap()
    }

    fn node_mut(&mut self, i: usize) -> &mut Node<K, V> {
        self.slots[i].as_mut().unwrap()
    }

    fn unlink(&mut self, i: usize) {
        let (prev, next) = (self.node(i).prev, self.node(i).next);
        if prev == NIL { self.head = next } else { self.node_mut(prev).next = next }
        if next == NIL { self.tail = prev } else { self.node_mut(next).prev = prev }
    }

    fn push_front(&mut self, i: usize) {
        let head = self.head;
        let n = self.node_mut(i);
        n.prev = NIL;
        n.next = head;
        if head == NIL { self.tail = i } else { self.node_mut(head).prev = i }
        self.head = i;
    }

    fn touch(&mut self, key: &K) -> Option<usize> {
        let i = *self.map.get(key)?;
        self.unlink(i);
        self.push_front(i);
        Some(i)
    }

    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        if let Some(i) = self.touch(&key) {
            self.node_mut(i).value = value;
            return None;
        }
        if self.capacity == 0 {
            return Some((key, value));
        }
        let mut evicted = None;
        if self.map.len() == self.capacity {
            let t = self.tail;
            self.unlink(t);
            let old = self.slots[t].take().unwrap();
            self.map.remove(&old.key);
            self.free.push(t);
            evicted = Some((old.key, old.value));
        }
        let node = Some(Node { key: key.clone(), value, prev: NIL, next: NIL });
        let i = match self.free.pop() {
            Some(i) => { self.slots[i] = node; i }
            None => { self.slots.push(node); self.slots.len() - 1 }
        };
        self.map.insert(key, i);
        self.push_front(i);
        evicted
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        let i = self.touch(key)?;
        Some(&self.node(i).value)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let i = self.touch(key)?;
        Some(&mut self.node_mut(i).value)
    }

    pub fn peek(&self, key: &K) -> Option<&V> {
        self.map.get(key).map(|&i| &self.node(i).value)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let i = self.map.remove(key)?;
        self.unlink(i);
        self.free.push(i);
        Some(self.slots[i].take().unwrap().value)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        let mut i = self.head;
        std::iter::from_fn(move || {
            if i == NIL {
                return None;
            }
            let n = self.node(i);
            i = n.next;
            Some((&n.key, &n.value))
        })
    }
}
