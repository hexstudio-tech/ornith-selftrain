/// One undo step: at char position `at`, `removed` was replaced by `inserted`; cursors before and after.
struct Step {
    at: usize,
    removed: String,
    inserted: String,
    before: usize,
    after: usize,
}

#[derive(Default)]
pub struct Editor {
    text: String,
    cursor: usize,
    undo: Vec<Step>,
    redo: Vec<Step>,
    merging: bool,
}

fn byte(s: &str, ch: usize) -> usize {
    s.char_indices().nth(ch).map_or(s.len(), |(b, _)| b)
}

impl From<&str> for Editor {
    fn from(text: &str) -> Editor {
        Editor { text: text.to_string(), cursor: text.chars().count(), ..Default::default() }
    }
}

impl Editor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    fn len(&self) -> usize {
        self.text.chars().count()
    }

    fn splice(&mut self, at: usize, remove: usize, insert: &str) -> String {
        let (a, b) = (byte(&self.text, at), byte(&self.text, at + remove));
        let removed = self.text[a..b].to_string();
        self.text.replace_range(a..b, insert);
        removed
    }

    fn edit(&mut self, at: usize, remove: usize, insert: &str, after: usize) {
        if remove == 0 && insert.is_empty() {
            return;
        }
        let before = self.cursor;
        let removed = self.splice(at, remove, insert);
        self.cursor = after;
        self.redo.clear();
        self.merging = false;
        self.undo.push(Step { at, removed, inserted: insert.to_string(), before, after });
    }

    pub fn insert(&mut self, s: &str) {
        let mut cs = s.chars();
        let single = matches!((cs.next(), cs.next()), (Some(c), None) if c != ' ');
        if single && self.merging && self.undo.last().is_some_and(|l| l.after == self.cursor) {
            self.splice(self.cursor, 0, s);
            self.cursor += 1;
            let last = self.undo.last_mut().unwrap();
            last.inserted.push_str(s);
            last.after = self.cursor;
            self.redo.clear();
            return;
        }
        let at = self.cursor;
        self.edit(at, 0, s, at + s.chars().count());
        self.merging = single;
    }

    pub fn backspace(&mut self, n: usize) {
        let k = n.min(self.cursor);
        let at = self.cursor - k;
        self.edit(at, k, "", at);
    }

    pub fn delete(&mut self, n: usize) {
        let k = n.min(self.len() - self.cursor);
        let at = self.cursor;
        self.edit(at, k, "", at);
    }

    pub fn move_to(&mut self, pos: usize) {
        self.cursor = pos.min(self.len());
        self.merging = false;
    }

    pub fn select_all_replace(&mut self, s: &str) {
        let len = self.len();
        self.edit(0, len, s, s.chars().count());
    }

    pub fn undo(&mut self) -> bool {
        let Some(s) = self.undo.pop() else { return false };
        self.splice(s.at, s.inserted.chars().count(), &s.removed);
        self.cursor = s.before;
        self.redo.push(s);
        self.merging = false;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(s) = self.redo.pop() else { return false };
        self.splice(s.at, s.removed.chars().count(), &s.inserted);
        self.cursor = s.after;
        self.undo.push(s);
        self.merging = false;
        true
    }
}
