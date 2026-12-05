use std::fmt::Display;

pub struct Luhn {
    input: String,
}

impl Luhn {
    pub fn is_valid(&self) -> bool {
        let mut sum = 0;
        let mut digit_count = 0;
        let mut double = false;

        for c in self.input.chars().rev() {
            match c.to_digit(10) {
                Some(digit) => {
                    digit_count += 1;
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
                None => {
                    if c != ' ' {
                        return false;
                    }
                }
            }
        }

        digit_count > 1 && sum % 10 == 0
    }
}

impl<T: Display> From<T> for Luhn {
    fn from(input: T) -> Self {
        Luhn {
            input: input.to_string(),
        }
    }
}
