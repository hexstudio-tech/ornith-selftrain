Looking at this exercise, I need to implement two functions:
1. `count` - counts occurrences of a specific nucleotide (validating both the nucleotide param and the DNA string)
2. `nucleotide_counts` - counts all four nucleotides (returning all four keys even with 0 count)

Both need to return `Err(char)` with the first invalid character encountered.

src/lib.rs
```rust
use std::collections::HashMap;

pub fn count(nucleotide: char, dna: &str) -> Result<usize, char> {
    if !is_valid_nucleotide(nucleotide) {
        return Err(nucleotide);
    }

    let mut count = 0;
    for c in dna.chars() {
        if !is_valid_nucleotide(c) {
            return Err(c);
        }
        if c == nucleotide {
            count += 1;
        }
    }

    Ok(count)
}

pub fn nucleotide_counts(dna: &str) -> Result<HashMap<char, usize>, char> {
    let mut counts = HashMap::new();
    counts.insert('A', 0);
    counts.insert('C', 0);
    counts.insert('G', 0);
    counts.insert('T', 0);

    for c in dna.chars() {
        if !is_valid_nucleotide(c) {
            return Err(c);
        }
        *counts.get_mut(&c).unwrap() += 1;
    }

    Ok(counts)
}

fn is_valid_nucleotide(c: char) -> bool {
    matches!(c, 'A' | 'C' | 'G' | 'T')
}
```

Cargo.toml doesn't require any changes since no new dependencies are needed.