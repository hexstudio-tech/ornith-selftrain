pub fn number(user_number: &str) -> Option<String> {
    let mut digits = String::new();

    for c in user_number.chars() {
        if c.is_ascii_digit() {
            digits.push(c);
        } else if c.is_ascii_alphabetic() {
            // Letters make the number invalid.
            return None;
        } else {
            match c {
                // Allowed separators / formatting characters.
                ' ' | '-' | '.' | '(' | ')' | '+' => {}
                // Any other punctuation is invalid.
                _ => return None,
            }
        }
    }

    // An 11-digit number may only carry the NANP country code `1`.
    if digits.len() == 11 {
        if digits.chars().next().unwrap() == '1' {
            digits.remove(0);
        } else {
            return None;
        }
    }

    // A valid NANP number has exactly ten digits.
    if digits.len() != 10 {
        return None;
    }

    let bytes = digits.as_bytes();
    // The area code (first digit) and exchange code (fourth digit)
    // must both be in the range 2-9.
    if bytes[0] < b'2' || bytes[3] < b'2' {
        return None;
    }

    Some(digits)
}
