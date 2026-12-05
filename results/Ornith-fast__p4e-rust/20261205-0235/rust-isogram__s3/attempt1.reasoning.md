The task is to implement an isogram checker in Rust. An isogram is a word or phrase without a repeating letter, but spaces and hyphens can repeat.

Let me write the implementation.

I need to:
1. Filter out non-letter characters (or handle spaces and hyphens)
2. Convert to lowercase
3. Check for repeating letters

Let me write the code:

```rust
pub fn check(candidate: &str) -> bool {
    let mut seen = std::collections::HashSet::new();
    for ch in candidate.chars() {
        if ch.is_alphabetic() {
            let lower = ch.to_lowercase().next().unwrap();
            if !seen.insert(lower) {
                return false;
            }
        }
    }
    true
}
```

Wait, I need to be careful. The problem says spaces and hyphens are allowed to appear multiple times. So I only care about alphabetic characters. Let me use `is_alphabetic()` and convert to lowercase.

Actually, let me think about whether to use `is_ascii_alphabetic()` or `is_alphabetic()`. The examples are all ASCII. But using `is_alphabetic()` is more general. However, `to_lowercase()` could produce multiple chars for some unicode characters. Let me handle that.

Let me keep it simple but correct. I'll use a HashSet of char.

Let me write:

```rust
use std::collections::HashSet;

pub fn check(candidate: &str) -> bool {
    let mut seen: HashSet<char> = HashSet::new();
    for ch in candidate.chars() {
        if ch.is_alphabetic() {
            let lower = ch.to_lowercase().next().unwrap();
            if !seen.insert(lower) {
                return false;
            }
        }
    }
    true
}
```

This should work. Let me consider edge cases:
- Empty string -> true (no repeating letters)
- "isograms" -> 's' repeats -> false
- "six-year-old" -> s,i,x,y,e,a,r,o,l,d all unique -> true
- "lumberjacks" -> all unique -> true

Let me double check "six-year-old": s,i,x,-,y,e,a,r,-,o,l,d. Letters: s,i,x,y,e,a,r,o,l,d. All unique. True. Good.

This looks correct. Let me finalize.

I'll only change src/lib.rs. Cargo.toml doesn't need changes since I'm using std.