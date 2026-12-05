pub struct Luhn {
    input: String,
}

impl Luhn {
    pub fn is_valid(&self) -> bool {
        let without_spaces: Vec<char> = self.input.chars().filter(|c| *c != ' ').collect();

        // A valid Luhn number must have more than one digit.
        if without_spaces.len() <= 1 {
            return false;
        }

        let mut sum = 0;
        for (index, char) in without_spaces.iter().rev().enumerate() {
            let digit = match char.to_digit(10) {
                Some(digit) => digit,
                None => return false,
            };

            let mut value = digit;
            if index % 2 == 1 {
                value *= 2;
                if value > 9 {
                    value -= 9;
                }
            }

            sum += value;
        }

        sum % 10 == 0
    }
}

/// Generates a `From` implementation for every type passed in.
/// This avoids the overlap conflict you'd get from a blanket
/// `impl<T: Display> From<T> for Luhn` (since `&str: Display`).
macro_rules! impl_from {
    ($($ty:ty),+) => {
        $(
            impl From<$ty> for Luhn {
                fn from(input: $ty) -> Self {
                    Luhn {
                        input: input.to_string(),
                    }
                }
            }
        )*
    };
}

impl_from!(&str, String, u8, u16, u32, u64, usize, u128);
