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
    if is_sublist(first_list, second_list) {
        return Comparison::Sublist;
    }
    if is_sublist(second_list, first_list) {
        return Comparison::Superlist;
    }
    Comparison::Unequal
}

fn is_sublist<T: PartialEq>(small: &[T], large: &[T]) -> bool {
    if small.is_empty() {
        return true;
    }
    if small.len() > large.len() {
        return false;
    }
    for i in 0..=(large.len() - small.len()) {
        if &large[i..i + small.len()] == small {
            return true;
        }
    }
    false
}
