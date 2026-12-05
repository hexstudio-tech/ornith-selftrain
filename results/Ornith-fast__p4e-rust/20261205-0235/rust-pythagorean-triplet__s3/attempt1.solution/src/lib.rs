use std::collections::HashSet;

pub fn find(sum: u32) -> HashSet<[u32; 3]> {
    let mut result = HashSet::new();
    let sum = sum as u64;

    // a is the smallest of the three, so a < sum / 3
    for a in 1..=sum / 3 {
        // Derived from a + b + c = sum and a² + b² = c²:
        // b = (sum² - 2*sum*a) / (2*(sum - a))
        let numerator = sum * sum - 2 * sum * a;
        let denominator = 2 * (sum - a);

        // b must be a whole number
        if numerator % denominator == 0 {
            let b = numerator / denominator;
            let c = sum - a - b;

            if a < b && b < c && a * a + b * b == c * c {
                result.insert([a as u32, b as u32, c as u32]);
            }
        }
    }

    result
}
