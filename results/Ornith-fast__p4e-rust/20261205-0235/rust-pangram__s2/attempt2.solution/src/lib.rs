/// Determine whether a sentence is a pangram.
pub fn is_pangram(sentence: &str) -> bool {
    let mut found = [false; 26];
    for c in sentence.chars() {
        if let Some(lower) = c.to_ascii_lowercase().to_ascii_alphabetic() {
            found[(lower - b'a') as usize] = true;
        }
    }
    found.iter().all(|&f| f)
}
