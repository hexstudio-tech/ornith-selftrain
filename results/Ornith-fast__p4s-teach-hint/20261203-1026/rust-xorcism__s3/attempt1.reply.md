Looking at this task, I need to implement a `Xorcism` struct that XORs a key with data, being stateful about key position, with no heap allocation.

Let me think through the design:
- Store `key: &'a [u8]` and a `pos: usize` (state for continuing the XOR stream)
- A shared helper `next_key_byte` avoids duplicating the wrap-around logic between `munge_in_place` and `munge`
- For `munge`, capture `key` (Copy) and `&mut self.pos` in a closure, using `Borrow<u8>` so the iterator can yield either `u8` or `&u8`
- Gate the `io` feature items (`reader`, `writer`, `Reader`, `Writer`) behind `#[cfg(feature = "io")]`

path/src/lib.rs
```rust
use std::borrow::Borrow;

#[cfg(feature = "io")]
use std::io::{self, Read, Write};

/// A munger which XORs a key with some data.
///
/// The key is repeated as many times as necessary to cover the input data,
/// producing an output of the same length as the input.
///
/// This structure is *stateful*: repeated calls to [`munge`] or
/// [`munge_in_place`] continue the XOR stream from where the previous call
/// left off, so the results depend on the history of calls, not just the
/// current input.
///
/// XOR is symmetric, so applying this munger twice with the same key recovers
/// the original data.
#[derive(Clone)]
pub struct Xorcism<'a> {
    key: &'a [u8],
    pos: usize,
}

/// Return the next byte of the key, wrapping around to the start when the end
/// is reached, and advance the position.
///
/// This is the single point of key-stream logic, shared by both
/// [`Xorcism::munge`] and [`Xorcism::munge_in_place`] so they never duplicate
/// it.
fn next_key_byte(key: &[u8], pos: &mut usize) -> u8 {
    let b = key[*pos];
    *pos += 1;
    if *pos >= key.len() {
        *pos = 0;
    }
    b
}

impl<'a> Xorcism<'a> {
    /// Create a new `Xorcism` munger from a key.
    ///
    /// Should accept anything which has a cheap conversion to a byte slice,
    /// e.g. `&str`, `&String`, `&[u8]`, or `&[u8; N]`.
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
        for d in data.iter_mut() {
            *d ^= next_key_byte(self.key, &mut self.pos);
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
        // Capture the key (a Copy reference) and a mutable borrow of our
        // position so the returned iterator can advance the key stream.
        let key = self.key;
        let pos = &mut self.pos;
        data.into_iter()
            .map(move |d| d.borrow() ^ next_key_byte(key, pos))
    }

    /// Convert this into a [`Writer`] which XORs data with the key as it is
    /// written.
    #[cfg(feature = "io")]
    pub fn writer<W>(self, writer: W) -> Writer<'a, W>
    where
        W: Write,
    {
        Writer {
            xorcism: self,
            writer,
        }
    }

    /// Convert this into a [`Reader`] which XORs data with the key as it is
    /// read.
    #[cfg(feature = "io")]
    pub fn reader<R>(self, reader: R) -> Reader<'a, R>
    where
        R: Read,
    {
        Reader {
            xorcism: self,
            reader,
        }
    }
}

/// A [`Write`] adapter which XORs each byte with the key before forwarding it
/// to the underlying writer.
#[cfg(feature = "io")]
#[derive(Clone)]
pub struct Writer<'a, W> {
    xorcism: Xorcism<'a>,
    writer: W,
}

#[cfg(feature = "io")]
impl<'a, W> Writer<'a, W>
where
    W: Write,
{
    /// Create a new `Writer` from a key and an underlying writer.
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
        // `munge` borrows `self.xorcism` mutably, but that borrow ends once
        // `munged` is collected, so `self.writer` can be used afterwards.
        let munged: Vec<_> = self.xorcism.munge(data).collect();
        self.writer.write_all(&munged)?;
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}

/// A [`Read`] adapter which XORs each byte with the key after reading it.
#[cfg(feature = "io")]
#[derive(Clone)]
pub struct Reader<'a, R> {
    xorcism: Xorcism<'a>,
    reader: R,
}

#[cfg(feature = "io")]
impl<'a, R> Reader<'a, R>
where
    R: Read,
{
    /// Create a new `Reader` from a key and an underlying reader.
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

Cargo.toml stays unchanged (no new dependencies needed), so I'm not modifying it.

Key design points:
- **Single source of truth for the key stream**: `next_key_byte` handles indexing and wrap-around, used by both `munge_in_place` and `munge` — no duplication.
- **No allocation**: `munge_in_place` XORs in place; `munge` produces an iterator with no intermediate heap buffers (only the `Writer` collects into a `Vec`, which is inherent to `Write`'s blocking contract).
- **`Borrow<u8>` bound**: lets `munge` accept iterators yielding either `u8` (owned) or `&u8` (borrowed).
- **`'b` lifetime on `munge`'s return**: the returned iterator holds `&'b mut self.pos`, so `impl 'b + Iterator` correctly ties its lifetime to the mutable borrow of `self`.
- **`io` gating**: `reader`/`writer`/`Reader`/`Writer` and the `std::io` import are all `#[cfg(feature = "io")]` so the crate compiles without the feature.