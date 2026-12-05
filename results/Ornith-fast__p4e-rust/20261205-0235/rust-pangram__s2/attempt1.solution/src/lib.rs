/// Determine whether a sentence is a pangram.
pub fn is_pangram(sentence: &str) -> bool {
    let mut found = [false; 26];
    for c in sentence.chars() {
        if let Some(lower) = c.to_ascii_lowercase() {
            if lower.is_ascii_alphabetic() {
                found[(lower as u8 - b'a') as usize] = true;
            }
        }
    }
    found.iter().all(|&f| f)
}
