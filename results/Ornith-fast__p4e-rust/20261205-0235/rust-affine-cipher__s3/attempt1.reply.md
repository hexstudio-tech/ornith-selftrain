Looking at this task, I need to implement the affine cipher with:
- Coprimality checking (error if `a` and `m=26` aren't coprime)
- Encryption: `E(x) = (ai + b) mod m`
- Decryption: `D(y) = (a⁻¹)(y - b) mod m` using modular multiplicative inverse
- Filter out spaces/punctuation, keep digits, group encode output in 5s

Let me verify my math against the examples before finalizing (e.g., `E(19)` for `t` with `a=5, b=7` = `(95+7) mod 26` = `24` = `y` ✓).

src/lib.rs
```rust
/// While the problem description indicates a return status of 1 should be returned on errors,
/// it is much more common to return a `Result`, so we provide an error type for the result here.
#[derive(Debug, Eq, PartialEq)]
pub enum AffineCipherError {
    NotCoprime(i32),
}

/// Encodes the plaintext using the affine cipher with key (`a`, `b`). Note that, rather than
/// returning a return code, the more common convention in Rust is to return a `Result`.
pub fn encode(plaintext: &str, a: i32, b: i32) -> Result<String, AffineCipherError> {
    if !is_coprime(a, 26) {
        return Err(AffineCipherError::NotCoprime(a));
    }

    let mut result = String::new();
    for c in plaintext.chars() {
        if c.is_ascii_alphabetic() {
            let lower = c.to_ascii_lowercase();
            let i = (lower as u8 - b'a') as i32;
            let e = (a * i + b).rem_euclid(26);
            result.push((b'a' + e as u8) as char);
        } else if c.is_ascii_digit() {
            result.push(c);
        }
    }

    Ok(group_by_five(&result))
}

/// Decodes the ciphertext using the affine cipher with key (`a`, `b`). Note that, rather than
/// returning a return code, the more common convention in Rust is to return a `Result`.
pub fn decode(ciphertext: &str, a: i32, b: i32) -> Result<String, AffineCipherError> {
    if !is_coprime(a, 26) {
        return Err(AffineCipherError::NotCoprime(a));
    }

    let a_inv = mmi(a, 26);

    let mut result = String::new();
    for c in ciphertext.chars() {
        if c.is_ascii_alphabetic() {
            let lower = c.to_ascii_lowercase();
            let y = (lower as u8 - b'a') as i32;
            let d = (a_inv * (y - b)).rem_euclid(26);
            result.push((b'a' + d as u8) as char);
        } else if c.is_ascii_digit() {
            result.push(c);
        }
    }

    Ok(result)
}

/// Splits a string into groups of `group_size` characters separated by spaces.
fn group_by_five(s: &str) -> String {
    let mut result = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && i % 5 == 0 {
            result.push(' ');
        }
        result.push(c);
    }
    result
}

/// Computes the greatest common divisor of two integers.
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

/// Returns true if `a` and `m` are coprime (their gcd is 1).
fn is_coprime(a: i32, m: i32) -> bool {
    gcd(a, m) == 1
}

/// Finds the modular multiplicative inverse of `a` modulo `m`,
/// i.e. the value `x` such that `(a * x) mod m == 1`.
/// Requires `a` and `m` to be coprime.
fn mmi(a: i32, m: i32) -> i32 {
    for x in 1..m {
        if (a * x).rem_euclid(m) == 1 {
            return x;
        }
    }
    panic!("modular multiplicative inverse does not exist");
}
```