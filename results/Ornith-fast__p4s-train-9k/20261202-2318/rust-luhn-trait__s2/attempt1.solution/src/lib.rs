use std::fmt::Display;

pub trait Luhn {
    fn valid_luhn(&self) -> bool;
}

impl<T: Display> Luhn for T {
    fn valid_luhn(&self) -> bool {
        let chars: Vec<char> = self
            .to_string()
            .chars()
            .filter(|&c| c != ' ')
            .collect();

        if chars.len() < 2 {
            return false;
        }

        let mut sum = 0;
        for (i, c) in chars.iter().rev().enumerate() {
            let d = match c.to_ascii_digit() {
                Some(d) => d,
                None => return false,
            };
            let mut digit = d as u32;
            if i % 2 == 1 {
                digit *= 2;
                if digit > 9 {
                    digit -= 9;
                }
            }
            sum += digit;
        }

        sum % 10 == 0
    }
}
