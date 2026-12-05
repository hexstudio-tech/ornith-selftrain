use std::collections::HashSet;

pub fn anagrams_for<'a>(word: &'a str, possible_anagrams: &[&'a str]) -> HashSet<&'a str> {
    let lower_word = word.to_lowercase();
    let mut sorted_word: Vec<char> = lower_word.chars().collect();
    sorted_word.sort();

    possible_anagrams
        .iter()
        .filter(|&&candidate| {
            let lower_candidate = candidate.to_lowercase();
            // A word is not its own anagram.
            if lower_candidate == lower_word {
                return false;
            }
            let mut sorted_candidate: Vec<char> = lower_candidate.chars().collect();
            sorted_candidate.sort();
            sorted_candidate == sorted_word
        })
        .copied()
        .collect()
}
