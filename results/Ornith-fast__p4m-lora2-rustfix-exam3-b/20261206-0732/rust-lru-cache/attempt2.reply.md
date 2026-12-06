Two issues to fix:
1. `map.remove` returns `Option<usize>`, so the pattern should be `Some(idx)` not `Some(&idx)`.
2. In `put`, `key` is moved into `alloc_node` then reused in `map.insert`. Since the map and the node each need their own copy of the key, I'll insert into the map with a clone.

src/lib.rs
```rust
use std::collections::HashMap;
use std::hash::Hash;

struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<usize>,
    next: Option<usize>,
}

pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, usize>,
    nodes: Vec<Option<Node<K, V>>>,
    free: Vec<usize>,
    head: Option<usize>,
    tail: Option<usize>,
    len: usize,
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
            len: 0,
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn clear(&mut self) {
        self.map.clear();
        self.nodes.clear();
        self.free.clear();
        self.head = None;
        self.tail = None;
        self.len = 0;
    }

    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        if self.capacity == 0 {
            return Some((key, value));
        }

        if let Some(&idx) = self.map.get(&key) {
            self.nodes[idx].as_mut().unwrap().value = value;
            self.unlink(idx);
            self.link_front(idx);
            return None;
        }

        let idx = self.alloc_node(key, value);
        self.map.insert(key.clone(), idx);
        self.link_front(idx);
        self.len += 1;

        if self.len > self.capacity {
            let tail_idx = self.tail.expect("cache full but tail missing");
            let (evicted_key, evicted_value) = self.pop_node(tail_idx);
            self.map.remove(&evicted_key);
            self.len -= 1;
            Some((evicted_key, evicted_value))
        } else {
            None
        }
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        if let Some(&idx) = self.map.get(key) {
            self.unlink(idx);
            self.link_front(idx);
            Some(&self.nodes[idx].as_ref().unwrap().value)
        } else {
            None
        }
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        if let Some(&idx) = self.map.get(key) {
            self.unlink(idx);
            self.link_front(idx);
            Some(&mut self.nodes[idx].as_mut().unwrap().value)
        } else {
            None
        }
    }

    pub fn peek(&self, key: &K) -> Option<&V> {
        match self.map.get(key) {
            Some(&idx) => self.nodes[idx].as_ref().map(|n| &n.value),
            None => None,
        }
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        if let Some(idx) = self.map.remove(key) {
            self.unlink(idx);
            self.len -= 1;
            let node = self.nodes[idx].take().expect("node missing");
            self.free.push(idx);
            Some(node.value)
        } else {
            None
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        let mut current = self.head;
        std::iter::from_fn(move || match current {
            Some(idx) => {
                let node = &self.nodes[idx].as_ref().unwrap();
                current = node.prev;
                Some((&node.key, &node.value))
            }
            None => None,
        })
    }

    // --- internal linked-list helpers ---

    fn alloc_node(&mut self, key: K, value: V) -> usize {
        if let Some(idx) = self.free.pop() {
            self.nodes[idx] = Some(Node {
                key,
                value,
                prev: None,
                next: None,
            });
            idx
        } else {
            self.nodes.push(Some(Node {
                key,
                value,
                prev: None,
                next: None,
            }));
            self.nodes.len() - 1
        }
    }

    fn pop_node(&mut self, idx: usize) -> (K, V) {
        let node = self.nodes[idx].take().expect("node missing");
        self.free.push(idx);
        (node.key, node.value)
    }

    fn unlink(&mut self, idx: usize) {
        let (prev, next) = {
            let node = self.nodes[idx].as_mut().unwrap();
            (node.prev, node.next)
        };

        match prev {
            Some(p) => self.nodes[p].as_mut().unwrap().next = next,
            None => self.head = next,
        }

        match next {
            Some(n) => self.nodes[n].as_mut().unwrap().prev = prev,
            None => self.tail = prev,
        }
    }

    fn link_front(&mut self, idx: usize) {
        self.nodes[idx].as_mut().unwrap().prev = None;
        match self.head {
            Some(old_head) => {
                self.nodes[idx].as_mut().unwrap().next = Some(old_head);
                self.nodes[old_head].as_mut().unwrap().prev = Some(idx);
            }
            None => {
                self.nodes[idx].as_mut().unwrap().next = None;
                self.tail = Some(idx);
            }
        }
        self.head = Some(idx);
    }
}
```