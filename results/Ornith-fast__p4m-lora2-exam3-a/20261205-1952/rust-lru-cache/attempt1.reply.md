Looking at this problem, I need O(1) operations, which calls for a hash map (key → node index) plus a doubly linked list (to track recency order). I'll use a `Vec` as a memory pool with index-based pointers, plus a free list for reuse.

Let me implement it carefully, handling the swap-with-last trick for O(1) removal while keeping list pointers consistent.

src/lib.rs
```rust
use std::hash::Hash;
use std::collections::HashMap;

struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<usize>,
    next: Option<usize>,
}

pub struct LruCache<K, V> {
    nodes: Vec<Node<K, V>>,
    key_to_index: HashMap<K, usize>,
    head: Option<usize>, // most recently used
    tail: Option<usize>, // least recently used
    capacity: usize,
    free: Vec<usize>,
}

impl<K, V> LruCache<K, V> {
    fn unlink(&mut self, index: usize) {
        let (prev, next) = {
            let node = &mut self.nodes[index];
            (node.prev, node.next)
        };
        match prev {
            Some(p) => self.nodes[p].next = next,
            None => self.head = next,
        }
        match next {
            Some(n) => self.nodes[n].prev = prev,
            None => self.tail = prev,
        }
    }

    fn link_front(&mut self, index: usize) {
        let node = &mut self.nodes[index];
        node.prev = None;
        node.next = self.head;
        if let Some(h) = self.head {
            self.nodes[h].prev = Some(index);
        }
        self.head = Some(index);
        if self.tail.is_none() {
            self.tail = Some(index);
        }
    }

    fn alloc(&mut self, key: K, value: V) -> usize {
        if let Some(free_index) = self.free.pop() {
            let node = &mut self.nodes[free_index];
            node.key = key;
            node.value = value;
            free_index
        } else {
            self.nodes.push(Node {
                key,
                value,
                prev: None,
                next: None,
            });
            self.nodes.len() - 1
        }
    }

    /// Remove and return the key/value of the least recently used entry.
    fn evict(&mut self) -> (K, V) {
        let lru_index = self.tail.expect("evict called on empty cache");
        let last_index = self.nodes.len() - 1;
        if lru_index != last_index {
            std::mem::swap(&mut self.nodes[lru_index], &mut self.nodes[last_index]);
            // The node now at lru_index moved from last_index; point its
            // neighbours at the new location.
            let p = self.nodes[lru_index].prev;
            let n = self.nodes[lru_index].next;
            if let Some(pp) = p {
                self.nodes[pp].next = Some(lru_index);
            }
            if let Some(nn) = n {
                self.nodes[nn].prev = Some(lru_index);
            }
            let key = &self.nodes[lru_index].key;
            self.key_to_index.insert(key.clone(), lru_index);
        }
        let remove_index = if lru_index == last_index {
            lru_index
        } else {
            last_index
        };
        let removed = self.nodes.remove(remove_index);
        self.free.push(remove_index);
        self.key_to_index.remove(&removed.key);
        self.tail = removed.prev;
        if let Some(t) = self.tail {
            self.nodes[t].next = None;
        }
        (removed.key, removed.value)
    }
}

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        LruCache {
            nodes: Vec::new(),
            key_to_index: HashMap::new(),
            head: None,
            tail: None,
            capacity,
            free: Vec::new(),
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn len(&self) -> usize {
        self.key_to_index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.key_to_index.is_empty()
    }

    pub fn clear(&mut self) {
        self.nodes.clear();
        self.key_to_index.clear();
        self.head = None;
        self.tail = None;
        self.free.clear();
    }

    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        if self.capacity == 0 {
            return Some((key, value));
        }
        if let Some(&index) = self.key_to_index.get(&key) {
            self.nodes[index].value = value;
            self.unlink(index);
            self.link_front(index);
            return None;
        }
        let removed = if self.len() >= self.capacity {
            Some(self.evict())
        } else {
            None
        };
        let index = self.alloc(key.clone(), value);
        self.link_front(index);
        self.key_to_index.insert(key, index);
        removed
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        let index = *self.key_to_index.get(key)?;
        self.unlink(index);
        self.link_front(index);
        Some(&self.nodes[index].value)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let index = *self.key_to_index.get(key)?;
        self.unlink(index);
        self.link_front(index);
        Some(&mut self.nodes[index].value)
    }

    pub fn peek(&self, key: &K) -> Option<&V> {
        let index = *self.key_to_index.get(key)?;
        Some(&self.nodes[index].value)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.key_to_index.contains_key(key)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let index = *self.key_to_index.remove(key)?;
        self.unlink(index);
        let last_index = self.nodes.len() - 1;
        if index != last_index {
            std::mem::swap(&mut self.nodes[index], &mut self.nodes[last_index]);
            let p = self.nodes[index].prev;
            let n = self.nodes[index].next;
            if let Some(pp) = p {
                self.nodes[pp].next = Some(index);
            }
            if let Some(nn) = n {
                self.nodes[nn].prev = Some(index);
            }
            let key = &self.nodes[index].key;
            self.key_to_index.insert(key.clone(), index);
        }
        let remove_index = if index == last_index {
            index
        } else {
            last_index
        };
        let removed = self.nodes.remove(remove_index);
        self.free.push(remove_index);
        self.key_to_index.remove(&removed.key);
        if let Some(t) = self.tail {
            self.nodes[t].next = None;
        }
        Some(removed.value)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        let mut index = self.head;
        std::iter::Iterator::from_fn(move || {
            let i = index?;
            index = self.nodes[i].prev;
            Some((&self.nodes[i].key, &self.nodes[i].value))
        })
    }
}
```