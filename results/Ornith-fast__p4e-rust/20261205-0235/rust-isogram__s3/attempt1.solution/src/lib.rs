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
