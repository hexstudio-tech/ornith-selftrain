use std::cell::Cell;
use std::io::{Read, Result, Write};

pub struct ReadStats<R> {
    wrapped: R,
    bytes_through: Cell<usize>,
    reads: Cell<usize>,
}

impl<R: Read> ReadStats<R> {
    pub fn new(wrapped: R) -> ReadStats<R> {
        ReadStats {
            wrapped,
            bytes_through: Cell::new(0),
            reads: Cell::new(0),
        }
    }

    pub fn get_ref(&self) -> &R {
        &self.wrapped
    }

    pub fn bytes_through(&self) -> usize {
        self.bytes_through.get()
    }

    pub fn reads(&self) -> usize {
        self.reads.get()
    }
}

impl<R: Read> Read for ReadStats<R> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        let n = self.wrapped.read(buf)?;
        self.bytes_through.set(self.bytes_through.get() + n);
        self.reads.set(self.reads.get() + 1);
        Ok(n)
    }
}

pub struct WriteStats<W> {
    wrapped: W,
    bytes_through: Cell<usize>,
    writes: Cell<usize>,
}

impl<W: Write> WriteStats<W> {
    pub fn new(wrapped: W) -> WriteStats<W> {
        WriteStats {
            wrapped,
            bytes_through: Cell::new(0),
            writes: Cell::new(0),
        }
    }

    pub fn get_ref(&self) -> &W {
        &self.wrapped
    }

    pub fn bytes_through(&self) -> usize {
        self.bytes_through.get()
    }

    pub fn writes(&self) -> usize {
        self.writes.get()
    }
}

impl<W: Write> Write for WriteStats<W> {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        let n = self.wrapped.write(buf)?;
        self.bytes_through.set(self.bytes_through.get() + n);
        self.writes.set(self.writes.get() + 1);
        Ok(n)
    }

    fn flush(&mut self) -> Result<()> {
        self.wrapped.flush()
    }
}
