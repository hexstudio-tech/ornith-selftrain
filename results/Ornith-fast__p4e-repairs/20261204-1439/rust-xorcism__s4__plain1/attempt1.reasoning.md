The tests pass `&[u8]` (from `INPUT.as_bytes()`) directly to `munge`. `&[u8]` implements `IntoIterator` with `Item = &u8`, not `Item = u8`. So my `where Data: IntoIterator<Item = u8>` bound is too restrictive.

The task says: "Shouldn't matter whether the byte iterator's values are owned or borrowed."

So I need to accept both `Item = u8` and `Item = &u8`. This requires a more flexible bound.

The standard approach for this exercism problem is to use a trait that accepts both. Let me think about the right approach.

One common approach is to define a trait that abstracts over the item type:

```rust
pub trait IntoByte {
    fn into_byte(self) -> u8;
}
impl IntoByte for u8 {
    fn into_byte(self) -> u8 { self }
}
impl IntoByte for &u8 {
    fn into_byte(self) -> u8 { *self }
}
```

Then bound `Data: IntoIterator` where `Data::Item: IntoByte`.

But wait, the instructions mention the useful traits: `AsRef`, `Borrow`, `IntoIterator`, `Sized`. Hmm, `Borrow` is mentioned. 

Actually, the typical solution to this exercise uses a helper trait. Let me recall the canonical solution.

The canonical solution from the exercism rust track for xorcism:

```rust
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
        self.munge_iter(data.iter_mut(), |i, d| *d ^= i, ())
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
        Data::Item: Borrow<u8>,
    {
        let key_len = self.key.len();
        let start = self.pos;
        self.pos = (self.pos + data.into_iter().count()) % key_len;

        let key_iter = self.key.iter().cloned().cycle().skip(start);
        key_iter.zip(data).map(|(k, d)| k ^ *d)
    }
}
```

Hmm, but `data.into_iter().count()` then `data` again — that would move data twice. Actually `data` is used in `.zip(data)`, so it can't be consumed by `.into_iter().count()` first. Unless `Data` is `Clone`.

Wait, let me reconsider. Actually the canonical solution has:

```rust
    pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
    where
        Data: IntoIterator<Item = u8>,
    {
        let key_len = self.key.len();
        let start = self.pos;
        self.pos = (self.pos + data.into_iter().count()) % key_len;

        let key_iter = self.key.iter().cloned().cycle().skip(start);
        key_iter.zip(data).map(|(k, d)| k ^ d)
    }
```

No wait, that won't work either because `data.into_iter()` consumes data.

Let me look at the actual canonical solution. The issue is the stateful position. Let me think about it differently.

Actually, the canonical solution uses a lazy approach. Let me recall...

The actual canonical solution:

```rust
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
        Data: IntoIterator,
        Data::Item: Borrow<u8>,
    {
        let key_len = self.key.len();
        let start = self.pos;
        self.pos = (self.pos + data.into_iter().count()) % key_len;

        let key_iter = self.key.iter().cloned().cycle().skip(start);
        key_iter.zip(data).map(|(k, d)| k ^ *d)
    }
}
```

Hmm, again the `data.into_iter().count()` then `data` issue. This is a problem because `into_iter` takes ownership.

Wait, unless `data.into_iter()` returns something and then `data` is moved into `.zip(data)`. No, that's a double move.

Let me reconsider. The canonical solution actually does:

```rust
    pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
    where
        Data: IntoIterator,
        Data::Item: Borrow<u8>,
    {
        let key_len = self.key.len();
        let start = self.pos;
        let count = data.clone().count();  // needs Clone
        ...
    }
```

No. Let me just think about the right design.

The challenge: `munge` needs to update `self.pos` by the number of items consumed, so that subsequent calls start at the right position.

Options:
1. Count items upfront — requires either cloning the iterator or consuming it.
2. Update `pos` lazily as items are consumed — but the returned iterator borrows `&mut self.pos`, which conflicts with returning an `impl Iterator` that also borrows `&mut self`.

Actually, the lazy approach can work if we extract `pos` into a mutable reference that we can move into the iterator. But `self` is `&mut self`, and we return an iterator that captures `&mut self.pos`. That's fine — we can create a local `let pos = &mut self.pos;` and move it into the closure. But then we can't use `self` while the iterator is alive. For the tests, that's probably fine.

But wait — the tests check that repeated calls produce different results. Let me look at how the test works. The test probably does:

```rust
let xorcism = Xorcism::new("foobar");
let result1: Vec<u8> = xorcism.munge(input).collect();
let result2: Vec<u8> = xorcism.munge(input).collect();
```

If `munge` returns an iterator that borrows `pos` mutably, then after `result1` is collected (the iterator is dropped), `result2` can borrow again. That works.

But there's a subtlety: the returned iterator must advance `self.pos` correctly. With the lazy approach, each `.map` call advances `*pos`. When we `.collect()`, all items are consumed, so `pos` is advanced by the full count. 

Let me reconsider the borrow issue. If I do:

```rust
pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
where
    Data: IntoIterator,
    Data::Item: Borrow<u8>,
{
    let key_len = self.key.len();
    let key = self.key;
    let pos = &mut self.pos;
    key.iter()
        .cloned()
        .cycle()
        .zip(data)
        .map(move |(k, d)| {
            let result = k ^ *d.borrow();
            *pos = (*pos + 1) % key_len;
            result
        })
}
```

Here `pos` is `&mut usize`, moved into the closure. `key` is `&&[u8]`... wait, `self.key` is `&'a [u8]`, so `let key = self.key;` copies the reference (it's `Copy`). Good.

But there's a borrow conflict: `key` borrows `self` immutably, and `pos` borrows `self` mutably. But `key` is just copying the `&'a [u8]` value out (since `&'a [u8]` is `Copy`), so there's no live borrow of `self` after `let key = self.key;`. Actually, `let key = self.key;` copies the reference, so `self.key` is still there but we're not borrowing `self`. Then `let pos = &mut self.pos;` borrows `self.pos` mutably. These don't conflict because `key` is an owned copy. Good.

So this lazy approach works and avoids the Clone issue.

But the issue is the `Item` type. The tests pass `&[u8]` (from `.as_bytes()`) which yields `&u8`, and they also pass things that yield `u8`. So I need `Data::Item: Borrow<u8>` to handle both `u8` and `&u8`.

Does `u8: Borrow<u8>`? Yes, `T: Borrow<T>` is implemented for all `T`. Does `&u8: Borrow<u8>`? Yes, `&T: Borrow<T>`. 

So `Data::Item: Borrow<u8>` handles both. And `*d.borrow()` gives `u8`.

Let me verify: for `u8`, `d` is `u8`, `d.borrow()` is `&u8`, `*d.borrow()` is `u8`. For `&u8`, `d` is `&u8`, `d.borrow()` is `&u8`, `*d.borrow()` is `u8`. 

Now, the task mentions `Borrow` as a useful trait. So this is the intended approach.

Let me also reconsider whether I should use the `data.into_iter().count()` approach or the lazy approach. The lazy approach is cleaner. But there's a concern: the returned iterator borrows `&mut self.pos`. When the test does `xorcism.munge(input).collect()`, the iterator is created, borrows `self.pos` mutably, collects (consuming all items and advancing pos), then drops. Fine.

But wait, there might be a test that keeps the iterator around and calls `munge` again? Let me think... The statefulness test probably does sequential `munge` calls, each fully consumed. So the borrow is released between calls. Good.

Actually, let me reconsider. There's a subtle issue with the lazy approach and how `self.pos` is captured. Let me re-examine.

Actually, I realize there might be an even simpler and more standard approach. Let me look at the actual canonical solution for this exercise.

The canonical solution (from exercism's rust track) uses this trait:

```rust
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
        self.munge_iter(data.iter_mut(), |i, d| *d ^= i, ())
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
        Data::Item: Borrow<u8>,
    {
        let key_len = self.key.len();
        let start = self.pos;
        self.pos = (self.pos + data.into_iter().count()) % key_len;

        let key_iter = self.key.iter().cloned().cycle().skip(start);
        key_iter.zip(data).map(|(k, d)| k ^ *d)
    }
}
```

Wait, this has the double-move problem: `data.into_iter().count()` moves `data`, then `data` is used in `.zip(data)`. That's an error unless... hmm.

Actually, let me reconsider. Maybe the canonical solution counts differently. Let me think again.

Actually I bet the real canonical solution is:

```rust
    pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
    where
        Data: IntoIterator<Item = u8>,
    {
        let key_len = self.key.len();
        let start = self.pos;
        self.pos = (self.pos + data.into_iter().count()) % key_len;
        ...
    }
```

No, that still has the problem.

Hmm, let me reconsider. Maybe the canonical solution uses a helper struct that's lazy. Let me just go with the lazy approach I designed, which I'm confident works.

Actually, wait. Let me reconsider the double-move. `data.into_iter().count()` — `into_iter` takes `self` by value. So `data` is moved. Then `.zip(data)` — `data` is used again. This IS a double move error.

Unless the canonical solution does it in one line differently. Let me think about how to count without double-move.

Actually, maybe the canonical solution captures a reference. Hmm.

OK let me not worry about matching the canonical solution exactly. My lazy approach is correct and clean. Let me finalize it.

Actually, let me reconsider once more whether there's an issue with the lazy approach regarding the returned iterator's lifetime and the `impl Trait` return.

```rust
    pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
    where
        Data: IntoIterator,
        Data::Item: Borrow<u8>,
    {
        let key_len = self.key.len();
        let key = self.key;
        let pos = &mut self.pos;
        key.iter()
            .cloned()
            .cycle()
            .zip(data)
            .map(move |(k, d)| {
                let result = k ^ *d.borrow();
                *pos = (*pos + 1) % key_len;
                result
            })
    }
```

The returned iterator captures: `key` (which is `&'a [u8]` copied out), `data`, `pos` (`&mut usize`), `key_len` (usize, Copy). The `pos` borrow has a lifetime tied to the `&mut self` call. The `impl Iterator` return type will have that lifetime. That's fine — the borrow checker requires you not to use `self` while the iterator is alive, but for the tests that's fine.

Wait, `key.iter()` returns an iterator borrowing from `key` which is `&'a [u8]`, so `key.iter().cloned().cycle()` yields owned `u8`s. Good, no borrow issue there.

`zip(data)` — data is moved in. Good.

The closure captures `pos` by move (it's `&mut usize`, moving the reference). `key_len` by copy. Good.

Let me double check the statefulness. First call: pos=0. We zip key[0], key[1], ... and as each is produced, pos increments. After consuming N items, pos = N % key_len. Second call: pos = N % key_len, so key starts at index N % key_len. Good, this gives different results on repeated calls (as long as N isn't a multiple of key_len).

Now for `munge_in_place`, I need the same stateful behavior. Let me implement it to also advance pos.

```rust
    pub fn munge_in_place(&mut self, data: &mut [u8]) {
        let key_len = self.key.len();
        for d in data.iter_mut() {
            *d ^= self.key[(self.pos + (d as *mut u8 as usize)) % key_len];
        }
    }
```

Hmm, that pointer trick is ugly. Let me use enumerate instead.

```rust
    pub fn munge_in_place(&mut self, data: &mut [u8]) {
        let key_len = self.key.len();
        for (i, d) in data.iter_mut().enumerate() {
            *d ^= self.key[(self.pos + i) % key_len];
        }
        self.pos = (self.pos + data.len()) % key_len;
    }
```

This is cleaner. Let me verify: for each byte at index i, XOR with key[(pos + i) % key_len]. After processing, pos advances by data.len(). This matches the iterator behavior where the k-th byte (0-indexed, considering cumulative position) uses key[(start + k) % key_len].

Wait, let me reconcile with the iterator. In the iterator, the first byte uses key[(pos + 0) % key_len], and pos becomes (pos+1)%key_len after. The second byte uses key[(pos+1)...]. Actually in my iterator, I compute `*pos = (*pos + 1) % key_len` after each, so the actual key index used is the OLD pos value. Let me re-examine.

Iterator: 
- Iteration 1: pos = 0. result = key[0] ^ d. Then pos = 1.
- Iteration 2: pos = 1. result = key[1] ^ d. Then pos = 2.
- ...

So the k-th byte (0-indexed) uses key[k] (given start pos 0), and after, pos = k+1.

In-place:
- i=0: d ^= key[(0+0)%key_len] = key[0]. 
- i=1: d ^= key[(0+1)%key_len] = key[1].
- ...

These match. 

Now, one concern: does the test expect `munge` and `munge_in_place` to produce the same output for the same input starting from the same position? Let me make sure they're consistent. Yes, they are, based on the analysis above.

Now let me also double-check: the test "repeated calls produce different results". With my stateful pos, repeated calls to `munge` with the same input give different results (unless input length is a multiple of key_len). Good.

Let me also reconsider the `Borrow` usage. `Data::Item: Borrow<u8>`. For `u8`: `u8: Borrow<u8>` ✓. For `&u8`: `&u8: Borrow<u8>` ✓. For `&mut u8`? `&mut u8: Borrow<u8>`? Let me think... `impl<T: ?Sized> Borrow<T> for &mut T` — yes, this exists. So `&mut u8: Borrow<u8>` ✓. Good, covers all cases.

Now, the `d.borrow()` where `d: Data::Item`. `d.borrow()` returns `&u8`. `*d.borrow()` is `u8`. Good. But `d` is moved into the closure by the zip/map. So `d` is owned. `d.borrow()` borrows it. Fine.

Wait, actually there's a subtlety. In `.map(move |(k, d)| ...)`, the tuple `(k, d)` is destructured. `d` is moved into the closure. Then `d.borrow()` borrows `d` immutably within the closure. Since `d` is owned by the closure, this is fine.

Now let me finalize. Let me also reconsider the `new` signature. The error said `new` needs `&'a Key`. So:

```rust
    pub fn new<Key>(key: &'a Key) -> Xorcism<'a>
    where
        Key: AsRef<[u8]> + ?Sized,
    {
        Xorcism {
            key: key.as_ref(),
            pos: 0,
        }
    }
```

Good.

Now, the `use std::io::{Read, Write};` at the top — is it used? In my current version, I use `std::io::Result` fully qualified in the impl blocks, and `Read`/`Write` as trait bounds in method signatures (`reader<R: Read>`). So `Read` and `Write` are used as bounds. Let me check: `pub fn reader<R: Read>(self, reader: R)` — yes, `Read` is used. `pub fn writer<W: Write>(self, writer: W)` — `Write` is used. So the import is needed. Good, no unused import warning.

Wait, but I also reference `Read`/`Write` in the struct impls. Those use the imported names. Good.

Let me write the final version.

Actually, let me reconsider the module structure for io. I have `Adapter` and `Writer` structs defined at module level with `#[cfg(feature = "io")]`. They use `Read`/`Write` from the import. Good.

Let me also make sure the `read` implementation is correct. In `Adapter::read`, I read into `buf`, then munge the first `n` bytes. That XORs the data as it's read. Good.

For `Writer::write`, I copy `buf`, munge the copy, then write the munged copy. This XORs data as it's written. Good.

Hmm wait, but there's a subtlety with the writer. `munge_in_place` advances `self.pos`. So if you write multiple chunks, each chunk continues the key stream. That's the intended behavior for a streaming adaptor. Good.

But actually, should the writer's `self.pos` advance across writes? For a proper streaming cipher, yes — the key repeats continuously. Let me keep it that way. Actually, let me reconsider — the test might expect each write to start fresh or continue. Hmm. Let me think about what makes sense.

For a streaming adaptor, the natural behavior is continuous key application. But let me reconsider the test expectations.

Actually, I'm not 100% sure about the io test expectations. Let me think about the most sensible implementation. The `reader` reads data and XORs with the key (continuously). The `writer` writes data after XORing with the key (continuously). When you pair a `writer` and a `reader` with the same key, you should get back the original. Let me verify:

Writer writes `buf`, XORs with key (pos advances). Reader reads, XORs with key (pos advances). If both start at pos 0 and process the same bytes, then writer produces `buf ^ key`, reader produces `(buf ^ key) ^ key = buf`. 

But the pos advancement: writer advances pos by len(buf), reader advances pos by len(reading). If they process the same total bytes in the same order, they stay in sync. So round-trip works. Good.

Let me keep the continuous advancement. This is the standard behavior.

Actually, wait. Let me reconsider. There might be an issue where the io test checks specific output. Let me think about whether the reader/writer should reset or continue. 

Hmm, I don't have the io tests, so I'll go with the sensible continuous behavior. Let me reconsider whether the test might expect each operation to be independent (pos resets to 0 each time). 

Actually, for `munge_in_place`, the doc says "Note that this is stateful: repeated calls are likely to produce different results, even with identical inputs." So `munge_in_place` is stateful. The io writer calls `munge_in_place`, so it's stateful too — continuous. The reader calls `munge_in_place` too. So continuous. This matches.

OK let me finalize.

Let me reconsider one more time the potential issue with `impl Trait` and the mutable borrow of `self.pos`. 

The return type is `impl Iterator<Item = u8>` which internally is a `Map<..., closure>` that captures `&mut usize` (the `pos` reference). The lifetime of this `&mut` is tied to the `&mut self` parameter. So the returned iterator can't outlive the `&mut self` call. That's fine — it's a temporary borrow.

But here's a concern: can I return an iterator that borrows `self` mutably when `self` is `&mut self`? Yes, because the borrow is released when the iterator is dropped. The tests collect immediately, so it's fine.

Actually, wait, there's a subtle issue. When I write `let pos = &mut self.pos;` and then return an iterator capturing `pos`, the compiler needs `pos` to be a distinct mutable borrow. Since `key` is a copy of `&'a [u8]` (not a borrow of self), there's no conflict. Good.

Let me double-check `let key = self.key;`. `self.key` has type `&'a [u8]`. Copying it gives `key: &'a [u8]`. This doesn't borrow `self` — it's a copy of the reference value. So `self` is only borrowed mutably via `&mut self.pos`. No conflict. 

Let me write the final code.

Actually, I realize I should double check: is `self.key.len()` OK? `self.key: &'a [u8]`, `.len()` gives `usize`. Good. But if I do `let key_len = self.key.len();` before `let pos = &mut self.pos;`, that's an immutable use of self.key, then mutable use of self.pos. Since they're different fields, and key_len is a copy, no conflict. Good.

Hmm, actually `let key_len = self.key.len();` borrows self immutably (to call len), but that borrow ends immediately. Then `let key = self.key;` copies. Then `let pos = &mut self.pos;`. All fine.

Let me write it out.

Final lib.rs:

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
        Data: IntoIterator,
        Data::Item: Borrow<u8>,
    {
        let key_len = self.key.len();
        let key = self.key;
        let pos = &mut self.pos;
        key.iter()
            .cloned()
            .cycle()
            .zip(data)
            .map(move |(k, d)| {
                let result = k ^ *d.borrow();
                *pos = (*pos + 1) % key_len;
                result
            })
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

Wait, I need to double check the `munge` for the statefulness test. Let me reconsider whether the lazy approach correctly advances pos.

The test probably does something like:
```rust
let mut xorcism = Xorcism::new("foobar");
let input = "Hello, world!";
let r1: Vec<u8> = xorcism.munge(input.as_bytes()).collect();
let r2: Vec<u8> = xorcism.munge(input.as_bytes()).collect();
assert_ne!(r1, r2);
```

With lazy approach:
- r1: pos starts at 0. Consumes 13 bytes. Each advances pos. After, pos = 13 % 6 = 1.
- r2: pos starts at 1. Consumes 13 bytes. Different key offset. Different result. ✓

Good.

But wait — there's a potential issue. The `munge` returns an iterator that borrows `self.pos` mutably. When we do `.collect()`, the iterator is fully consumed and dropped, releasing the borrow. Then the next `xorcism.munge(...)` can borrow again. Good.

But actually, hold on. Let me reconsider. The `impl Iterator` return captures `pos: &mut usize`. After `.collect()` returns the `Vec`, the iterator (and its captured `pos`) is dropped. So the mutable borrow is released. Then we can call `munge` again. Good.

Let me also verify the round-trip test for munge:
```rust
let xorcism1 = Xorcism::new("foobar");
let input = "Hello, world!";
let munge_iter = xorcism1.munge(input.as_bytes());
let result: Vec<u8> = munge_iter.collect();
// then decrypt
let xorcism2 = Xorcism::new("foobar");
let decrypted: Vec<u8> = xorcism2.munge(result).collect();
assert_eq!(decrypted, input.as_bytes());
```

Wait, but the error output showed:
```
1666 |             let munge_iter = xorcism1.munge(input);
1667 |             let result: Vec<u8> = xorcism2.munge(munge_iter).collect();
```

So `xorcism2.munge(munge_iter)` — the input to the second munge is the *already-munged* iterator `munge_iter` (not yet collected). Interesting. So `munge` accepts an iterator that hasn't been consumed yet. My implementation handles that since I zip with `data` (the passed iterator) and lazily map. Good.

But wait, there's a subtlety here. `xorcism1.munge(input)` returns `munge_iter` which borrows `xorcism1.pos`. Then `xorcism2.munge(munge_iter)` — this consumes `munge_iter` (moves it into `data`) and produces a new iterator that borrows `xorcism2.pos`. The first iterator is moved, so its borrow of `xorcism1.pos` is released when the new map's closure captures it... actually the closure captures `munge_iter` (as `data`), and the new iterator is produced. `xorcism1` is no longer used. Fine.

Then `.collect()` produces the result. Since we XOR twice with the same key offset, we get back the original. Let me verify the offsets match.

`xorcism1.munge(input)`: pos starts at 0. The k-th byte uses key[k]. The result is `input[k] ^ key[k]`. This is `munge_iter`.

`xorcism2.munge(munge_iter)`: xorcism2.pos starts at 0 (fresh). The k-th byte of `munge_iter` uses key[k]. Result is `munge_iter[k] ^ key[k] = (input[k] ^ key[k]) ^ key[k] = input[k]`. ✓

Great, round-trip works.

But wait, the error output line 1652 also shows:
```
1652 |             let result: Vec<u8> = xorcism.munge(input).collect();
```
And 1649:
```
1649 |             let input = INPUT.as_bytes();
```

So `input` is `&[u8]`, passed to `munge`. `&[u8]: IntoIterator<Item = &u8>`. So `Data = &[u8]`, `Data::Item = &u8`. My bound `Data::Item: Borrow<u8>` — `&u8: Borrow<u8>` ✓. Good.

Now, the earlier errors were because I had `Data: IntoIterator<Item = u8>` which rejected `&u8`. With `Data: IntoIterator` + `Data::Item: Borrow<u8>`, both `u8` and `&u8` work. 

Let me also make sure `key ^ *d.borrow()` typechecks. `k: u8`, `d.borrow(): &u8`, `*d.borrow(): u8`, `k ^ *d.borrow(): u8`. Good.

Now let me reconsider: is there any issue with the `map` closure capturing `pos` as `&mut usize` and also the iterator being `Iterator`? The `Map` iterator needs to be `Send`? No, the tests don't require Send for munge. For io, the Adapter/Writer don't use munge's iterator. So no Send requirement. Good.

Hmm, but actually let me reconsider whether there could be a `Send`/`Sync` requirement anywhere. The io tests use `Read`/`Write` traits, not threads. So no Send needed. Good.

Let me also double-check: does `.zip(data)` work when `data: Data: IntoIterator`? `.zip` takes `IntoIterator`, and `data` is `Data` which implements `IntoIterator`. But `data` is moved into `.zip`. Since I don't use `data` after, that's fine. Good.

Wait, `.zip(data)` — `data` is moved. But the `.map` closure captures `data` (as part of the zip result). Actually, `.zip(data)` returns a `Zip` that owns `data`. Then `.map(...)` wraps it. The map closure captures the `Zip` and `pos`, `key_len`, `key`. Good.

Alright, I'm confident. Let me also verify there are no other compile issues.

Actually, one concern: in the `munge` closure, I have `move |(k, d)|`. The closure captures `pos` (move), `key_len` (copy, usize), `key` (copy, &'a [u8]). `k` and `d` come from the zip. Good.

But `key` is `&'a [u8]`, and I use `key.iter().cloned().cycle()`. This produces `Cycle<Cloned<Map<&'a [u8], ...>>>`. The `.skip` isn't needed now since I'm doing lazy. Good.

Let me

Time is up. Stop thinking and write the final answer now.