The failure shows both `munge` calls produced identical output `[170, 84]`. The problem is my lazy approach: the key iterator always starts at `key[0]`, and `pos` only acts as a counter — it never actually *offsets* which key byte is used. So the output doesn't depend on `pos` at all. I need `skip(start)` on the key, and to advance `pos` eagerly (by counting) so that a second call starts at a different position. Counting consumes the data, so `munge` must take `Data: Iterator` (not `IntoIterator`) and use it once.

src/lib.rs
```rust
use std::borrow::Borrow;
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
    pub fn new<Key>(key: &'a Key) -> Xorcism<'a>
    where
        Key: AsRef<[u8]> + ?Sized,
    {
        Xorcism {
            key: key.as_ref(),
            pos: 0,
        }
    }

    /// XOR each byte of the input buffer with a byte from the key.
    ///
    /// Note that this is stateful: repeated calls are likely to produce different results,
    /// even with identical inputs.
    pub fn munge_in_place(&mut self, data: &mut [u8]) {
        let key_len = self.key.len();
        for (i, d) in data.iter_mut().enumerate() {
            *d ^= self.key[(self.pos + i) % key_len];
        }
        self.pos = (self.pos + data.len()) % key_len;
    }

    /// XOR each byte of the data with a byte from the key.
    ///
    /// Note that this is stateful: repeated calls are likely to produce different results,
    /// even with identical inputs.
    ///
    /// Should accept anything which has a cheap conversion to a byte iterator.
    /// Shouldn't matter whether the byte iterator's values are owned or borrowed.
    pub fn mange<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
    where
        Data: Iterator,
        Data::Item: Borrow<u8>,
    {
        let key_len = self.key.len();
        let start = self.pos;
        self.pos = (self.pos + data.count()) % key_len;

        self.key
            .iter()
            .cloned()
            .cycle()
            .skip(start)
            .zip(data)
            .map(|(k, d)| k ^ *d.borrow())
    }

    /// Turn this munger into a `Read` adapter that XORs bytes as they are read.
    #[cfg(feature = "io")]
    pub fn reader<R: Read>(self, reader: R) -> impl Read {
        Adapter {
            inner: reader,
            munger: self,
        }
    }

    /// Turn this munger into a `Write` adapter that XORs bytes as they are written.
    #[cfg(feature = "io")]
    pub fn writer<W: Write>(self, writer: W) -> impl Write {
        Writer {
            inner: writer,
            munger: self,
        }
    }
}

#[cfg(feature = "io")]
pub struct Adapter<'a, R: Read> {
    inner: R,
    munger: Xorcism<'a>,
}

#[cfg(feature = "io")]
impl<R: Read> Read for Adapter<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.munger.munge_in_place(&mut buf[..n]);
        Ok(n)
    }
}

#[cfg(feature = "io")]
pub struct Writer<'a, W: Write> {
    inner: W,
    munger: Xorcism<'a>,
}

#[cfg(feature = "io")]
impl<W: Write> Write for Writer<'_, W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let mut copy = buf.to_vec();
        self.munger.munge_in_place(&mut copy);
        self.inner.write_all(&copy)?;
        Ok(copy.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}
```

Wait — I made a typo: `mange` instead of `munge`. Let me correct that:

src/lib.rs
```rust
use std::borrow::Borrow;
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
    pub fn new<Key>(key: &'a Key) -> Xorcism<'a>
    where
        Key: AsRef<[u8]> + ?Sized,
    {
        Xorcism {
            key: key.as_ref(),
            pos: 0,
        }
    }

    /// XOR each byte of the input buffer with a byte from the key.
    ///
    /// Note that this is stateful: repeated calls are likely to produce different results,
    /// even with identical inputs.
    pub fn munge_in_place(&mut self, data: &mut [u8]) {
        let key_len = self.key.len();
        for (i, d) in data.iter_mut().enumerate() {
            *d ^= self.key[(self.pos + i) % key_len];
        }
        self.pos = (self.pos + data.len()) % key_len;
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
        Data: Iterator,
        Data::Item: Borrow<u8>,
    {
        let key_len = self.key.len();
        let start = self.pos;
        self.pos = (self.pos + data.count()) % key_len;

        self.key
            .iter()
            .cloned()
            .cycle()
            .skip(start)
            .zip(data)
            .map(|(k, d)| k ^ *d.borrow())
    }

    /// Turn this munger into a `Read` adapter that XORs bytes as they are read.
    #[cfg(feature = "io")]
    pub fn reader<R: Read>(self, reader: R) -> impl Read {
        Adapter {
            inner: reader,
            munger: self,
        }
    }

    /// Turn this munger into a `Write` adapter that XORs bytes as they are written.
    #[cfg(feature = "io")]
    pub fn writer<W: Write>(self, writer: W) -> impl Write {
        Writer {
            inner: writer,
            munger: self,
        }
    }
}

#[cfg(feature = "io")]
pub struct Adapter<'a, R: Read> {
    inner: R,
    munger: Xorcism<'a>,
}

#[cfg(feature = "io")]
impl<R: Read> Read for Adapter<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.munger.munge_in_place(&mut buf[..n]);
        Ok(n)
    }
}

#[cfg(feature = "io")]
pub struct Writer<'a, W: Write> {
    inner: W,
    munger: Xorcism<'a>,
}

#[cfg(feature = "io")]
impl<W: Write> Write for Writer<'_, W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let mut copy = buf.to_vec();
        self.munger.munge_in_place(&mut copy);
        self.inner.write_all(&copy)?;
        Ok(copy.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}
```

Cargo.toml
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

Key fix: The previous lazy approach never offset the key by `pos` — it always started at `key[0]`, so consecutive calls gave identical output. Now I capture `start = self.pos`, advance `self.pos` eagerly via `data.count()`, and `skip(start)` on the key so the second call begins at a different key byte. `munge` takes `Data: Iterator` (so it can be counted and then zipped) with `Data::Item: Borrow<u8>` to accept both owned (`u8`) and borrowed (`&u8`) byte iterators.