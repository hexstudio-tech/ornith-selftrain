use std::collections::HashMap;

pub struct Index<'a> {
    text: &'a str,
    /// (byte start, byte end, line) of every word.
    spans: Vec<(usize, usize, usize)>,
    by_word: HashMap<String, Vec<usize>>,
}

impl<'a> Index<'a> {
    pub fn new(text: &'a str) -> Self {
        let mut spans = vec![];
        let (mut line, mut start) = (1, None);
        for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
            if c.is_alphanumeric() && i < text.len() {
                start.get_or_insert(i);
            } else if let Some(s) = start.take() {
                spans.push((s, i, line));
            }
            if c == '\n' {
                line += 1;
            }
        }
        let mut by_word: HashMap<String, Vec<usize>> = HashMap::new();
        for (k, &(s, e, _)) in spans.iter().enumerate() {
            by_word.entry(text[s..e].to_lowercase()).or_default().push(k);
        }
        Index { text, spans, by_word }
    }

    fn hits(&self, word: &str) -> &[usize] {
        self.by_word.get(&word.to_lowercase()).map_or(&[], Vec::as_slice)
    }

    pub fn count(&self, word: &str) -> usize {
        self.hits(word).len()
    }

    pub fn lines(&self, word: &str) -> Vec<usize> {
        let mut v: Vec<usize> = self.hits(word).iter().map(|&k| self.spans[k].2).collect();
        v.dedup();
        v
    }

    pub fn forms(&self, word: &str) -> Vec<&'a str> {
        let mut v: Vec<&'a str> = vec![];
        for &k in self.hits(word) {
            let w = &self.text[self.spans[k].0..self.spans[k].1];
            if !v.contains(&w) {
                v.push(w);
            }
        }
        v
    }

    pub fn most_common(&self, n: usize) -> Vec<(String, usize)> {
        let mut v: Vec<(String, usize)> = self.by_word.iter().map(|(w, k)| (w.clone(), k.len())).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(n);
        v
    }

    pub fn context(&self, word: &str, k: usize) -> Vec<&'a str> {
        let text = self.text;
        self.hits(word)
            .iter()
            .map(|&i| {
                let a = self.spans[i.saturating_sub(k)].0;
                let b = self.spans[(i + k).min(self.spans.len() - 1)].1;
                &text[a..b]
            })
            .collect()
    }

    pub fn words(&self) -> impl Iterator<Item = &'a str> + '_ {
        let text = self.text;
        self.spans.iter().map(move |&(s, e, _)| &text[s..e])
    }
}
