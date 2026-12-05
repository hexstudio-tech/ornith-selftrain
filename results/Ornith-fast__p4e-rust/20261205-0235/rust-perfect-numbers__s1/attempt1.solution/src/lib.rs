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

    let aliquot_sum: u128 = aliquot_sum_of(num);
    let num = num as u128;

    Some(match aliquot_sum.cmp(&num) {
        std::cmp::Ordering::Equal => Classification::Perfect,
        std::cmp::Ordering::Less => Classification::Deficient,
        std::cmp::Ordering::Greater => Classification::Abundant,
    })
}

fn aliquot_sum_of(num: u64) -> u128 {
    if num == 1 {
        return 0;
    }

    let mut sum: u128 = 1;
    let mut i = 2u64;
    while i <= num / i {
        if num % i == 0 {
            sum += i as u128;
            let other = num / i;
            if other != i {
                sum += other as u128;
            }
        }
        i += 1;
    }

    sum
}
