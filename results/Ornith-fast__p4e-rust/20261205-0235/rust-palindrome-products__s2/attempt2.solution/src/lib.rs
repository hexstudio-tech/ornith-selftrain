use std::collections::HashSet;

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
    if n < 10 {
        return true;
    }
    let mut reversed = 0;
    let mut original = n;
    while original > 0 {
        reversed = reversed * 10 + original % 10;
        original /= 10;
    }
    reversed == n
}

pub fn palindrome_products(min: u64, max: u64) -> Option<(Palindrome, Palindrome)> {
    if min > max {
        return None;
    }

    let mut smallest: Option<Palindrome> = None;
    let mut largest: Option<Palindrome> = None;

    for i in min..=max {
        for j in i..=max {
            let product = i * j;
            if is_palindrome(product) {
                let factor = (i, j);

                match &mut smallest {
                    None => {
                        smallest = Some(Palindrome {
                            value: product,
                            factors: HashSet::from([factor]),
                        });
                    }
                    Some(s) if product < s.value => {
                        s.value = product;
                        s.factors = HashSet::from([factor]);
                    }
                    Some(s) if product == s.value => {
                        s.factors.insert(factor);
                    }
                    _ => {}
                }

                match &mut largest {
                    None => {
                        largest = Some(Palindrome {
                            value: product,
                            factors: HashSet::from([factor]),
                        });
                    }
                    Some(l) if product > l.value => {
                        l.value = product;
                        l.factors = HashSet::from([factor]);
                    }
                    Some(l) if product == l.value => {
                        l.factors.insert(factor);
                    }
                    _ => {}
                }
            }
        }
    }

    match (smallest, largest) {
        (Some(s), Some(l)) => Some((s, l)),
        _ => None,
    }
}
