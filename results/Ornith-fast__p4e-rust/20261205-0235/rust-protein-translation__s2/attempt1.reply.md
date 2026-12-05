# Analysis

I need to translate an RNA string into a list of amino acids (proteins). Key considerations:

1. **Split into codons** — groups of 3 nucleotides.
2. **Map each codon** to its amino acid.
3. **STOP codons** (`UAA`, `UAG`, `UGA`) terminate translation immediately.
4. **Invalid input** (unknown codon, or a leftover partial codon) returns `None`.

A clean way to split is `&str::chunks(3)`, which yields `&str` slices on valid UTF-8 boundaries. If the string length isn't a multiple of 3, the final chunk will be shorter than 3 chars and won't match any codon — correctly triggering `None`. An empty string produces no chunks, yielding `Some([])`.

# Solution

src/lib.rs
```rust
pub fn translate(rna: &str) -> Option<Vec<&str>> {
    let mut proteins = Vec::new();

    for codon in rna.chunks(3) {
        match codon {
            "AUG" => proteins.push("Methionine"),
            "UUU" | "UUC" => proteins.push("Phenylalanine"),
            "UUA" | "UUG" => proteins.push("Leucine"),
            "UCU" | "UCC" | "UCA" | "UCG" => proteins.push("Serine"),
            "UAU" | "UAC" => proteins.push("Tyrosine"),
            "UGU" | "UGC" => proteins.push("Cysteine"),
            "UGG" => proteins.push("Tryptophan"),
            "UAA" | "UAG" | "UGA" => return Some(proteins),
            _ => return None,
        }
    }

    Some(proteins)
}
```

Cargo.toml
```toml
[package]
name = "protein_translation"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```

**How it works:**
- `rna.chunks(3)` produces 3-byte slices; the last one may be shorter if the length isn't a multiple of 3.
- Each codon is matched to its amino acid.
- A STOP codon returns the proteins collected so far (ignoring anything after it).
- Any unrecognized codon (or a leftover partial codon of length 1–2) falls through to `_ => return None`.
- An empty string iterates zero times and returns `Some([])`.