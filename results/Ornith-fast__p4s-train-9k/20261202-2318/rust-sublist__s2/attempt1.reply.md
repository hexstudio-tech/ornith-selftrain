Looking at this problem, I need to:
1. Check equality
2. Check if first contains second (Superlist)
3. Check if second contains first (Sublist)
4. Otherwise Unequal

I'll use a helper that checks if a `needle` slice is a contiguous subsequence of a `haystack` slice using `windows()`.

Key edge cases: an empty list is a subsequence of any list, and the equality check handles the both-empty case first.

src/lib.rs
```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Comparison {
    Equal,
    Sublist,
    Superlist,
    Unequal,
}

/// Returns true if `needle` is a contiguous subsequence of `haystack`.
fn contains(haystack: &[i32], needle: &[i32]) -> bool {
    if needle.is_empty() {
        return true;
    }
    if needle.len() > haystack.len() {
        return false;
    }
    haystack.windows(needle.len()).any(|window| window == needle)
}

pub fn sublist(first_list: &[i32], second_list: &[i32]) -> Comparison {
    if first_list == second_list {
        return Comparison::Equal;
    }
    if contains(first_list, second_list) {
        return Comparison::Superlist;
    }
    if contains(second_list, first_list) {
        return Comparison::Sublist;
    }
    Comparison::Unequal
}
```