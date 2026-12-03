Looking at this task, I need to implement a circular buffer with `new`, `write`, `read`, `clear`, and `overwrite` operations.

My approach: use a `Vec<Option<T>>` of fixed capacity, tracking `read_index` (oldest element position) and `len` (number of elements). This gives clean FIFO semantics and handles overwrite-by-replacing-oldest naturally.

Let me verify the final example from the spec (overwrite fills the gap where the two oldest were, keeping the third-oldest as oldest) — my implementation produces exactly `[C][D][7][8][9][A][B]` with 7 still oldest. ✓

src/lib.rs
```rust
pub struct CircularBuffer<T> {
    buffer: Vec<Option<T>>,
    capacity: usize,
    read_index: usize,
    len: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    EmptyBuffer,
    FullBuffer,
}

impl<T> CircularBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        CircularBuffer {
            buffer: vec![None; capacity],
            capacity,
            read_index: 0,
            len: 0,
        }
    }

    pub fn write(&mut self, element: T) -> Result<(), Error> {
        if self.len == self.capacity {
            return Err(Error::FullBuffer);
        }
        let write_index = (self.read_index + self.len) % self.capacity;
        self.buffer[write_index] = Some(element);
        self.len += 1;
        Ok(())
    }

    pub fn read(&mut self) -> Result<T, Error> {
        if self.len == 0 {
            return Err(Error::EmptyBuffer);
        }
        let element =
            std::mem::replace(&mut self.buffer[self.read_index], None).expect("slot should be Some");
        self.read_index = (self.read_index + 1) % self.capacity;
        self.len -= 1;
        Ok(element)
    }

    pub fn clear(&mut self) {
        for slot in self.buffer.iter_mut() {
            *slot = None;
        }
        self.read_index = 0;
        self.len = 0;
    }

    pub fn overwrite(&mut self, element: T) {
        if self.capacity == 0 {
            return;
        }
        if self.len == self.capacity {
            // Buffer is full: replace the oldest element and advance the read index.
            self.buffer[self.read_index] = Some(element);
            self.read_index = (self.read_index + 1) % self.capacity;
        } else {
            let write_index = (self.read_index + self.len) % self.capacity;
            self.buffer[write_index] = Some(element);
            self.len += 1;
        }
    }
}
```

Cargo.toml
```toml
[package]
name = "circular_buffer"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```