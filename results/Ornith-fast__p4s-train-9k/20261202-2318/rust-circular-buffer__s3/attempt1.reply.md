path/src/lib.rs
```rust
pub struct CircularBuffer<T> {
    buffer: Vec<Option<T>>,
    capacity: usize,
    head: usize,
    tail: usize,
    len: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    EmptyBuffer,
    FullBuffer,
}

impl<T> CircularBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        let mut buffer = Vec::with_capacity(capacity.max(1));
        for _ in 0..capacity {
            buffer.push(None);
        }
        Self {
            buffer,
            capacity,
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    pub fn write(&mut self, element: T) -> Result<(), Error> {
        if self.len == self.capacity {
            return Err(Error::FullBuffer);
        }
        self.buffer[self.tail] = Some(element);
        self.tail = (self.tail + 1) % self.capacity;
        self.len += 1;
        Ok(())
    }

    pub fn read(&mut self) -> Result<T, Error> {
        if self.len == 0 {
            return Err(Error::EmptyBuffer);
        }
        let element = self.buffer[self.head].take().unwrap();
        self.head = (self.head + 1) % self.capacity;
        self.len -= 1;
        Ok(element)
    }

    pub fn clear(&mut self) {
        for slot in self.buffer.iter_mut() {
            slot.take();
        }
        self.head = 0;
        self.tail = 0;
        self.len = 0;
    }

    pub fn overwrite(&mut self, element: T) {
        if self.capacity == 0 {
            return;
        }
        if self.len == self.capacity {
            self.buffer[self.head] = Some(element);
            self.head = (self.head + 1) % self.capacity;
        } else {
            self.buffer[self.tail] = Some(element);
            self.tail = (self.tail + 1) % self.capacity;
            self.len += 1;
        }
    }
}
```