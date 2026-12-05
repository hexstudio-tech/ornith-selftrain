#[derive(Debug, PartialEq, Eq)]
pub enum Classification {
    Abundant,
    Perfect,
    Deficient,
}

pub fn classify(num: u64) -> Option<Classification> {
    // 0 is not a positive integer, so it cannot be classified.
    if num == 0 {
        return None;
    }

    // 1 has no proper divisors (other than itself), so its aliquot sum is 0,
    // which is less than 1, making it deficient.
    if num == 1 {
        return Some(Classification::Deficient);
    }

    // 1 is always a proper divisor of any number greater than 1.
    let mut sum: u128 = 1;

    // Only need to check up to the square root of num, adding both the
    // divisor and its complement (num / divisor) when found.
    let mut i: u64 = 2;
    while i.checked_mul(i).unwrap_or(u64::MAX) <= num {
        if num % i == 0 {
            sum += i as u128;
            let other = num / i;
            if other != i {
                sum += other as u128;
            }
        }
        i += 1;
    }

    match sum.cmp(&(num as u128)) {
        std::cmp::Ordering::Equal => Some(Classification::Perfect),
        std::cmp::Ordering::Greater => Some(Classification::Abundant),
        std::cmp::Ordering::Less => Some(Classification::Deficient),
    }
}
