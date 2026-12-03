pub trait Luhn {
    fn valid_luhn(&self) -> bool;
}

/// Blanket implementation: any type that can be displayed as a string
/// automatically gets Luhn validation. This covers `&str`, `String`,
/// and all the integer primitives, and will keep working for new types.
impl<T: std::fmt::Display> Luhn for T {
    fn valid_luhn(&self) -> bool {
        let mut sum = 0;
        let mut count = 0;

        for (i, c) in self
            .to_string()
            .chars()
            .rev()
            .filter(|c| *c != ' ')
            .enumerate()
        {
            match c.to_digit(10) {
                Some(d) => {
                    let mut value = d;
                    if i % 2 == 1 {
                        value *= 2;
                        if value > 9 {
                            value -= 9;
                        }
                    }
                    sum += value;
                    count += 1;
                }
                // Any non-digit character (other than a space) makes it invalid.
                None => return false,
            }
        }

        // A single digit is never a valid Luhn number.
        count > 1 && sum % 10 == 0
    }
}
