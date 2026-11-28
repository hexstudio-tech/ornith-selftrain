The tests use `assert_eq!` which requires both sides to implement `Debug`. I need to implement `Debug` for `Decimal`. Let me add that.

The only issue is that `Debug` is not implemented. Let me add a `Debug` implementation. The simplest approach is to derive it or implement it manually. Since I already have `Display`, I could implement `Debug` to use the same formatting.

Let me add:

```rust
impl std::fmt::Debug for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
```

That should fix it. Let me provide the complete file.