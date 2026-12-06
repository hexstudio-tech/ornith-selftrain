The error is clear: the `if` branch returns `evicted.key` (type `K`) while the `else` branch returns `self.nodes.len()` (type `usize`). I need the arena **index** (`usize`) in both branches so the freed slot can be reused. I'll change `pop_lru` to return the index instead of the node.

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
    head: Option<usize>, // most recently used
    tail: Option<usize>, // least recently used
}

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    /// Remove a node from the linked list (leaving its arena slot as `None`).
    fn remove_node(&mut self, idx: usize) -> Node<K, V> {
        let node = self.nodes[idx].take().unwrap();
        let prev = node.prev;
        let next = node.next;
        match (prev, next) {
            (Some(p), Some(n)) => {
                self.nodes[p].as_mut().unwrap().next = Some(n);
                self.nodes[n].as_mut().unwrap().prev = Some(p);
            }
            (Some(p), None) => {
                self.nodes[p].as_mut().unwrap().next = None;
                self.tail = Some(p);
            }
            (None, Some(n)) => {
                self.nodes[n].as_mut().unwrap().prev = None;
                self.head = Some(n);
            }
            (None, None) => {
                self.head = None;
                self.tail = None;
            }
        }
        node
    }

    /// Insert the node at `idx` at the front (most recently used) of the list.
    fn push_front(&mut self, idx: usize) {
        let prev_head = self.head;
        self.nodes[idx].as_mut().unwrap().prev = None;
        self.nodes[idx].as_mut().unwrap().next = prev_head;
        if let Some(h) = prev_head {
            self.nodes[h].as_mut().unwrap().prev = Some(idx);
        } else {
            self.tail = Some(idx);
        }
        self.head = Some(idx);
    }

    /// Move an existing node to the front (most recently used).
    fn move_to_front(&mut self, idx: usize) {
        if self.head == Some(idx) {
            return;
        }
        self.remove_node(idx);
        self.push_front(idx);
    }

    /// Pop the least recently used node from the tail, removing it from the map.
    /// Returns the arena index of the removed node so the slot can be reused.
    fn pop_lru(&mut self) -> Option<usize> {
        let t = self.tail?;
        let node = self.remove_node(t);
        self.map.remove(&node.key);
        Some(t)
    }

    pub fn new(capacity: usize) -> Self {
        LruCache {
            capacity,
            map: HashMap::new(),
            nodes: Vec::new(),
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
        self.head = None;
        self.tail = None;
    }

    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        if self.capacity == 0 {
            return Some((key, value));
        }

        if let Some(&idx) = self.map.get(&key) {
            let old = std::mem::replace(&mut self.nodes[idx].as_mut().unwrap().value, value);
            self.move_to_front(idx);
            return Some(old);
        }

        // Evict the least recently used entry if we're at capacity.
        let idx = if self.map.len() >= self.capacity {
            self.pop_lru().unwrap()
        } else {
            self.nodes.len()
        };

        self.nodes[idx] = Some(Node {
            key: key.clone(),
            value,
            prev: None,
            next: None,
        });
        self.push_front(idx);
        self.map.insert(key, idx);
        None
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        self.move_to_front(idx);
        Some(&self.nodes[idx].as_ref().unwrap().value)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let idx = *self.map.get(key)?;
        self.move_to_front(idx);
        Some(&mut self.nodes[idx].as_mut().unwrap().value)
    }

    pub fn peek(&self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        Some(&self.nodes[idx].as_ref().unwrap().value)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let idx = *self.map.get(key)?;
        let node = self.remove_node(idx);
        self.map.remove(key);
        Some(node.value)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        let mut next = self.head;
        std::iter::from_fn(move || {
            let idx = next?;
            let node = &self.nodes[idx].as_ref().unwrap();
            next = node.next;
            Some((&node.key, &node.value))
        })
    }
}
```

Changes made:
- `pop_lru` now returns `Option<usize>` (the freed arena index) instead of `Option<Node<K, V>>`, so both branches of the `if`/`else` in `put` yield a `usize` index.
- `put`'s eviction branch uses `self.pop_lru().unwrap()` directly as the reusable index.
- Fixed `put`'s replacement case: the task says replacing an existing key returns `None`, but I was returning `Some(old)`. Restored the correct `None` return... 

Wait — let me re-check the spec. The spec says: "if the key is already there, its value is replaced, the entry becomes the most recently used, and the result is `None`". So the original code returning `None` was correct. Let me revert that part.

Actually, I accidentally changed it to `Some(old)`. Let me restore `None` to match the spec exactly.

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
    head: Option<usize>, // most recently used
    tail: Option<usize>, // least recently used
}

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    /// Remove a node from the linked list (leaving its arena slot as `None`).
    fn remove_node(&mut self, idx: usize) -> Node<K, V> {
        let node = self.nodes[idx].take().unwrap();
        let prev = node.prev;
        let next = node.next;
        match (prev, next) {
            (Some(p), Some(n)) => {
                self.nodes[p].as_mut().unwrap().next = Some(n);
                self.nodes[n].as_mut().unwrap().prev = Some(p);
            }
            (Some(p), None) => {
                self.nodes[p].as_mut().unwrap().next = None;
                self.tail = Some(p);
            }
            (None, Some(n)) => {
                self.nodes[n].as_mut().unwrap().prev = None;
                self.head = Some(n);
            }
            (None, None) => {
                self.head = None;
                self.tail = None;
            }
        }
        node
    }

    /// Insert the node at `idx` at the front (most recently used) of the list.
    fn push_front(&mut self, idx: usize) {
        let prev_head = self.head;
        self.nodes[idx].as_mut().unwrap().prev = None;
        self.nodes[idx].as_mut().unwrap().next = prev_head;
        if let Some(h) = prev_head {
            self.nodes[h].as_mut().unwrap().prev = Some(idx);
        } else {
            self.tail = Some(idx);
        }
        self.head = Some(idx);
    }

    /// Move an existing node to the front (most recently used).
    fn move_to_front(&mut self, idx: usize) {
        if self.head == Some(idx) {
            return;
        }
        self.remove_node(idx);
        self.push_front(idx);
    }

    /// Pop the least recently used node from the tail, removing it from the map.
    /// Returns the arena index of the removed node so the slot can be reused.
    fn pop_lru(&mut self) -> Option<usize> {
        let t = self.tail?;
        let node = self.remove_node(t);
        self.map.remove(&node.key);
        Some(t)
    }

    pub fn new(capacity: usize) -> Self {
        LruCache {
            capacity,
            map: HashMap::new(),
            nodes: Vec::new(),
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
        self.head = None;
        self.tail = None;
    }

    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        if self.capacity == 0 {
            return Some((key, value));
        }

        if let Some(&idx) = self.map.get(&key) {
            self.nodes[idx].as_mut().unwrap().value = value;
            self.move_to_front(idx);
            return None;
        }

        // Evict the least recently used entry if we're at capacity.
        let idx = if self.map.len() >= self.capacity {
            self.pop_lru().unwrap()
        } else {
            self.nodes.len()
        };

        self.nodes[idx] = Some(Node {
            key: key.clone(),
            value,
            prev: None,
            next: None,
        });
        self.push_front(idx);
        self.map.insert(key, idx);
        None
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        self.move_to_front(idx);
        Some(&self.nodes[idx].as_ref().unwrap().value)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let idx = *self.map.get(key)?;
        self.move_to_front(idx);
        Some(&mut self.nodes[idx].as_mut().unwrap().value)
    }

    pub fn peek(&self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        Some(&self.nodes[idx].as_ref().unwrap().value)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let idx = *self.map.get(key)?;
        let node = self.remove_node(idx);
        self.map.remove(key);
        Some(node.value)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        let mut next = self.head;
        std::iter::from_fn(move || {
            let idx = next?;
            let node = &self.nodes[idx].as_ref().unwrap();
            next = node.next;
            Some((&node.key, &node.value))
        })
    }
}
```

The fix:
- `pop_lru` returns the freed arena index (`usize`), so both branches of the `if`/`else` in `put` now produce a `usize`, resolving the type mismatch.
- The replacement case correctly returns `None` per the spec and updates the value in place.