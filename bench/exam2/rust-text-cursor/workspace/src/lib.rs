pub struct Buffer {}

pub struct Cursor<'a> {
    buffer: &'a mut Buffer,
}

impl Buffer {
    pub fn new(text: &str) -> Self {
        todo!("a buffer with {text:?}")
    }

    pub fn text(&self) -> String {
        todo!()
    }

    pub fn line_count(&self) -> usize {
        todo!()
    }

    pub fn cursor_start(&mut self) -> Cursor<'_> {
        todo!()
    }

    pub fn cursor_end(&mut self) -> Cursor<'_> {
        todo!()
    }

    pub fn undo(&mut self) -> bool {
        todo!()
    }
}

impl Cursor<'_> {
    pub fn position(&self) -> (usize, usize) {
        todo!()
    }

    pub fn left(&mut self) -> bool {
        todo!()
    }

    pub fn right(&mut self) -> bool {
        todo!()
    }

    pub fn up(&mut self) -> bool {
        todo!()
    }

    pub fn down(&mut self) -> bool {
        todo!()
    }

    pub fn insert(&mut self, text: &str) {
        todo!("insert {text:?}")
    }

    pub fn backspace(&mut self) -> Option<char> {
        todo!()
    }

    pub fn delete(&mut self) -> Option<char> {
        todo!()
    }
}
