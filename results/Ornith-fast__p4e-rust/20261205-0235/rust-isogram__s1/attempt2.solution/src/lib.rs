pub fn check(candidate: &str) -> bool {
    let mut seen = std::collections::HashSet::new();
    for ch in candidate.chars() {
        if ch.is_alphabetic() {
            for lower in ch.to_lowercase() {
                if !seen.insert(lower) {
                    return false;
                }
            }
        }
    }
    true
}
