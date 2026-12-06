use std::collections::BTreeMap;

pub struct Trie<V> {
    value: Option<V>,
    children: BTreeMap<char, Trie<V>>,
}

impl<V> Default for Trie<V> {
    fn default() -> Self {
        Trie { value: None, children: BTreeMap::new() }
    }
}

impl<V> Trie<V> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, key: &str, value: V) -> Option<V> {
        let mut node = self;
        for c in key.chars() {
            node = node.children.entry(c).or_default();
        }
        node.value.replace(value)
    }

    fn node(&self, key: &str) -> Option<&Trie<V>> {
        let mut node = self;
        for c in key.chars() {
            node = node.children.get(&c)?;
        }
        Some(node)
    }

    pub fn get(&self, key: &str) -> Option<&V> {
        self.node(key)?.value.as_ref()
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut V> {
        let mut node = self;
        for c in key.chars() {
            node = node.children.get_mut(&c)?;
        }
        node.value.as_mut()
    }

    pub fn remove(&mut self, key: &str) -> Option<V> {
        let mut chars = key.chars();
        match chars.next() {
            None => self.value.take(),
            Some(c) => {
                let child = self.children.get_mut(&c)?;
                let v = child.remove(chars.as_str());
                if child.value.is_none() && child.children.is_empty() {
                    self.children.remove(&c);
                }
                v
            }
        }
    }

    pub fn len(&self) -> usize {
        self.value.is_some() as usize + self.children.values().map(Trie::len).sum::<usize>()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn node_count(&self) -> usize {
        1 + self.children.values().map(Trie::node_count).sum::<usize>()
    }

    fn collect<'a>(&'a self, key: &mut String, out: &mut Vec<(String, &'a V)>) {
        if let Some(v) = &self.value {
            out.push((key.clone(), v));
        }
        for (c, child) in &self.children {
            key.push(*c);
            child.collect(key, out);
            key.pop();
        }
    }

    pub fn with_prefix(&self, prefix: &str) -> Vec<(String, &V)> {
        let mut out = Vec::new();
        if let Some(n) = self.node(prefix) {
            n.collect(&mut prefix.to_string(), &mut out);
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    pub fn longest_prefix_of<'t>(&self, text: &'t str) -> Option<(&'t str, &V)> {
        let mut node = self;
        let mut best = node.value.as_ref().map(|v| (&text[..0], v));
        for (i, c) in text.char_indices() {
            match node.children.get(&c) {
                Some(n) => node = n,
                None => break,
            }
            if let Some(v) = &node.value {
                best = Some((&text[..i + c.len_utf8()], v));
            }
        }
        best
    }
}

impl<'k, V> FromIterator<(&'k str, V)> for Trie<V> {
    fn from_iter<I: IntoIterator<Item = (&'k str, V)>>(it: I) -> Self {
        let mut t = Trie::new();
        for (k, v) in it {
            t.insert(k, v);
        }
        t
    }
}
