use std::hash::Hash;
use std::collections::HashMap;

struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<usize>,
    next: Option<usize>,
}

pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, usize>,
    nodes: Vec<Node<K, V>>,
    free: Vec<usize>,
    head: Option<usize>,
    tail: Option<usize>,
}

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        LruCache {
            capacity,
            map: HashMap::new(),
            nodes: Vec::new(),
            free: Vec::new(),
            head: None,
            tail: None,
        }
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
        self.map.clear();
        self.nodes.clear();
        self.free.clear();
        self.head = None;
        self.tail = None;
    }

    fn remove_node(&mut self, index: usize) {
        let (prev, next) = {
            let node = &mut self.nodes[index];
            node.prev = None;
            node.next = None;
            (node.prev, node.next)
        };
        match (prev, next) {
            (Some(p), Some(n)) => {
                self.nodes[p].next = Some(n);
                self.nodes[n].prev = Some(p);
            }
            (Some(p), None) => {
                self.tail = Some(p);
                self.nodes[p].next = None;
            }
            (None, Some(n)) => {
                self.head = Some(n);
                self.nodes[n].prev = None;
            }
            (None, None) => {
                self.head = None;
                self.tail = None;
            }
        }
    }

    fn push_front(&mut self, index: usize) {
        let old_head = self.head;
        self.nodes[index].prev = None;
        self.nodes[index].next = old_head;
        if let Some(h) = old_head {
            self.nodes[h].prev = Some(index);
        }
        self.head = Some(index);
        if self.tail.is_none() {
            self.tail = Some(index);
        }
    }

    fn move_to_front(&mut self, index: usize) {
        if self.head == Some(index) {
            return;
        }
        self.remove_node(index);
        self.push_front(index);
    }

    fn pop_back(&mut self) -> Option<usize> {
        let tail = self.tail?;
        self.remove_node(tail);
        Some(tail)
    }

    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        if self.capacity == 0 {
            return Some((key, value));
        }

        if let Some(&index) = self.map.get(&key) {
            self.move_to_front(index);
            let old = std::mem::replace(&mut self.nodes[index].value, value);
            return None;
        }

        if self.map.len() >= self.capacity {
            let evicted = self.pop_back().unwrap();
            let evicted_key = std::mem::replace(&mut self.nodes[evicted].key, key.clone());
            self.map.remove(&evicted_key);
            self.free.push(evicted);
        }

        let index = match self.free.pop() {
            Some(idx) => {
                let node = &mut self.nodes[idx];
                node.key = key.clone();
                node.value = value;
                node.prev = None;
                node.next = None;
                idx
            }
            None => {
                let index = self.nodes.len();
                self.nodes.push(Node {
                    key,
                    value,
                    prev: None,
                    next: None,
                });
                index
            }
        };

        self.push_front(index);
        self.map.insert(key, index);
        None
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        let index = *self.map.get(key)?;
        self.move_to_front(index);
        Some(&self.nodes[index].value)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let index = *self.map.get(key)?;
        self.move_to_front(index);
        Some(&mut self.nodes[index].value)
    }

    pub fn peek(&self, key: &K) -> Option<&V> {
        self.map.get(key).map(|&index| &self.nodes[index].value)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let index = self.map.remove(key)?;
        self.remove_node(index);
        let node = std::mem::replace(&mut self.nodes[index], Node {
            key: K::default_placeholder(),
            value: V::default_placeholder(),
            prev: None,
            next: None,
        });
        self.free.push(index);
        Some(node.value)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        let mut current = self.head;
        std::iter::from_fn(move || {
            match current {
                Some(index) => {
                    let node = &self.nodes[index];
                    current = node.prev;
                    Some((&node.key, &node.value))
                }
                None => None,
            }
        })
    }
}

trait DefaultPlaceholder {
    fn default_placeholder() -> Self;
}

impl<K: Eq + Hash + Clone> DefaultPlaceholder for K {
    fn default_placeholder() -> Self {
        unreachable!("placeholder is never used; the value is immediately overwritten")
    }
}

impl<V> DefaultPlaceholder for V {
    fn default_placeholder() -> Self {
        unreachable!("placeholder is never used; the value is immediately overwritten")
    }
}
