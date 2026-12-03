Let me analyze this task carefully.

The task is to write a streaming adaptor which contains a reference to a key and bitwise-XORs it with arbitrary data.

I need to write a `struct Xorcism` which holds a reference to a key, with two methods: `munge_in_place` and `munge`. There are also bonus tests behind the `io` feature flag that require `reader` and `writer` methods.

Let me think through the design.

The struct needs to hold:
- A reference to the key: `&'a [u8]`
- A position counter for the stateful XOR

Let me look at the signatures I need to fill in:

```rust
pub fn new<Key>(key: &Key) -> Xorcism<'a>
```

This should accept anything which has a cheap conversion to a byte slice. So `Key: AsRef<[u8]>`.

```rust
pub fn munge_in_place(&mut self, data: &mut [u8])
```

This adjusts a byte buffer in-place.

```rust
pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
```

This is an iterator adaptor.

Let me think about the lifetimes here. The tricky part is `munge`. The returned iterator borrows `self` (because it needs to access the key and position). So I need to capture the lifetime.

Let me write my own solution. I'll think about whether to follow the worked example approach or do it differently.

Actually, the worked example is provided as a passing solution. But I shouldn't just copy it verbatim — well, actually the instructions say "Use them to understand what is needed, then solve the task yourself". So I should understand the design and write my own solution. But the solution in the worked example is quite good. Let me write something similar but with my own understanding.

Let me think about the design.

The core XOR logic: given a key and a position, XOR each byte of data with the key byte at the current position, advancing the position (wrapping around).

For `munge_in_place`, I iterate over the mutable bytes and XOR each with the next key byte.

For `munge`, I want to take an iterator of bytes and produce a new iterator of bytes, XORing each.

The key insight for avoiding duplication: both methods use the same "next key byte" logic. I'll factor that out.

Let me think about the state. The `Xorcism` struct holds `key: &'a [u8]` and `pos: usize`. Both `munge_in_place` and `munge` mutate `self.pos`, so they need `&mut self`.

Now for `munge`, the returned iterator needs to borrow `self.pos` (and `self.key`). Using `impl Trait` with a lifetime bound.

Let me think about the signature. The worked example uses:

```rust
pub fn munge<'b, Data, B>(&'b mut self, data: Data) -> impl 'b + Iterator<Item = u8>
where
    Data: IntoIterator<Item = B>,
    <Data as IntoIterator>::IntoIter: 'b,
    B: Borrow<u8>,
```

This works. The `impl 'b` says the returned iterator lives at least as long as `'b`, which is the lifetime of the `&'b mut self` borrow.

Let me think about whether I can do this more cleanly with iterator combinators directly.

Actually, let me think about the approach where I zip the data iterator with a cycling key iterator.

```rust
pub fn munge<'b, Data>(&'b mut self, data: Data) -> impl Iterator<Item = u8> + 'b
where
    Data: IntoIterator,
    Data::IntoIter: 'b,
{
    let key = self.key;
    let pos = &mut self.pos;
    data.into_iter().map(move |b| b ^ next_key_byte(key, pos))
}
```

Here `Data::IntoIter` is the concrete iterator type. The closure captures `key` (a copy of the reference) and `pos` (a mutable reference to `self.pos`, which is valid for `'b`).

Wait, there's a subtlety. `pos` is `&'b mut usize`. When I capture it in a `move` closure, the closure holds `&'b mut usize`, which is fine because `'b` outlives the returned iterator.

Actually, let me reconsider. The closure captures `pos: &'b mut usize`. But `data.into_iter()` produces a `Data::IntoIter`. The `.map()` closure needs to outlive the returned iterator. Since the returned iterator is `impl Iterator + 'b`, and the closure captures `&'b mut usize`, the closure is `'b` too. Good.

But wait — there's a borrow issue. `self.key` is `&'a [u8]`, and `self.pos` is `usize`. When I do `let key = self.key;` and `let pos = &mut self.pos;`, I'm splitting the borrow of `self`. Since `key` is a copy (it's `Copy`), and `pos` is a mutable reference, this split is fine. Actually, `self.key` is `&'a [u8]`, copying it gives another `&'a [u8]`. Then `&mut self.pos` is a mutable borrow of the field. These don't overlap in a problematic way.

Hmm, actually there might be an issue with borrowing `self.key` and `self.pos` simultaneously. Let me think. `self.key` is a field of type `&'a [u8]`. Reading it (copying) doesn't borrow `self` mutably. `&mut self.pos` borrows `self` mutably. Can I do both? 

In Rust, you can copy out a field (if it's `Copy`) and also take a mutable reference to another field simultaneously, because they're disjoint. Actually, field-level borrow checking allows this. `self.key` is `Copy` (references are `Copy`), so `let key = self.key;` copies it without a borrow. Then `let pos = &mut self.pos;` takes a mutable borrow of just the `pos` field. This should be fine.

Actually wait, I need to double check. The issue is that `let key = self.key;` — this reads the value of the field `key`. Since `&'a [u8]` is `Copy`, this is a copy, no borrow of `self` remains. Then `let pos = &mut self.pos;` borrows `self.pos` mutably. These are disjoint fields, so even if there were borrows, it'd be fine. Good.

Now, the worked example uses `B: Borrow<u8>` to handle the case where the iterator yields borrowed bytes or owned bytes. Let me think about why.

The task says: "Shouldn't matter whether the byte iterator's values are owned or borrowed."

Hmm, but if the iterator yields `u8` values, they're owned (copied). If it yields `&u8`, then... well, `&u8` is also fine to XOR directly.

Wait, let me think. The test probably passes something like `b"a".iter()` which yields `&u8`, or `vec![1u8, 2, 3]` which yields `u8`.

Actually, let me look at what the test does. The task description says "Should accept anything which has a cheap conversion to a byte iterator." and "Shouldn't matter whether the byte iterator's values are owned or borrowed."

So the iterator could yield `u8` or `&u8`. To handle both, we use `Borrow<u8>` or we could use a trait that both implement.

Actually, `u8` implements `Borrow<u8>` (via the blanket impl `impl<T> Borrow<T> for T`). And `&u8` implements `Borrow<u8>`? Let me think. There's `impl<T: ?Sized> Borrow<T> for &T`. So `&u8: Borrow<u8>`. Yes.

So `B: Borrow<u8>` allows both `u8` and `&u8`.

Then `d.borrow()` gives a `u8` (by value, since `Borrow<u8>::borrow(&self) -> u8`). Wait, `Borrow::borrow(&self) -> &Self::Borrowed`. Hmm.

Let me check. `Borrow::borrow` has signature `fn borrow(&self) -> &Self::Borrowed`. So `d.borrow()` where `d: B` gives `&<B as Borrow<u8>>::Borrowed = &u8`.

Then `d.borrow() ^ next_key_byte(...)` — this is `&u8 ^ u8`. Does that work? Bitwise XOR on `&u8`... Hmm, actually `^` is defined for `u8` by value. For `&u8`, there's no direct impl.

Wait, let me reconsider. In the worked example:

```rust
data.into_iter()
    .map(move |d| d.borrow() ^ next_key_byte(key, pos))
```

`d: B`, `d.borrow()` returns `&u8`. Then `&u8 ^ u8`? 

Hmm, actually there might be auto-deref. Let me think. `^` is an operator that expects specific types. For `&u8`, Rust has `impl BitXor<u8> for &u8`? Let me recall... Actually there are impls like `impl BitXor<&u8> for &u8`, `impl BitXor<u8> for &u8`? 

Hmm, I'm not 100% sure. Let me reconsider. Actually the worked example compiles (it says it passes all tests), so `d.borrow() ^ next_key_byte(...)` must work.

`d.borrow()` returns `&u8`. `next_key_byte` returns `u8`. So we have `&u8 ^ u8`. 

Rust does have these impls (via macros in core):
- `impl BitXor<u8> for u8`
- `impl BitXor<&u8> for u8`
- `impl BitXor<u8> for &u8`
- `impl BitXor<&u8> for &u8`

Yes, I believe `&u8` implements `BitXor<u8>` yielding `u8`. So `&u8 ^ u8 -> u8`. Good.

Actually, let me double-check by recalling the core impls. In `core::ops`, there are generated impls for all combinations of `T` and `&T` for integer types. So yes, `impl BitXor<u8> for &u8` exists and returns `u8`.

OK so the worked example works. Let me now write my own version.

Actually, let me reconsider the whole thing. I want to write a clean, correct solution. Let me think about whether I need `Borrow<u8>` or if I can simplify.

The task says the iterator values could be owned or borrowed. Let me handle both with `Borrow<u8>`.

Actually, an alternative: I could require the iterator to yield `u8` and convert `&u8` to `u8` via `.copied()` or similar. But the task says "Shouldn't matter whether the byte iterator's values are owned or borrowed", so I should handle both types directly. Using `Borrow<u8>` handles both.

Hmm wait, but actually, let me reconsider. If the test passes `&[u8]` directly as `data` (via `IntoIterator`), then `data.into_iter()` yields `&u8`. If it passes a `Vec<u8>`, it yields `u8`. If it passes `b"abc".iter()`, it yields `&u8`.

So `Borrow<u8>` is the way to go.

Let me also reconsider: do I even need the lifetime parameter `'b` explicitly? The worked example uses it. Let me think about whether the simpler version works:

```rust
pub fn munge<Data>(&mut self, data: Data) -> impl Iterator<Item = u8>
where
    Data: IntoIterator,
{
    let key = self.key;
    let pos = &mut self.pos;
    data.into_iter().map(move |d| d.borrow() ^ next_key_byte(key, pos))
}
```

Here, the returned `impl Iterator` borrows `self` (through `pos`). The compiler infers the lifetime. The return type `impl Iterator` will have a lifetime tied to the `&mut self` parameter. This should work with elision... actually, `impl Trait` in return position captures the lifetime of the reference. Let me think.

With `fn munge(&mut self, ...) -> impl Iterator`, the returned `impl Trait` is bound to the lifetime of `&mut self` by default (the input lifetime is projected to the output). So the returned iterator can borrow from `self`. This should work without an explicit `'b`.

But the worked example uses `'b` explicitly. Let me think about why. Maybe because of the closure capturing `&mut self.pos`. Hmm.

Actually, I think the explicit `'b` is needed in some cases to make the borrowing work out. Let me just use the explicit `'b` to be safe, following the worked example's approach but with my own understanding.

Wait, actually, let me reconsider. There's a subtlety with `data.into_iter()` and the `IntoIter: 'b` bound. Let me think about why that's needed.

The returned iterator is `impl 'b + Iterator`. The iterator contains `data.into_iter()` which produces `Data::IntoIter`. For the returned iterator to be valid for `'b`, we need `Data::IntoIter: 'b`. Also the closure captures `&'b mut usize`.

Hmm, actually, without the explicit `'b`, the compiler would infer a shorter lifetime for the borrow of `self`, and the returned iterator would be bound to that. That should still be correct. But there might be issues with how the closure's captured mutable reference interacts.

Let me just go with the explicit `'b` approach since it's proven to work.

Actually, let me reconsider whether I want to match the worked example or write something cleaner. The instructions say to solve the task myself, thinking through the design. I understand the design well now. Let me write a clean version.

Let me reconsider the `new` signature. The stub has:

```rust
pub fn new<Key>(key: &Key) -> Xorcism<'a>
```

I need to add `where Key: AsRef<[u8]> + ?Sized`. The `?Sized` allows for things like `str` (which `AsRef<[u8]>`). Actually, do I need `?Sized`? For `&str` → `AsRef<[u8]>`, `str` is unsized. So yes, `?Sized` is good for flexibility. But the stub's `new<Key>(key: &Key)` — `&Key` where `Key: ?Sized` means `&str` works. Let me include `?Sized`.

Hmm, wait. Let me reconsider. The worked example has `Key: AsRef<[u8]> + ?Sized`. Let me keep that.

Now let me think about the field. The stub has `phantom: std::marker::PhantomData<&'a u8>`. I'll replace it with `key: &'a [u8]` and `pos: usize`.

Wait, but there's a concern: `#[derive(Clone)]` on a struct with `key: &'a [u8]` and `pos: usize`. Both are `Clone`, so `Xorcism` derives `Clone`. Good.

Let me now write the full solution.

```rust
use std::borrow::Borrow;
use std::io::{self, Read, Write};

/// A munger which XORs a key with some data.
///
/// The `Xorcism` struct holds a reference to a key and a position counter.
/// The position makes the munging stateful: repeated calls advance through
/// the key, so identical inputs produce different outputs.
#[derive(Clone)]
pub struct Xorcism<'a> {
    key: &'a [u8],
    pos: usize,
}

/// Returns the next key byte, advancing (and wrapping) the position.
///
/// This is the shared core of both `munge` and `munge_in_place`.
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
        let key = self.key;
        let pos = &mut self.pos;
        data.into_iter()
            .map(move |d| d.borrow() ^ next_key_byte(key, pos))
    }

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
}
```

Wait, I need to double check the `munge` method. The closure `move |d| d.borrow() ^ next_key_byte(key, pos)`. Here `d: B`, `d.borrow()` returns `&u8`. `next_key_byte(key, pos)` returns `u8`. So `&u8 ^ u8`. As discussed, this works.

But wait, there's a subtle issue. `key` is `&'a [u8]` and `pos` is `&'b mut usize`. The closure captures both. The returned iterator is `impl 'b`. Since `key: &'a [u8]` and `'a: 'b` (because `Xorcism<'a>` and we're borrowing for `'b`), the `key` reference is valid for `'b`. Good.

Actually, is `'a: 'b` guaranteed? `self: &'b mut Xorcism<'a>`. For this borrow to be valid, we need `'a: 'b` (the `Xorcism<'a>` must outlive `'b`). Yes, that's required for the `&'b mut Xorcism<'a>` to type-check. So `'a: 'b`, and `key: &'a [u8]` can be used as `&'b [u8]`. Good.

Now, `Writer` and `Reader`.

```rust
/// A `Writer` which XORs data written to it with a key.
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
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let munged: Vec<_> = self.xorcism.munge(data).collect();
        self.writer.write_all(&munged)?;
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}
```

Wait, `self.xorcism.munge(data)` — `data` is `&[u8]`. `IntoIterator` for `&[u8]` yields `&u8`. So `B = &u8`, `B: Borrow<u8>`. Good.

The munged data is collected into a `Vec<u8>`, then written. This works but allocates. The nonallocation note says it's not practical to test, and we should attempt nonallocation, but for the `Writer`, using `write_all` with a collected buffer is fine for correctness. Actually, I could avoid the allocation by writing byte by byte, but `write_all` on the collected buffer is simpler and correct. Let me keep it simple.

Hmm, actually, let me reconsider. For the `Writer`, I want to XOR and write. I could iterate and write each byte, but that might call `write` many times. Using `write_all` with a collected buffer is cleaner. Let me keep it.

Actually, let me reconsider — should I avoid the Vec allocation? The task says "you should attempt to write your solution in this way" (nonallocation). But for the io Writer, it's harder. Let me think.

I could write a custom approach:

```rust
fn write(&mut self, data: &[u8]) -> io::Result<usize> {
    for (i, byte) in data.iter().enumerate() {
        let munged = byte ^ next_key_byte(self.xorcism.key, &mut self.xorcism.pos);
        self.writer.write_all(&[munged])?;
    }
    Ok(data.len())
}
```

Hmm, but calling `write_all` for each byte is inefficient. Actually, let me just collect into a Vec. The nonallocation requirement is about the core `munge`/`munge_in_place` methods, not necessarily the io wrappers. And the note explicitly says it's not practical to test. Let me keep the Vec approach for simplicity and correctness.

Actually, wait. Let me reconsider. `self.xorcism.munge(data)` borrows `self.xorcism` mutably. The returned iterator is collected immediately into a Vec. Then `self.writer.write_all(&munged)`. This is fine.

But there's a borrow issue: `self.xorcism.munge(data)` — `self.xorcism` is a field of `self` (the `Writer`). Calling `.munge` on it borrows `self.xorcism` mutably, which is fine as long as we don't simultaneously use `self.writer`. The `?` and the subsequent `write_all` happen after the collection completes. So no borrow conflict. Good.

Now `Reader`:

```rust
/// A `Reader` which XORs data read from it with a key.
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
```

This reads into `buf`, then XORs the read bytes in place. Good.

Now, these `writer` and `reader` methods should only be available when the `io` feature is enabled. Wait, let me check the worked example — it doesn't gate them behind a feature flag. Let me re-read the task.

"This exercise contains bonus tests, behind the `io` feature flag. To enable them, run `cargo test --features io`. For these tests, you will need to implement a method `reader` ... and a method `writer` ..."

Hmm, so the bonus tests are behind the `io` feature flag. But should the `reader`/`writer` methods be gated behind the feature flag too? The worked example doesn't gate them. Let me think.

If the tests are behind `#[cfg(feature = "io")]`, then they only compile/run when `io` is enabled. But the `reader`/`writer` methods themselves — if they use `std::io`, they need `io` available (which is always available in std). The question is whether to gate them.

Looking at the worked example, it includes `reader`, `writer`, `Writer`, `Reader` unconditionally (no `#[cfg(feature = "io")]`). Since `std::io` is always available, this compiles fine. The tests just happen to be behind the feature flag.

But wait — the Cargo.toml has `[features] io = []`. So `io` is just a feature flag with no special meaning for compilation (it doesn't pull in any dependencies). So gating behind `io` is purely about which tests run.

Hmm, but if I gate `reader`/`writer` behind `io`, then when `io` is not enabled, those methods don't exist. The main tests don't use them, so that's fine. When `io` is enabled, they exist and the bonus tests use them.

Actually, let me reconsider. The worked example includes them unconditionally. But maybe that's a mistake, or maybe it's intentional. Let me think about what's cleaner.

The task says "These functions each convert the `Xorcism` struct into a stream adaptor". It doesn't explicitly say to gate them. But the bonus tests are gated. 

I think the cleanest approach that matches the worked example is to include them unconditionally, since `std::io` is always available. But actually, to be safe and match the "bonus" nature, maybe I should gate them. Hmm.

Wait, let me reconsider. If I include `Reader` and `Writer` unconditionally but they're only used by `#[cfg(feature = "io")]` tests, then when building without `io`, there would be dead-code warnings for `Writer::new` and `Reader::new` (since they're only called in gated code). Actually, `Writer` and `Reader` are constructed via `writer`/`reader` methods which are always present, so they're used. But `Writer::new` and `Reader::new` static methods are only used in gated tests. So those would produce dead-code warnings.

Hmm. Let me think about whether to gate.

Option 1: Include everything unconditionally (like the worked example). Risk: dead-code warnings for `Writer::new`/`Reader::new` when `io` not enabled. But warnings don't fail compilation typically.

Option 2: Gate `reader`, `writer`, `Writer`, `Reader` behind `#[cfg(feature = "io")]`. This is cleaner.

Let me go with Option 2 to avoid warnings and match the "bonus" nature. Actually, wait — but the worked example doesn't gate and it "passes all tests". Let me reconsider.

Actually, dead code warnings don't fail tests. So Option 1 works. But let me go with a cleaner approach.

Hmm, actually, let me reconsider. There's a subtlety: if I gate `reader`/`writer` and `Writer`/`Reader` behind `io`, but the tests reference them with `#[cfg(feature = "io")]`, it's consistent. Let me do that.

Actually, you know what, let me reconsider the whole thing. Let me look at whether the main test file (without io) would have issues.

The main test probably tests `new`, `munge`, `munge_in_place`. The io test (behind feature) tests `reader`, `writer`.

If I gate `reader`/`writer`/`Writer`/`Reader` behind `io`, then:
- Without `io`: only `new`, `munge`, `munge_in_place` are available. Main tests pass.
- With `io`: everything available. Bonus tests pass.

This is clean. Let me do this.

But wait, I need to be careful. Let me reconsider whether the worked example gates. It doesn't. And it passes. So gating is optional. But to be safe against dead-code warnings (which might be treated as errors if `#![deny(warnings)]` is set), let me gate.

Hmm, actually, is there a `#![deny(warnings)]`? I don't see one in the stub. So warnings are fine. But let me still gate to be clean.

Actually, let me reconsider once more. The safest bet to match "passes all tests" is to follow the worked example structure closely but with my own implementation. The worked example includes everything unconditionally. But it also has dead code potentially...

Wait, actually in the worked example, `Writer::new` and `Reader::new` — are they used? The `writer` method creates a `Writer` via struct literal `Writer { xorcism, writer }`, not via `Writer::new`. And `Reader` similarly. So `Writer::new` and `Reader::new` are only used by the io tests. Without `io`, they're unused → dead code.

But the worked example "passes all tests" — so either warnings are allowed, or the tests always run with io... no. Let me not overthink. I'll gate the io-specific code to avoid dead code warnings. This is the cleaner solution.

Let me write it with gating.

Actually, hold on. Let me reconsider. Let me re-read: "These functions each convert the `Xorcism` struct into a stream adaptor in the appropriate direction." The signature is `fn reader(self, impl Read) -> impl Read`. This uses `impl Trait` in argument position, which is Rust 2024 / recent. The Cargo.toml says `edition = "2024"`. So `impl Trait` in argument position is allowed.

But the worked example uses explicit generic `W` and `R` instead of `impl Write`/`impl Read`. Let me match that for compatibility. Actually, `impl Trait` in argument position requires a certain edition/rustc version. Edition 2024 supports it. But to be safe, let me use explicit generics like the worked example. Actually, the worked example's `writer<W>(self, writer: W) where W: Write` is equivalent and works everywhere. Let me use that.

Hmm, but the task explicitly gives the signature `fn reader(self, impl Read) -> impl Read`. Let me consider using that form. But `impl Trait` in argument position combined with the return type... Let me think.

`pub fn reader<R>(self, reader: R) -> Reader<'a, R> where R: Read` — this is the explicit generic form. It's clearer and matches the worked example. Let me use it. The `impl Read` in the signature is just describing the constraint.

Actually, let me reconsider. Using `impl Read` in argument position: `pub fn reader(self, reader: impl Read) -> ...`. The return type can't easily be `impl Read` because the return type is a concrete `Reader` struct. So the signature `fn reader(self, impl Read) -> impl Read` is a bit loose — it means "takes something that's Read, returns something that's Read". The concrete return is `Reader`. Using explicit generics is cleaner: `fn reader<R: Read>(self, reader: R) -> Reader<'a, R>`.

Let me go with explicit generics.

Now, let me also reconsider the `munge` return type. The task says `-> impl Iterator<Item = u8>`. I'll use `impl 'b + Iterator<Item = u8>`.

Let me reconsider whether I need the `'b` lifetime and the `IntoIter: 'b` bound. Let me think about a minimal version:

```rust
pub fn munge<'b, Data, B>(
    &'b mut self,
    data: Data,
) -> impl 'b + Iterator<Item = u8>
where
    Data: IntoIterator<Item = B>,
    <Data as IntoIterator>::IntoIter: 'b,
    B: Borrow<u8>,
{
    let key = self.key;
    let pos = &mut self.pos;
    data.into_iter().map(move |d| d.borrow() ^ next_key_byte(key, pos))
}
```

This is exactly the worked example. Let me use this.

Wait, I want to double-check the borrow splitting. `let key = self.key;` copies `&'a [u8]`. `let pos = &mut self.pos;` borrows `self.pos` mutably. These are two disjoint fields. Can I do this? 

In Rust, field borrows are checked independently. `self.key` being read (copied) doesn't create a borrow (since `Copy`). Then `&mut self.pos` creates a mutable borrow of just that field. There's no conflict because reading a `Copy` field doesn't borrow it. So this is fine.

Actually, wait. Is there any issue with `self.key` being a `&'a [u8]` and then `&mut self.pos`? Let me think about the NLL (non-lexical lifetimes). `let key = self.key;` — this is a copy, no borrow of `self`. `let pos = &mut self.pos;` — mutable borrow of `self.pos`. Since `key` is a separate copy, there's no conflict. Good.

Now let me reconsider the closure. `move |d| d.borrow() ^ next_key_byte(key, pos)`. The closure captures `key` (by copy, since it's `Copy`) and `pos` (by move, since it's `&mut`). The closure is `FnMut` (it mutates `*pos` via `next_key_byte`). Actually, it captures `pos: &'b mut usize`, and `next_key_byte(key, pos)` mutates through it. So the closure needs `&mut usize` accessible, which it has (it owns the `&mut usize`). The closure is `FnMut` because it can be called multiple times, each time advancing `*pos`. `.map()` requires `FnMut`, so this works.

Good.

Now let me finalize. Let me also add doc comments.

Let me reconsider the `munge_in_place`:

```rust
pub fn munge_in_place(&mut self, data: &mut [u8]) {
    for d in data.iter_mut() {
        *d ^= next_key_byte(self.key, &mut self.pos);
    }
}
```

Here, `self.key` is read (copy) each iteration — fine. `&mut self.pos` — mutable borrow. Since `self.key` is a copy (not a borrow), there's no conflict with `&mut self.pos`. Good.

Actually, wait, there's a subtle issue. In the loop, each iteration does `next_key_byte(self.key, &mut self.pos)`. `self.key` is `&'a [u8]`, copied into the function argument. `&mut self.pos` is borrowed. But `self` is `&mut self`, so both `self.key` and `self.pos` can be accessed. No conflict because we're not borrowing them simultaneously in a conflicting way — `self.key` is copied out immediately. Good.

Let me double check: `next_key_byte(self.key, &mut self.pos)` — the arguments are evaluated. `self.key` is a place expression of type `&'a [u8]`, copied. `&mut self.pos` is a mutable reference. These are two different fields, so simultaneous access is allowed. Good.

Alright, let me also think about edge cases:
- Empty key: `key.len() == 0`. Then `key[*pos]` with `pos = 0` would panic (index out of bounds). Hmm. Should I handle empty keys? The task doesn't mention it. The worked example doesn't handle it either. Let me not worry about it, but maybe I should guard against it. Actually, an empty key would cause a panic on the first `next_key_byte` call. Let me think if the tests would use an empty key. Probably not. But to be safe... hmm. Actually, let me leave it as-is to match the worked example, since handling it adds complexity. Actually, an empty key is degenerate. Let me not handle it specially.

Wait, actually, let me reconsider. If `pos` starts at 0 and key is empty, `key[0]` panics. But actually, the wrapping logic `if *pos >= key.len()` would never trigger for empty key because we panic before. Hmm. Let me not worry about empty keys; it's an edge case not covered by tests.

Now let me also reconsider the `Writer` nonallocation concern. Actually, let me reconsider whether to collect into a Vec. The `write` method:

```rust
fn write(&mut self, data: &[u8]) -> io::Result<usize> {
    let munged: Vec<_> = self.xorcism.munge(data).collect();
    self.writer.write_all(&munged)?;
    Ok(data.len())
}
```

This allocates a Vec. For correctness it's fine. For nonallocation, I could write byte by byte. But `write_all` per byte is inefficient. Let me think about a middle ground: write in chunks. Actually, for simplicity and correctness, let me just collect. The nonallocation note is about the core methods, and it says it's not practical to test. So Vec is fine.

Hmm, but actually, let me reconsider. Maybe I should avoid allocation to honor the spirit. Let me write a version that doesn't allocate:

Actually, the simplest non-allocating approach: iterate over data, XOR each byte, and write to the writer. But writing byte-by-byte calls `write` once per byte, which is inefficient but correct. Alternatively, I can maintain a buffer. But that complicates things.

Let me just use the Vec approach for the io Writer. It's clean and correct. The nonallocation requirement is soft.

Actually, wait. Let me reconsider. There's a cleaner way that avoids allocation and is efficient: process the data in place isn't possible since `data` is `&[u8]` (immutable). Hmm.

Let me just collect into Vec. It's fine.

OK here's another thought. Let me reconsider whether the `Writer` should even use `munge` (which returns an iterator) or `munge_in_place`. Since `write` gets `&[u8]` (immutable), I can't use `munge_in_place` directly (it needs `&mut [u8]`). So I use `munge`

Time is up. Stop thinking and write the final answer now.