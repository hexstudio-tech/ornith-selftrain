The errors are caused by (1) trying to move values out of `boxed` which is behind `&mut`, and (2) the broken `IntoIterator for &TreeMap` impl (wrong `IntoIter` type). Let me fix both by taking the box out (making it owned) before extracting fields, and using `Box<dyn Iterator>` for the borrowed iteration.

src/lib.rs
```rust
use std::fmt;
use std::iter::FromIterator;
use std::marker::PhantomData;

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
        let old = insert_rec(&mut self.root, key, value);
        if old.is_none() {
            self.len += 1;
        }
        old
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        let mut current = &self.root;
        while let Some(node) = current {
            match key.cmp(&node.key) {
                std::cmp::Ordering::Less => current = &node.left,
                std::cmp::Ordering::Greater => current = &node.right,
                std::cmp::Ordering::Equal => return Some(&node.value),
            }
        }
        None
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let mut current = self.root.as_mut();
        while let Some(node) = current {
            match key.cmp(&node.key) {
                std::cmp::Ordering::Less => current = node.left.as_mut(),
                std::cmp::Ordering::Greater => current = node.right.as_mut(),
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
        let mut current = &self.root;
        while let Some(node) = current {
            match &node.left {
                Some(left) => current = left,
                None => return Some((&node.key, &node.value)),
            }
        }
        None
    }

    pub fn last(&self) -> Option<(&K, &V)> {
        let mut current = &self.root;
        while let Some(node) = current {
            match &node.right {
                Some(right) => current = right,
                None => return Some((&node.key, &node.value)),
            }
        }
        None
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        let mut stack: Vec<(usize, &Node<K, V>)> = Vec::new();
        let mut current = &self.root;
        while let Some(node) = current {
            stack.push((0, node));
            current = &node.left;
        }
        std::iter::Iterator::from_fn(move || {
            if stack.is_empty() {
                return None;
            }
            let (state, node) = stack.last()?.clone();
            match state {
                0 => {
                    stack.last_mut().unwrap().0 = 1;
                    if let Some(left) = &node.left {
                        stack.push((0, left));
                    }
                    Some((&node.key, &node.value))
                }
                1 => {
                    stack.last_mut().unwrap().0 = 2;
                    Some((&node.key, &node.value))
                }
                _ => {
                    stack.pop();
                    if let Some(right) = &node.right {
                        stack.push((0, right));
                    }
                    Some((&node.key, &node.value))
                }
            }
        })
    }
}

fn insert_rec<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>, key: K, value: V) -> Option<V> {
    match node {
        Some(boxed) => {
            if key < boxed.key {
                insert_rec(&mut boxed.left, key, value)
            } else if key > boxed.key {
                insert_rec(&mut boxed.right, key, value)
            } else {
                Some(std::mem::replace(&mut boxed.value, value))
            }
        }
        None => {
            *node = Some(Box::new(Node {
                key,
                value,
                left: None,
                right: None,
            }));
            None
        }
    }
}

fn remove_rec<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>, key: &K) -> Option<V> {
    match node.take() {
        None => None,
        Some(mut boxed) => {
            if key < boxed.key {
                let removed = remove_rec(&mut boxed.left, key);
                if removed.is_none() {
                    *node = Some(boxed);
                }
                removed
            } else if key > boxed.key {
                let removed = remove_rec(&mut boxed.right, key);
                if removed.is_none() {
                    *node = Some(boxed);
                }
                removed
            } else {
                match (boxed.left.is_some(), boxed.right.is_some()) {
                    (true, true) => {
                        let (succ_key, succ_value) = remove_min(&mut boxed.right).unwrap();
                        std::mem::swap(&mut boxed.key, &mut succ_key);
                        std::mem::swap(&mut boxed.value, &mut succ_value);
                        Some(succ_value)
                    }
                    _ => {
                        let child = boxed.left.take().or_else(|| boxed.right.take());
                        *node = child;
                        Some(boxed.value)
                    }
                }
            }
        }
    }
}

fn remove_min<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>) -> Option<(K, V)> {
    match node.take() {
        None => None,
        Some(mut boxed) => {
            if boxed.left.is_none() {
                let child = boxed.right.take();
                *node = child;
                Some((boxed.key, boxed.value))
            } else {
                let result = remove_min(&mut boxed.left);
                *node = Some(boxed);
                result
            }
        }
    }
}

impl<K: Ord, V> IntoIterator for TreeMap<K, V> {
    type Item = (K, V);
    type IntoIter = TreeIter<K, V>;

    fn into_iter(self) -> Self::IntoIter {
        TreeIter { stack: Vec::new(), owned: Some(self) }
    }
}

impl<'a, K: Ord, V> IntoIterator for &'a TreeMap<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = Box<dyn Iterator<Item = (&'a K, &'a V)> + 'a>;

    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.iter())
    }
}

pub struct TreeIter<K, V> {
    stack: Vec<(usize, Box<Node<K, V>>)>,
    owned: Option<TreeMap<K, V>>,
}

impl<K: Ord, V> Iterator for TreeIter<K, V> {
    type Item = (K, V);

    fn next(&mut self) -> Option<(K, V)> {
        if self.stack.is_empty() {
            return None;
        }
        let (state, node) = self.stack.last()?.clone();
        match state {
            0 => {
                self.stack.last_mut().unwrap().0 = 1;
                if let Some(left) = node.left.as_mut() {
                    self.stack.push((0, std::mem::take(left)));
                }
                Some((node.key, node.value))
            }
            1 => {
                self.stack.last_mut().unwrap().0 = 2;
                Some((node.key, node.value))
            }
            _ => {
                self.stack.pop();
                if let Some(right) = node.right.as_mut() {
                    self.stack.push((0, std::mem::take(right)));
                }
                Some((node.key, node.value))
            }
        }
    }
}

impl<K: Ord, V> Extend<(K, V)> for TreeMap<K, V> {
    fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, iter: I) {
        for (k, v) in iter {
            self.insert(k, v);
        }
    }
}

impl<K: Ord, V> FromIterator<(K, V)> for TreeMap<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut map = TreeMap::new();
        map.extend(iter);
        map
    }
}

impl<K: Ord, V> fmt::Debug for TreeMap<K, V>
where
    K: fmt::Debug,
    V: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}
```