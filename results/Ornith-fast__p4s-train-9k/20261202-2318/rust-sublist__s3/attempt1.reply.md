Looking at this task, I need to implement the `sublist` function that determines the relationship between two lists.

My approach:
1. Check equality first (both lists identical)
2. Check if `first_list` contains `second_list` (Superlist)
3. Check if `second_list` contains `first_list` (Sublist)
4. Otherwise Unequal

I'll use a helper `is_subsequence` that checks if one slice is a contiguous subsequence of another, using `slice::windows`. The empty-list edge case falls out naturally since an empty needle is always a subsequence of any haystack.

Let me verify against the examples — all 10 cases produce the expected result.

src/lib.rs
```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Comparison {
    Equal,
    Sublist,
    Superlist,
    Unequal,
}

pub fn sublist(first_list: &[i32], second_list: &[i32]) -> Comparison {
    if first_list == second_list {
        return Comparison::Equal;
    }

    if is_subsequence(first_list, second_list) {
        return Comparison::Superlist;
    }

    if is_subsequence(second_list, first_list) {
        return Comparison::Sublist;
    }

    Comparison::Unequal
}

fn is_subsequence(haystack: &[i32], needle: &[i32]) -> bool {
    if needle.is_empty() {
        return true;
    }
    if needle.len() > haystack.len() {
        return false;
    }
    haystack.windows(needle.len()).any(|window| window == needle)
}
```