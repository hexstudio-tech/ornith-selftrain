Looking at this problem, I need to:
1. Generate a zig-zag pattern of rail indices for each character position
2. **Encode**: group characters by their rail, then concatenate rows
3. **Decode**: figure out how many chars go in each rail, fill rows, then read in zig-zag order

Let me verify with the example: for "XOXOXOXOXOXOXOXOXO" with 2 rails, the pattern is `0,1,0,1,...`, giving row 0 = positions 0,2,4,... = "XXXXXXXXX" and row 1 = "OOOOOOOOO" → "XXXXXXXXXOOOOOOOOO" ✓

I'll panic on `rails == 0` (the natural behavior since `rows` would be empty, matching the reference solution's expected `#[should_panic]` test).

src/lib.rs
```rust
pub struct RailFence {
    rails: u32,
}

impl RailFence {
    pub fn new(rails: u32) -> RailFence {
        RailFence { rails }
    }

    /// Build the rail index for each character position using a zig-zag.
    fn rail_pattern(rails: usize, n: usize) -> Vec<usize> {
        let mut pattern = Vec::with_capacity(n);
        // With 0 or 1 rails there is effectively a single rail.
        if rails <= 1 {
            for _ in 0..n {
                pattern.push(0);
            }
            return pattern;
        }

        let mut rail = 0usize;
        let mut direction = 1isize;
        for _ in 0..n {
            pattern.push(rail);
            if rail == 0 {
                direction = 1;
            } else if rail == rails - 1 {
                direction = -1;
            }
            rail = (rail as isize + direction) as usize;
        }
        pattern
    }

    pub fn encode(&self, text: &str) -> String {
        let rails = self.rails as usize;
        if rails == 1 {
            return text.chars().collect();
        }

        let chars: Vec<char> = text.chars().collect();
        let n = chars.len();
        let pattern = Self::rail_pattern(rails, n);

        let mut rows: Vec<Vec<char>> = vec![Vec::new(); rails];
        for (i, &r) in pattern.iter().enumerate() {
            rows[r].push(chars[i]);
        }

        rows.into_iter().flatten().collect()
    }

    pub fn decode(&self, cipher: &str) -> String {
        let rails = self.rails as usize;
        if rails == 1 {
            return cipher.chars().collect();
        }

        let chars: Vec<char> = cipher.chars().collect();
        let n = chars.len();
        let pattern = Self::rail_pattern(rails, n);

        // Count how many characters belong to each rail.
        let mut counts = vec![0usize; rails];
        for &r in &pattern {
            counts[r] += 1;
        }

        // Split the ciphertext into the individual rails.
        let mut rows: Vec<Vec<char>> = vec![Vec::new(); rails];
        let mut idx = 0;
        for (r, &count) in counts.iter().enumerate() {
            rows[r] = chars[idx..idx + count].to_vec();
            idx += count;
        }

        // Walk the zig-zag again, pulling the next character from each rail.
        let mut row_pointers = vec![0usize; rails];
        let mut result = String::new();
        for &r in &pattern {
            result.push(rows[r][row_pointers[r]]);
            row_pointers[r] += 1;
        }

        result
    }
}
```