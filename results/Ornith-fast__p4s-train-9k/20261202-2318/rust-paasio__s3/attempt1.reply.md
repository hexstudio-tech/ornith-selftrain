# Analysis

The wrapper types need to track statistics while delegating to the underlying `Read`/`Write` implementation. Since the mutating methods (`read`/`write`) take `&mut self`, I can use direct fields for the counters — no `RefCell` needed. The accessor methods take `&self` and only read the counters.

Key design decisions:
- Count every successful call to `read`/`write` as one operation (including EOF reads returning 0, matching typical behavior).
- `bytes_through` accumulates the bytes *actually* read/written (the return value), so partial writes count correctly.
- Use `?` so that failed operations (returning `Err`) don't pollute the counters.

src/lib.rs
```rust
use std::io::{Read, Result, Write};

pub struct ReadStats<R> {
    wrapped: R,
    bytes_through: usize,
    reads: usize,
}

impl<R: Read> ReadStats<R> {
    pub fn new(wrapped: R) -> ReadStats<R> {
        ReadStats {
            wrapped,
            bytes_through: 0,
            reads: 0,
        }
    }

    pub fn get_ref(&self) -> &R {
        &self.wrapped
    }

    pub fn bytes_through(&self) -> usize {
        self.bytes_through
    }

    pub fn reads(&self) -> usize {
        self.reads
    }
}

impl<R: Read> Read for ReadStats<R> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        let reads = self.wrapped.read(buf)?;
        self.reads += 1;
        self.bytes_through += reads;
        Ok(reads)
    }
}

pub struct WriteStats<W> {
    wrapped: W,
    bytes_through: usize,
    writes: usize,
}

impl<W: Write> WriteStats<W> {
    pub fn new(wrapped: W) -> WriteStats<W> {
        WriteStats {
            wrapped,
            bytes_through: 0,
            writes: 0,
        }
    }

    pub fn get_ref(&self) -> &W {
        &self.wrapped
    }

    pub fn bytes_through(&self) -> usize {
        self.bytes_through
    }

    pub fn writes(&self) -> usize {
        self.writes
    }
}

impl<W: Write> Write for WriteStats<W> {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        let writes = self.wrapped.write(buf)?;
        self.writes += 1;
        self.bytes_through += writes;
        Ok(writes)
    }

    fn flush(&mut self) -> Result<()> {
        self.wrapped.flush()
    }
}
```

Cargo.toml
```toml
[package]
name = "paasio"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```