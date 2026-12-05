I need to actually read the test file to understand the exact expected semantics. Let me look at it.

tests/paasio.rs
```rust
use std::io::Cursor;
use std::io::Read;
use std::io::Write;
use std::sync::Arc;

use crate::*;

fn read_through<R: Read>(reader: &mut R) -> usize {
    let mut buf = [0u8; 1024];
    let mut total = 0usize;
    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => total += n,
            Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => panic!("{}", e),
        }
    }
    total
}

fn write_through<W: Write>(writer: &mut W, data: &[u8]) -> usize {
    let mut total = 0usize;
    for chunk in data.chunks(1024) {
        total += writer.write(chunk).unwrap();
    }
    total
}
```

Let me continue reading the test file to see the actual assertions.