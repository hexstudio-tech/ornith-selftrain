pub fn number(user_number: &str) -> Option<String> {
    // Reject any input containing alphabetic characters.
    if user_number.chars().any(|c| c.is_ascii_alphabetic()) {
        return None;
    }

    // Keep only the digits.
    let digits: Vec<char> = user_number
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();

    // Strip a leading country code (`1`) if present (11 digits total).
    let cleaned: Vec<char> = match (digits.len(), digits.first()) {
        (11, Some('1')) => digits[1..].to_vec(),
        _ => digits,
    };

    // A valid NANP number has exactly 10 digits.
    if cleaned.len() != 10 {
        return None;
    }

    // The area code and exchange code must not start with 0 or 1.
    if cleaned[0] < '2' || cleaned[3] < '2' {
        return None;
    }

    Some(cleaned.into_iter().collect())
}
