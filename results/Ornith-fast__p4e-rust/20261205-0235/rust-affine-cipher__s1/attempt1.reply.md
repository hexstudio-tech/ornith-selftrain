Looking at this problem, I need to:
1. Implement a GCD function to check coprimality
2. Find the Modular Multiplicative Inverse (MMI) for decryption
3. Handle encryption/decryption with proper character filtering
4. Group encrypted output into chunks of 5

Let me verify my approach against the given examples before finalizing.

**Verification** for `E(x)=(5x+7) mod 26` on "test": t(19)→(95+7)%26=102%26=24='y' ✓, e(4)→27%26=1='b' ✓, s(18)→97%26=19='t' ✓ → "ybty" ✓

**Verification** for decode MMI(5,26)=21 (5·21=105≡1): D(y)=21·(y-7) mod 26 handles negatives correctly via `rem_euclid`.

I use `rem_euclid` to correctly handle negative intermediate values (e.g. `y - b` during decryption).

src/lib.rs
```rust
/// While the problem description indicates a return status of 1 should be returned on errors,
/// it is much more common to return a `Result`, so we provide an error type for the result here.
#[derive(Debug, Eq, PartialEq)]
pub enum AffineCipherError {
    NotCoprime(i32),
}

const M: i32 = 26;

/// Returns the greatest common divisor of `a` and `b` using the Euclidean algorithm.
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

/// Returns the modular multiplicative inverse of `a` mod `m`, if it exists.
/// This exists if and only if `a` and `m` are coprime.
fn mmi(a: i32, m: i32) -> Option<i32> {
    (1..m).find(|&x| ((a % m) * x) % m == 1)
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
        if c.is_ascii_alphabetic() {
            let i = (c.to_ascii_lowercase() as u8 - b'a') as i32;
            let encrypted = (a * i + b).rem_euclid(M);
            result.push((b'a' + encrypted as u8) as char);
            count += 1;
        } else if c.is_ascii_digit() {
            result.push(c);
            count += 1;
        } else {
            continue;
        }

        if count % 5 == 0 {
            result.push(' ');
        }
    }

    // Remove any trailing space added after the final group.
    if result.ends_with(' ') {
        result.pop();
    }

    Ok(result)
}

/// Decodes the ciphertext using the affine cipher with key (`a`, `b`). Note that, rather than
/// returning a return code, the more common convention in Rust is to return a `Result`.
pub fn decode(ciphertext: &str, a: i32, b: i32) -> Result<String, AffineCipherError> {
    if gcd(a, M) != 1 {
        return Err(AffineCipherError::NotCoprime(a));
    }

    let a_inv = mmi(a, M).ok_or(AffineCipherError::NotCoprime(a))?;

    let mut result = String::new();

    for c in ciphertext.chars() {
        if c.is_ascii_alphabetic() {
            let y = (c.to_ascii_lowercase() as u8 - b'a') as i32;
            let decrypted = (a_inv * (y - b)).rem_euclid(M);
            result.push((b'a' + decrypted as u8) as char);
        } else if c.is_ascii_digit() {
            result.push(c);
        }
        // Spaces and any other characters are ignored.
    }

    Ok(result)
}
```

Cargo.toml
```toml
[package]
name = "affine_cipher"
version = 0.1.0
edition = 2024

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```