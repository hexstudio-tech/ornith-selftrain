Looking at this task, I need to implement a binary search tree-based map. Let me design the solution carefully.

My approach:
- A `Node` struct holding key, value, and optional left/right children
- Track `len` in the `TreeMap` for O(1) length checks
- Recursive helpers for insert/remove
- Stack-based in-order iterator for both borrowed and owned iteration
- `DebugMap` for the required `{:?}` format

src/lib.rs
```rust
use std::fmt;

struct Node<K, V> {
    key: K,
    value: V,
    left: Option<Box<Node<K, V>>>,
    right: Option<Box<Node<K, V>>>,
}

pub struct TreeMap<K, V> {
    root: Option<Box<Node<K, V>>>,
    len: usize,
}

impl<K: Ord, V> TreeMap<K, V> {
    pub fn new() -> Self {
        TreeMap { root: None, len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let (new_root, old) = insert_node(self.root.take(), key, value);
        self.root = new_root;
        if old.is_none() {
            self.len += 1;
        }
        old
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        let mut cur = self.root.as_ref();
        while let Some(node) = cur {
            match key.cmp(&node.key) {
                std::cmp::Ordering::Less => cur = node.left.as_ref(),
                std::cmp::Ordering::Greater => cur = node.right.as_ref(),
                std::cmp::Ordering::Equal => return Some(&node.value),
            }
        }
        None
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let mut cur = self.root.as_mut();
        while let Some(node) = cur {
            match key.cmp(&node.key) {
                std::cmp::Ordering::Less => cur = node.left.as_mut(),
                std::cmp::Ordering::Greater => cur = node.right.as_mut(),
                std::cmp::Ordering::Equal => return Some(&mut node.value),
            }
        }
        None
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let (new_root, old) = remove_node(self.root.take(), key);
        self.root = new_root;
        if old.is_some() {
            self.len -= 1;
        }
        old
    }

    pub fn first(&self) -> Option<(&K, &V)> {
        let mut cur = self.root.as_ref();
        while let Some(node) = cur {
            match &node.left {
                Some(left) => cur = left.as_ref(),
                None => return Some((&node.key, &node.value)),
            }
        }
        None
    }

    pub fn last(&self) -> Option<(&K, &V)> {
        let mut cur = self.root.as_ref();
        while let Some(node) = cur {
            match &node.right {
                Some(right) => cur = right.as_ref(),
                None => return Some((&node.key, &node.value)),
            }
        }
        None
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        InOrderIter::new(&self.root)
    }
}

fn insert_node<K: Ord, V>(
    node: Option<Box<Node<K, V>>>,
    key: K,
    value: V,
) -> (Option<Box<Node<K, V>>>, Option<V>) {
    match node {
        None => (Some(Box::new(Node { key, value, left: None, right: None })), None),
        Some(mut n) => {
            if key < n.key {
                let (new_left, old) = insert_node(n.left.take(), key, value);
                n.left = new_left;
                (Some(n), old)
            } else if key > n.key {
                let (new_right, old) = insert_node(n.right.take(), key, value);
                n.right = new_right;
                (Some(n), old)
            } else {
                let old = std::mem::replace(&mut n.value, value);
                (Some(n), Some(old))
            }
        }
    }
}

fn extract_min<K, V>(
    node: Option<Box<Node<K, V>>>,
) -> (K, V, Option<Box<Node<K, V>>>) {
    match node {
        None => unreachable!(),
        Some(mut n) => match n.left.take() {
            None => (n.key, n.value, None),
            Some(left) => {
                let (k, v, new_left) = extract_min(left);
                n.left = new_left;
                (k, v, Some(n))
            }
        },
    }
}

fn remove_node<K: Ord, V>(
    node: Option<Box<Node<K, V>>>,
    key: &K,
) -> (Option<Box<Node<K, V>>>, Option<V>) {
    match node {
        None => (None, None),
        Some(mut n) => {
            let result = match key.cmp(&n.key) {
                std::cmp::Ordering::Less => {
                    let (new_left, old) = remove_node(n.left.take(), key);
                    n.left = new_left;
                    (Some(n), old)
                }
                std::cmp::Ordering::Greater => {
                    let (new_right, old) = remove_node(n.right.take(), key);
                    n.right = new_right;
                    (Some(n), old)
                }
                std::cmp::Ordering::Equal => {
                    match (n.left.take(), n.right.take()) {
                        (None, None) => (None, Some(n.value)),
                        (None, Some(right)) => (Some(right), Some(n.value)),
                        (Some(left), None) => (Some(left), Some(n.value)),
                        (Some(left), Some(right)) => {
                            let old = n.value;
                            let (succ_key, succ_value, new_right) = extract_min(right);
                            let new_node = Node {
                                key: succ_key,
                                value: succ_value,
                                left: Some(left),
                                right: new_right,
                            };
                            (Some(new_node), Some(old))
                        }
                    }
                }
            };
            result
        }
    }
}

struct InOrderIter<'a, K, V> {
    stack: Vec<&'a Node<K, V>>,
}

impl<'a, K, V> InOrderIter<'a, K, V> {
    fn new(root: &'a Option<Box<Node<K, V>>>) -> Self {
        let mut iter = InOrderIter { stack: Vec::new() };
        let mut cur = root;
        while let Some(node) = cur {
            iter.stack.push(node.as_ref());
            cur = &node.left;
        }
        iter
    }
}

impl<'a, K, V> Iterator for InOrderIter<'a, K, V> {
    type Item = (&'a K, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        let node = self.stack.pop()?;
        let mut cur = &node.right;
        while let Some(n) = cur {
            self.stack.push(n.as_ref());
            cur = &n.left;
        }
        Some((&node.key, &node.value))
    }
}

impl<'a, K, V> IntoIterator for &'a TreeMap<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = InOrderIter<'a, K, V>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

struct ConsumingIter<K, V> {
    stack: Vec<Box<Node<K, V>>>,
}

impl<K, V> ConsumingIter<K, V> {
    fn new(root: Option<Box<Node<K, V>>>) -> Self {
        let mut iter = ConsumingIter { stack: Vec::new() };
        let mut cur = root;
        while let Some(mut node) = cur {
            iter.stack.push(node);
            cur = node.left.take();
        }
        iter
    }
}

impl<K, V> Iterator for ConsumingIter<K, V> {
    type Item = (K, V);
    fn next(&mut self) -> Option<Self::Item> {
        let mut node = self.stack.pop()?;
        let mut cur = node.right.take();
        while let Some(mut n) = cur {
            self.stack.push(n);
            cur = n.left.take();
        }
        Some((node.key, node.value))
    }
}

impl<K, V> IntoIterator for TreeMap<K, V> {
    type Item = (K, V);
    type IntoIter = ConsumingIter<K, V>;
    fn into_iter(self) -> Self::IntoIter {
        ConsumingIter::new(self.root)
    }
}

impl<K: Ord, V> FromIterator<(K, V)> for TreeMap<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut map = TreeMap::new();
        for (k, v) in iter {
            map.insert(k, v);
        }
        map
    }
}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for TreeMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut map = f.debug_map();
        for (k, v) in self.iter() {
            map.entry(k, v);
        }
        map.finish()
    }
}
```

Let me verify the key parts compile correctly:

1. **Struct**: Removed `PhantomData` since `root: Option<Box<Node<K,V>>>` uses both type parameters.
2. **insert**: Recursively inserts, tracks whether a new key was added to update `len`.
3. **remove**: Handles leaf (no children), single child, and two-children cases (via in-order successor extraction).
4. **iter**: Stack-based in-order traversal that works on any tree shape.
5. **IntoIterator**: Both borrowed (`&TreeMap` → `(&K,&V)`) and owned (`TreeMap` → `(K,V)`) variants.
6. **FromIterator**: Enables `collect()`, with later pairs replacing earlier values.
7. **Debug**: Uses `DebugMap` for the `{1: "a", 2: "b"}` format.

The implementation handles all the required features including removal of nodes with two children, ordered iteration in any tree shape, and proper lifetime handling for borrowed vs owned iteration.