use std::collections::HashSet;

pub fn find(sum: u32) -> HashSet<[u32; 3]> {
    let mut result = HashSet::new();
    let s = sum as u64;

    for a in 1..sum / 3 {
        let a = a as u64;
        // Deriving from a + b + c = N and a^2 + b^2 = c^2:
        //   b = (N^2 - 2*N*a) / (2*(N - a))
        let numerator = s * s - 2 * s * a;
        let denominator = 2 * (s - a);

        if numerator % denominator == 0 {
            let b = numerator / denominator;
            let c = s - a - b;

            if a < b && b < c && a * a + b * b == c * c {
                result.insert([a as u32, b as u32, c as u32]);
            }
        }
    }

    result
}
