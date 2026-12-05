pub struct Luhn {
    input: String,
}

impl Luhn {
    pub fn is_valid(&self) -> bool {
        // Strip spaces before processing.
        let trimmed: String = self
            .input
            .chars()
            .filter(|c| *c != ' ')
            .collect();

        // A valid Luhn number must have at least two digits.
        if trimmed.len() < 2 {
            return false;
        }

        let mut sum = 0;
        let mut double = false;

        // Process from the rightmost digit, doubling every second digit.
        for c in trimmed.chars().rev() {
            match c.to_digit(10) {
                Some(digit) => {
                    let mut value = digit;
                    if double {
                        value *= 2;
                        if value > 9 {
                            value -= 9;
                        }
                    }
                    sum += value;
                    double = !double;
                }
                // Any non-digit character makes the input invalid.
                None => return false,
            }
        }

        sum % 10 == 0
    }
}

// Blanket implementation: any type that can be displayed as a string
// (e.g. &str, String, u8, u16, u32, u64, u128, usize) can be converted.
impl<T: ToString> From<T> for Luhn {
    fn from(input: T) -> Self {
        Luhn {
            input: input.to_string(),
        }
    }
}
