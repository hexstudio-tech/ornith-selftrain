Let me analyze this task. I need to implement a `Poly` struct representing a polynomial in `x` with `i64` coefficients.

Let me understand the requirements:

1. `Poly::new(&[c0, c1, c2, ...])` creates `c0 + c1·x + c2·x² + ...`
2. `Poly::term(c, n)` creates `c·xⁿ`
3. `Poly::default()` is zero
4. `.coeff(n)` is the coefficient of `xⁿ` (0 if absent)
5. `.degree()` is `None` for the zero polynomial, otherwise the largest exponent with a coefficient different from 0
6. `.eval(x)` is the value at `x`
7. `.derivative()` is the derivative
8. `+`, `-`, `*` between two polynomials, both as `Poly op Poly` and `&Poly op &Poly`
9. `-p` and `-&p`
10. `p * k` with an `i64`
11. `.sum::<Poly>()` on an iterator of `Poly`
12. `Clone`, `Debug`, `PartialEq`, `Eq`
13. Display formatting

Let me think about the internal representation. I'll store coefficients as a `Vec<i64>` where index `n` is the coefficient of `xⁿ`.

For the zero polynomial, I should probably use an empty Vec or a Vec with all zeros. Let me think about `coeff(n)` - it should return 0 if absent. If I use a Vec, then `coeff(n)` would be `self.0.get(n as usize).copied().unwrap_or(0)`.

For `degree()`, I need to find the largest exponent with a non-zero coefficient. I can iterate from the end.

Let me think about the Display implementation carefully.

Examples:
- `3x^2 - x + 1`
- `-x^3 + 2`
- `x`
- `-5`
- `2x - 1`

Rules:
- Print terms from largest exponent, skipping coefficient 0 terms
- A term is `cx^n`; exponent left out when 1 (`cx`), x left out when 0 (`c`)
- Coefficient 1 or -1 not written, except in the constant term
- First term starts with `-` if negative
- Next terms joined by ` + ` or ` - `
- Zero is `0`

Let me think about the formatting logic:

For each term with coefficient `c` and exponent `n` (from largest to smallest, skipping zeros):

The sign handling:
- For the first term: if negative, prefix with `-`, then format the absolute value
- For subsequent terms: if positive, prefix with ` + `, if negative, prefix with ` - `, then format the absolute value

Wait, let me look at the examples again.

`3x^2 - x + 1`: terms are `3x^2`, `-x`, `+1`. So the first term `3x^2` is positive (no prefix), then `-x` is joined by ` - `, then `+1` is joined by ` + `.

`-x^3 + 2`: first term `-x^3` starts with `-`, then `+2` joined by ` + `.

`x`: single term, coefficient 1, exponent 1.

`-5`: single constant term, coefficient -5. Note coefficient -1 not written except constant term, but here it's -5 so the whole thing is -5.

`2x - 1`: `2x`, then `-1` joined by ` - `.

So the logic:
- For each term, determine its sign.
- The first term: if negative, output `-`; else nothing. Then output the magnitude-formatted term.
- Subsequent terms: if positive, output ` + `; if negative, output ` - `. Then output the magnitude-formatted term.

For the magnitude-formatted term (using absolute value of coefficient):
- If exponent == 0: output the coefficient (absolute value). Wait, but for constant term, coefficient 1 or -1 IS written. So the constant term always shows the number. E.g., `-5`, `+2`, `+1`.
- If exponent == 1: output `x` (unless coefficient is 1 or -1, in which case just `x`). E.g., `2x`, `x`, `-x` (magnitude `x`).
- If exponent >= 2: output `x^<exponent>` (unless coefficient is 1 or -1, in which case just `x^<exponent>`). E.g., `3x^2`, `x^3`.

Wait, let me reconsider. The coefficient 1 or -1 is not written except in the constant term. So:
- For exponent >= 1: if |c| == 1, don't write the coefficient, just write the x part.
- For exponent == 0 (constant): always write the coefficient (even if 1 or -1).

Let me verify with `x`: coefficient 1, exponent 1. |c| == 1, so just `x`. Correct.

`3x^2`: coefficient 3, exponent 2. |c| = 3 ≠ 1, so write `3x^2`. Correct.

`-x`: coefficient -1, exponent 1. Sign is negative so first term gets `-`. |c| == 1 so just `x`. Result: `-x`. Correct.

`x^3` in `-x^3 + 2`: coefficient -1, exponent 3. First term negative → `-`. |c| == 1 → `x^3`. Result: `-x^3`. Correct.

`2`: coefficient 2, exponent 0. ` + `. Constant term writes 2. Result: ` + 2`. Correct.

`-5`: coefficient -5, exponent 0. First term negative → `-`. Constant writes 5. Result: `-5`. Correct.

`2x - 1`: `2x` first term positive → `2x`. Then `-1` → ` - ` + constant 1 → ` - 1`. Result: `2x - 1`. Correct.

Now let me think about how to compute the magnitude term.

For a term with absolute coefficient `a = |c|` and exponent `n`:
- If `n == 0`: return `a.to_string()` (always show the number)
- If `n == 1`: if `a == 1` return `"x"` else return `format!("{}x", a)`
- If `n >= 2`: if `a == 1` return `format!("x^{}", n)` else return `format!("{}x^{}", a, n)`

Now the sign joining. Let me collect terms from highest to lowest exponent. For each term, I have the sign and the magnitude string.

Let me write the Display impl.

```rust
use std::fmt;

impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Collect terms from highest exponent to lowest
        // Find degree
        // ...
    }
}
```

Let me think about the internal structure. I'll store `Vec<i64>`. The degree is the highest index with non-zero coefficient.

Actually, let me think about whether to trim trailing zeros. It might be cleaner to keep the Vec as-is but handle it properly. But for `degree()`, I need to find the highest non-zero. Let me just compute it.

Actually, let me think about `new`. `Poly::new(&[c0, c1, ...])`. Should I trim trailing zeros? For example, `new(&[1, 2, 0])` — is this `1 + 2x` or `1 + 2x + 0x^2`? The degree should be 1 (highest exponent with non-zero coefficient). Let me trim trailing zeros to keep it clean, but it doesn't strictly matter as long as `coeff` and `degree` work. Actually, let me trim to avoid issues.

Hmm, but wait. Let me reconsider. If I trim trailing zeros, then `new(&[0, 0, 0])` becomes empty Vec, which represents zero. Good.

Let me think about whether trimming could cause issues with `PartialEq`. `PartialEq` is derived, so two polys are equal iff their Vecs are equal. But the task says "equal (`==`) when all their coefficients are equal, however they were built". So `new(&[1, 2, 0])` and `new(&[1, 2])` should be equal. If I trim trailing zeros, both become `[1, 2]`, so they're equal. Good. But if I don't trim, they'd be `[1, 2, 0]` and `[1, 2]`, not equal. So I should trim trailing zeros, OR implement PartialEq manually.

Hmm, but the derive is already there: `#[derive(Debug, Clone, Default, PartialEq, Eq)]`. Wait, the task says polynomials are equal when all coefficients are equal. Let me think.

Actually, I could implement PartialEq manually to compare coefficients properly. But the derive is in the template. Let me reconsider — the template has `#[derive(Debug, Clone, Default, PartialEq, Eq)]`. I can keep it but I need to make sure the representation normalizes.

Actually, the cleanest approach: normalize by trimming trailing zeros in `new`, `term`, and after operations. Then the derived PartialEq works.

But wait, there's a subtlety. `Default` for a struct with `Vec<i64>` gives empty Vec, which is zero. Good.

Let me think about whether trimming is enough. Consider `new(&[0, 1])` = `x`. After trimming, `[1]`. `degree()` = 1. Good.

Let me consider the operations:
- Addition: add coefficients. Result might have trailing zeros. Trim.
- Subtraction: subtract. Trim.
- Multiplication: convolve. Trim.
- Negation: negate all. Trim (e.g., negating zero gives zero).
- Derivative: derivative of constant is zero. Trim.

Let me make sure that after each operation, the result is trimmed so PartialEq works.

Actually, let me reconsider. Maybe I should just implement PartialEq manually to be safe. But the derive is there. Let me think about which is cleaner.

If I trim trailing zeros everywhere, the derived PartialEq works fine. Let me go with that approach but be careful.

Actually, let me reconsider the whole thing. Let me implement PartialEq manually to compare based on coefficients regardless of trailing zeros. That's more robust. But then I'd need to remove `PartialEq` from derive. Hmm, the task says the struct should be `==` when all coefficients equal. Let me implement it manually.

Wait, but actually if I trim trailing zeros, the derived PartialEq is correct and simpler. Let me just trim.

Hmm, but there's a subtle issue. What if someone constructs a Poly directly... no, they can't, the field is private. All construction goes through `new`, `term`, `default`, and operations. So if I normalize in all of these, the invariant holds.

Let me go with trimming approach. Actually, let me reconsider — is it cleaner to keep the Vec as the raw coefficients and just handle everything in the methods? The issue is PartialEq. Let me just normalize.

Let me write helper to normalize:

```rust
fn normalize(mut self) -> Self {
    while let Some(&last) = self.0.last() {
        if last == 0 {
            self.0.pop();
        } else {
            break;
        }
    }
    self
}
```

Now let me implement each method.

```rust
pub struct Poly(Vec<i64>);

impl Poly {
    pub fn new(coefficients: &[i64]) -> Self {
        let mut p = Poly(coefficients.to_vec());
        p.normalize();
        p
    }

    pub fn term(coefficient: i64, exponent: u32) -> Self {
        if coefficient == 0 {
            return Poly::default();
        }
        let mut v = vec![0; (exponent as usize) + 1];
        v[exponent as usize] = coefficient;
        Poly(v)
    }

    pub fn coeff(&self, exponent: u32) -> i64 {
        self.0.get(exponent as usize).copied().unwrap_or(0)
    }

    pub fn degree(&self) -> Option<u32> {
        self.0.iter().rposition(|&c| c != 0).map(|i| i as u32)
    }

    pub fn eval(&self, x: i64) -> i64 {
        // Horner's method
        let mut result = 0;
        for &c in self.0.iter().rev() {
            result = result * x + c;
        }
        result
    }

    pub fn derivative(&self) -> Poly {
        let mut v = Vec::with_capacity(self.0.len().saturating_sub(1));
        for (i, &c) in self.0.iter().enumerate() {
            if i > 0 {
                v.push(c * i as i64);
            }
        }
        Poly(v).normalize()
    }
}
```

Wait, for `eval`, if the polynomial is zero (empty Vec), the loop doesn't execute, returns 0. Good.

Let me double check `eval` with Horner. For `c0 + c1 x + c2 x^2`, rev gives `[c2, c1, c0]`. 
- result = 0
- result = 0*x + c2 = c2
- result = c2*x + c1
- result = (c2*x + c1)*x + c0 = c2 x^2 + c1 x + c0. Correct.

Now operations. Let me add trait implementations.

Addition:
```rust
impl Add for Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        let len = self.0.len().max(rhs.0.len());
        let mut v = Vec::with_capacity(len);
        for i in 0..len {
            let a = self.0.get(i).copied().unwrap_or(0);
            let b = rhs.0.get(i).copied().unwrap_or(0);
            v.push(a + b);
        }
        Poly(v).normalize()
    }
}
```

For `&Poly op &Poly`:
```rust
impl Add for &Poly {
    type Output = Poly;
    fn add(self, rhs: &Poly) -> Poly {
        (*self) + (*rhs)
    }
}
```

Hmm wait, but `impl Add for &Poly` — the `add` signature is `fn add(self, rhs: &Poly)`. Let me check. Actually, there's a subtlety. When you write `&a + &b`, Rust looks for an impl of `Add` where the receiver is `&Poly` and argument is `&Poly`. So `impl Add for &Poly { fn add(self: &Poly, rhs: &Poly) -> ... }`. Wait no.

Let me think. `impl Add for &Poly` means `(&Poly).add(rhs)`. The method signature would be `fn add(self, rhs: Rhs)`. Here `self` is `&Poly` (since the impl is for `&Poly`). So `rhs` needs to be `&Poly` for `&a + &b` to work.

Actually, let me reconsider. When you have `impl Add for &Poly`, the `Self` in the trait is `&Poly`. So `fn add(self, rhs: <Rhs>)` where `self: &Poly`. To call `&a + &b`, we need `&a.add(&b)`, so `rhs = &b: &Poly`. So `Rhs = &Poly`. Good.

But there's a potential conflict issue. Let me think about whether `impl Add for &Poly` and `impl Add for Poly` can coexist. Yes, they can, because they're different types (`Poly` vs `&Poly`).

Actually, wait. There's a subtle issue with the standard library's blanket impls. There's `impl<'a, 'b> Add<&'b Poly> for &'a Poly` in some cases? No, the std doesn't have that for custom types. But there are blanket impls like `impl<A, B> Add<B> for A where B: ...`? No. Actually, there might be conflicts. Let me think.

Hmm, actually there are some impls in std like:
```rust
impl<'a, B> Add<&'b B> for &'a A where A: Add<&B> ...
```
These are the "reference" impls. Let me recall. In std, there are impls like:
```rust
impl<'a, 'b> Add<&'b i32> for &'a i32
```
for primitive types. But for custom types, the compiler provides some blanket impls in core? Let me recall the exact ones.

Actually, core provides these blanket impls (in `core::ops`):
```rust
impl<A, B> Add<B> for A
where B: Copy, A: Add<B, Output = ...>
```
Hmm, I don't think there's such a blanket. Let me just be careful.

Actually, the standard library has these impls for references:
```rust
// from core/ops/arith.rs
macro_rules! impl_arith_ref {
    ($lhs_ty:ty, $rhs_ty:ty, $impl:path, $method:ident, $output:ty) => {
        impl Add<$rhs_ty> for $lhs_ty { ... }
    }
}
```

These are generated for specific primitive types, not generic. So for a custom `Poly`, there's no conflict.

But wait, there IS a concern. If I write `impl Add for &Poly`, and also the compiler might try to use `impl Add for Poly` with autoref. Let me think about `&a + &b`. 

The expression `&a + &b` desugars to `Add::add(&a, &b)`. For this to work, we need `&Poly: Add<&Poly>`. So I need `impl Add for &Poly` with `Rhs = &Poly`. 

But could the compiler also try `impl Add for Poly`? For that, it would need `&a` to coerce to `Poly`, which it won't. So no.

Actually, let me reconsider. There might be a conflict because of how the reference impls work. Let me just test mentally. I'll write both impls and it should be fine.

Actually, I realize there might be an issue. Let me reconsider the reference impls more carefully.

In `core`, there's:
```rust
impl<'a, 'b, Rhs, Output> Add<Rhs> for &'a Poly  // no this isn't generic
```

Hmm, let me just recall. The relevant blanket impls in core::ops are:

```rust
impl<T> Add<T> for T { ... }  // no

```

OK here's the actual list from core/ops/arith.rs (approximate):
```rust
impl<A, B> Add<B> for A where A: ..., B: ... 
```
No.

Let me just recall concretely. There are these impls:
- `impl Add for T` for each primitive (via macro)
- Reference versions: `impl<'a, 'b> Add<&'b T> for &'a T` for primitives.

For a custom type, only my impls exist. So `impl Add for Poly` and `impl Add for &Poly` are fine.

But hold on — there's a subtle issue with `impl Add for &Poly`. The `add` method takes `self: &Poly`. But when I do `(*self) + (*rhs)`, that's `Poly + Poly`, which uses `impl Add for Poly`. Good.

Let me also handle `-p` and `-&p`.

```rust
impl Neg for Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        Poly(self.0.iter().map(|&c| -c).collect()).normalize()
    }
}

impl Neg for &Poly {
    type Output = Poly;
    fn neg(self) -> Poly {
        (-*self)
    }
}
```

For `p * k` with i64:
```rust
impl Mul<i64> for Poly {
    type Output = Poly;
    fn mul(self, rhs: i64) -> Poly {
        Poly(self.0.iter().map(|&c| c * rhs).collect()).normalize()
    }
}
```

Should I also do `k * p`? The task only says `p * k`. Let me just do `Poly * i64`. But maybe also `i64 * Poly` for completeness? The task says "p * k with an i64". Let me just implement `Mul<i64> for Poly`. Actually, to be safe, let me also implement `Mul<Poly> for i64`? Hmm, the task doesn't ask for it. Let me stick to what's asked. Actually, let me add it too just in case tests check, but no — let me not over-engineer. The task says `p * k`. I'll implement `Mul<i64> for Poly`.

Hmm, but wait, `Mul<Poly> for Poly` is the polynomial multiplication. And `Mul<i64> for Poly` is scalar. Let me implement both.

```rust
impl Mul for Poly {
    type Output = Poly;
    fn mul(self, rhs: Poly) -> Poly {
        if self.0.is_empty() || rhs.0.is_empty() {
            return Poly::default();
        }
        let len = self.0.len() + rhs.0.len() - 1;
        let mut v = vec![0; len];
        for (i, &a) in self.0.iter().enumerate() {
            for (j, &b) in rhs.0.iter().enumerate() {
                v[i + j] += a * b;
            }
        }
        Poly(v).normalize()
    }
}
```

For `&Poly op &Poly` for Mul:
```rust
impl Mul for &Poly {
    type Output = Poly;
    fn mul(self, rhs: &Poly) -> Poly {
        (*self) * (*rhs)
    }
}
```

Now `.sum::<Poly>()` on an iterator. This requires `Default` and `AddAssign`. The task says `.sum::<Poly>()`. The `sum` method requires `Self: Default + Sum`. `Default` is derived. `Sum` is provided by the standard library for types implementing `Add + Default`? Let me recall.

Actually, `Sum` is implemented for types where the elements can be summed. The blanket impl is:
```rust
impl<S, I> Sum<I> for S where S: Default + AddAssign<I::Item>
```
Wait, let me recall. `Sum` is implemented for `T` where `T: AddAssign + Default`? Let me check.

From std:
```rust
impl<T> Sum<T> for T where T: Add<Output = T> { ... }  // no

impl<S, I> Sum<I> for S
where
    S: Default + AddAssign<I::Item>,
    I: Iterator,
    I::Item: ...
```

Hmm, let me recall the actual impl. 

```rust
impl<T, I> Sum<I> for T
where
    T: Default + AddAssign<T>,
    I: Iterator<Item = T>,
{
    fn sum<I>(iter: I) -> T { ... }
}
```

Wait, I think the std impl is:
```rust
impl<T> Sum<T> for T where T: Add<Output = T>
```
for the same-type case, and there's a more general one. Let me recall.

Actually, the general one is:
```rust
impl<S, I> Sum<I> for S
where
    S: Default + AddAssign<I::Item>,
    I: Iterator,
{
    fn sum(iter: I) -> S {
        let mut total = S::default();
        for x in iter {
            total += x;
        }
        total
    }
}
```

So for `Poly` to implement `Sum`, I need `Poly: Default + AddAssign<Poly>`. `Default` is derived. I need to implement `AddAssign`.

```rust
impl AddAssign for Poly {
    fn add_assign(&mut self, rhs: Poly) {
        *self = (*self) + rhs;
    }
}
```

Then `.sum::<Poly>()` works because `Poly: Default + AddAssign<Poly>`.

Wait, but the blanket impl requires `S: Default + AddAssign<I::Item>` where `I::Item = Poly`. So `Poly: AddAssign<Poly>`. Yes. Good.

Let me make sure `AddAssign` is imported. It's in `std::ops`. Let me import what I need: `use std::ops::{Add, Sub, Mul, Neg, AddAssign};`.

Now subtraction:
```rust
impl Sub for Poly {
    type Output = Poly;
    fn sub(self, rhs: Poly) -> Poly {
        let len = self.0.len().max(rhs.0.len());
        let mut v = Vec::with_capacity(len);
        for i in 0..len {
            let a = self.0.get(i).copied().unwrap_or(0);
            let b = rhs.0.get(i).copied().unwrap_or(0);
            v.push(a - b);
        }
        Poly(v).normalize()
    }
}

impl Sub for &Poly {
    type Output = Poly;
    fn sub(self, rhs: &Poly) -> Poly {
        (*self) - (*rhs)
    }
}
```

Now let me write the Display implementation.

```rust
impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            return write!(f, "0");
        }
        
        // Collect (exponent, coefficient) for non-zero terms, from high to low
        let terms: Vec<(u32, i64)> = self
            .degree()
            .map(|d| (0..=d).rev().map(|n| (n, self.coeff(n)))
                .filter(|&(_, c)| c != 0)
                .collect())
            .unwrap_or_default();
        
        let mut first = true;
        for (n, c) in terms {
            let neg = c < 0;
            let a = c.unsigned_abs(); // absolute value as i64
            
            // sign
            if first {
                if neg {
                    write!(f, "-")?;
                }
            } else {
                if neg {
                    write!(f, " - ")?;
                } else {
                    write!(f, " + ")?;
                }
            }
            
            // magnitude term
            if n == 0 {
                write!(f, "{}", a)?;
            } else if n == 1 {
                if a == 1 {
                    write!(f, "x")?;
                } else {
                    write!(f, "{}x", a)?;
                }
            } else {
                if a == 1 {
                    write!(f, "x^{}", n)?;
                } else {
                    write!(f, "{}x^{}", a, n)?;
                }
            }
            
            first = false;
        }
        Ok(())
    }
}
```

Wait, `c.unsigned_abs()` returns u64. Let me use `c.unsigned_abs() as i64` or just format it. Actually `write!(f, "{}", a)` where `a` is u64 works fine. But let me use i64 to be safe. Actually, `unsigned_abs` returns u64. Let me just use it directly in write.

Hmm, but for the constant term, if c = -5, then a = 5, and we write "5" with a preceding "-", giving "-5". Good. If c = 5, first term, no "-", write "5". Good.

Let me double check the `degree().map(...).unwrap_or_default()`. `degree()` returns `Option<u32>`. If None (zero poly), we already handled empty case above. But to be safe, unwrap_or_default gives empty Vec. Actually if `.0` is empty, `degree()` is None, and we return "0" earlier. So the map branch is only hit when degree is Some. Fine.

Wait, but there's a subtle issue. What if the polynomial has terms but after filtering all are zero? That can't happen because degree() returns the highest non-zero, and we filter non-zero. So terms is non-empty. Good.

Let me trace through examples:

`3x^2 - x + 1`: coefficients [1, -1, 3]. degree = 2. terms (high to low): (2, 3), (1, -1), (0, 1).
- (2, 3): first, positive, no sign. n=2, a=3, write "3x^2". Result so far: "3x^2".
- (1, -1): not first, negative, " - ". n=1, a=1, write "x". Result: "3x^2 - x".
- (0, 1): not first, positive, " + ". n=0, write "1". Result: "3x^2 - x + 1". 

`-x^3 + 2`: coefficients [2, 0, 0, -1]. degree = 3. terms: (3, -1), (2, 0) filtered out, (1, 0) filtered out, (0, 2).
- (3, -1): first, negative, "-". n=3, a=1, write "x^3". Result: "-x^3".
- (0, 2): not first, positive, " + ". n=0, write "2". Result: "-x^3 + 2". 

`x`: coefficients [0, 1]. degree = 1. terms: (1, 1).
- (1, 1): first, positive. n=1, a=1, write "x". Result: "x". 

`-5`: coefficients [-5]. degree = 0. terms: (0, -5).
- (0, -5): first, negative, "-". n=0, write "5". Result: "-5". 

`2x - 1`: coefficients [-1, 2]. degree = 1. terms: (1, 2), (0, -1).
- (1, 2): first, positive. n=1, a=2, write "2x". Result: "2x".
- (0, -1): not first, negative, " - ". n=0, write "1". Result: "2x - 1". 

All examples match.

Now let me reconsider the `unsigned_abs`. For `i64`, `c.unsigned_abs()` returns `u64`. Writing u64 with `{}` works. Good.

But wait, what about the coefficient being `i64::MIN`? `unsigned_abs` of `i64::MIN` is `9223372036854775808` which fits in u64. So it's fine. But this is an edge case unlikely to be tested.

Now, let me reconsider the imports and structure.

Let me also double check: the derive `#[derive(Debug, Clone, Default, PartialEq, Eq)]` on `Poly(Vec<i64>)`. Debug prints `Poly([...])`. Hmm, the task says polynomials are `Debug`. It doesn't specify the Debug format. The derived Debug would print `Poly([1, -1, 3])`. That should be fine. Actually, wait — should I implement Debug manually to print like a polynomial? The task doesn't specify. Let me keep the derived Debug. Actually, let me reconsider. The task says "polynomials are `Clone` and `Debug`". It just needs to be Debug-able. Derived is fine.

Hmm, but actually, let me reconsider whether to keep the tuple struct `Poly(Vec<i64>)` or a named field. The template has `pub struct Poly {}`. I need to add a field. Let me use `pub struct Poly(Vec<i64>);`.

Wait, but the derive is on the struct definition line. I need to keep `#[derive(Debug, Clone, Default, PartialEq, Eq)]` and change the struct to have a field.

Let me reconsider PartialEq. With derived PartialEq on `Poly(Vec<i64>)`, two polys are equal iff their Vecs are equal. Since I normalize (trim trailing zeros) in all constructors and operations, this should be consistent. Let me verify:
- `new(&[1, 2, 0])` → normalize → `[1, 2]`.
- `new(&[1, 2])` → `[1, 2]`.
- Equal. Good.
- `term(2, 1)` → `[0, 2]` → normalize → `[2]`.
- `new(&[2])` → `[2]`.
- Equal. Good.

But wait, what about `new(&[0, 0])` → normalize → `[]`. And `Poly::default()` → `[]`. Equal. Good.

What about operations producing trailing zeros? E.g., `(x) - (x)` = `[1] - [1]`... wait `x` is `[1]`. `[1] - [1]`: len 1, v[0] = 1 - 1 = 0. → `[0]` → normalize → `[]`. Good, represents zero.

`(x^2) - (x^2)`: `[0,0,1] - [0,0,1]` = `[0,0,0]` → normalize → `[]`. Good.

OK the normalization approach works. Let me make sure `normalize` is called everywhere.

Actually, let me reconsider: should I even keep trailing zeros? Let me just always normalize. It's cleaner.

Now, one concern: `term` with exponent 0. `term(5, 0)` → `[5]`. Good. `term(0, 5)` → coefficient 0, returns default `[]`. Good.

Let me also reconsider `eval` for the zero polynomial. `self.0` is empty, loop doesn't run, returns 0. Correct (0 at any x).

Let me reconsider `derivative`. For `c0 + c1 x + c2 x^2 + ...`, derivative is `c1 + 2 c2 x + 3 c3 x^2 + ...`. So new coefficient at index i (for i >= 1) is `c_i * i`. Index 0 is dropped. My code:
```rust
for (i, &c) in self.0.iter().enumerate() {
    if i > 0 {
        v.push(c * i as i64);
    }
}
```
So v = [c1*1, c2*2, ...]. Good. Then normalize. E.g., derivative of constant `c0` → v empty → `[]` → zero. Good. Derivative of `x^2` = `[0,0,1]` → v = [0*1, 1*2] = [0, 2] → normalize → [2] → `2x`. Correct.

Now let me also think: do I need `Sum` explicitly? No, the blanket impl handles it once `AddAssign` and `Default` are there. Let me double-check the blanket impl signature.

From std documentation:
```rust
impl<S, I> Sum<I> for S
where
    S: Default + AddAssign<I::Item>,
    I: Iterator,
```
Yes. So I need `Poly: Default + AddAssign<Poly>`. Default is derived, AddAssign I implement. Good.

Let me now also reconsider: the task says `.sum::<Poly>()` on an iterator of `Poly`. So `vec![...].iter().sum::<Poly>()` or `vec![...].into_iter().sum::<Poly>()`. Both should work with the blanket impl.

Now let me write out the full file.

```rust
use std::fmt;
use std::ops::{Add, AddAssign, Mul, Neg, Sub};

/// A polynomial in x with integer coefficients.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Poly(Vec<i64>);

impl Poly {
    pub fn new(coefficients: &[i64]) -> Self {
        Poly(coefficients.to_vec()).normalize()
    }

    pub fn term(coefficient: i64, exponent: u32) -> Self {
        if coefficient == 0 {
            return Poly::default();
        }
        let mut v = vec![0; exponent as usize + 1];
        v[exponent as usize] = coefficient;
        Poly(v)
    }

    pub fn coeff(&self, exponent: u32) -> i64 {
        self.0.get(exponent as usize).copied().unwrap_or(0)
    }

    pub fn degree(&self) -> Option<u32> {
        self.0.iter().rposition(|&c| c != 0).map(|i| i as u32)
    }

    pub fn eval(&self, x: i64) -> i64 {
        let mut result = 0;
        for &c in self.0.iter().rev() {
            result = result * x + c;
        }
        result
    }

    pub fn derivative(&self) -> Poly {
        let mut v = Vec::new();
        for (i, &c) in self.0.iter().enumerate() {
            if i > 0 {
                v.push(c * i as i64);
            }
        }
        Poly(v).normalize()
    }

    fn normalize(mut self) -> Self {
        while self.0.last().map_or(false, |&c| c == 0) {
            self.0.pop();
        }
        self
    }
}

impl Add for Poly {
    type Output = Poly;
    fn add(self, rhs: Poly) -> Poly {
        let len = self.0.len().max(rhs.0.len());
        let mut v = Vec::with_capacity(len);
        for i in 0..len {
            let a = self.0.get(i).copied().unwrap_or(0);
            let b = rhs.0.get(i).copied().unwrap_or(0);
            v.push(a + b);
        }
        Poly(v).normalize()
    }
}

impl Sub for Poly {
    type Output = Poly;
    fn sub(self, rhs: Poly) -> Poly {
        let len = self.0.len().max(rhs.0.len());
        let mut v = Vec::with_capacity(len);
        for i in 0..len {
            let a = self.0.get(i).copied().unwrap_or(0);
            let b = rhs.0.get(i).copied().unwrap_or(0);
            v.push(a - b);
        }
        Poly(v).normalize()
    }
}

impl Mul for Poly {
    type Output

Time is up. Stop thinking and write the final answer now.