The error is in the `compare_mag` function. I have a variable naming conflict. Look at this:

```rust
impl Decimal {
    /// Compare magnitudes (ignoring sign) after aligning scales.
    fn compare_mag(a: &Decimal, b: &Decimal) -> std::cmp::Ordering {
        match a.scale.cmp(&b.scale) {
            std::cmp::Ordering::Equal => compare_coeffs(&a.coeff, &b.coeff),
            std::cmp::Ordering::Less => {
                let mut a = a.coeff.clone();  // <-- This shadows `a` with a Vec<u8>!
                for _ in 0..(b.scale - a.scale) {  // <-- `a` is now Vec<u8>, no `.scale`
                    a.push(0);
                }
                compare_coeffs(&a, &b.coeff)
            }
            std::cmp::Ordering::Greater => {
                let mut b = b.coeff.clone();  // <-- This shadows `b` with a Vec<u8>!
                for _ in 0..(a.scale - b.scale) {  // <-- `b` is now Vec<u8>, no `.scale`
                    b.push(0);
                }
                compare_coeffs(&a.coeff, &b)
            }
        }
    }
}
```

The problem is I'm shadowing the `a` and `b` parameters (which are `&Decimal`) with local variables `a` and `b` that are `Vec<u8>`. So when I try to access `a.scale` inside the `Less` arm, `a` refers to the `Vec<u8>`.

Let me fix this by using different variable names.

```rust
impl Decimal {
    /// Compare magnitudes (ignoring sign) after aligning scales.
    fn compare_mag(a: &Decimal, b: &Decimal) -> std::cmp::Ordering {
        match a.scale.cmp(&b.scale) {
            std::cmp::Ordering::Equal => compare_coeffs(&a.coeff, &b.coeff),
            std::cmp::Ordering::Less => {
                let mut a_digits = a.coeff.clone();
                for _ in 0..(b.scale - a.scale) {
                    a_digits.push(0);
                }
                compare_coeffs(&a_digits, &b.coeff)
            }
            std::cmp::Ordering::Greater => {
                let mut b_digits = b.coeff.clone();
                for _ in 0..(a.scale - b.scale) {
                    b_digits.push(0);
                }
                compare_coeffs(&a.coeff, &b_digits)
            }
        }
    }
}
```

Let me rewrite the whole file with this fix.