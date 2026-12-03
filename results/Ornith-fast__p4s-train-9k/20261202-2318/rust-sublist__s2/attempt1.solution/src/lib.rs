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
