Looking at the errors, I need to fix:
1. `new_node` needs to be wrapped in `Box::new()`
2. The `IntoIterator`/`Debug` impls call `self.iter()` which requires `K: Ord` — I'll construct the iterators directly instead
3. Borrow-after-move in `ConsumingIter::new` and `next` — take the child before pushing the node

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
        None => (
            Some(Box::new(Node {
                key,
                value,
                left: None,
                right: None,
            })),
            None,
        ),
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
                            (Some(Box::new(new_node)), Some(old))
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
        let mut iter = InOrderIter {
            stack: Vec::new(),
        };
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
        InOrderIter::new(&self.root)
    }
}

struct ConsumingIter<K, V> {
    stack: Vec<Box<Node<K, V>>>,
}

impl<K, V> ConsumingIter<K, V> {
    fn new(root: Option<Box<Node<K, V>>>) -> Self {
        let mut iter = ConsumingIter {
            stack: Vec::new(),
        };
        let mut cur = root;
        while let Some(mut node) = cur {
            cur = node.left.take();
            iter.stack.push(node);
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
            cur = n.left.take();
            self.stack.push(n);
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
        for (k, v) in InOrderIter::new(&self.root) {
            map.entry(k, v);
        }
        map.finish()
    }
}
```