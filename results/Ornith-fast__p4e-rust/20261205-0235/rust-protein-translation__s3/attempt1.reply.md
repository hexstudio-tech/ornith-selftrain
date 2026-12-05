Looking at this task, I need to:
1. Split the RNA string into 3-character codons
2. Map each codon to its amino acid
3. Stop when encountering a STOP codon (returning what we have so far)
4. Return `None` if any codon is invalid

Here's my implementation:

src/lib.rs
```rust
pub fn translate(rna: &str) -> Option<Vec<&str>> {
    let mut proteins = Vec::new();

    for chunk in rna.as_bytes().chunks(3) {
        let codon = std::str::from_utf8(chunk).ok()?;

        let protein = match codon {
            "AUG" => "Methionine",
            "UUU" | "UUC" => "Phenylalanine",
            "UUA" | "UUG" => "Leucine",
            "UCU" | "UCC" | "UCA" | "UCG" => "Serine",
            "UAU" | "UAC" => "Tyrosine",
            "UGU" | "UGC" => "Cysteine",
            "UGG" => "Tryptophan",
            "UAA" | "UAG" | "UGA" => return Some(proteins),
            _ => return None,
        };

        proteins.push(protein);
    }

    Some(proteins)
}
```

How it works:
- `rna.as_bytes().chunks(3)` splits the RNA into 3-byte codon chunks. For an empty string, this yields no chunks, so we return `Some([])`.
- `std::str::from_utf8(chunk).ok()?` converts each chunk back to a `&str`; if it isn't valid UTF-8 (e.g., a chunk spanning a multi-byte character), the `?` propagates `None`.
- The `match` maps each codon to its amino acid.
- A STOP codon returns the proteins collected so far.
- Any unrecognized codon (including a leftover fragment shorter than 3, like `"U"` in `"AUGU"`) hits the `_ =>` arm and returns `None` for invalid RNA.