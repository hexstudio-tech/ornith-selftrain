Looking at this task, I need to implement a circular buffer that works for any type `T` (including non-`Clone`, non-`Default` types).

My approach: use a `VecDeque<T>` with a fixed capacity, leveraging `try_push_back`, `try_pop_front`, and `is_full` (all stabilized in Rust 1.53, so available in edition 2024). This avoids needing any bounds on `T`.

Let me trace through the key behaviors to verify:
- `write` → append, fail with `FullBuffer` if full ✓
- `read` → pop oldest, fail with `EmptyBuffer` if empty ✓
- `overwrite` when full → drop oldest (pop front), append new (push back) ✓
- `clear` → drop all elements ✓

Path of changes: only `src/lib.rs`.

src/lib.rs
```rust
use std::collections::VecDeque;

pub struct CircularBuffer<T> {
    buffer: VecDeque<T>,
    capacity: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    EmptyBuffer,
    FullBuffer,
}

impl<T> CircularBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        CircularBuffer {
            buffer: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    pub fn write(&mut self, element: T) -> Result<(), Error> {
        self.buffer
            .try_push_back(element)
            .map_err(|_| Error::FullBuffer)
    }

    pub fn read(&mut self) -> Result<T, Error> {
        self.buffer
            .try_pop_front()
            .map_err(|_| Error::EmptyBuffer)
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
    }

    pub fn overwrite(&mut self, element: T) {
        if self.buffer.is_full() {
            // Remove the oldest element to free a slot, then append the new one.
            let _ = self.buffer.try_pop_front();
            let _ = self.buffer.try_push_back(element);
        } else {
            let _ = self.buffer.try_push_back(element);
        }
    }
}
```