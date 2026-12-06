The errors are because I'm trying to move out of `*self` and `*rhs` which are behind shared references. I need to dereference differently. Since the inner `Vec<i64>` is `Copy`? No, `Vec` is not `Copy`. 

The simplest fix is to implement the `&Poly` variants by dereferencing the `Vec` directly, or by cloning. But cloning is wasteful. Actually, the cleaner approach: the owned `Add` impl takes `Poly` by value. For `&Poly`, I can just call the owned version by dereferencing the inner Vec.

Actually, the issue is `(*self) + (*rhs)` tries to move the `Poly` out of the reference. Instead, I should dereference to the inner Vec. But `Add` is implemented for `Poly`, not `Vec`.

Option: Implement the `&Poly` versions by delegating to a helper that works on slices, or just clone. Cloning is acceptable per the compiler's suggestion but wasteful.

Better: I can implement `Add` for `&Poly` by calling the owned impl with clones, OR I can make the inner logic work on `&Vec`.

Actually the cleanest: implement the `&Poly` operators by dereferencing the `Vec<i64>` which IS... no, Vec is not Copy.

Let me think. The real issue is that `self` is `&Poly`, and `*self` is `Poly` (not Copy). To pass it by value to the `Add for Poly` impl, I'd need to move it, but it's behind a reference.

The simplest correct approach: clone. But that's wasteful.

Alternative: implement the binary ops on `&Poly` by directly computing from the slices. Let me refactor to have a helper that does the arithmetic on `&[i64]` slices.

Actually, the cleanest is to just dereference the `Vec`. Let me reconsider: `self.0` where `self: &Poly` gives `&Vec<i64>`. I can do `self.0.clone()` — no.

Hmm, let me just implement the `&Poly` versions by calling owned versions with clones. That's the compiler's suggestion and it's fine for correctness. But let me do it more elegantly by having the ops work on slices.

Let me refactor: I'll make the core logic operate on `&[i64]`.

Actually, simpler: for `&Poly` ops, I can dereference and clone just the Vec which is cheap-ish, or I can implement using the owned impl by cloning the whole Poly.

Let me write helper functions:

```rust
fn add_coeffs(a: &[i64], b: &[i64]) -> Poly {
    let len = a.len().max(b.len());
    let mut v = Vec::with_capacity(len);
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        v.push(x + y);
    }
    Poly(v).normalize()
}
```

Then `Add for Poly` calls `add_coeffs(&self.0, &rhs.0)`, and `Add for &Poly` calls `add_coeffs(&self.0, &rhs.0)`.

This avoids the move entirely. Let me rewrite the operator implementations.

For `Neg`: `for &Poly`, I can do `Poly(self.0.iter().map(|&c| -c).collect()).normalize()` instead of `(-*self)`.

Let me rewrite the whole file cleanly.