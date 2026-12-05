Looking at this task, I need to implement the rail fence cipher encoding and decoding.

**Approach:**
1. Generate the zig-zag "rail pattern" — a sequence marking which rail each character position maps to (e.g., for 3 rails: `0,1,2,1,0,1,2,1,0,...`)
2. **Encode**: group characters by rail (reading down the pattern) and concatenate rail-by-rail
3. **Decode**: count how many chars belong to each rail, slice the ciphertext into rails, then read back out following the zig-zag pattern

Let me verify with the example (rails=3, "WEAREDISCOVEREDFLEEATONCE"): rail 0 gets 7 chars, rail 1 gets 12, rail 2 gets 6 — matching `WECRLTE` + `ERDSOEEFEAOC` + `AIVDEN`. ✓

```rust
pub struct RailFence {
    rails: u32,
}

impl RailFence {
    pub fn new(rails: u32) -> RailFence {
        RailFence { rails }
    }

    pub fn encode(&self, text: &str) -> String {
        let chars: Vec<char> = text.chars().collect();
        let length = chars.len();
        let pattern = rail_pattern(self.rails, length);
        let mut result = String::new();
        for rail in 0..self.rails {
            for (i, &p) in pattern.iter().enumerate() {
                if p == rail {
                    result.push(chars[i]);
                }
            }
        }
        result
    }

    pub fn decode(&self, cipher: &str) -> String {
        let chars: Vec<char> = cipher.chars().collect();
        let length = chars.len();
        let pattern = rail_pattern(self.rails, length);

        // Count how many characters belong to each rail.
        let mut counts = vec![0u32; self.rails as usize];
        for &p in &pattern {
            counts[p as usize] += 1;
        }

        // Slice the ciphertext into the individual rails.
        let mut rail_chars: Vec<Vec<char>> = Vec::new();
        let mut idx = 0usize;
        for count in &counts {
            let rail: Vec<char> = chars[idx..idx + *count as usize].to_vec();
            rail_chars.push(rail);
            idx += *count as usize;
        }

        // Walk the zig-zag pattern again, pulling the next char from each rail.
        let mut rail_indices = vec![0u32; self.rails as usize];
        let mut result = String::new();
        for &p in &pattern {
            let rail = p as usize;
            result.push(rail_chars[rail][rail_indices[rail] as usize]);
            rail_indices[rail] += 1;
        }
        result
    }
}

/// Produces the rail index (0..rails) for each character position in zig-zag order.
fn rail_pattern(rails: u32, length: usize) -> Vec<u32> {
    if rails <= 1 {
        return vec![0; length];
    }
    let mut pattern = Vec::with_capacity(length);
    let mut rail = 0u32;
    let mut direction = 1i32; // 1 = moving down, -1 = moving up
    for _ in 0..length {
        pattern.push(rail);
        if rail == 0 {
            direction = 1;
        } else if rail == rails - 1 {
            direction = -1;
        }
        rail = (rail as i32 + direction) as u32;
    }
    pattern
}
```

**Key details:**
- `rail_pattern` handles the degenerate `rails <= 1` case (a single rail just returns the text unchanged), and otherwise bounces the rail index between `0` and `rails-1`.
- Both encode and decode reuse the same pattern, guaranteeing they're exact inverses.
- All characters (including spaces and punctuation) are preserved, which matches the actual test cases.