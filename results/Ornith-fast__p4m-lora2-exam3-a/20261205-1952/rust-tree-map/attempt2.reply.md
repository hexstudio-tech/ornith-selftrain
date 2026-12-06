Looking at the errors, I need to fix several issues:
1. `std::mem::take` needs `Default` — I'll own the box instead to move values out without `Clone`/`Default`.
2. Self-referential borrow issues in `remove` — restructure to own the box.
3. `first`/`last` type mismatches — use `&Node` references consistently.
4. `Default` impl needs `Ord` bound.

src/lib.rs
```rust
use std::cmp::Ordering;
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
        let old = Self::insert_node(&mut self.root, key, value);
        if old.is_none() {
            self.len += 1;
        }
        old
    }

    fn insert_node(node: &mut Option<Box<Node<K, V>>>, key: K, value: V) -> Option<V> {
        match node {
            None => {
                *node = Some(Box::new(Node {
                    key,
                    value,
                    left: None,
                    right: None,
                }));
                None
            }
            Some(boxed) => match key.cmp(&boxed.key) {
                Ordering::Less => Self::insert_node(&mut boxed.left, key, value),
                Ordering::Greater => Self::insert_node(&mut boxed.right, key, value),
                Ordering::Equal => Some(std::mem::replace(&mut boxed.value, value)),
            },
        }
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        let mut cur = &self.root;
        while let Some(boxed) = cur {
            match key.cmp(&boxed.key) {
                Ordering::Less => cur = &boxed.left,
                Ordering::Greater => cur = &boxed.right,
                Ordering::Equal => return Some(&boxed.value),
            }
        }
        None
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let mut cur = &mut self.root;
        while let Some(boxed) = cur {
            match key.cmp(&boxed.key) {
                Ordering::Less => cur = &mut boxed.left,
                Ordering::Greater => cur = &mut boxed.right,
                Ordering::Equal => return Some(&mut boxed.value),
            }
        }
        None
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let removed = Self::remove_node(&mut self.root, key);
        if removed.is_some() {
            self.len -= 1;
        }
        removed
    }

    fn remove_node(node: &mut Option<Box<Node<K, V>>>, key: &K) -> Option<V> {
        match node.take() {
            None => None,
            Some(mut boxed) => match key.cmp(&boxed.key) {
                Ordering::Less => {
                    let result = Self::remove_node(&mut boxed.left, key);
                    *node = Some(boxed);
                    result
                }
                Ordering::Greater => {
                    let result = Self::remove_node(&mut boxed.right, key);
                    *node = Some(boxed);
                    result
                }
                Ordering::Equal => {
                    if boxed.left.is_none() {
                        let right = boxed.right.take();
                        let value = boxed.value;
                        *node = right;
                        Some(value)
                    } else if boxed.right.is_none() {
                        let left = boxed.left.take();
                        let value = boxed.value;
                        *node = left;
                        Some(value)
                    } else {
                        let (successor_key, successor_value) =
                            Self::remove_min(&mut boxed.right).unwrap();
                        boxed.key = successor_key;
                        boxed.value = successor_value;
                        *node = Some(boxed);
                        Some(successor_value)
                    }
                }
            },
        }
    }

    fn remove_min(node: &mut Option<Box<Node<K, V>>>) -> Option<(K, V)> {
        match node.take() {
            None => None,
            Some(mut boxed) => {
                if boxed.left.is_none() {
                    let right = boxed.right.take();
                    let key = boxed.key;
                    let value = boxed.value;
                    *node = right;
                    Some((key, value))
                } else {
                    let result = Self::remove_min(&mut boxed.left);
                    *node = Some(boxed);
                    result
                }
            }
        }
    }

    pub fn first(&self) -> Option<(&K, &V)> {
        let mut cur: Option<&Node<K, V>> = self.root.as_deref();
        loop {
            let node = cur?;
            match &node.left {
                Some(l) => cur = Some(l),
                None => return Some((&node.key, &node.value)),
            }
        }
    }

    pub fn last(&self) -> Option<(&K, &V)> {
        let mut cur: Option<&Node<K, V>> = self.root.as_deref();
        loop {
            let node = cur?;
            match &node.right {
                Some(r) => cur = Some(r),
                None => return Some((&node.key, &node.value)),
            }
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        InOrderIterator::new(&self.root)
    }
}

struct InOrderIterator<'a, K, V> {
    stack: Vec<&'a Box<Node<K, V>>>,
}

impl<'a, K, V> InOrderIterator<'a, K, V> {
    fn new(root: &'a Option<Box<Node<K, V>>>) -> Self {
        let mut iter = InOrderIterator {
            stack: Vec::new(),
        };
        let mut node = root;
        while let Some(boxed) = node {
            iter.stack.push(boxed);
            node = &boxed.left;
        }
        iter
    }
}

impl<'a, K, V> Iterator for InOrderIterator<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        let boxed = self.stack.pop()?;
        let mut node = &boxed.right;
        while let Some(b) = node {
            self.stack.push(b);
            node = &b.left;
        }
        Some((&boxed.key, &boxed.value))
    }
}

impl<K: Ord, V> IntoIterator for TreeMap<K, V> {
    type Item = (K, V);
    type IntoIter = std::vec::IntoIter<(K, V)>;

    fn into_iter(self) -> Self::IntoIter {
        let mut vec = Vec::with_capacity(self.len);
        collect_owned(self.root, &mut vec);
        vec.into_iter()
    }
}

fn collect_owned(node: Option<Box<Node<K, V>>>, out: &mut Vec<(K, V)>) {
    if let Some(boxed) = node {
        collect_owned(boxed.left.take(), out);
        out.push((boxed.key, boxed.value));
        collect_owned(boxed.right.take(), out);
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

impl<K, V> Default for TreeMap<K, V> {
    fn default() -> Self {
        TreeMap::new()
    }
}

impl<K: Ord + fmt::Debug, V: fmt::Debug> fmt::Debug for TreeMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{{");
        for (i, (k, v)) in self.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{:?}: {:?}", k, v)?;
        }
        write!(f, "}}")
    }
}
```