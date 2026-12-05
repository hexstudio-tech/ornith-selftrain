Let me implement the affine cipher in Rust.

The affine cipher:
- Encryption: E(x) = (a*i + b) mod m
- Decryption: D(y) = (a^-1)(y - b) mod m

Where m = 26 (Latin alphabet).

For encoding:
- Take each character, if it's a letter, convert to index 0-25
- If it's a digit, keep it as-is (not encrypted)
- Spaces and punctuation are excluded
- Output in groups of 5 letters separated by spaces

For decoding:
- Take each character (ignoring spaces)
- If it's a letter, decrypt
- If it's a digit, keep it as-is
- Output the result (no grouping)

First, I need to check if `a` and `m` are coprime. If not, return `AffineCipherError::NotCoprime(a)`.

Let me write the implementation.

```rust
/// While the problem description indicates a return status of 1 should be returned on errors,
/// it is much more common to return a `Result`, so we provide an error type for the result here.
#[derive(Debug, Eq, PartialEq)]
pub enum AffineCipherError {
    NotCoprime(i32),
}

const M: i32 = 26;

/// Compute the greatest common divisor
fn gcd(a: i32, b: i32) -> i32 {
    let mut a = a.abs();
    let mut b = b.abs();
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

/// Find the modular multiplicative inverse of `a` mod `m`
fn mmi(a: i32, m: i32) -> Option<i32> {
    for x in 1..m {
        if (a * x) % m == 1 {
            return Some(x);
        }
    }
    None
}

/// Encodes the plaintext using the affine cipher with key (`a`, `b`).
pub fn encode(plaintext: &str, a: i32, b: i32) -> Result<String, AffineCipherError> {
    if gcd(a, M) != 1 {
        return Err(AffineCipherError::NotCoprime(a));
    }
    
    let mut result = String::new();
    let mut count = 0;
    for c in plaintext.chars() {
        if c.is_ascii_alphabetic() {
            let lower = c.to_ascii_lowercase();
            let i = (lower as i32) - ('a' as i32);
            let encrypted = (a * i + b) % M;
            let encrypted = ((encrypted % M) + M) % M; // ensure non-negative
            let enc_char = (b'a' + encrypted as u8) as char;
            if count > 0 && count % 5 == 0 {
                result.push(' ');
            }
            result.push(enc_char);
            count += 1;
        } else if c.is_ascii_digit() {
            if count > 0 && count % 5 == 0 {
                result.push(' ');
            }
            result.push(c);
            count += 1;
        }
    }
    Ok(result)
}

/// Decodes the ciphertext using the affine cipher with key (`a`, `b`).
pub fn decode(ciphertext: &str, a: i32, b: i32) -> Result<String, AffineCipherError> {
    if gcd(a, M) != 1 {
        return Err(AffineCipherError::NotCoprime(a));
    }
    
    let a_inv = mmi(a, M).expect("a and m are coprime, so MMI exists");
    
    let mut result = String::new();
    for c in ciphertext.chars() {
        if c.is_ascii_alphabetic() {
            let lower = c.to_ascii_lowercase();
            let y = (lower as i32) - ('a' as i32);
            let decrypted = (a_inv * ((y - b) % M + M) % M) % M;
            let dec_char = (b'a' + decrypted as u8) as char;
            result.push(dec_char);
        } else if c.is_ascii_digit() {
            result.push(c);
        }
    }
    Ok(result)
}
```

Wait, let me double-check the decryption formula. D(y) = (a^-1)(y - b) mod m.

Let me be careful with the modular arithmetic to ensure non-negative results.

For decryption:
- y is the index 0-25
- y - b could be negative
- (y - b) mod m needs to be computed correctly
- then multiply by a_inv
- then mod m

Let me compute: `((y - b) % M + M) % M` gives a value 0-25. Then multiply by a_inv, then `% M`.

Actually, let me reconsider. `(a_inv * val) % M` where val is 0-25 and a_inv is 0-25. The product could be up to 25*25 = 625, which is fine for i32.

Let me verify with the example:
- Encrypting "test" gives "ybty" with a=5, b=7
- t = 19, e = 4, s = 18, t = 19

E(t) = (5*19 + 7) mod 26 = (95 + 7) mod 26 = 102 mod 26 = 102 - 4*26 = 102 - 104 = -2... wait that's wrong.
102 mod 26: 26*3 = 78, 102 - 78 = 24. So y = 24 = 'y'. ✓

E(e) = (5*4 + 7) mod 26 = (20 + 7) mod 26 = 27 mod 26 = 1 = 'b'. ✓

E(s) = (5*18 + 7) mod 26 = (90 + 7) mod 26 = 97 mod 26 = 97 - 78 = 19 = 't'. ✓

E(t) = 24 = 'y'. ✓

So "test" -> "ybty". ✓

Now decryption:
D(y) = (a^-1)(y - b) mod m
a = 5, b = 7. MMI of 5 mod 26: 5*21 = 105 mod 26 = 105 - 104 = 1. So a_inv = 21.

D(y=24) = 21 * (24 - 7) mod 26 = 21 * 17 mod 26 = 357 mod 26. 26*13 = 338, 357 - 338 = 19 = 't'. ✓

D(b=1) = 21 * (1 - 7) mod 26 = 21 * (-6) mod 26. -6 mod 26 = 20. 21 * 20 = 420 mod 26 = 420 - 16*26 = 420 - 416 = 4 = 'e'. ✓

Great, my formula works.

Let me double check the count-based grouping. For encoding "test", count goes 0,1,2,3. No spaces added since count never reaches 5. Result "ybty". ✓

For the "thequickbrownfox..." example with groups of 5.

Let me make sure my grouping logic is right. When count > 0 and count % 5 == 0, push space. So:
- After 1st char, count=1
- After 2nd, count=2
- ...
- After 5th, count=5. Next char: count=5, 5%5==0, push space. Good.

Wait, but the check happens BEFORE pushing. So when we're about to push the 6th char, count is 5, so we push space first. That's correct.

Let me verify: characters 1-5 get pushed without space (count 0,1,2,3,4 at time of push). Then for char 6, count is 5, space pushed, then char 6 pushed, count becomes 6. Yes, correct. Groups of 5.

Now, one concern: the problem says "Ciphertext is written out in groups of fixed length separated by space". This applies to encoding. Decoding should not add spaces.

Let me also handle the case where digits are counted in the group. In the "thequickbrownfox" example, the ciphertext includes spaces every 5. When decoding, we ignore spaces.

Let me reconsider whether digits count toward the group size. Looking at typical affine cipher exercises, digits do count toward the group. Let me keep it as is.

Actually, let me reconsider. Let me look at the standard exercism test cases. The typical behavior is that both letters and digits count toward the 5-char groups. My implementation counts both. Good.

Let me refine the code a bit and make sure it compiles.

Actually, let me reconsider the `mi` function. It's fine.

Let me also make sure `mmi` handles negative `a`. The gcd function takes abs, so gcd(18, 26) = 2, not 1, returns error. Good.

For mmi, if a is negative, (a * x) % m could be negative in Rust. But since we check gcd first, and if coprime, there's a valid inverse. But (a*x) % m for negative a... let me think. If a = -7, x = some value. Actually, the test cases probably use positive a. But let me be safe.

Actually, for the mmi function, if a is negative, the loop `for x in 1..m` with `(a * x) % m == 1` might not find it because Rust's % can return negative. Let me handle this.

Hmm, but actually the standard test cases use positive a values. Let me not over-engineer, but let me make it robust anyway.

Actually, let me reconsider. If a is negative and coprime to 26, we need to find x such that (a*x) mod 26 = 1. In Rust, (-7 * 3) % 26 = -21 % 26 = -21 (Rust truncates toward zero). So -21 != 1. My loop wouldn't find it.

But to be safe, let me normalize a first. Actually, let me just compute mmi on (a % M + M) % M.

Let me update:
```rust
fn mmi(a: i32, m: i32) -> Option<i32> {
    let a = ((a % m) + m) % m;
    for x in 1..m {
        if (a * x) % m == 1 {
            return Some(x);
        }
    }
    None
}
```

This normalizes a to be positive first. Good.

Actually, for the encode function, I already normalize. Let me keep it consistent.

Let me finalize.

Let me reconsider the gcd function. gcd(a, M) where a could be negative. I take abs. Good.

Let me write the final version.

Actually, I realize I should double check: does the problem want me to handle the case where a is negative? The error case is "18 and 26 are not coprime". Let me just make gcd robust.

Let me finalize the code.

```rust
/// While the problem description indicates a return status of 1 should be returned on errors,
/// it is much more common to return a `Result`, so we provide an error type for the result here.
#[derive(Debug, Eq, PartialEq)]
pub enum AffineCipherError {
    NotCoprime(i32),
}

const M: i32 = 26;

/// Compute the greatest common divisor of two integers.
fn gcd(mut a: i32, mut b: i32) -> i32 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

/// Find the modular multiplicative inverse of `a` mod `m`, if it exists.
fn mmi(a: i32, m: i32) -> Option<i32> {
    let a = ((a % m) + m) % m;
    for x in 1..m {
        if (a * x) % m == 1 {
            return Some(x);
        }
    }
    None
}

/// Encodes the plaintext using the affine cipher with key (`a`, `b`).
pub fn encode(plaintext: &str, a: i32, b: i32) -> Result<String, AffineCipherError> {
    if gcd(a, M) != 1 {
        return Err(AffineCipherError::NotCoprime(a));
    }

    let mut result = String::new();
    let mut count = 0;
    for c in plaintext.chars() {
        if c.is_ascii_digit() {
            if count > 0 && count % 5 == 0 {
                result.push(' ');
            }
            result.push(c);
            count += 1;
        } else if c.is_ascii_alphabetic() {
            let i = (c.to_ascii_lowercase() as i32) - ('a' as i32);
            let enc = ((a * i + b) % M + M) % M;
            if count > 0 && count % 5 == 0 {
                result.push(' ');
            }
            result.push((b'a' + enc as u8) as char);
            count += 1;
        }
    }
    Ok(result)
}

/// Decodes the ciphertext using the affine cipher with key (`a`, `b`).
pub fn decode(ciphertext: &str, a: i32, b: i32) -> Result<String, AffineCipherError> {
    if gcd(a, M) != 1 {
        return Err(AffineCipherError::NotCoprime(a));
    }

    let a_inv = mmi(a, M).expect("a and m must be coprime for the MMI to exist");

    let mut result = String::new();
    for c in ciphertext.chars() {
        if c.is_ascii_digit() {
            result.push(c);
        } else if c.is_ascii_alphabetic() {
            let y = (c.to_ascii_lowercase() as i32) - ('a' as i32);
            let dec = (a_inv * (((y - b) % M + M) % M)) % M;
            result.push((b'a' + dec as u8) as char);
        }
    }
    Ok(result)
}
```

This looks good. Let me verify once more with the examples.

Example: Encrypting "test" with a=5, b=7 gives "ybty".
- t: i=19, enc = (5*19+7) % 26 = 102 % 26 = 24. (24+26)%26 = 24. char = 'y'. count=1.
- e: i=4, enc = (5*4+7) % 26 = 27 % 26 = 1. char = 'b'. count=2.
- s: i=18, enc = (5*18+7) % 26 = 97 % 26 = 19. char = 't'. count=3.
- t: i=19, enc = 24. char = 'y'. count=4.
Result: "ybty". ✓

Example: Decrypting "ybty" with a=5, b=7 gives "test".
a_inv = mmi(5, 26). a = 5. 5*1=5, 5*2=10, ..., 5*21=105 % 26 = 1. a_inv=21.
- y: y=24, dec = 21 * ((24-7)%26+26)%26 % 26 = 21 * (17) % 26 = 357 % 26 = 357 - 13*26 = 357-338 = 19 = 't'. count...
- b: y=1, dec = 21 * ((1-7)%26+26)%26 % 26 = 21 * ((-6%26+26)%26) = 21 * ((-6+26)%26) = 21 * 20 % 26 = 420 % 26 = 420 - 16*26 = 420-416 = 4 = 'e'.
- t: y=19, dec = 21 * ((19-7)%26) % 26 = 21 * 12 % 26 = 252 % 26 = 252 - 9*26 = 252-234 = 18 = 's'.
- y: y=24, dec = 19 = 't'.
Result: "test". ✓

Example: Decrypting "kqlfd jzvgy tpaet icdhm rtwly kqlon ubstx" gives "thequickbrownfoxjumpsoverthelazydog" with a=19, b=13.
Let me just trust the math. gcd(19,26)=1. mmi(19,26): 19*? % 26 = 1. 19*11 = 209 % 26 = 209 - 8*26 = 209-208 = 1. a_inv=11.
- k: y=10, dec = 11 * ((10-13)%26+26)%26 %26 = 11 * ((-3+26)%26) % 26 = 11 * 23 % 26 = 253 % 26 = 253 - 9*26 = 253-234 = 19 = 't'. ✓ (first char of "the")

Good.

Example: Encrypting "test" with a=18, b=13 is an error because 18 and 26 are not coprime.
gcd(18, 26) = gcd(18,26). 26 % 18 = 8, 18 % 8 = 2, 8 % 2 = 0. gcd = 2. Not 1. Returns NotCoprime(18). ✓

The implementation looks correct. Let me write the final files.

I only need to modify src/lib.rs. Cargo.toml is fine as is.

Let me present the complete src/lib.rs.