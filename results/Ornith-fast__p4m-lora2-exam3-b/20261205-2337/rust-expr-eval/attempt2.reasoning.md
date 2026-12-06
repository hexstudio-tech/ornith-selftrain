Let me analyze the errors:

1. `EvalError` doesn't implement `Debug` - need to add `#[derive(Debug)]` to the enum.
2. `Some(TokenKind::Minus)` should be `Some(&TokenKind::Minus)` - because `self.peek().map(|t| &t.kind)` returns `Option<&TokenKind>`.
3. Same for `Some(TokenKind::Caret)`.
4. `cannot assign to self.pos because it is borrowed` in `parse_primary` - because `match self.peek()` borrows `self`, and then we try to mutate `self.pos`. Need to restructure.

Let me fix these.

For the `parse_primary` borrow issue, I need to extract the token first, then mutate. Let me restructure:

```rust
fn parse_primary(&mut self) -> Result<Expr, EvalError> {
    let tok = self.peek().cloned();
    match tok {
        Some(Token {
            kind: TokenKind::Num(s),
            ..
        }) => {
            self.pos += 1;
            let n: i64 = s.parse().map_err(|_| EvalError::Overflow)?;
            Ok(Expr::Num(n))
        }
        ...
    }
}
```

But `Token` needs to be `Clone`. Let me add `#[derive(Clone)]` to `Token`.

Actually, let me reconsider. The `peek()` returns `Option<&Token>`. I can clone the token. Let me add `Clone` to `TokenKind` and `Token`.

Let me rewrite the whole file carefully.

For the `parse_primary`, I'll clone the token to avoid the borrow issue.

Let me also double check the `parse_unary` and `parse_power` comparisons. `self.peek().map(|t| &t.kind)` gives `Option<&TokenKind>`. So comparing with `Some(&TokenKind::Minus)` is correct.

Let me write the fixed version.

Actually, for the `parse_primary`, let me use a cleaner approach. I'll clone the token.

Let me add `#[derive(Clone)]` to `TokenKind` and `Token`.

Let me write it out.