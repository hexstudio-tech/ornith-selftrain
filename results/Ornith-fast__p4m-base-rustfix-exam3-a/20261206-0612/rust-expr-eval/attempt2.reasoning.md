There are two compile errors to fix:

1. `vars` is not in scope in `eval_primary`. I need to store the `vars` reference in the `Parser` struct.

2. `eat` has a borrow issue because it returns a reference into `self.toks` while also mutating `self.pos`. I need to refactor.

Let me fix both issues.

For issue 1: Add `vars: &HashMap<&str, i64>` field to the `Parser` struct and pass it when constructing.

For issue 2: The `eat` method returns `Option<&Tok>` which borrows `self`, making it impossible to mutate `self.pos`. I'll change the approach. Instead of having `eat` return a reference, I can restructure to avoid the borrow.

Let me rewrite `eval_primary` and the `eat` method to avoid the borrow issue.

Option: Make `eat` return `Option<Tok>` by cloning, but Tok doesn't derive Clone... actually I did derive Clone for Tok. Let me check - yes, `#[derive(Debug, Clone, PartialEq, Eq)]`. So Tok is Clone.

But cloning the whole Tok (which contains a String for Num/Name) might be wasteful but fine. Actually, let me just restructure to avoid returning references.

Let me rewrite:
- `peek` returns `Option<&Tok>` - that's fine as long as we don't mutate.
- `eat` - I'll change to not return a reference. Instead, I'll make helper methods that check the current token and advance.

Actually the cleanest fix: store `vars` in Parser, and change `eat` to not return a reference. Let me rewrite `eval_primary`:

```rust
fn eval_primary(&mut self) -> Result<i64, EvalError> {
    let tok = match self.peek().cloned() {
        Some(t) => t,
        None => return Err(EvalError::UnexpectedEnd),
    };
    match tok {
        Tok::Num(n) => self.parse_number(&n),
        Tok::Name(name) => match self.vars.get(name.as_str()) {
            Some(&v) => Ok(v),
            None => Err(EvalError::UnknownVariable(name)),
        },
        Tok::LParen => {
            self.pos += 1;
            let v = self.eval_additive()?;
            match self.peek() {
                Some(Tok::RParen) => {
                    self.pos += 1;
                    Ok(v)
                }
                _ => Err(EvalError::UnexpectedToken(
                    self.next_pos().unwrap_or(0),
                )),
            }
        }
        _ => Err(EvalError::UnexpectedToken(
            self.next_pos().unwrap_or(0),
        )),
    }
}
```

Wait, but `self.peek().cloned()` returns a clone. For Num, `n` is a String clone. That's fine.

Actually, let me keep `eat` but make it return `Option<Tok>` by cloning. That's simplest.

Let me define:
```rust
fn eat(&mut self) -> Option<Tok> {
    let r = self.peek().cloned();
    if r.is_some() {
        self.pos += 1;
    }
    r
}
```

This avoids the borrow issue since it returns an owned `Tok`.

Then in `eval_primary`:
```rust
fn eval_primary(&mut self) -> Result<i64, EvalError> {
    match self.eat() {
        None => Err(EvalError::UnexpectedEnd),
        Some(Tok::Num(n)) => self.parse_number(&n),
        Some(Tok::Name(name)) => match self.vars.get(name.as_str()) {
            Some(&v) => Ok(v),
            None => Err(EvalError::UnknownVariable(name)),
        },
        Some(Tok::LParen) => {
            let v = self.eval_additive()?;
            match self.eat() {
                Some(Tok::RParen) => Ok(v),
                _ => Err(EvalError::UnexpectedToken(
                    self.next_pos().unwrap_or(0),
                )),
            }
        }
        _ => Err(EvalError::UnexpectedToken(
            self.next_pos().unwrap_or(0),
        )),
    }
}
```

This works. The borrow issue is fixed because `eat` returns owned values.

Now I need to add `vars` field to Parser struct:

```rust
struct Parser {
    toks: Vec<(Tok, usize)>,
    pos: usize,
    vars: &HashMap<&str, i64>,
}
```

And construct it with:
```rust
let mut parser = Parser { toks, pos: 0, vars };
```

Let me verify the whole file. Let me also double check `parse_number` takes `&str` and I pass `&n` where `n` is the cloned String. Good.

Let me write the full corrected file.

Actually, one concern: `self.peek().cloned()` - `peek` returns `Option<&Tok>`, `.cloned()` gives `Option<Tok>`. Good.

Let me finalize.