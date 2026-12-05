Looking at this task, I need to implement two functions:
1. `count` - counts a specific nucleotide in a DNA string
2. `nucleotide_counts` - counts all four nucleotides

Both need to validate the input and return an error (`char`) if invalid characters are found.

src/lib.rs
```rust
use std::collections::HashMap;

fn is_valid_nucleotide(n: char) -> bool {
    matches!(n, 'A' | 'C' | 'G' | 'T')
}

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
        *counts.entry(c).or_insert(0) += 1;
    }

    Ok(counts)
}
```