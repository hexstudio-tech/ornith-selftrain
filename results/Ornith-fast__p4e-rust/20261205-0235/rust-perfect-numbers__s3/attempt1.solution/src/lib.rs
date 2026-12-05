#[derive(Debug, PartialEq, Eq)]
pub enum Classification {
    Abundant,
    Perfect,
    Deficient,
}

pub fn classify(num: u64) -> Option<Classification> {
    if num == 0 {
        return None;
    }

    // The only proper divisor of 1 is... nothing (1 divides itself), so its
    // aliquot sum is 0, making it deficient.
    if num == 1 {
        return Some(Classification::Deficient);
    }

    // Divisors come in pairs (d, num / d), so we only need to scan up to
    // sqrt(num). This keeps the algorithm O(sqrt(num)).
    let mut aliquot_sum: u64 = 1; // 1 is a proper divisor of every num > 1
    let mut divisor: u64 = 2;
    while divisor * divisor <= num {
        if num % divisor == 0 {
            aliquot_sum += divisor;
            let complementary = num / divisor;
            if complementary != divisor {
                aliquot_sum += complementary;
            }
        }
        divisor += 1;
    }

    Some(match aliquot_sum.cmp(&num) {
        std::cmp::Ordering::Equal => Classification::Perfect,
        std::cmp::Ordering::Greater => Classification::Abundant,
        std::cmp::Ordering::Less => Classification::Deficient,
    })
}
