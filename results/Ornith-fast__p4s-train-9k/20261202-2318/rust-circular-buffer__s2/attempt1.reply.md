Looking at this task, I need to implement a circular buffer that handles arbitrary types `T` (without requiring `Clone`/`Copy`).

My approach: use a `Vec<Option<T>>` of the given capacity, tracking `read_index` (oldest element), `write_index` (next free slot), and `len` (number of elements). This lets me `take()` values out without needing `Clone` bounds, and avoids modulo-by-zero issues for capacity 0.

Key logic:
- **write**: error if full, else place at `write_index`, advance
- **read**: error if empty, else `take()` from `read_index`, advance
- **overwrite**: if full, replace oldest (at `write_index` == `read_index` when full) and advance both; otherwise just write
- **clear**: drop all values, reset indices

src/lib.rs
```rust
pub struct CircularBuffer<T> {
    buffer: Vec<Option<T>>,
    read_index: usize,
    write_index: usize,
    len: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    EmptyBuffer,
    FullBuffer,
}

impl<T> CircularBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        let mut buffer = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            buffer.push(None);
        }
        Self {
            buffer,
            read_index: 0,
            write_index: 0,
            len: 0,
        }
    }

    pub fn write(&mut self, element: T) -> Result<(), Error> {
        if self.len == self.buffer.len() {
            return Err(Error::FullBuffer);
        }
        self.buffer[self.write_index] = Some(element);
        self.write_index = (self.write_index + 1) % self.buffer.len();
        self.len += 1;
        Ok(())
    }

    pub fn read(&mut self) -> Result<T, Error> {
        if self.len == 0 {
            return Err(Error::EmptyBuffer);
        }
        let element = self
            .buffer[self.read_index]
            .take()
            .expect("slot should contain a value");
        self.read_index = (self.read_index + 1) % self.buffer.len();
        self.len -= 1;
        Ok(element)
    }

    pub fn clear(&mut self) {
        for slot in self.buffer.iter_mut() {
            *slot = None;
        }
        self.read_index = 0;
        self.write_index = 0;
        self.len = 0;
    }

    pub fn overwrite(&mut self, element: T) {
        if self.buffer.is_empty() {
            return;
        }
        if self.len == self.buffer.len() {
            // Buffer is full: the next write slot coincides with the oldest element.
            self.buffer[self.write_index] = Some(element);
            self.write_index = (self.write_index + 1) % self.buffer.len();
            self.read_index = (self.read_index + 1) % self.buffer.len();
        } else {
            self.write(element).expect("buffer is not full");
        }
    }
}
```

Cargo.toml requires no changes (no new dependencies needed).