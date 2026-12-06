Looking at this problem, I need a data structure that supports O(1) operations while maintaining insertion/reuse order. The classic approach is a `HashMap` plus an intrusive doubly-linked list, using raw pointers to satisfy the borrow checker.

Let me implement it carefully:

src/lib.rs
```rust
use std::collections::HashMap;
use std::hash::Hash;
use std::marker::PhantomData;
use std::ptr::NonNull;

struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<NonNull<Node<K, V>>>,
    next: Option<NonNull<Node<K, V>>>,
}

pub struct LruCache<K, V> {
    map: HashMap<K, Box<Node<K, V>>>,
    head: Option<NonNull<Node<K, V>>>, // most recently used
    tail: Option<NonNull<Node<K, V>>>, // least recently used
    capacity: usize,
    _marker: PhantomData<(K, V)>,
}

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        LruCache {
            map: HashMap::new(),
            head: None,
            tail: None,
            capacity,
            _marker: PhantomData,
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
        self.head = None;
        self.tail = None;
    }

    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        if self.capacity == 0 {
            return Some((key, value));
        }

        if let Some(box_node) = self.map.get_mut(&key) {
            let node = NonNull::from(box_node.as_ref());
            unsafe {
                self.detach(node);
                self.push_front(node);
            }
            let box_node = self.map.get_mut(&key).unwrap();
            let node = box_node.as_mut();
            let old = std::mem::replace(&mut node.value, value);
            return None;
        }

        let mut box_node = Box::new(Node {
            key,
            value,
            prev: None,
            next: None,
        });
        let node = NonNull::from(box_node.as_ref());
        unsafe {
            self.push_front(node);
        }
        self.map.insert(key, box_node);

        if self.map.len() > self.capacity {
            let tail = self.pop_back();
            let key = tail.as_ref().key.clone();
            self.map.remove(&key);
        }

        None
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        if self.capacity == 0 {
            return None;
        }
        let node = {
            let box_node = self.map.get_mut(key)?;
            NonNull::from(box_node.as_ref())
        };
        unsafe {
            self.detach(node);
            self.push_front(node);
        }
        let box_node = self.map.get_mut(key).unwrap();
        Some(&box_node.value)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        if self.capacity == 0 {
            return None;
        }
        let node = {
            let box_node = self.map.get_mut(key)?;
            NonNull::from(box_node.as_ref())
        };
        unsafe {
            self.detach(node);
            self.push_front(node);
        }
        let box_node = self.map.get_mut(key).unwrap();
        Some(&mut box_node.value)
    }

    pub fn peek(&self, key: &K) -> Option<&V> {
        if self.capacity == 0 {
            return None;
        }
        self.map.get(key).map(|b| &b.value)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        if self.capacity == 0 {
            return false;
        }
        self.map.contains_key(key)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let box_node = self.map.remove(key)?;
        let node = NonNull::from(box_node.as_ref());
        unsafe {
            self.detach(node);
        }
        let Node { key: _, value, .. } = *box_node;
        Some(value)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        LruIter {
            current: self.head,
            _marker: PhantomData,
        }
    }

    // --- intrusive list helpers (unsafe: operate on raw pointers) ---

    unsafe fn detach(&mut self, node: NonNull<Node<K, V>>) {
        let (prev, next) = {
            let n = node.as_mut();
            (n.prev, n.next)
        };
        if let Some(prev) = prev {
            prev.as_mut().next = next;
        } else {
            self.head = next;
        }
        if let Some(next) = next {
            next.as_mut().prev = prev;
        } else {
            self.tail = prev;
        }
    }

    unsafe fn push_front(&mut self, node: NonNull<Node<K, V>>) {
        let n = node.as_mut();
        n.prev = None;
        n.next = self.head;
        if let Some(head) = self.head {
            head.as_mut().prev = Some(node);
        } else {
            self.tail = Some(node);
        }
        self.head = Some(node);
    }

    unsafe fn pop_back(&mut self) -> NonNull<Node<K, V>> {
        let tail = self.tail.expect("pop from empty list");
        self.detach(tail);
        tail
    }
}

struct LruIter<'a, K, V> {
    current: Option<NonNull<Node<K, V>>>,
    _marker: PhantomData<&'a Node<K, V>>,
}

impl<'a, K, V> Iterator for LruIter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.current?;
        let r = node.as_ref();
        self.current = r.next;
        Some((&r.key, &r.value))
    }
}
```

Key design points:

- **`HashMap<K, Box<Node>>`** gives O(1) lookups; the `Box` keeps node addresses stable so `NonNull` pointers remain valid.
- **Intrusive doubly-linked list** (`head` = MRU, `tail` = LRU) with `detach`/`push_front`/`pop_back` in O(1). Raw pointers bypass the borrow checker so I can reorder nodes and then return a reference into the (unchanged-memory) node.
- **`put`**: replaces in place (moving to front, returns `None`) or inserts new and evicts the tail when over capacity (returns the evicted `(K, V)`). Capacity 0 short-circuits.
- **`remove`** extracts the value by destructuring the `Box` (works for any `V`, no `Default` needed) after detaching from the list.
- **`iter`** walks from `head` to `tail` (MRU → LRU) via `next` pointers, using a `PhantomData<&'a Node>` to tie the returned references' lifetime to `&self`.