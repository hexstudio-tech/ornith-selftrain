use std::collections::HashMap;

pub fn count(nucleotide: char, dna: &str) -> Result<usize, char> {
    if !matches!(nucleotide, 'A' | 'C' | 'G' | 'T') {
        return Err(nucleotide);
    }

    let mut count = 0;
    for c in dna.chars() {
        if !matches!(c, 'A' | 'C' | 'G' | 'T') {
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
    counts.insert('A', 0usize);
    counts.insert('C', 0usize);
    counts.insert('G', 0usize);
    counts.insert('T', 0usize);

    for c in dna.chars() {
        if !counts.contains_key(&c) {
            return Err(c);
        }
        *counts.get_mut(&c).unwrap() += 1;
    }

    Ok(counts)
}
