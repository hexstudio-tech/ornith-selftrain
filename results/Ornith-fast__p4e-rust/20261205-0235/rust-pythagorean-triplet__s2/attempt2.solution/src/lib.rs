use std::collections::HashSet;

pub fn find(sum: u32) -> HashSet<[u32; 3]> {
    let mut triplets = HashSet::new();
    let sum = sum as u64;

    for a in 1..=sum / 3 {
        let numerator = sum * sum - 2 * sum * a;
        let denominator = 2 * (sum - a);
        if numerator % denominator == 0 {
            let b = numerator / denominator;
            let c = sum - a - b;
            if a < b && b < c {
                triplets.insert([a as u32, b as u32, c as u32]);
            }
        }
    }

    triplets
}
