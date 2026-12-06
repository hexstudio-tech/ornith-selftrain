The error is clear. The issue is that `task_set.iter()` over a `BTreeSet<&str>` yields `&&str`. Then `.filter(|t| !done.contains(**t))` keeps `&&str`, and `.cloned()` changes `&&str` to `&str` (because `Clone` on `&&str` gives `&str`), not `String`.

So I need to map to `String` instead of using `.cloned()`.

Let me fix both occurrences. The pattern is:

```rust
let mut cycle: Vec<String> = task_set
    .iter()
    .filter(|t| !done.contains(**t))
    .cloned()
    .collect();
```

I should replace `.cloned()` with `.map(|t| t.to_string())`.

Let me rewrite the file.