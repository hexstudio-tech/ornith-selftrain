#[derive(Debug, PartialEq, Eq)]
pub enum Comparison {
    Equal,
    Sublist,
    Superlist,
    Unequal,
}

pub fn sublist(first_list: &[i32], second_list: &[i32]) -> Comparison {
    let equal = first_list == second_list;
    let first_contains_second = is_subsequence(first_list, second_list);
    let second_contains_first = is_subsequence(second_list, first_list);

    if equal {
        Comparison::Equal
    } else if first_contains_second {
        Comparison::Superlist
    } else if second_contains_first {
        Comparison::Sublist
    } else {
        Comparison::Unequal
    }
}

/// Returns `true` if `needle` is a contiguous sub-sequence of `haystack`.
fn is_subsequence(haystack: &[i32], needle: &[i32]) -> bool {
    if needle.is_empty() {
        return true;
    }
    haystack.windows(needle.len()).any(|window| window == needle)
}
