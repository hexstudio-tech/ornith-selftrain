pub struct Buffer {
    chars: Vec<char>,
    history: Vec<Vec<char>>,
}

pub struct Cursor<'a> {
    buffer: &'a mut Buffer,
    at: usize,
}

impl Buffer {
    pub fn new(text: &str) -> Self {
        Buffer { chars: text.chars().collect(), history: Vec::new() }
    }

    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }

    pub fn line_count(&self) -> usize {
        self.chars.iter().filter(|&&c| c == '\n').count() + 1
    }

    pub fn cursor_start(&mut self) -> Cursor<'_> {
        Cursor { buffer: self, at: 0 }
    }

    pub fn cursor_end(&mut self) -> Cursor<'_> {
        let at = self.chars.len();
        Cursor { buffer: self, at }
    }

    pub fn undo(&mut self) -> bool {
        match self.history.pop() {
            Some(old) => {
                self.chars = old;
                true
            }
            None => false,
        }
    }

    /// Index of the first character of a line, if the line exists.
    fn line_start(&self, line: usize) -> Option<usize> {
        if line == 0 {
            return Some(0);
        }
        self.chars.iter().enumerate().filter(|(_, &c)| c == '\n').nth(line - 1).map(|(i, _)| i + 1)
    }
}

impl Cursor<'_> {
    pub fn position(&self) -> (usize, usize) {
        let before = &self.buffer.chars[..self.at];
        let line = before.iter().filter(|&&c| c == '\n').count();
        let column = before.iter().rev().take_while(|&&c| c != '\n').count();
        (line, column)
    }

    pub fn left(&mut self) -> bool {
        let can = self.at > 0;
        self.at -= can as usize;
        can
    }

    pub fn right(&mut self) -> bool {
        let can = self.at < self.buffer.chars.len();
        self.at += can as usize;
        can
    }

    fn go_to_line(&mut self, line: usize, column: usize) -> bool {
        let Some(start) = self.buffer.line_start(line) else { return false };
        let len = self.buffer.chars[start..].iter().take_while(|&&c| c != '\n').count();
        self.at = start + column.min(len);
        true
    }

    pub fn up(&mut self) -> bool {
        let (line, column) = self.position();
        line > 0 && self.go_to_line(line - 1, column)
    }

    pub fn down(&mut self) -> bool {
        let (line, column) = self.position();
        self.go_to_line(line + 1, column)
    }

    pub fn insert(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.buffer.history.push(self.buffer.chars.clone());
        let old_len = self.buffer.chars.len();
        self.buffer.chars.splice(self.at..self.at, text.chars());
        self.at += self.buffer.chars.len() - old_len;
    }

    pub fn backspace(&mut self) -> Option<char> {
        if self.left() {
            self.delete()
        } else {
            None
        }
    }

    pub fn delete(&mut self) -> Option<char> {
        if self.at == self.buffer.chars.len() {
            return None;
        }
        self.buffer.history.push(self.buffer.chars.clone());
        Some(self.buffer.chars.remove(self.at))
    }
}
