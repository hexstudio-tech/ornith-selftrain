use std::cell::Cell;
use std::ops::BitXor;

/// A munger which XORs a key with some data
#[derive(Clone)]
pub struct Xorcism<'a> {
    key: &'a [u8],
    /// The current position into the key. This makes the munger stateful:
    /// repeated calls continue where the previous one left off.
    position: Cell<usize>,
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
            position: Cell::new(0),
        }
    }

    /// XOR each byte of the input buffer with a byte from the key.
    ///
    /// Note that this is stateful: repeated calls are likely to produce different results,
    /// even with identical inputs.
    pub fn munge_in_place(&mut self, data: &mut [u8]) {
        let len = self.key.len();
        if len == 0 {
            return;
        }
        for (offset, byte) in data.iter_mut().enumerate() {
            *byte ^= self.key[(self.position.get() + offset) % len];
        }
        self.position.set((self.position.get() + data.len()) % len);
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
        Data::Item: BitXor<u8, Output = u8>,
    {
        let len = self.key.len();
        let key = self.key;
        let position = &self.position;

        data.into_iter().map(move |byte| {
            let key_byte = if len == 0 {
                0u8
            } else {
                let p = position.get();
                position.set(p + 1);
                key[p % len]
            };
            byte ^ key_byte
        })
    }

    /// Wrap an input reader, XORing every byte it reads with the key.
    #[cfg(feature = "io")]
    pub fn reader<R: std::io::Read>(self, reader: R) -> impl std::io::Read {
        Reader {
            inner: reader,
            munger: self,
        }
    }

    /// Wrap an output writer, XORing every byte it writes with the key.
    #[cfg(feature = "io")]
    pub fn writer<W: std::io::Write>(self, writer: W) -> impl std::io::Write {
        Writer {
            inner: writer,
            munger: self,
        }
    }
}

#[cfg(feature = "io")]
struct Reader<R: std::io::Read> {
    inner: R,
    munger: Xorcism<'static>,
}

#[cfg(feature = "io")]
impl<R: std::io::Read> std::io::Read for Reader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.munger.munge_in_place(&mut buf[..n]);
        Ok(n)
    }
}

#[cfg(feature = "io")]
struct Writer<W: std::io::Write> {
    inner: W,
    munger: Xorcism<'static>,
}

#[cfg(feature = "io")]
impl<W: std::io::Write> std::io::Write for Writer<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        // XOR a copy of the bytes so we don't disturb the caller's buffer.
        let mut mutated = buf.to_vec();
        self.munger.munge_in_place(&mut mutated);
        self.inner.write(&mutated)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}
