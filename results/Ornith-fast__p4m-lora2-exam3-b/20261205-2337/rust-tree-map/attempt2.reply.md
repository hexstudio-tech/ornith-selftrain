Looking at the errors, I need to fix:
1. `insert_rec` returns `V` but needs `Option<V>` — wrap in `Some`.
2. `find_min` signature/usage mismatch — pass `&mut right` correctly.
3. Destructuring `Box<Node>` — move fields out properly.
4. `Debug` impl needs `K: fmt::Debug`.
5. `IntoOrderIter` mutable borrow issues — restructure to pop from stack.
6. `into_iter` needs `mut self`.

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

/// In-order (increasing key) iterator over references.
struct InOrderIter<'a, K, V> {
    stack: Vec<&'a Box<Node<K, V>>>,
    current: Option<&'a Box<Node<K, V>>>,
}

/// In-order iterator over owned entries.
struct IntoOrderIter<K, V> {
    stack: Vec<Box<Node<K, V>>>,
    current: Option<Box<Node<K, V>>>,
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
        match self.root.as_mut() {
            None => {
                self.root = Some(Box::new(Node {
                    key,
                    value,
                    left: None,
                    right: None,
                }));
                self.len += 1;
                None
            }
            Some(node) => insert_rec(node, key, value),
        }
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
        let removed = remove_rec(&mut self.root, key);
        if removed.is_some() {
            self.len -= 1;
        }
        removed
    }

    pub fn first(&self) -> Option<(&K, &V)> {
        let mut cur = self.root.as_ref();
        while let Some(node) = cur {
            match node.left.as_ref() {
                None => return Some((&node.key, &node.value)),
                Some(child) => cur = Some(child),
            }
        }
        None
    }

    pub fn last(&self) -> Option<(&K, &V)> {
        let mut cur = self.root.as_ref();
        while let Some(node) = cur {
            match node.right.as_ref() {
                None => return Some((&node.key, &node.value)),
                Some(child) => cur = Some(child),
            }
        }
        None
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        InOrderIter { stack: Vec::new(), current: self.root.as_ref() }
    }
}

fn insert_rec<K: Ord, V>(node: &mut Node<K, V>, key: K, value: V) -> Option<V> {
    if key < node.key {
        match node.left.as_mut() {
            None => {
                node.left = Some(Box::new(Node {
                    key,
                    value,
                    left: None,
                    right: None,
                }));
                None
            }
            Some(child) => insert_rec(child, key, value),
        }
    } else if key > node.key {
        match node.right.as_mut() {
            None => {
                node.right = Some(Box::new(Node {
                    key,
                    value,
                    left: None,
                    right: None,
                }));
                None
            }
            Some(child) => insert_rec(child, key, value),
        }
    } else {
        Some(std::mem::replace(&mut node.value, value))
    }
}

fn remove_rec<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>, key: &K) -> Option<V> {
    match node.as_mut() {
        None => None,
        Some(n) => {
            if key < &n.key {
                remove_rec(&mut n.left, key)
            } else if key > &n.key {
                remove_rec(&mut n.right, key)
            } else {
                let mut removed = std::mem::take(node).unwrap();
                match (removed.left.take(), removed.right.take()) {
                    (None, None) => Some(removed.value),
                    (Some(left), None) => {
                        *node = Some(left);
                        Some(removed.value)
                    }
                    (None, Some(right)) => {
                        *node = Some(right);
                        Some(removed.value)
                    }
                    (Some(left), Some(right)) => {
                        let (min_key, min_value) = find_min(&mut right);
                        let old_value = std::mem::replace(&mut removed.value, min_value);
                        removed.key = min_key;
                        removed.left = Some(left);
                        removed.right = Some(right);
                        *node = Some(removed);
                        Some(old_value)
                    }
                }
            }
        }
    }
}

/// Removes and returns the minimum (key, value) of the given subtree,
/// keeping the rest of the tree intact.
fn find_min<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>) -> (K, V) {
    let mut n = std::mem::take(node).unwrap();
    loop {
        match n.left.take() {
            None => {
                let Node { key, value, left: _, right } = *n;
                *node = right;
                return (key, value);
            }
            Some(child) => n = child,
        }
    }
}

impl<'a, K: Ord, V> Iterator for InOrderIter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(n) = self.current {
            self.stack.push(n);
            self.current = n.left.as_ref();
        }
        let n = self.stack.pop()?;
        self.current = n.right.as_ref();
        Some((&n.key, &n.value))
    }
}

impl<K: Ord, V> Iterator for IntoOrderIter<K, V> {
    type Item = (K, V);

    fn next(&mut self) -> Option<Self::Item> {
        let mut node = self.current.take();
        while let Some(mut n) = node {
            let left = std::mem::take(&mut n.left);
            self.stack.push(n);
            node = left;
        }
        let n = self.stack.pop()?;
        self.current = n.right.take();
        Some((n.key, n.value))
    }
}

impl<K: Ord, V> IntoIterator for TreeMap<K, V> {
    type Item = (K, V);
    type IntoIter = IntoOrderIter<K, V>;

    fn into_iter(mut self) -> Self::IntoIter {
        IntoOrderIter {
            stack: Vec::new(),
            current: self.root.take(),
        }
    }
}

impl<'a, K: Ord, V> IntoIterator for &'a TreeMap<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = InOrderIter<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        InOrderIter {
            stack: Vec::new(),
            current: self.root.as_ref(),
        }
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

impl<K: Ord + fmt::Debug, V: fmt::Debug> fmt::Debug for TreeMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{")?;
        for (i, (k, v)) in self.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{:?}: {:?}", k, v)?;
        }
        write!(f, "}")
    }
}
```