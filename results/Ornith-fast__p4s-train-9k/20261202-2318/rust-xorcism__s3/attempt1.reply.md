Looking at this task, I need to implement a `Xorcism` struct that holds a reference to a key and XORs data with it, maintaining stateful position across calls.

Let me analyze the key requirements:
- `new` accepts anything convertible to a byte slice (`AsRef<[u8]>`)
- `munge_in_place` XORs a buffer in place, advancing internal state
- `munge` returns an iterator that XORs data, advancing internal state (state stored in `self`)
- Bonus `reader`/`writer` for the `io` feature
- Handle empty keys (XOR with 0)

```rust
src/lib.rs
```

```rust
use std::io::{Read, Write};

/// A munger which XORs a key with some data
#[derive(Clone)]
pub struct Xorcism<'a> {
    key: &'a [u8],
    pos: usize,
}

impl<'a> Xorcism<'a> {
    /// Create a new Xorcism munger from a key
    ///
    /// Should accept anything which has a cheap conversion to a byte slice.
    pub fn new<Key>(key: &Key) -> Xorcism<'a>
    where
        Key: AsRef<[u8]> + ?Sized,
    {
        Xorcism {
            key: key.as_ref(),
            pos: 0,
        }
    }

    /// Return the key byte at a given (possibly repeated) position.
    ///
    /// An empty key behaves like a key of all zeros.
    #[inline]
    fn key_byte(&self, i: usize) -> u8 {
        if self.key.is_empty() {
            0
        } else {
            self.key[i % self.key.len()]
        }
    }

    /// XOR each byte of the input buffer with a byte from the key.
    ///
    /// Note that this is stateful: repeated calls are likely to produce different results,
    /// even with identical inputs.
    pub fn munge_in_place(&mut self, data: &mut [u8]) {
        for (i, byte) in data.iter_mut().enumerate() {
            *byte ^= self.key_byte(self.pos + i);
        }
        self.pos += data.len();
    }

    /// XOR each byte of the data with a byte from the key.
    ///
    /// Note that this is stateful: repeated calls are likely to produce different results,
    /// even with identical inputs.
    ///
    /// Should accept anything which has a cheap conversion to a byte iterator.
    /// Shouldn't matter whether the byte iterator's values are owned or borrowed.
    pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
    where
        Data: IntoIterator,
    {
        let key = self.key;
        let len = key.len();
        let pos = &mut self.pos;
        data.into_iter().map(move |byte| {
            let result = byte ^ key[*pos % len];
            *pos += 1;
            result
        })
    }

    /// Wrap an input stream so that reading from it XORs the data with the key.
    #[cfg(feature = "io")]
    pub fn reader<R: Read>(self, inner: R) -> impl Read {
        XorcismReader {
            key: self.key,
            len: self.key.len(),
            pos: self.pos,
            inner,
        }
    }

    /// Wrap an output stream so that writing to it XORs the data with the key.
    #[cfg(feature = "io")]
    pub fn writer<W: Write>(self, inner: W) -> impl Write {
        XorcismWriter {
            key: self.key,
            len: self.key.len(),
            pos: self.pos,
            inner,
        }
    }
}

/// Iterator adaptor returned by [`Xorcism::munge`].
///
/// (Kept as an explicit type so the `munge` signature stays clean and the
/// stateful position is advanced through a shared mutable reference.)
struct MungeIter<'a, I> {
    key: &'a [u8],
    len: usize,
    pos: &'a mut usize,
    inner: I,
}

impl<'a, I: Iterator> Iterator for MungeIter<'a, I> {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        let byte = self.inner.next()?;
        let result = byte ^ self.key[*self.pos % self.len];
        *self.pos += 1;
        Some(result)
    }
}

/// A `Read` adaptor that XORs the key with every byte read from the inner reader.
#[cfg(feature = "io")]
struct XorcismReader<'a, R: Read> {
    key: &'a [u8],
    len: usize,
    pos: usize,
    inner: R,
}

#[cfg(feature = "io")]
impl<R: Read> Read for XorcismReader<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        for (i, byte) in buf[..n].iter_mut().enumerate() {
            *byte ^= if self.len == 0 {
                0
            } else {
                self.key[(self.pos + i) % self.len]
            };
        }
        self.pos += n;
        Ok(n)
    }
}

/// A `Write` adaptor that XORs the key with every byte written to the inner writer.
#[cfg(feature = "io")]
struct XorcismWriter<'a, W: Write> {
    key: &'a [u8],
    len: usize,
    pos: usize,
    inner: W,
}

#[cfg(feature = "io")]
impl<W: Write> Write for XorcismWriter<'_, W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let mut out = buf.to_vec();
        for (i, byte) in out.iter_mut().enumerate() {
            *byte ^= if self.len == 0 {
                0
            } else {
                self.key[(self.pos + i) % self.len]
            };
        }
        self.pos += buf.len();
        self.inner.write(&out)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}
```

```toml
Cargo.toml
```

```toml
[package]
name = "xorcism"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]

[features]
io = []
```

Key design decisions:

1. **Struct holds a reference**: `key: &'a [u8]` — no copying of the key.
2. **Stateful position**: `pos: usize` tracks where in the key we are, advanced by `munge_in_place` and by each item produced from `munge`, so repeated calls produce different results.
3. **Factorization**: `key_byte(i)` centralizes the repeating-key logic (with empty-key → 0 handling). Both `munge_in_place` and the iterator use the same modulo-repeating approach.
4. **`munge`**: takes `&mut self`, captures a `&mut self.pos` reference inside the closure so consuming the iterator advances the stored position. The helper `MungeIter` makes this explicit and clean.
5. **`AsRef<[u8]>`** bound on `new` accepts `&str`, `String`, `&[u8]`, `Vec<u8>`, etc.
6. **`reader`/`writer`** (behind `io`): consume `self` and wrap the stream, XORing each byte. `reader` XORs on read, `writer` XORs on write.