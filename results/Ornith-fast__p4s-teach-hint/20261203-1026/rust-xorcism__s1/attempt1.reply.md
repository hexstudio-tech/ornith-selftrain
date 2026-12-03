Looking at this task, I need to:
1. Store a key reference plus a position counter (for stateful XOR)
2. Factor out the shared "next key byte" logic used by both `munge` and `munge_in_place`
3. Handle lifetimes carefully for the `munge` return value
4. Gate the `io`-specific `reader`/`writer`/`Reader`/`Writer` behind the feature flag to avoid dead-code warnings

Here's my solution:

src/lib.rs
```rust
use std::borrow::Borrow;
use std::io::{self, Read, Write};

/// A munger which XORs a key with some data.
///
/// The structure holds a reference to a key plus a position counter. The
/// position makes munging *stateful*: each byte is XORed with the next byte of
/// the key (repeating/wrapping around as needed), so repeated calls advance
/// through the key and are likely to produce different results even for
/// identical inputs.
#[derive(Clone)]
pub struct Xorcism<'a> {
    key: &'a [u8],
    pos: usize,
}

/// Returns the next key byte, advancing (and wrapping) the position.
///
/// This is the single shared core used by both [`Xorcism::munge`] and
/// [`Xorcism::munge_in_place`], keeping the two methods free of duplication.
fn next_key_byte(key: &[u8], pos: &mut usize) -> u8 {
    let b = key[*pos];
    *pos += 1;
    if *pos >= key.len() {
        *pos = 0;
    }
    b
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
        // Split the borrow of `self`: `key` is a `Copy` of the reference, and
        // `pos` is a mutable borrow of the position field. These are disjoint
        // fields, so the split is sound.
        let key = self.key;
        let pos = &mut self.pos;
        data.into_iter()
            .map(move |d| d.borrow() ^ next_key_byte(key, pos))
    }
}

#[cfg(feature = "io")]
mod io_adapters {
    use super::{next_key_byte, Xorcism};
    use std::io::{self, Read, Write};

    /// Convert this into a [`Writer`].
    pub fn writer<W>(self, writer: W) -> Writer<'a, W>
    where
        W: Write,
    {
        Writer {
            xorcism: self,
            writer,
        }
    }

    /// Convert this into a [`Reader`].
    pub fn reader<R>(self, reader: R) -> Reader<'a, R>
    where
        R: Read,
    {
        Reader {
            xorcism: self,
            reader,
        }
    }

    /// A [`Write`] adapter which XORs data written to it with a key.
    #[derive(Clone)]
    pub struct Writer<'a, W> {
        xorcism: Xorcism<'a>,
        writer: W,
    }

    impl<'a, W> Writer<'a, W>
    where
        W: Write,
    {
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

    impl<W> Write for Writer<'_, W>
    where
        W: Write,
    {
        /// This implementation will block until the underlying writer
        /// has written the entire input buffer.
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            let munged: Vec<_> = self.xorcism.munge(data).collect();
            self.writer.write_all(&munged)?;
            Ok(data.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            self.writer.flush()
        }
    }

    /// A [`Read`] adapter which XORs data read from it with a key.
    #[derive(Clone)]
    pub struct Reader<'a, R> {
        xorcism: Xorcism<'a>,
        reader: R,
    }

    impl<'a, R> Reader<'a, R>
    where
        R: Read,
    {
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

Key design decisions:

- **State via `pos`**: `Xorcism` stores `key: &'a [u8]` and a `pos: usize` counter. The counter is what makes munging stateful across calls.
- **Shared core**: `next_key_byte` encapsulates the "grab key[pos], advance, wrap" logic so `munge` and `munge_in_place` don't duplicate it.
- **`munge` lifetimes**: `&'b mut self` with `impl 'b + Iterator` lets the returned iterator borrow `self.pos` (via `pos: &'b mut usize`) and `self.key` (valid because `'a: 'b`). The `B: Borrow<u8>` bound accepts both owned `u8` and borrowed `&u8` iterator items.
- **`io` feature gating**: `reader`/`writer`/`Reader`/`Writer` live in a `#[cfg(feature = "io")]` module so they don't produce dead-code warnings when the feature is off, matching the bonus-test design.