use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palindrome {
    value: u64,
    factors: HashSet<(u64, u64)>,
}

impl Palindrome {
    pub fn value(&self) -> u64 {
        self.value
    }

    pub fn into_factors(self) -> HashSet<(u64, u64)> {
        self.factors
    }
}

fn is_palindrome(n: u64) -> bool {
    let mut digits = Vec::new();
    let mut temp = n;
    while temp > 0 {
        digits.push(temp % 10);
        temp /= 10;
    }
    let len = digits.len();
    for i in 0..len / 2 {
        if digits[i] != digits[len - 1 - i] {
            return false;
        }
    }
    true
}

pub fn palindrome_products(min: u64, max: u64) -> Option<(Palindrome, Palindrome)> {
    if min > max {
        return None;
    }

    let mut products: HashMap<u64, HashSet<(u64, u64)>> = HashMap::new();

    for i in min..=max {
        for j in i..=max {
            let product = i * j;
            if is_palindrome(product) {
                products.entry(product).or_default().insert((i, j));
            }
        }
    }

    if products.is_empty() {
        return None;
    }

    let smallest_value = products.keys().min().copied().unwrap();
    let largest_value = products.keys().max().copied().unwrap();

    let smallest = Palindrome {
        value: smallest_value,
        factors: products[&smallest_value].clone(),
    };
    let largest = Palindrome {
        value: largest_value,
        factors: products[&largest_value].clone(),
    };

    Some((smallest, largest))
}
