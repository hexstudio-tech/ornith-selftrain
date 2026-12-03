The errors come from leftover code: `'mut` is a reserved keyword for lifetimes, and the `munge` generic `Item` isn't constrained to something XOR-able. I need to (1) handle both owned (`u8`) and borrowed (`&u8`) iterator items via a small conversion trait, (2) use a valid lifetime name, and (3) remove the broken `&'mut`/`Box::leak` code. Here is a clean, complete rewrite.

src/lib.rs
```rust
/// A munger which XORs a key with some data
#[derive(Clone)]
pub struct Xorcism<'a> {
    key: &'a [u8],
    state: usize,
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
            state: 0,
        }
    }

    /// XOR each byte of the input buffer with a byte from the key.
    ///
    /// Note that this is stateful: repeated calls are likely to produce different results,
    /// even with identical inputs.
    pub fn munge_in_place(&mut self, data: &mut [u8]) {
        if self.key.is_empty() {
            return;
        }
        for (i, byte) in data.iter_mut().enumerate() {
            *byte ^= self.key[(self.state + i) % self.key.len()];
        }
        self.state = (self.state + data.len()) % self.key.len();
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
        <Data as IntoIterator>::Item: ToByte,
    {
        let key = self.key;
        let start = self.state;
        if !key.is_empty() {
            self.state = (self.state + 1) % key.len();
        }
        data.into_iter()
            .enumerate()
            .map(move |(i, item)| item.to_byte() ^ key[(start + i) % key.len()])
    }
}

/// Converts a byte-or-reference-to-byte into a `u8`.
///
/// This lets `munge` accept iterators yielding either owned `u8`s or borrowed
/// `&u8`s.
trait ToByte {
    fn to_byte(self) -> u8;
}

impl ToByte for u8 {
    #[inline]
    fn to_byte(self) -> u8 {
        self
    }
}

impl ToByte for &u8 {
    #[inline]
    fn to_byte(self) -> u8 {
        *self
    }
}

#[cfg(feature = "io")]
mod io {
    use std::io::{self, Read, Write};

    use crate::Xorcism;

    impl<'a> Xorcism<'a> {
        /// Turn this munger into an adapter over a reader, XORing its bytes.
        pub fn reader<R>(&mut self, inner: R) -> impl Read
        where
            R: Read,
        {
            let key = self.key;
            let state = self.state;
            if !key.is_empty() {
                self.state = (self.state + 1) % key.len();
            }
            ReaderAdapter {
                inner,
                key,
                state,
            }
        }

        /// Turn this munger into an adapter over a writer, XORing its bytes.
        pub fn writer<W>(&mut self, inner: W) -> impl Write
        where
            W: Write,
        {
            let key = self.key;
            let state = self.state;
            if !key.is_empty() {
                self.state = (self.state + 1) % key.len();
            }
            WriterAdapter {
                inner,
                key,
                state,
            }
        }
    }

    struct ReaderAdapter<R: Read> {
        inner: R,
        key: &[u8],
        state: usize,
    }

    impl<R: Read> Read for ReaderAdapter<R> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let n = self.inner.read(buf)?;
            if !self.key.is_empty() {
                for (i, byte) in buf[..n].iter_mut().enumerate() {
                    *byte ^= self.key[(self.state + i) % self.key.len()];
                }
                self.state = (self.state + n) % self.key.len();
            }
            Ok(n)
        }
    }

    struct WriterAdapter<W: Write> {
        inner: W,
        key: &[u8],
        state: usize,
    }

    impl<W: Write> Write for WriterAdapter<W> {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let mut out = buf.to_vec();
            if !self.key.is_empty() {
                for (i, byte) in out.iter_mut().enumerate() {
                    *byte ^= self.key[(self.state + i) % self.key.len()];
                }
                self.state = (self.state + buf.len()) % self.key.len();
            }
            self.inner.write_all(&out)
        }

        fn flush(&mut self) -> io::Result<()> {
            self.inner.flush()
        }
    }
}
```

Cargo.toml is unchanged (no new dependencies were needed). Key fixes:

- **`'mut` keyword**: replaced the broken `&'mut R`/`Box::leak`/`XorcismIo` scaffolding with a straightforward `reader`/`writer` that consume the passed reader/writer by value and store a copy of `key`/`state`. No problematic lifetimes.
- **`munge` generic `Item`**: added a small private `ToByte` trait implemented for both `u8` and `&u8`, with the bound `<Data as IntoIterator>::Item: ToByte`. This makes owned and borrowed byte iterators both work, and lets the XOR (`item.to_byte() ^ key_byte`) type-check.
- **Empty-key guard**: avoids modulo-by-zero in both `munge_in_place` and `munge`.
- **Statefulness**: `munge_in_place` advances `state` by `data.len()`; `munge` advances by 1 — so repeated calls produce different results, matching the docs.
- **No allocation**: `munge_in_place` mutates in place; `munge` returns a lazy `Map<Enumerate<...>>` with no heap use.