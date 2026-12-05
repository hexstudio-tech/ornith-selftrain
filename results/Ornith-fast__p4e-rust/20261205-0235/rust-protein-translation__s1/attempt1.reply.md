Looking at this task, I need to implement RNA-to-protein translation. Let me analyze the requirements:

1. Split RNA into 3-character codons
2. Map each codon to an amino acid
3. Stop at STOP codons (UAA, UAG, UGA)
4. Return `None` for invalid input (unknown codons or incomplete final codon)

My approach uses byte chunks of 3, which cleanly handles both the incomplete-codon case (via `try_into` failing) and invalid codon matching (via the catch-all arm).

src/lib.rs
```rust
pub fn translate(rna: &str) -> Option<Vec<&str>> {
    let mut proteins = Vec::new();

    for chunk in rna.as_bytes().chunks(3) {
        let codon: &[u8; 3] = match chunk.try_into() {
            Ok(c) => c,
            Err(_) => return None, // incomplete codon at the end
        };

        match codon {
            b"AUG" => proteins.push("Methionine"),
            b"UUU" | b"UUC" => proteins.push("Phenylalanine"),
            b"UUA" | b"UUG" => proteins.push("Leucine"),
            b"UCU" | b"UCC" | b"UCA" | b"UCG" => proteins.push("Serine"),
            b"UAU" | b"UAC" => proteins.push("Tyrosine"),
            b"UGU" | b"UGC" => proteins.push("Cysteine"),
            b"UGG" => proteins.push("Tryptophan"),
            b"UAA" | b"UAG" | b"UGA" => return Some(proteins),
            _ => return None, // unknown codon
        }
    }

    Some(proteins)
}
```