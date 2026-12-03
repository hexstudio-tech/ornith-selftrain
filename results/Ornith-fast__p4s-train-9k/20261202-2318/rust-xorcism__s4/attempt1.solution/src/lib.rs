use std::io::{self, Read, Write};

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

    /// XOR each byte of the input buffer with a byte from the key.
    ///
    /// Note that this is stateful: repeated calls are likely to produce different results,
    /// even with identical inputs.
    pub fn munge_in_place(&mut self, data: &mut [u8]) {
        let key_len = self.key.len();
        for d in data.iter_mut() {
            *d ^= self.key[self.pos % key_len];
            self.pos = (self.pos + 1) % key_len;
        }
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
        Data: IntoIterator<Item = u8>,
    {
        let key_len = self.key.len();
        let start = self.pos;
        self.pos = (self.pos + data.clone().count()) % key_len;

        let key_iter = self.key.iter().cloned().cycle().skip(start);
        key_iter.zip(data).map(|(k, d)| k ^ d)
    }

    /// Turn this munger into an adapter over a `Read`, XORing the bytes as
    /// they are read.
    #[cfg(feature = "io")]
    pub fn reader<R: Read>(self, reader: R) -> impl Read {
        let mut self_ = self;
        io::Adapter::new(reader, &mut self_)
    }

    /// Turn this munger into an adapter over a `Write`, XORing the bytes as
    /// they are written.
    #[cfg(feature = "io")]
    pub fn writer<W: Write>(self, writer: W) -> impl Write {
        let mut self_ = self;
        io::Writer::new(writer, &mut self_)
    }
}

#[cfg(feature = "io")]
mod io {
    use super::Xorcism;
    use std::io::{self, Read, Write};

    /// An adapter over a `Read` that XORs each byte with the key.
    pub struct Adapter<'a, R: Read> {
        inner: R,
        munger: &'a mut Xorcism<'a>,
    }

    impl<'a, R: Read> Adapter<'a, R> {
        fn new(inner: R, munger: &'a mut Xorcism<'a>) -> Self {
            Adapter { inner, munger }
        }
    }

    impl<R: Read> Read for Adapter<'_, R> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let n = self.inner.read(buf)?;
            self.munger.munge_in_place(&mut buf[..n]);
            Ok(n)
        }
    }

    /// An adapter over a `Write` that XORs each byte with the key.
    pub struct Writer<'a, W: Write> {
        inner: W,
        munger: &'a mut Xorcism<'a>,
    }

    impl<'a, W: Write> Writer<'a, W> {
        fn new(inner: W, munger: &'a mut Xorcism<'a>) -> Self {
            Writer { inner, munger }
        }
    }

    impl<W: Write> Write for Writer<'_, W> {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let mut copy = buf.to_vec();
            self.munger.munge_in_place(&mut copy);
            self.inner.write(&copy)
        }

        fn flush(&mut self) -> io::Result<()> {
            self.inner.flush()
        }
    }
}
