The error is in the `PartialEq` implementation. The `coeff` method expects `u32`, but I'm passing `usize` from the iterator. Let me fix this by using the internal `coeffs` slice directly instead of the public `coeff` method.

Let me fix the `PartialEq` implementation to compare the internal vectors directly.