src/lib.rs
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

/// Encodes the plaintext using the affine cipher with key (`a`, `b`). Note that, rather than
/// returning a return code, the more common convention in Rust is to return a `Result`.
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

/// Decodes the ciphertext using the affine cipher with key (`a`, `b`). Note that, rather than
/// returning a return code, the more common convention in Rust is to return a `Result`.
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

Cargo.toml
```toml
[package]
name = "affine_cipher"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```

I implemented the affine cipher with the following approach:

- **Coprimality check**: A `gcd` helper verifies `a` and `m` (26) are coprime before any encoding/decoding. If not, it returns `AffineCipherError::NotCoprime(a)`.
- **MMI (modular multiplicative inverse)**: The `mmi` function finds `x` such that `(a·x) mod 26 == 1`, normalizing `a` to a non-negative residue first.
- **Encoding**: Letters are mapped to their index, encrypted via `E(x) = (a·i + b) mod m`, and output in groups of 5 separated by spaces. Digits pass through unchanged; everything else is ignored.
- **Decoding**: Letters are decrypted via `D(y) = a⁻¹·(y − b) mod m`; digits pass through; spaces from grouping are naturally skipped.

All modular operations normalize negative intermediate results with `((x % m) + m) % m` to keep indices in the `0..26` range.