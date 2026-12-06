Looking at this problem, I need a data structure that provides O(1) operations for an LRU cache. The classic approach combines a `HashMap` (for key lookup) with a doubly linked list (for ordering by recency). I'll use an arena of nodes indexed by `usize` to avoid `Rc`/`RefCell` overhead and keep everything owned.

Let me trace through the design carefully, paying attention to borrow-checker constraints (can't hold two mutable borrows into the same `Vec` simultaneously, so I split operations across statements).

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
    fn pop_lru(&mut self) -> Option<Node<K, V>> {
        let t = self.tail?;
        let node = self.remove_node(t);
        self.map.remove(&node.key);
        Some(node)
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
            return None;
        }

        // Evict the least recently used entry if we're at capacity.
        let idx = if self.map.len() >= self.capacity {
            let evicted = self.pop_lru().unwrap();
            evicted.key // reuse the freed arena slot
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

Key design points:

- **Arena of nodes** (`Vec<Option<Node>>`) indexed by `usize` gives O(1) allocation/deallocation without `Rc`/`RefCell`. Freed slots are reused by `put` when evicting, keeping the vec compact.
- **Doubly linked list** with `head` (MRU) and `tail` (LRU) enables O(1) move-to-front and evict-from-tail.
- **HashMap** maps keys to node indices for O(1) lookup.
- Borrow-checker safety: I split multi-step node mutations across separate statements so I never hold two mutable borrows of the same `Vec` at once, and `remove_node` returns the owned `Node` so callers don't double-`take`.
- `put` uses `key.clone()` for the stored node while moving the original into the map, avoiding a double borrow.
- `iter` uses `std::iter::from_fn` walking the list from `head` to `tail`.

All operations except `iter` and `clear` are O(1) on average.