Let me implement the `Poly` struct. I'll store coefficients in a `Vec<i64>` where index `n` corresponds to the coefficient of `x^n`.

Let me think through each method:

1. `new(&[c0, c1, ...])` - store coefficients directly. But we should probably trim trailing zeros? Actually, for equality to work regardless of how built, we should normalize. Let me think. The requirement says polynomials are equal when all their coefficients are equal. Since `coeff(n)` returns 0 for absent, and we compare all coefficients, we need to make sure the internal representation is consistent. If I store `[1, 2, 0, 0]` vs `[1, 2]`, then `coeff(2)` returns 0 for both, `coeff(3)` returns 0 for both. So equality via comparing all coefficients... but if I derive `PartialEq` on the Vec, `[1,2,0,0] != [1,2]`. So I need a custom `PartialEq`.

Let me store the Vec as-is but implement `PartialEq` manually comparing coefficients up to the max length. Actually simpler: normalize by trimming trailing zeros in `new`, `term`, etc. But operations might produce trailing zeros too. Let me just implement custom `PartialEq` and `Debug` (derive Debug is fine since it prints the Vec, but the task wants a custom Display). Wait, the task says polynomials are `Debug`. Deriving Debug is fine. But Display is what controls `{}`.

Let me re-read: "`{}` prints the terms...". So we need `Display` impl. And `Debug` is derived (already there).

For equality: "equal (`==`) when all their coefficients are equal, however they were built". So I need custom `PartialEq`. Let me implement it comparing up to the longer length.

Let me store coefficients in a Vec. I'll keep trailing zeros trimmed to keep things clean, but it's not strictly necessary if I implement custom PartialEq. Let me trim to be safe and clean.

Actually, let me think about whether trimming could cause issues. If I trim trailing zeros, then `Poly::new(&[0,0,0])` becomes empty Vec, degree None, eval 0. Good.

Let me implement:

```rust
use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Sub, SubAssign, Mul, Neg};

#[derive(Debug, Clone)]
pub struct Poly {
    coeffs: Vec<i64>,
}

impl Default for Poly {
    fn default() -> Self {
        Poly { coeffs: Vec::new() }
    }
}

impl Poly {
    pub fn new(coefficients: &[i64]) -> Self {
        let mut coeffs: Vec<i64> = coefficients.to_vec();
        while matches!(coeffs.last(), Some(&0)) {
            coeffs.pop();
        }
        Poly { coeffs }
    }

    pub fn term(coefficient: i64, exponent: u32) -> Self {
        if coefficient == 0 {
            return Poly::default();
        }
        let mut coeffs = vec![0i64; (exponent + 1) as usize];
        coeffs[exponent as usize] = coefficient;
        Poly { coeffs }
    }

    pub fn coeff(&self, exponent: u32) -> i64 {
        self.coeffs.get(exponent as usize).copied().unwrap_or(0)
    }

    pub fn degree(&self) -> Option<u32> {
        self.coeffs.len().checked_sub(1).map(|n| n as u32)
    }

    pub fn eval(&self, x: i64) -> i64 {
        // Horner's method
        let mut result = 0i64;
        for &c in self.coeffs.iter().rev() {
            result = result * x + c;
        }
        result
    }

    pub fn derivative(&self) -> Poly {
        let mut coeffs = Vec::with_capacity(self.coeffs.len().saturating_sub(1));
        for (n, &c) in self.coeffs.iter().enumerate() {
            if n > 0 {
                coeffs.push(c * n as i64);
            }
        }
        Poly::new(&coeffs)
    }
}
```

Wait, `degree` for empty vec: `0usize.checked_sub(1)` is None. Good. For non-empty, returns len-1. Good.

Now arithmetic operations.

Add:
```rust
impl Add for Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        let len = self.coeffs.len().max(rhs.coeffs.len());
        let mut coeffs = Vec::with_capacity(len);
        for i in 0..len {
            let a = self.coeffs.get(i).copied().unwrap_or(0);
            let b = rhs.coeffs.get(i).copied().unwrap_or(0);
            coeffs.push(a + b);
        }
        Poly::new(&coeffs)
    }
}
```

For `&Poly op &Poly`, I need `impl Add<&Poly> for Poly`? No. The task says "both as `Poly op Poly` and as `&Poly op &Poly`". So I need `impl Add<&Poly> for &Poly`. Let me implement for references.

Actually, the cleanest is to implement for `&Poly`:
```rust
impl Add<&Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly { ... }
}
```
And for value:
```rust
impl Add<Poly> for Poly {
    ...
}
```

Hmm, but if I implement `Add<Poly> for Poly`, then `a + b` where both are values works. And `&a + &b` needs `Add<&Poly> for &Poly`.

Let me implement both. Actually, I can implement the core logic once and delegate.

Let me write a helper that takes two slices.

```rust
fn add_coeffs(a: &[i64], b: &[i64]) -> Poly {
    let len = a.len().max(b.len());
    let mut coeffs = Vec::with_capacity(len);
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        coeffs.push(x + y);
    }
    Poly::new(&coeffs)
}
```

Then:
```rust
impl Add for Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly { add_coeffs(&self.coeffs, &rhs.coeffs) }
}
impl Add<&Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly { add_coeffs(&self.coeffs, &rhs.coeffs) }
}
```

Similarly for Sub and Mul.

Mul (polynomial multiplication):
```rust
fn mul_coeffs(a: &[i64], b: &[i64]) -> Poly {
    if a.is_empty() || b.is_empty() {
        return Poly::default();
    }
    let mut coeffs = vec![0i64; a.len() + b.len() - 1];
    for (i, &ai) in a.iter().enumerate() {
        if ai == 0 { continue; }
        for (j, &bj) in b.iter().enumerate() {
            coeffs[i + j] += ai * bj;
        }
    }
    Poly::new(&coeffs)
}
```

Neg:
```rust
impl Neg for Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly { coeffs: self.coeffs.iter().map(|c| -c).collect() }
    }
}
impl Neg for &Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly { coeffs: self.coeffs.iter().map(|c| -c).collect() }
    }
}
```

`p * k` with i64:
```rust
impl Mul<i64> for Poly {
    type Output = Poly;
    fn mul(self, k: i64) -> Poly {
        Poly::new(&self.coeffs.iter().map(|c| c * k).collect::<Vec<_>>())
    }
}
```

Should I also do `k * p`? The task only says `p * k`. Let me just do `p * k`. Maybe also add `Mul<Poly> for i64`? Not required. Let me keep it minimal but maybe add for convenience. Actually the task says "p * k with an i64". I'll implement `Mul<i64> for Poly`.

`.sum::<Poly>()` on an iterator of Poly:
```rust
impl Sum for Poly {
    fn sum<I: Iterator<Item = Poly>>(iter: I) -> Poly {
        iter.fold(Poly::default(), |a, b| a + b)
    }
}
```

Now Display:
"{}` prints the terms from the largest exponent, skipping those with coefficient 0. A term is `cx^n`; the exponent is left out when it is 1 (`cx`) and `x` is left out when it is 0 (`c`). A coefficient 1 or -1 is not written, except in the constant term. The first term starts with `-` if negative; the next ones are joined by ` + ` or ` - `. Zero is `0`."

Examples: `3x^2 - x + 1`, `-x^3 + 2`, `x`, `-5`, `2x - 1`.

Let me think about the format for each term.

For a term with coefficient `c` and exponent `n`:
- The coefficient part: if `n == 0` (constant), print `c` (including sign handling). If `n > 0` and `|c| == 1`, print nothing (just `x^n` or `x`). If `|c| != 1`, print `|c|`.
- The variable part: if `n == 0`, nothing. If `n == 1`, `x`. If `n > 1`, `x^n`.

Sign handling: The first term: if negative, prefix with `-`. Subsequent terms: use ` + ` if positive, ` - ` if negative.

Let me build a list of (sign, coeff_abs, var_part) for nonzero coefficients, from highest exponent to lowest.

Let me write:

```rust
impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.coeffs.is_empty() {
            return write!(f, "0");
        }
        // Collect nonzero terms from highest to lowest
        let terms: Vec<(usize, i64)> = self
            .coeffs
            .iter()
            .enumerate()
            .filter(|(_, &c)| c != 0)
            .map(|(n, &c)| (n, c))
            .collect();
        // terms are in ascending exponent order; reverse
        let mut result = String::new();
        let count = terms.len();
        for (idx, &(n, c)) in terms.iter().rev().enumerate() {
            let is_first = idx == 0;
            let negative = c < 0;
            let abs_c = c.abs();
            // coefficient string
            let coeff_str = if n == 0 {
                abs_c.to_string()
            } else if abs_c == 1 {
                String::new()
            } else {
                abs_c.to_string()
            };
            // variable string
            let var_str = if n == 0 {
                String::new()
            } else if n == 1 {
                "x".to_string()
            } else {
                format!("x^{}", n)
            };
            let term_str = format!("{}{}", coeff_str, var_str);
            if is_first {
                if negative {
                    result.push('-');
                }
                result.push_str(&term_str);
            } else {
                if negative {
                    result.push_str(" - ");
                } else {
                    result.push_str(" + ");
                }
                result.push_str(&term_str);
            }
        }
        write!(f, "{}", result)
    }
}
```

Wait, for the constant term with n==0, the coefficient is printed as `abs_c`. But what about the sign? For the first term being a negative constant, e.g., `-5`. is_first, negative=true, push '-', then term_str = "5". Result = "-5". Good.

For `2x - 1`: terms are (1, 2), (0, -1). Reversed: (1,2) first, (0,-1) second.
- idx 0, n=1, c=2: negative=false, abs_c=2, coeff_str="2", var_str="x", term_str="2x". is_first, not negative, push "2x". result="2x".
- idx 1, n=0, c=-1: negative=true, abs_c=1, coeff_str="1", var_str="", term_str="1". not first, negative, push " - ", then "1". result="2x - 1". 

For `3x^2 - x + 1`: terms (0,1),(1,-1),(2,3). Reversed: (2,3),(1,-1),(0,1).
- idx0, n=2, c=3: coeff_str="3", var_str="x^2", term="3x^2". result="3x^2".
- idx1, n=1, c=-1: abs_c=1, coeff_str="" (n>0), var_str="x", term="x". negative, " - ", result="3x^2 - x".
- idx2, n=0, c=1: coeff_str="1", var_str="", term="1". positive, " + ", result="3x^2 - x + 1". 

For `-x^3 + 2`: terms (0,2),(3,-1). Reversed: (3,-1),(0,2).
- idx0, n=3, c=-1: abs_c=1, coeff_str="", var_str="x^3", term="x^3". negative, push '-', result="-x^3".
- idx1, n=0, c=2: coeff_str="2", term="2". positive, " + ", result="-x^3 + 2". 

For `x`: terms (1,1). Reversed: (1,1).
- idx0, n=1, c=1: abs_c=1, coeff_str="", var_str="x", term="x". not negative, result="x". 

For `0`: coeffs empty -> "0". Good.

Now, one concern: the `Debug` derive. The task says polynomials are `Debug`. Deriving Debug prints `Poly { coeffs: [...] }`. That's fine, it's still Debug. But wait, do we want the derived Debug? The original has `#[derive(Debug, Clone, Default)]`. I'll keep Debug and Clone derived, remove Default from derive and implement manually (or keep it). Actually Default derive on empty struct... the struct has a field now. Deriving Default would require the field to be Default, which Vec is. So `#[derive(Default)]` would give empty vec. That works. But let me implement Default manually to be safe. Actually deriving is fine. Let me keep derive for Debug, Clone, Default.

Wait, but if I derive Default, `Poly::default()` returns empty vec. Good.

Hmm, but actually there might be a subtlety: the task says `Poly::default()` is zero. Empty vec is zero. Good.

Let me also double check `eval` with Horner. For zero polynomial, coeffs empty, loop doesn't run, result=0. Good. For `3x^2 - x + 1` = [1,-1,3], eval at x=2: Horner: start 0. rev: 3 -> 0*2+3=3; -1 -> 3*2-1=5; 1 -> 5*2+1=11. Value = 3*4 - 2 + 1 = 12-2+1=11. Correct.

Overflow: Horner could overflow for large values but that's expected with i64. Fine.

Now let me reconsider the `Mul<i64>`. Should output be normalized? `Poly::new` trims trailing zeros. Good.

Let me also consider whether we need `AddAssign`, `SubAssign`. Not required. Skip.

Let me reconsider the reference operations. `&Poly op &Poly`. I implemented `Add<&Poly> for &Poly`. Good. Similarly Sub, Mul.

For `Mul`, `&Poly op &Poly` gives polynomial multiplication. Good.

Now, is there a concern that `impl Mul<i64> for Poly` conflicts with anything? No.

Let me also think: should `p * k` where k is i64 also work when p is &Poly? The task says "p * k with an i64". Probably value. But to be safe, maybe also `Mul<i64> for &Poly`. Let me add it too for robustness. Actually, let me keep it simple and just do value. But adding ref version doesn't hurt. Hmm, but the test might do `&p * 2`. Let me add both to be safe.

Actually, let me reconsider. Let me add `Mul<i64> for Poly` and `Mul<i64> for &Poly`.

Let me now also double-check: the task says "both as `Poly op Poly` and as `&Poly op &Poly`" for +, -, *. So I need value-value and ref-ref. Let me implement all.

Let me write the full file.

Actually, one more: for `Sum`, the iterator yields `Poly` (owned). `iter.fold(Poly::default(), |a,b| a+b)`. Good.

Let me also think about whether `PartialEq` should be derived or custom. The task requires custom semantics. Let me implement manually:

```rust
impl PartialEq for Poly {
    fn eq(&self, other: &Self) -> bool {
        let len = self.coeffs.len().max(other.coeffs.len());
        (0..len).all(|i| self.coeff(i) == other.coeff(i))
    }
}
```

And hash? Not required. Skip. Actually if we don't derive Hash, that's fine.

Let me finalize.

Wait, I should double check the `degree` type. `u32`. `self.coeffs.len()` is usize. `checked_sub(1)` on usize. For len=0 -> None. For len>=1 -> Some(len-1 as u32). Good.

Let me also reconsider `term` with exponent 0 and coefficient nonzero: `vec![0; 1]`, coeffs[0]=c. Good. With coefficient 0, returns default. Good.

Now let me write the complete lib.rs.

Let me reconsider imports. I need `std::fmt`. The ops are in `std::ops`. `Sum` in `std::iter`.

Let me write it out.

```rust
use std::fmt;
use std::iter::Sum;
use std::ops::{Add, Mul, Neg, Sub};

/// A polynomial in x with integer coefficients.
#[derive(Debug, Clone)]
pub struct Poly {
    coeffs: Vec<i64>,
}

impl Default for Poly {
    fn default() -> Self {
        Poly { coeffs: Vec::new() }
    }
}

impl Poly {
    pub fn new(coefficients: &[i64]) -> Self {
        let mut coeffs: Vec<i64> = coefficients.to_vec();
        while matches!(coeffs.last(), Some(&0)) {
            coeffs.pop();
        }
        Poly { coeffs }
    }

    pub fn term(coefficient: i64, exponent: u32) -> Self {
        if coefficient == 0 {
            return Poly::default();
        }
        let mut coeffs = vec![0i64; (exponent + 1) as usize];
        coeffs[exponent as usize] = coefficient;
        Poly { coeffs }
    }

    pub fn coeff(&self, exponent: u32) -> i64 {
        self.coeffs.get(exponent as usize).copied().unwrap_or(0)
    }

    pub fn degree(&self) -> Option<u32> {
        self.coeffs.len().checked_sub(1).map(|n| n as u32)
    }

    pub fn eval(&self, x: i64) -> i64 {
        let mut result = 0i64;
        for &c in self.coeffs.iter().rev() {
            result = result * x + c;
        }
        result
    }

    pub fn derivative(&self) -> Poly {
        let mut coeffs = Vec::with_capacity(self.coeffs.len().saturating_sub(1));
        for (n, &c) in self.coeffs.iter().enumerate() {
            if n > 0 {
                coeffs.push(c * n as i64);
            }
        }
        Poly::new(&coeffs)
    }
}

fn add_coeffs(a: &[i64], b: &[i64]) -> Poly {
    let len = a.len().max(b.len());
    let mut coeffs = Vec::with_capacity(len);
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        coeffs.push(x + y);
    }
    Poly::new(&coeffs)
}

fn sub_coeffs(a: &[i64], b: &[i64]) -> Poly {
    let len = a.len().max(b.len());
    let mut coeffs = Vec::with_capacity(len);
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        coeffs.push(x - y);
    }
    Poly::new(&coeffs)
}

fn mul_coeffs(a: &[i64], b: &[i64]) -> Poly {
    if a.is_empty() || b.is_empty() {
        return Poly::default();
    }
    let mut coeffs = vec![0i64; a.len() + b.len() - 1];
    for (i, &ai) in a.iter().enumerate() {
        if ai == 0 {
            continue;
        }
        for (j, &bj) in b.iter().enumerate() {
            coeffs[i + j] += ai * bj;
        }
    }
    Poly::new(&coeffs)
}

impl Add for Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        add_coeffs(&self.coeffs, &rhs.coeffs)
    }
}

impl Add<&Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        add_coeffs(&self.coeffs, &rhs.coeffs)
    }
}

impl Sub for Poly {
    type Output = Poly;
    fn sub(self, rhs: Poly) -> Poly {
        sub_coeffs(&self.coeffs, &rhs.coeffs)
    }
}

impl Sub<&Poly> for &Poly {
    type Output = Poly;
    fn sub(self, rhs: &Poly) -> Poly {
        sub_coeffs(&self.coeffs, &rhs.coeffs)
    }
}

impl Mul for Poly {
    type Output = Poly;
    fn mul(self, rhs: Poly) -> Poly {
        mul_coeffs(&self.coeffs, &rhs.coeffs)
    }
}

impl Mul<&Poly> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: &Poly) -> Poly {
        mul_coeffs(&self.coeffs, &rhs.coeffs)
    }
}

impl Neg for Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly {
            coeffs: self.coeffs.iter().map(|c| -c).collect(),
        }
    }
}

impl Neg for &Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly {
            coeffs: self.coeffs.iter().map(|c| -c).collect(),
        }
    }
}

impl Mul<i64> for Poly {
    type Output = Poly;
    fn mul(self, k: i64) -> Poly {
        Poly::new(&self.coeffs.iter().map(|c| c * k).collect::<Vec<_>>())
    }
}

impl Mul<i64> for &Poly {
    type Output = Poly;
    fn mul(self, k: i64) -> Poly {
        Poly::new(&self.coeffs.iter().map(|c| c * k).collect::<Vec<_>>())
    }
}

impl Sum for Poly {
    fn sum<I: Iterator<Item = Poly>>(iter: I) -> Poly {
        iter.fold(Poly::default(), |a, b| a + b)
    }
}

impl PartialEq for Poly {
    fn eq(&self, other: &Self) -> bool {
        let len = self.coeffs.len().max(other.coeffs.len());
        (0..len).all(|i| self.coeff(i) == other.coeff(i))
    }
}

impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.coeffs.is_empty() {
            return write!(f, "0");
        }
        let terms: Vec<(usize, i64)> = self
            .coeffs
            .iter()
            .enumerate()
            .filter(|(_, &c)| c != 0)
            .map(|(n, &c)| (n, c))
            .collect();

        let mut result = String::new();
        for (idx, &(n, c)) in terms.iter().rev().enumerate() {
            let negative = c < 0;
            let abs_c = c.abs();
            let coeff_str = if n == 0 {
                abs_c.to_string()
            } else if abs_c == 1 {
                String::new()
            } else {
                abs_c.to_string()
            };
            let var_str = match n {
                0 => String::new(),
                1 => "x".to_string(),
                _ => format!("x^{}", n),
            };
            let term_str = format!("{}{}", coeff_str, var_str);

            if idx == 0 {
                if negative {
                    result.push('-');
                }
                result.push_str(&term_str);
            } else if negative {
                result.push_str(" - ");
                result.push_str(&term_str);
            } else {
                result.push_str(" + ");
                result.push_str(&term_str);
            }
        }
        write!(f, "{}", result)
    }
}
```

This looks complete. Let me double check the `matches!` macro usage - it's available in Rust. Yes.

Let me reconsider: the derive on the struct is `#[derive(Debug, Clone)]`. I removed Default from derive and implemented manually. Good.

One concern: `eval` might overflow in debug mode and panic. But tests presumably use reasonable values. Fine.

Let me reconsider the `Sum` - it requires `Item = Poly`. The task says `.sum::<Poly>()` on an iterator of `Poly`. Good.

I think this is complete. Let me also verify there are no issues with unused imports. I use Add, Mul, Neg, Sub - all used. Sum used. fmt used. Good.

Let me write the final file.

Actually, let me reconsider whether I should keep `#[derive(Default)]`. The original code had it. But since I'm adding a field, deriving Default still works (Vec implements Default). But I've implemented Default manually. Either is fine. I'll keep manual impl and not derive Default to avoid conflict. Actually I can't derive Default and also impl Default - that would conflict. So I'll just impl manually.

Final answer.