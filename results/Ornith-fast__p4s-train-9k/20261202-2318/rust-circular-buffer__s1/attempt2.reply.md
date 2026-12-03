The error is clear: `try_push_back`/`try_pop_front`/`is_full` aren't available in this toolchain. I'll switch to a manual index-based implementation using `Vec<Option<T>>` with read/write positions and a length counter, which works for any `T` and doesn't need those methods.

I traced the overwrite semantics against the problem's narrative (overwrite replaces the oldest element, keeping the newest at the write position).

src/lib.rs
```rust
pub struct CircularBuffer<T> {
    // A ring buffer of slots. `None` marks an empty slot.
    buffer: Vec<Option<T>>,
    // Index of the slot that holds the oldest element (next to read).
    read_pos: usize,
    // Index of the slot that will be written next.
    write_pos: usize,
    // Number of elements currently stored in the buffer.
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
            read_pos: 0,
            write_pos: 0,
            len: 0,
        }
    }

    pub fn write(&mut self, element: T) -> Result<(), Error> {
        if self.len == self.buffer.len() {
            return Err(Error::FullBuffer);
        }
        self.buffer[self.write_pos] = Some(element);
        self.write_pos = (self.write_pos + 1) % self.buffer.len();
        self.len += 1;
        Ok(())
    }

    pub fn read(&mut self) -> Result<T, Error> {
        if self.len == 0 {
            return Err(Error::EmptyBuffer);
        }
        let element = self
            .buffer[self.read_pos]
            .take()
            .expect("buffer should contain an element when len > 0");
        self.read_pos = (self.read_pos + 1) % self.buffer.len();
        self.len -= 1;
        Ok(element)
    }

    pub fn clear(&mut self) {
        for slot in self.buffer.iter_mut() {
            *slot = None;
        }
        self.read_pos = 0;
        self.write_pos = 0;
        self.len = 0;
    }

    pub fn overwrite(&mut self, element: T) {
        // A zero-capacity buffer can never hold anything.
        if self.buffer.len() == 0 {
            return;
        }
        if self.len == self.buffer.len() {
            // Buffer is full: overwrite the oldest element. The new element
            // becomes the newest, so both pointers advance.
            self.buffer[self.read_pos] = Some(element);
            self.read_pos = (self.read_pos + 1) % self.buffer.len();
            self.write_pos = (self.write_pos + 1) % self.buffer.len();
        } else {
            // There is free space: append at the write position.
            self.buffer[self.write_pos] = Some(element);
            self.write_pos = (self.write_pos + 1) % self.buffer.len();
            self.len += 1;
        }
    }
}
```