Let me implement the `Poly` struct. I need to store the coefficients. Let me use a `Vec<i64>` where index `i` corresponds to the coefficient of `x^i`.

Let me think about the design:

```rust
pub struct Poly {
    coeffs: Vec<i64>,
}
```

Now let me implement each method.

`new(coefficients: &[i64])`:
- Create a Poly with the given coefficients.
- Should we trim trailing zeros? The task says equality is by coefficients, so we need to be careful. If we trim trailing zeros, then `Poly::new(&[1, 2, 0])` and `Poly::new(&[1, 2])` would be equal, which is correct behavior since the coefficient of x^2 is 0 in both cases.
- Actually, let me think. The `coeff(n)` returns 0 if absent. So trimming trailing zeros is fine and makes equality work naturally. Let me trim trailing zeros.

Wait, but there's a subtlety. If we trim, then `Poly::new(&[0, 0, 0])` becomes empty vec, which represents zero. `degree()` returns None for zero. Good.

Let me trim trailing zeros in `new`.

Actually, let me reconsider. Should I trim? Let me think about equality. The derive `PartialEq` compares the `coeffs` vecs directly. If I don't trim, then `Poly::new(&[1, 2, 0])` has coeffs `[1, 2, 0]` and `Poly::new(&[1, 2])` has coeffs `[1, 2]`, which are not equal. But the task says "equal when all their coefficients are equal, however they were built". So `Poly::new(&[1, 2, 0])` should equal `Poly::new(&[1, 2])` because the coefficient of x^2 is 0 in the first and absent (0) in the second. So I should trim trailing zeros.

Let me trim trailing zeros.

`term(coefficient, exponent)`:
- Create a polynomial with just one term.
- If coefficient is 0, return zero (empty).
- Otherwise, create a vec of length exponent+1 with zeros and set the last to coefficient.

`coeff(exponent)`:
- Return `self.coeffs.get(exponent as usize).copied().unwrap_or(0)`.

`degree()`:
- If empty, return None.
- Otherwise, the largest index. Since we trim trailing zeros, the last element is non-zero. So `Some((self.coeffs.len() - 1) as u32)`.

Wait, but what if the polynomial has been built in a way that leaves a trailing zero? We trim in `new` and `term`. But operations like `+`, `-`, `*` might produce trailing zeros. Let me make sure to trim after operations too. Actually, let me think about whether to trim always.

Hmm, let me reconsider. Maybe I should always keep the vec trimmed. Let me add a helper or just be careful.

Actually, let me think about the cleanest approach. Let me store the coeffs and always keep them trimmed (no trailing zeros). Then:
- `coeff(n)`: `self.coeffs.get(n as usize).copied().unwrap_or(0)`
- `degree()`: `self.coeffs.last().map(|_| (self.coeffs.len() - 1) as u32)` — since trimmed, last is non-zero (unless empty).

Wait, but if empty, `coeffs.last()` is None, so degree is None. Good.

`eval(x)`:
- Horner's method or direct. Let me use Horner.
- `self.coeffs.iter().rev().fold(0, |acc, &c| acc * x + c)`.
- Let me verify: coeffs = [c0, c1, c2]. rev = [c2, c1, c0]. 
  - acc = 0
  - acc = 0*x + c2 = c2
  - acc = c2*x + c1
  - acc = (c2*x + c1)*x + c0 = c2*x^2 + c1*x + c0. Correct.

`derivative()`:
- For each term c_i x^i, derivative is i*c_i x^(i-1).
- New coeffs: for i from 1 to len-1, new coefficient at i-1 is i*c_i.
- Result: `self.coeffs.iter().skip(1).enumerate().map(|(i, &c)| (i as i64) * c).collect()`.
- Then trim trailing zeros. E.g., derivative of constant is zero (empty vec). Derivative of `x^2` (coeffs [0,0,1]) is [0, 2], which is `2x`. Good.

Now the operations.

`+` for `Poly op Poly` and `&Poly op &Poly`:
- Pad to same length, add.
- Let me implement `Add<&Poly> for Poly`, `Add<Poly> for &Poly`, `Add<Poly> for Poly`, `Add<&Poly> for &Poly`.

Actually, the standard pattern:

```rust
impl Add<&Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly { ... }
}
impl Add<Poly> for Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly { ... }
}
```

And then `&a + &b` works via `Add<&Poly> for &Poly`. `a + b` works via `Add<Poly> for Poly`. `a + &b` — hmm, need `Add<&Poly> for Poly`. And `&a + b` needs `Add<Poly> for &Poly`.

Let me implement all four combinations to be safe.

Actually, a common trick is to implement for references and rely on auto-deref, but let me just implement all four.

Let me write a helper function:

```rust
fn add_poly(a: &[i64], b: &[i64]) -> Vec<i64> {
    let len = a.len().max(b.len());
    (0..len).map(|i| {
        let av = a.get(i).copied().unwrap_or(0);
        let bv = b.get(i).copied().unwrap_or(0);
        av + bv
    }).collect()
}
```

Then trim.

Similarly for subtract and multiply.

Multiply:
```rust
fn mul_poly(a: &[i64], b: &[i64]) -> Vec<i64> {
    if a.is_empty() || b.is_empty() { return vec![]; }
    let mut result = vec![0; a.len() + b.len() - 1];
    for (i, &ai) in a.iter().enumerate() {
        for (j, &bj) in b.iter().enumerate() {
            result[i + j] += ai * bj;
        }
    }
    result
}
```

`-p` and `-&p`:
```rust
impl Neg for Poly {
    type Output = Poly;
    fn neg(self) -> Poly { ... }
}
impl Neg for &Poly {
    type Output = Poly;
    fn neg(self) -> Poly { ... }
}
```

`p * k` with i64:
```rust
impl Mul<i64> for Poly {
    type Output = Poly;
    fn mul(self, rhs: i64) -> Poly { ... }
}
```

Wait, the task says `p * k` with an `i64`. So `Mul<i64> for Poly`. Should I also do `Mul<i64> for &Poly`? The task only mentions `p * k`. Let me implement `Mul<i64> for Poly` and maybe `Mul<i64> for &Poly` for completeness. Actually let me just do what's needed but adding the reference version doesn't hurt.

`.sum::<Poly>()` on an iterator of `Poly`:
- This requires `Sum<Poly> for Poly` and `Sum<&Poly> for Poly`. Actually, `sum` on an iterator of `Poly` (owned) requires `Sum<Poly> for Poly`. Let me implement both `Sum<Poly>` and `Sum<&Poly>`.

Actually, `Iterator::sum` requires `Self: Sum<Self::Item>`. If the iterator yields `Poly`, then we need `Poly: Sum<Poly>`. If it yields `&Poly`, we need `Poly: Sum<&Poly>`. Let me implement both.

Now the Display implementation.

The task says `{}` prints the terms. So I need to implement `Display`.

Let me re-read the formatting rules:
- Print terms from largest exponent, skipping those with coefficient 0.
- A term is `cx^n`; the exponent is left out when it is 1 (`cx`) and `x` is left out when it is 0 (`c`).
- A coefficient 1 or -1 is not written, except in the constant term.
- The first term starts with `-` if negative; the next ones are joined by ` + ` or ` - `.
- Zero is `0`.

Examples: `3x^2 - x + 1`, `-x^3 + 2`, `x`, `-5`, `2x - 1`.

Let me think about the algorithm.

First, if the polynomial is zero (empty coeffs), print `0`.

Otherwise, iterate over terms from largest exponent down to 0, skipping zero coefficients.

For each term with coefficient `c` and exponent `n`:
- Determine the sign and magnitude.
- For the first term: if negative, prefix with `-`; otherwise no prefix (or maybe a space? No).
- For subsequent terms: if the term is negative, join with ` - ` (and use magnitude); if positive, join with ` + `.

Wait, let me look at examples. `3x^2 - x + 1`: terms are 3x^2, -x, +1. First term `3x^2`, then ` - x`, then ` + 1`. So the join is ` - ` for negative and ` + ` for positive, and we use the magnitude of the coefficient.

`-x^3 + 2`: first term is `-x^3` (negative, so prefix `-`), then ` + 2`.

`x`: single term, coefficient 1, exponent 1. Coefficient 1 not written, so just `x`.

`-5`: single term, coefficient -5, exponent 0. Constant term, so coefficient written. Negative, prefix `-`. So `-5`.

`2x - 1`: terms 2x, -1. First `2x`, then ` - 1`.

Let me now think about the term formatting.

For a term with coefficient `c` (let's take absolute value `abs_c = |c|`) and exponent `n`:

The variable part:
- If `n == 0`: no variable part (just the constant).
- If `n == 1`: `x`.
- If `n >= 2`: `x^n`.

The coefficient part:
- If `n == 0` (constant term): write the coefficient (with sign handled by join/prefix). So for constant, we always write the number.
- If `n >= 1`: 
  - If `abs_c == 1`: don't write coefficient (just variable part).
  - Else: write `abs_c`.

Wait, but for the constant term, we write the full coefficient including sign. Let me handle sign separately.

Let me structure it:

```rust
impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.coeffs.is_empty() {
            write!(f, "0")
        } else {
            // collect terms
            let terms: Vec<(i64, u32)> = self.coeffs.iter().enumerate()
                .filter(|&(_, &c)| c != 0)
                .map(|(i, &c)| (c, i as u32))
                .collect();
            // terms are in ascending exponent order; we want descending
            // iterate reversed
            let mut first = true;
            for (i, (c, n)) in terms.iter().rev().enumerate() {
                let abs_c = c.abs();
                if first {
                    if *c < 0 {
                        write!(f, "-")?;
                    }
                    // format the term without sign
                    write_term(f, abs_c, *n)?;
                    first = false;
                } else {
                    if *c < 0 {
                        write!(f, " - ")?;
                    } else {
                        write!(f, " + ")?;
                    }
                    write_term(f, abs_c, *n)?;
                }
            }
            Ok(())
        }
    }
}
```

Where `write_term` writes the coefficient (if needed) and variable part:

```rust
fn write_term(f: &mut fmt::Formatter<'_>, abs_c: i64, n: u32) -> fmt::Result {
    if n == 0 {
        // constant term, always write coefficient
        write!(f, "{}", abs_c)
    } else {
        // variable part
        if abs_c != 1 {
            write!(f, "{}", abs_c)?;
        }
        if n == 1 {
            write!(f, "x")
        } else {
            write!(f, "x^{}", n)
        }
    }
}
```

Let me trace through examples.

`3x^2 - x + 1`: coeffs = [1, -1, 3]. terms = [(1,0), (-1,1), (3,2)]. reversed = [(3,2), (-1,1), (1,0)].
- (3,2): first, c>0, no prefix. write_term(3, 2): n!=0, abs_c=3 !=1, write "3", n!=1, write "x^2". => "3x^2".
- (-1,1): not first, c<0, " - ". write_term(1, 1): n!=0, abs_c=1, skip coeff, n==1, write "x". => " - x".
- (1,0): not first, c>0, " + ". write_term(1, 0): n==0, write abs_c=1 => "1". => " + 1".
Result: "3x^2 - x + 1". Correct!

`-x^3 + 2`: coeffs = [2, 0, 0, -1]. terms = [(2,0), (-1,3)]. reversed = [(-1,3), (2,0)].
- (-1,3): first, c<0, "-". write_term(1, 3): abs_c=1 skip, n!=1, write "x^3". => "-x^3".
- (2,0): not first, c>0, " + ". write_term(2, 0): write "2". => " + 2".
Result: "-x^3 + 2". Correct!

`x`: coeffs = [0, 1]. terms = [(1,1)]. reversed = [(1,1)].
- (1,1): first, c>0, no prefix. write_term(1, 1): abs_c=1 skip, n==1, write "x". => "x".
Result: "x". Correct!

`-5`: coeffs = [-5]. terms = [(-5,0)].
- (-5,0): first, c<0, "-". write_term(5, 0): write "5". => "-5".
Result: "-5". Correct!

`2x - 1`: coeffs = [-1, 2]. terms = [(-1,0), (2,1)]. reversed = [(2,1), (-1,0)].
- (2,1): first, c>0, no prefix. write_term(2, 1): abs_c=2, write "2", n==1 write "x". => "2x".
- (-1,0): not first, c<0, " - ". write_term(1, 0): write "1". => " - 1".
Result: "2x - 1". Correct!

Great, the algorithm works.

Now let me think about the `sum` implementation. 

```rust
impl Sum for Poly {
    fn sum<I: Iterator<Item = Poly>>(iter: I) -> Poly {
        iter.fold(Poly::default(), |a, b| a + b)
    }
}
```

Wait, `Sum` is generic over the item type. Let me check the signature. `impl Sum<Poly> for Poly` — actually the trait is:

```rust
pub trait Sum<A = Self> {
    fn sum<I>(iter: I) -> Self
    where I: Iterator<Item = A>;
}
```

So I implement `Sum<Poly> for Poly` and `Sum<&Poly> for Poly`.

```rust
impl Sum<Poly> for Poly {
    fn sum<I>(iter: I) -> Poly
    where I: Iterator<Item = Poly> {
        iter.fold(Poly::default(), |a, b| a + b)
    }
}

impl Sum<&Poly> for Poly {
    fn sum<I>(iter: I) -> Poly
    where I: Iterator<Item = &Poly> {
        iter.fold(Poly::default(), |a, b| a + b)
    }
}
```

Now let me think about the arithmetic implementations.

For Add:

```rust
impl Add<&Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        Poly { coeffs: add_poly(&self.coeffs, &rhs.coeffs) }
    }
}

impl Add<Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        Poly { coeffs: add_poly(&self.coeffs, &rhs.coeffs) }
    }
}

impl Add<&Poly> for Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        Poly { coeffs: add_poly(&self.coeffs, &rhs.coeffs) }
    }
}

impl Add<Poly> for Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        Poly { coeffs: add_poly(&self.coeffs, &rhs.coeffs) }
    }
}
```

Similarly for Sub and Mul.

For Neg:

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

For Mul<i64>:

```rust
impl Mul<i64> for Poly {
    type Output = Poly;
    fn mul(self, rhs: i64) -> Poly {
        Poly { coeffs: self.coeffs.iter().map(|c| c * rhs).collect() }
    }
}
```

Maybe also `Mul<i64> for &Poly`. Let me add it.

Now, the `add_poly`, `sub_poly`, `mul_poly` helpers need to trim trailing zeros. Let me make them return trimmed vecs.

Actually, let me create a helper that trims:

```rust
fn trim(mut coeffs: Vec<i64>) -> Vec<i64> {
    while coeffs.last().copied().unwrap_or(0) == 0 {
        coeffs.pop();
    }
    coeffs
}
```

Then `add_poly` returns `trim(...)`, etc.

Wait, but there's a subtlety with `degree()` and `coeff()`. If I always trim, then `coeff(n)` for n >= len returns 0 (via get). Good.

Let me reconsider whether trimming is always correct. Consider `Poly::new(&[1, 2, 3])`. This is fine. `Poly::term(5, 0)` = constant 5. coeffs = [5]. Good.

Let me also double check `derivative`. Derivative of `x` (coeffs [0, 1]) = [1]. Good, that's constant 1. Derivative of constant [5] = [] (empty), which is zero. Good.

Let me now also think: should `new` trim? Yes, to ensure equality works. Let me trim in `new` and `term`.

Actually, since all construction goes through helpers that trim, let me just make `new` and `term` call trim.

Let me write the full code.

```rust
use std::fmt;
use std::ops::{Add, Mul, Neg, Sub};

/// A polynomial in x with integer coefficients.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Poly {
    coeffs: Vec<i64>,
}

impl Poly {
    pub fn new(coefficients: &[i64]) -> Self {
        let mut coeffs: Vec<i64> = coefficients.to_vec();
        while coeffs.last().copied().unwrap_or(0) == 0 {
            coeffs.pop();
        }
        Poly { coeffs }
    }

    pub fn term(coefficient: i64, exponent: u32) -> Self {
        let mut coeffs = vec![0; exponent as usize + 1];
        coeffs[exponent as usize] = coefficient;
        while coeffs.last().copied().unwrap_or(0) == 0 {
            coeffs.pop();
        }
        Poly { coeffs }
    }

    pub fn coeff(&self, exponent: u32) -> i64 {
        self.coeffs.get(exponent as usize).copied().unwrap_or(0)
    }

    pub fn degree(&self) -> Option<u32> {
        self.coeffs.last().map(|_| (self.coeffs.len() - 1) as u32)
    }

    pub fn eval(&self, x: i64) -> i64 {
        self.coeffs.iter().rev().fold(0i64, |acc, &c| acc * x + c)
    }

    pub fn derivative(&self) -> Poly {
        let coeffs: Vec<i64> = self
            .coeffs
            .iter()
            .skip(1)
            .enumerate()
            .map(|(i, &c)| (i as i64) * c)
            .collect();
        Poly { coeffs }
    }
}
```

Wait, `derivative` might produce trailing zeros. E.g., derivative of `x^2 + x` (coeffs [1, 1, 1]) = [1, 2]. That's fine. But derivative of `x^2` (coeffs [0, 0, 1]) = [0, 2]. That's fine, no trailing zero. But what about derivative of `2x^3 + x^2`? coeffs = [0, 0, 1, 2]. skip(1) = [0, 1, 2]. enumerate: (0, 0)->0, (1, 1)->1, (2, 2)->4. So [0, 1, 4]. That's `x + 4x^2`? Wait let me recompute. Original: 2x^3 + x^2. Derivative: 6x^2 + 2x. coeffs should be [0, 2, 6]. Let me recompute.

coeffs = [0, 0, 1, 2] means c0=0, c1=0, c2=1, c3=2. So poly = x^2 + 2x^3. Derivative = 2x + 6x^2. coeffs should be [0, 2, 6].

My code: skip(1) = [0, 1, 2] (indices 1, 2, 3). enumerate: (0, 0)->0*... wait.

Let me recompute. `self.coeffs.iter().skip(1)` gives iterators over coeffs[1], coeffs[2], coeffs[3] = 0, 1, 2. enumerate gives (0, 0), (1, 1), (2, 2). map: (0 as i64)*0 = 0, (1 as i64)*1 = 1, (2 as i64)*2 = 4. So [0, 1, 4].

Hmm, that's wrong. Let me reconsider.

The issue: the new coefficient at position `i-1` should be `i * c_i`. So for coeffs[1]=0, new coeffs[0] = 1*0 = 0. For coeffs[2]=1, new coeffs[1] = 2*1 = 2. For coeffs[3]=2, new coeffs[2] = 3*2 = 6. So new coeffs = [0, 2, 6].

But my code uses enumerate index `i` which starts at 0, not the original index. Let me fix.

The original index of `self.coeffs.iter().skip(1)` element is `i+1` where `i` is the enumerate index. So the new coefficient at position `i` (enumerate index) is `(i+1) * c`.

Let me fix:

```rust
pub fn derivative(&self) -> Poly {
    let coeffs: Vec<i64> = self
        .coeffs
        .iter()
        .skip(1)
        .enumerate()
        .map(|(i, &c)| (i as i64 + 1) * c)
        .collect();
    Poly { coeffs }
}
```

Let me verify: coeffs = [0, 0, 1, 2]. skip(1) = [0, 1, 2]. enumerate: (0, 0)->(0+1)*0=0, (1, 1)->(1+1)*1=2, (2, 2)->(2+1)*2=6. So [0, 2, 6]. Correct!

But wait, this might produce trailing zeros? Let me think. The last element of `self.coeffs` is non-zero (trimmed). After skip(1), the last element is `coeffs[len-1]` which is non-zero. The new last coefficient is `(len-1) * coeffs[len-1]`. Since `coeffs[len-1] != 0` and `len-1 >= 1` (because we skipped 1, so len >= 2 for there to be a last after skip)... hmm, actually if len == 1 (constant), skip(1) is empty, so coeffs is empty. Good.

If len >= 2, the last original coeff is non-zero and multiplied by (len-1) >= 1, so non-zero. So no trailing zero from the last term. But could there be trailing zeros elsewhere? No, trailing zeros only matter at the end. The end is non-zero. So derivative is already trimmed at the end. But wait, what if len-1 times coeffs[len-1] overflows? That's a concern but let's not worry about overflow for now. Actually, the task uses i64, and multiplication could overflow. But let me not worry about that edge case unless tests check it.

Hmm, actually, let me reconsider. Should derivative trim? Since the last term is guaranteed non-zero (as argued), no trailing zero. But to be safe, I could trim. Actually it's fine without trimming since the last term is non-zero. But let me think again: is the last original coeff always non-zero? Yes, because we trim in new/term and all operations trim. So derivative's last term is non-zero. Good. But let me trim anyway to be safe and consistent. Actually, trimming is cheap and safe. Let me just construct via a helper. Actually, let me keep it simple and not trim in derivative since it's guaranteed. Hmm, but for safety and consistency, let me trim. Actually, I'll just build the vec and it's fine.

Wait, actually there's a subtle issue. What if the derivative produces a vec with a trailing zero due to... no, as argued, the last term is non-zero. Let me not trim. Actually, let me trim to be safe. It doesn't hurt.

Hmm, let me reconsider. Let me just make derivative return a trimmed Poly for safety. I'll use the same trim logic.

Actually, let me reconsider the whole design. Let me create a private helper `from_coeffs` that trims, and use it everywhere. That's cleaner.

```rust
impl Poly {
    fn from_coeffs(mut coeffs: Vec<i64>) -> Self {
        while coeffs.last().copied().unwrap_or(0) == 0 {
            coeffs.pop();
        }
        Poly { coeffs }
    }
}
```

Then `new`, `term`, and all ops use `Poly::from_coeffs(...)`.

Let me rewrite.

Actually, `from_coeffs` is a private helper. Let me make it `pub(crate)` or just private. Private is fine.

Let me now write the helper functions for add/sub/mul.

```rust
fn add_coeffs(a: &[i64], b: &[i64]) -> Vec<i64> {
    let len = a.len().max(b.len());
    (0..len)
        .map(|i| a.get(i).copied().unwrap_or(0) + b.get(i).copied().unwrap_or(0))
        .collect()
}

fn sub_coeffs(a: &[i64], b: &[i64]) -> Vec<i64> {
    let len = a.len().max(b.len());
    (0..len)
        .map(|i| a.get(i).copied().unwrap_or(0) - b.get(i).copied().unwrap_or(0))
        .collect()
}

fn mul_coeffs(a: &[i64], b: &[i64]) -> Vec<i64> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut result = vec![0i64; a.len() + b.len() - 1];
    for (i, &ai) in a.iter().enumerate() {
        for (j, &bj) in b.iter().enumerate() {
            result[i + j] += ai * bj;
        }
    }
    result
}
```

Now the ops.

Let me write everything out.

Actually, I realize I should double-check the `Default` derive. `Default` for `Vec<i64>` is empty vec, which represents zero. Good. So `Poly::default()` has empty coeffs, degree None, prints "0". Good.

Let me also verify `PartialEq` and `Eq` derive works. It compares coeffs vecs. Since we always trim, equality is by non-zero coefficients. Good.

Now let me also think about whether `coeff` should return the coefficient even for exponents beyond the stored vec. Yes, `get` returns None, unwrap_or(0). Good.

Let me finalize the code.

```rust
use std::fmt;
use std::ops::{Add, Mul, Neg, Sub};

/// A polynomial in x with integer coefficients.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Poly {
    coeffs: Vec<i64>,
}

impl Poly {
    fn from_coeffs(mut coeffs: Vec<i64>) -> Self {
        while coeffs.last().copied().unwrap_or(0) == 0 {
            coeffs.pop();
        }
        Poly { coeffs }
    }

    pub fn new(coefficients: &[i64]) -> Self {
        Poly::from_coeffs(coefficients.to_vec())
    }

    pub fn term(coefficient: i64, exponent: u32) -> Self {
        let mut coeffs = vec![0i64; exponent as usize + 1];
        coeffs[exponent as usize] = coefficient;
        Poly::from_coeffs(coeffs)
    }

    pub fn coeff(&self, exponent: u32) -> i64 {
        self.coeffs.get(exponent as usize).copied().unwrap_or(0)
    }

    pub fn degree(&self) -> Option<u32> {
        self.coeffs.last().map(|_| (self.coeffs.len() - 1) as u32)
    }

    pub fn eval(&self, x: i64) -> i64 {
        self.coeffs.iter().rev().fold(0i64, |acc, &c| acc * x + c)
    }

    pub fn derivative(&self) -> Poly {
        let coeffs: Vec<i64> = self
            .coeffs
            .iter()
            .skip(1)
            .enumerate()
            .map(|(i, &c)| (i as i64 + 1) * c)
            .collect();
        Poly::from_coeffs(coeffs)
    }
}

fn add_coeffs(a: &[i64], b: &[i64]) -> Vec<i64> {
    let len = a.len().max(b.len());
    (0..len)
        .map(|i| a.get(i).copied().unwrap_or(0) + b.get(i).copied().unwrap_or(0))
        .collect()
}

fn sub_coeffs(a: &[i64], b: &[i64]) -> Vec<i64> {
    let len = a.len().max(b.len());
    (0..len)
        .map(|i| a.get(i).copied().unwrap_or(0) - b.get(i).copied().unwrap_or(0))
        .collect()
}

fn mul_coeffs(a: &[i64], b: &[i64]) -> Vec<i64> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut result = vec![0i64; a.len() + b.len() - 1];
    for (i, &ai) in a.iter().enumerate() {
        for (j, &bj) in b.iter().enumerate() {
            result[i + j] += ai * bj;
        }
    }
    result
}

impl Add<&Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        Poly::from_coeffs(add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Add<Poly> for &Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        Poly::from_coeffs(add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Add<&Poly> for Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        Poly::from_coeffs(add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Add<Poly> for Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        Poly::from_coeffs(add_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Sub<&Poly> for &Poly {
    type Output = Poly;
    fn sub(self, rhs: &Poly) -> Poly {
        Poly::from_coeffs(sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Sub<Poly> for &Poly {
    type Output = Poly;
    fn sub(self, rhs: Poly) -> Poly {
        Poly::from_coeffs(sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Sub<&Poly> for Poly {
    type Output = Poly;
    fn sub(self, rhs: &Poly) -> Poly {
        Poly::from_coeffs(sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Sub<Poly> for Poly {
    type Output = Poly;
    fn sub(self, rhs: Poly) -> Poly {
        Poly::from_coeffs(sub_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Mul<&Poly> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: &Poly) -> Poly {
        Poly::from_coeffs(mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Mul<Poly> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: Poly) -> Poly {
        Poly::from_coeffs(mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Mul<&Poly> for Poly {
    type Output = Poly;
    fn mul(self, rhs: &Poly) -> Poly {
        Poly::from_coeffs(mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Mul<Poly> for Poly {
    type Output = Poly;
    fn mul(self, rhs: Poly) -> Poly {
        Poly::from_coeffs(mul_coeffs(&self.coeffs, &rhs.coeffs))
    }
}

impl Neg for Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly::from_coeffs(self.coeffs.iter().map(|c| -c).collect())
    }
}

impl Neg for &Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly::from_coeffs(self.coeffs.iter().map(|c| -c).collect())
    }
}

impl Mul<i64> for Poly {
    type Output = Poly;
    fn mul(self, rhs: i64) -> Poly {
        Poly::from_coeffs(self.coeffs.iter().map(|c| c * rhs).collect())
    }
}

impl Mul<i64> for &Poly {
    type Output = Poly;
    fn mul(self, rhs: i64) -> Poly {
        Poly::from_coeffs(self.coeffs.iter().map(|c| c * rhs).collect())
    }
}

impl Sum<Poly> for Poly {
    fn sum<I>(iter: I) -> Poly
    where
        I: Iterator<Item = Poly>,
    {
        iter.fold(Poly::default(), |a, b| a + b)
    }
}

impl Sum<&Poly> for Poly {
    fn sum<I>(iter: I) -> Poly
    where
        I: Iterator<Item = &Poly>,
    {
        iter.fold(Poly::default(), |a, b| a + b)
    }
}

impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.coeffs.is_empty() {
            return write!(f, "0");
        }

        let terms: Vec<(i64, u32)> = self
            .coeffs
            .iter()
            .enumerate()
            .filter(|&(_, &c)| c != 0)
            .map(|(i, &c)| (c, i as u32))
            .collect();

        let mut first = true;
        for &(c, n) in terms.iter().rev() {
            let abs_c = c.abs();
            if first {


Time is up. Stop thinking and write the final answer now.