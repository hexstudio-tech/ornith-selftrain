pub fn abbreviate(phrase: &str) -> String {
    phrase
        .split(|c: char| c.is_whitespace() || c == '-' || c == '_')
        .filter_map(|word| {
            let mut is_new_word = true;
            let mut acronym = String::new();
            for c in word.chars() {
                if c.is_alphabetic() {
                    if is_new_word {
                        acronym.push(c.to_ascii_uppercase());
                        is_new_word = false;
                    } else if c.is_uppercase() {
                        acronym.push(c);
                        is_new_word = true;
                    }
                }
            }
            if acronym.is_empty() {
                None
            } else {
                Some(acronym)
            }
        })
        .collect()
}
