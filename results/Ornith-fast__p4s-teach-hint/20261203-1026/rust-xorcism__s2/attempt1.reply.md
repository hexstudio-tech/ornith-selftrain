Looking at this task, I need to build a `Xorcism` struct that holds a reference to a key, tracks its position (making it stateful), and provides `munge_in_place` and `munge` methods sharing a common key-byte operation. I'll also add the `io`-gated `reader`/`writer` adapters.

Key design decisions:
- Store `key: &'a [u8]` and a `pos: usize` counter (stateful, non-allocating).
- Factor the shared work into `next_key_byte`.
- Use `Borrow<u8>` in `munge` so both owned (`u8`) and borrowed (`&u8`) byte iterators work.
- Extract `key`/`pos` before the closure to avoid overlapping borrows of `self`.
- Gate `reader`/`writer` (and their structs) behind `#[cfg(feature = "io")]`.

src/lib.rs
```rust
use std::borrow::Borrow;

#[cfg(feature = "io")]
use std::io::{self, Read, Write};

/// A munger which XORs a key with some data.
///
/// The key is held as a borrowed slice, and [`pos`] records how far through the
/// key we have consumed. Because the position advances on every byte, the
/// munger is stateful: repeated calls (even with identical inputs) yield
/// different results.
///
/// [`pos`]: Xorcism::pos
#[derive(Clone)]
pub struct Xorcism<'a> {
    key: &'a [u8],
    pos: usize,
}

/// Yields the next key byte, advancing (and wrapping) the position.
///
/// This is the single unit of work shared by [`Xorcism::munge`] and
/// [`Xorcism::munge_in_place`], letting both methods stay perfectly in sync
/// about where the key currently is.
///
/// [`Xorcism::munge`]: Xorcism::munge
/// [`Xorcism::munge_in_place`]: Xorcism::munge_in_place
fn next_key_byte(key: &[u8], pos: &mut usize) -> u8 {
    let byte = key[*pos];
    *pos += 1;
    if *pos == key.len() {
        *pos = 0;
    }
    byte
}

impl<'a> Xorcism<'a> {
    /// Create a new Xorcism munger from a key.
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
        for byte in data.iter_mut() {
            *byte ^= next_key_byte(self.key, &mut self.pos);
        }
    }

    /// XOR each byte of the data with a byte from the key.
    ///
    /// Note that this is stateful: repeated calls are likely to produce different results,
    /// even with identical inputs.
    ///
    /// Should accept anything which has a cheap conversion to a byte iterator.
    /// Shouldn't matter whether the byte iterator's values are owned or borrowed.
    pub fn munge<'b, Data, B>(&'b mut self, data: Data) -> impl 'b + Iterator<Item = u8>
    where
        Data: IntoIterator<Item = B>,
        <Data as IntoIterator>::IntoIter: 'b,
        B: Borrow<u8>,
    {
        // Pull the borrowed key out (it's `Copy`) and take a mutable reference
        // to the position, so the closure can hold both without overlapping
        // borrows of `self`.
        let key = self.key;
        let pos = &mut self.pos;
        data.into_iter()
            .map(move |item| item.borrow() ^ next_key_byte(key, pos))
    }

    #[cfg(feature = "io")]
    /// Convert this munger into a streaming [`Reader`] that XORs the key into
    /// every byte read from `reader`.
    ///
    /// [`Reader`]: Reader
    pub fn reader<R>(self, reader: R) -> Reader<'a, R>
    where
        R: Read,
    {
        Reader {
            xorcism: self,
            reader,
        }
    }

    #[cfg(feature = "io")]
    /// Convert this munger into a streaming [`Writer`] that XORs the key into
    /// every byte written to `writer`.
    ///
    /// [`Writer`]: Writer
    pub fn writer<W>(self, writer: W) -> Writer<'a, W>
    where
        W: Write,
    {
        Writer {
            xorcism: self,
            writer,
        }
    }
}

#[cfg(feature = "io")]
/// A [`Write`] adapter that XORs the key into the data stream before
/// forwarding it to the underlying writer.
///
/// [`Write`]: std::io::Write
#[derive(Clone)]
pub struct Writer<'a, W> {
    xorcism: Xorcism<'a>,
    writer: W,
}

#[cfg(feature = "io")]
impl<'a, W> Writer<'a, W> {
    /// Create a new writer from a key.
    pub fn new<Key>(key: &'a Key, writer: W) -> Writer<'a, W>
    where
        Key: AsRef<[u8]> + ?Sized,
    {
        Writer {
            xorcism: Xorcism::new(key),
            writer,
        }
    }
}

#[cfg(feature = "io")]
impl<W> Write for Writer<'_, W>
where
    W: Write,
{
    /// This implementation will block until the underlying writer
    /// has written the entire input buffer.
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let munged: Vec<u8> = self.xorcism.munge(data).collect();
        self.writer.write_all(&munged)?;
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}

#[cfg(feature = "io")]
/// A [`Read`] adapter that XORs the key into the data stream as it is read.
///
/// [`Read`]: std::io::Read
#[derive(Clone)]
pub struct Reader<'a, R> {
    xorcism: Xorcism<'a>,
    reader: R,
}

#[cfg(feature = "io")]
impl<'a, R> Reader<'a, R> {
    /// Create a new reader from a key.
    pub fn new<Key>(key: &'a Key, reader: R) -> Reader<'a, R>
    where
        Key: AsRef<[u8]> + ?Sized,
    {
        Reader {
            xorcism: Xorcism::new(key),
            reader,
        }
    }
}

#[cfg(feature = "io")]
impl<R> Read for Reader<'_, R>
where
    R: Read,
{
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let bytes_read = self.reader.read(buf)?;
        self.xorcism.munge_in_place(&mut buf[..bytes_read]);
        Ok(bytes_read)
    }
}
```

Cargo.toml (unchanged — the `io` feature is already declared):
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