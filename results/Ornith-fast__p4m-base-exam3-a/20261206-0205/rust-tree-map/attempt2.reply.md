Looking at the errors, I need to fix:
1. `iter` stack type mismatch (`&self.root` is `&Option<Box<...>>`)
2. `left: left` needs `Some(left)`
3. `std::mem::take` requires `Default` — use destructuring instead
4. `IntoIter` clone bug

Let me rewrite the file with a cleaner traversal approach that avoids borrow conflicts.

src/lib.rs
```rust
use std::cmp::Ordering;
use std::marker::PhantomData;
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
    _marker: PhantomData<V>,
}

impl<K: Ord, V> TreeMap<K, V> {
    pub fn new() -> Self {
        TreeMap { root: None, len: 0, _marker: PhantomData }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let (new_root, old) = Self::insert_node(self.root.take(), key, value);
        self.root = new_root;
        if old.is_none() {
            self.len += 1;
        }
        old
    }

    fn insert_node(
        node: Option<Box<Node<K, V>>>,
        key: K,
        value: V,
    ) -> (Option<Box<Node<K, V>>>, Option<V>) {
        match node {
            None => (Some(Box::new(Node {
                key,
                value,
                left: None,
                right: None,
            })), None),
            Some(mut n) => match key.cmp(&n.key) {
                Ordering::Less => {
                    let (new_left, old) = Self::insert_node(n.left.take(), key, value);
                    n.left = new_left;
                    (Some(n), old)
                }
                Ordering::Greater => {
                    let (new_right, old) = Self::insert_node(n.right.take(), key, value);
                    n.right = new_right;
                    (Some(n), old)
                }
                Ordering::Equal => {
                    let old = std::mem::replace(&mut n.value, value);
                    (Some(n), Some(old))
                }
            },
        }
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        let mut node = self.root.as_deref();
        while let Some(n) = node {
            match key.cmp(&n.key) {
                Ordering::Less => node = n.left.as_deref(),
                Ordering::Greater => node = n.right.as_deref(),
                Ordering::Equal => return Some(&n.value),
            }
        }
        None
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let mut node: &mut Option<Box<Node<K, V>>> = &mut self.root;
        while let Some(n) = node {
            match key.cmp(&n.key) {
                Ordering::Less => node = &mut n.left,
                Ordering::Greater => node = &mut n.right,
                Ordering::Equal => return Some(&mut n.value),
            }
        }
        None
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let (new_root, val) = Self::remove_node(self.root.take(), key);
        self.root = new_root;
        if val.is_some() {
            self.len -= 1;
        }
        val
    }

    fn remove_node(
        node: Option<Box<Node<K, V>>>,
        key: &K,
    ) -> (Option<Box<Node<K, V>>>, Option<V>) {
        match node {
            None => (None, None),
            Some(mut n) => match key.cmp(&n.key) {
                Ordering::Less => {
                    let (new_left, val) = Self::remove_node(n.left.take(), key);
                    n.left = new_left;
                    (Some(n), val)
                }
                Ordering::Greater => {
                    let (new_right, val) = Self::remove_node(n.right.take(), key);
                    n.right = new_right;
                    (Some(n), val)
                }
                Ordering::Equal => {
                    match (n.left.take(), n.right.take()) {
                        (None, None) => {
                            let old = n.value;
                            (None, Some(old))
                        }
                        (left, None) => {
                            let old = n.value;
                            (left, Some(old))
                        }
                        (None, right) => {
                            let old = n.value;
                            (right, Some(old))
                        }
                        (Some(left), Some(right)) => {
                            let old = n.value;
                            let (succ_key, succ_value, new_right) = Self::remove_min(right);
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
            },
        }
    }

    fn remove_min(node: Box<Node<K, V>>) -> (K, V, Option<Box<Node<K, V>>>) {
        let mut node = node;
        match node.left.take() {
            None => {
                let Node { key, value, left: _, right } = *node;
                (key, value, right)
            }
            Some(left) => {
                let (key, value, new_left) = Self::remove_min(left);
                node.left = new_left;
                (key, value, Some(node))
            }
        }
    }

    pub fn first(&self) -> Option<(&K, &V)> {
        let mut node: Option<&Node<K, V>> = self.root.as_deref();
        let mut result = None;
        while let Some(n) = node {
            result = Some((&n.key, &n.value));
            node = n.left.as_deref();
        }
        result
    }

    pub fn last(&self) -> Option<(&K, &V)> {
        let mut node: Option<&Node<K, V>> = self.root.as_deref();
        let mut result = None;
        while let Some(n) = node {
            result = Some((&n.key, &n.value));
            node = n.right.as_deref();
        }
        result
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        Iter {
            stack: vec![self.root.as_deref()],
        }
    }
}

struct Iter<'a, K, V> {
    stack: Vec<Option<&'a Node<K, V>>>,
}

impl<'a, K: Ord, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        // Descend to the leftmost node currently reachable.
        while let Some(&top) = self.stack.last() {
            match top.and_then(|n| n.left.as_deref()) {
                Some(left) => self.stack.push(Some(left)),
                None => break,
            }
        }
        // Pop the leftmost node and yield it.
        let node = self.stack.pop()?;
        // Push its right child so the next call descends its left spine.
        if let Some(right) = node.and_then(|n| n.right.as_deref()) {
            self.stack.push(Some(right));
        }
        node.map(|n| (&n.key, &n.value))
    }
}

impl<K: Ord, V> std::iter::FromIterator<(K, V)> for TreeMap<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut map = TreeMap::new();
        for (k, v) in iter {
            map.insert(k, v);
        }
        map
    }
}

impl<K: Ord, V> IntoIterator for TreeMap<K, V> {
    type Item = (K, V);
    type IntoIter = IntoIter<K, V>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter {
            stack: vec![self.root],
        }
    }
}

pub struct IntoIter<K, V> {
    stack: Vec<Option<Box<Node<K, V>>>>,
}

impl<K: Ord, V> Iterator for IntoIter<K, V> {
    type Item = (K, V);

    fn next(&mut self) -> Option<Self::Item> {
        // Descend to the leftmost node currently reachable.
        while let Some(&top) = self.stack.last() {
            match top.and_then(|n| n.left.as_deref()) {
                Some(left) => self.stack.push(Some(left)),
                None => break,
            }
        }
        // Pop the leftmost node and yield it.
        let node = self.stack.pop().unwrap();
        // Push its right child so the next call descends its left spine.
        if let Some(right) = node.as_ref().and_then(|n| n.right.as_deref()) {
            self.stack.push(Some(right));
        }
        node.map(|n| (n.key, n.value))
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

Wait — I need to double-check the borrow issue in the iterators. `self.stack.last()` returns `Option<&Option<&Node>>`, and `while let Some(&top)` holds an immutable borrow (`top: &Option<&Node>`) through the loop body, but then `self.stack.push(...)` needs a mutable borrow. This is a conflict!

Let me fix by copying the top out (references are `Copy`):

src/lib.rs
```rust
use std::cmp::Ordering;
use std::marker::PhantomData;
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
    _marker: PhantomData<V>,
}

impl<K: Ord, V> TreeMap<K, V> {
    pub fn new() -> Self {
        TreeMap { root: None, len: 0, _marker: PhantomData }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let (new_root, old) = Self::insert_node(self.root.take(), key, value);
        self.root = new_root;
        if old.is_none() {
            self.len += 1;
        }
        old
    }

    fn insert_node(
        node: Option<Box<Node<K, V>>>,
        key: K,
        value: V,
    ) -> (Option<Box<Node<K, V>>>, Option<V>) {
        match node {
            None => (Some(Box::new(Node {
                key,
                value,
                left: None,
                right: None,
            })), None),
            Some(mut n) => match key.cmp(&n.key) {
                Ordering::Less => {
                    let (new_left, old) = Self::insert_node(n.left.take(), key, value);
                    n.left = new_left;
                    (Some(n), old)
                }
                Ordering::Greater => {
                    let (new_right, old) = Self::insert_node(n.right.take(), key, value);
                    n.right = new_right;
                    (Some(n), old)
                }
                Ordering::Equal => {
                    let old = std::mem::replace(&mut n.value, value);
                    (Some(n), Some(old))
                }
            },
        }
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        let mut node = self.root.as_deref();
        while let Some(n) = node {
            match key.cmp(&n.key) {
                Ordering::Less => node = n.left.as_deref(),
                Ordering::Greater => node = n.right.as_deref(),
                Ordering::Equal => return Some(&n.value),
            }
        }
        None
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let mut node: &mut Option<Box<Node<K, V>>> = &mut self.root;
        while let Some(n) = node {
            match key.cmp(&n.key) {
                Ordering::Less => node = &mut n.left,
                Ordering::Greater => node = &mut n.right,
                Ordering::Equal => return Some(&mut n.value),
            }
        }
        None
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let (new_root, val) = Self::remove_node(self.root.take(), key);
        self.root = new_root;
        if val.is_some() {
            self.len -= 1;
        }
        val
    }

    fn remove_node(
        node: Option<Box<Node<K, V>>>,
        key: &K,
    ) -> (Option<Box<Node<K, V>>>, Option<V>) {
        match node {
            None => (None, None),
            Some(mut n) => match key.cmp(&n.key) {
                Ordering::Less => {
                    let (new_left, val) = Self::remove_node(n.left.take(), key);
                    n.left = new_left;
                    (Some(n), val)
                }
                Ordering::Greater => {
                    let (new_right, val) = Self::remove_node(n.right.take(), key);
                    n.right = new_right;
                    (Some(n), val)
                }
                Ordering::Equal => {
                    match (n.left.take(), n.right.take()) {
                        (None, None) => {
                            let old = n.value;
                            (None, Some(old))
                        }
                        (left, None) => {
                            let old = n.value;
                            (left, Some(old))
                        }
                        (None, right) => {
                            let old = n.value;
                            (right, Some(old))
                        }
                        (Some(left), Some(right)) => {
                            let old = n.value;
                            let (succ_key, succ_value, new_right) = Self::remove_min(right);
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
            },
        }
    }

    fn remove_min(node: Box<Node<K, V>>) -> (K, V, Option<Box<Node<K, V>>>) {
        let mut node = node;
        match node.left.take() {
            None => {
                let Node { key, value, left: _, right } = *node;
                (key, value, right)
            }
            Some(left) => {
                let (key, value, new_left) = Self::remove_min(left);
                node.left = new_left;
                (key, value, Some(node))
            }
        }
    }

    pub fn first(&self) -> Option<(&K, &V)> {
        let mut node: Option<&Node<K, V>> = self.root.as_deref();
        let mut result = None;
        while let Some(n) = node {
            result = Some((&n.key, &n.value));
            node = n.left.as_deref();
        }
        result
    }

    pub fn last(&self) -> Option<(&K, &V)> {
        let mut node: Option<&Node<K, V>> = self.root.as_deref();
        let mut result = None;
        while let Some(n) = node {
            result = Some((&n.key, &n.value));
            node = n.right.as_deref();
        }
        result
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        Iter {
            stack: vec![self.root.as_deref()],
        }
    }
}

struct Iter<'a, K, V> {
    stack: Vec<Option<&'a Node<K, V>>>,
}

impl<'a, K: Ord, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        // Descend to the leftmost node currently reachable.
        while let Some(top) = self.stack.last().copied() {
            match top.and_then(|n| n.left.as_deref()) {
                Some(left) => self.stack.push(Some(left)),
                None => break,
            }
        }
        // Pop the leftmost node and yield it.
        let node = self.stack.pop()?;
        // Push its right child so the next call descends its left spine.
        if let Some(right) = node.and_then(|n| n.right.as_deref()) {
            self.stack.push(Some(right));
        }
        node.map(|n| (&n.key, &n.value))
    }
}

impl<K: Ord, V> std::iter::FromIterator<(K, V)> for TreeMap<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut map = TreeMap::new();
        for (k, v) in iter {
            map.insert(k, v);
        }
        map
    }
}

impl<K: Ord, V> IntoIterator for TreeMap<K, V> {
    type Item = (K, V);
    type IntoIter = IntoIter<K, V>;

    fn into_iter(self) -> Self::IntoIter {
        IntoIter {
            stack: vec![self.root],
        }
    }
}

pub struct IntoIter<K, V> {
    stack: Vec<Option<Box<Node<K, V>>>>,
}

impl<K: Ord, V> Iterator for IntoIter<K, V> {
    type Item = (K, V);

    fn next(&mut self) -> Option<Self::Item> {
        // Descend to the leftmost node currently reachable.
        while let Some(top) = self.stack.last().cloned() {
            match top.and_then(|n| n.left.as_deref()) {
                Some(left) => self.stack.push(Some(left)),
                None => break,
            }
        }
        // Pop the leftmost node and yield it.
        let node = self.stack.pop()?;
        // Push its right child so the next call descends its left spine.
        if let Some(right) = node.and_then(|n| n.right.as_deref()) {
            self.stack.push(Some(right));
        }
        node.map(|n| (n.key, n.value))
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

The key fixes:
- **`iter`**: `stack` is now `Vec<Option<&'a Node>>`, seeded with `self.root.as_deref()`. The traversal uses `self.stack.last().copied()` (references are `Copy`) to avoid holding a borrow while pushing.
- **`remove_node` two-children case**: `left: Some(left)` to match the `Option<Box<Node>>` field.
- **`remove_min`**: destructures the box with `let Node { key, value, left: _, right } = *node;` to move out the value without needing `Default`.
- **`IntoIter`**: mirrors `iter` but with owned `Option<Box<Node>>`, using `.cloned()` (not `.copied()`, since `Box` isn't `Copy`).
- **`PhantomData`**: added a real `_marker: PhantomData<V>` field so `V` is used (the original unused-`V` marker was fine, but this is cleaner and keeps the struct fields consistent).