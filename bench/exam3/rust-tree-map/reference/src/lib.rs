use std::cmp::Ordering::*;
use std::fmt;

type Link<K, V> = Option<Box<Node<K, V>>>;

struct Node<K, V> {
    key: K,
    value: V,
    left: Link<K, V>,
    right: Link<K, V>,
}

pub struct TreeMap<K, V> {
    root: Link<K, V>,
    len: usize,
}

impl<K: Ord, V> Default for TreeMap<K, V> {
    fn default() -> Self {
        TreeMap { root: None, len: 0 }
    }
}

fn find<'a, K: Ord, V>(mut link: &'a Link<K, V>, key: &K) -> Option<&'a Node<K, V>> {
    while let Some(n) = link {
        match key.cmp(&n.key) {
            Less => link = &n.left,
            Greater => link = &n.right,
            Equal => return Some(n),
        }
    }
    None
}

fn take_min<K, V>(link: &mut Link<K, V>) -> Box<Node<K, V>> {
    if link.as_ref().unwrap().left.is_some() {
        take_min(&mut link.as_mut().unwrap().left)
    } else {
        let mut n = link.take().unwrap();
        *link = n.right.take();
        n
    }
}

fn remove_at<K: Ord, V>(link: &mut Link<K, V>, key: &K) -> Option<V> {
    match key.cmp(&link.as_ref()?.key) {
        Less => remove_at(&mut link.as_mut().unwrap().left, key),
        Greater => remove_at(&mut link.as_mut().unwrap().right, key),
        Equal => {
            let mut n = link.take().unwrap();
            *link = match (n.left.take(), n.right.take()) {
                (None, r) => r,
                (l, None) => l,
                (l, r) => {
                    let mut r = r;
                    let mut m = take_min(&mut r);
                    m.left = l;
                    m.right = r;
                    Some(m)
                }
            };
            Some(n.value)
        }
    }
}

impl<K: Ord, V> TreeMap<K, V> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let mut link = &mut self.root;
        while let Some(n) = link {
            match key.cmp(&n.key) {
                Less => link = &mut n.left,
                Greater => link = &mut n.right,
                Equal => return Some(std::mem::replace(&mut n.value, value)),
            }
        }
        *link = Some(Box::new(Node { key, value, left: None, right: None }));
        self.len += 1;
        None
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        find(&self.root, key).map(|n| &n.value)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let mut link = &mut self.root;
        while let Some(n) = link {
            match key.cmp(&n.key) {
                Less => link = &mut n.left,
                Greater => link = &mut n.right,
                Equal => return Some(&mut n.value),
            }
        }
        None
    }

    pub fn contains_key(&self, key: &K) -> bool {
        find(&self.root, key).is_some()
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let v = remove_at(&mut self.root, key);
        self.len -= v.is_some() as usize;
        v
    }

    pub fn first(&self) -> Option<(&K, &V)> {
        self.iter().next()
    }

    pub fn last(&self) -> Option<(&K, &V)> {
        let mut n = self.root.as_ref()?;
        while let Some(r) = &n.right {
            n = r;
        }
        Some((&n.key, &n.value))
    }

    pub fn iter(&self) -> Iter<'_, K, V> {
        let mut it = Iter { stack: Vec::new() };
        it.push_left(&self.root);
        it
    }
}

pub struct Iter<'a, K, V> {
    stack: Vec<&'a Node<K, V>>,
}

impl<'a, K, V> Iter<'a, K, V> {
    fn push_left(&mut self, mut link: &'a Link<K, V>) {
        while let Some(n) = link {
            self.stack.push(n);
            link = &n.left;
        }
    }
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        let n = self.stack.pop()?;
        self.push_left(&n.right);
        Some((&n.key, &n.value))
    }
}

impl<'a, K: Ord, V> IntoIterator for &'a TreeMap<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = Iter<'a, K, V>;
    fn into_iter(self) -> Iter<'a, K, V> {
        self.iter()
    }
}

impl<K, V> IntoIterator for TreeMap<K, V> {
    type Item = (K, V);
    type IntoIter = std::vec::IntoIter<(K, V)>;
    fn into_iter(mut self) -> Self::IntoIter {
        let mut out = Vec::with_capacity(self.len);
        let mut stack: Vec<Box<Node<K, V>>> = Vec::new();
        let mut link = self.root.take();
        loop {
            while let Some(mut n) = link {
                link = n.left.take();
                stack.push(n);
            }
            let Some(mut n) = stack.pop() else { break };
            link = n.right.take();
            out.push((n.key, n.value));
        }
        out.into_iter()
    }
}

impl<K: Ord, V> FromIterator<(K, V)> for TreeMap<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut m = TreeMap::new();
        for (k, v) in iter {
            m.insert(k, v);
        }
        m
    }
}

impl<K: Ord + fmt::Debug, V: fmt::Debug> fmt::Debug for TreeMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl<K, V> Drop for TreeMap<K, V> {
    fn drop(&mut self) {
        let mut stack: Vec<Box<Node<K, V>>> = self.root.take().into_iter().collect();
        while let Some(mut n) = stack.pop() {
            stack.extend(n.left.take());
            stack.extend(n.right.take());
        }
    }
}
