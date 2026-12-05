Looking at this task, I need to:

1. Store the actual nucleotide sequence data in both structs (currently empty).
2. Implement `Dna::new` and `Rna::new` to validate input, returning the char index of the first invalid nucleotide.
3. Implement `Dna::into_rna` to transcribe DNA → RNA.

Let me verify the complement mapping: `G→C`, `C→G`, `T→A`, `A→U`.

Key detail: the error must be the **char index**, so I'll use `chars().enumerate()` rather than byte indexing.

src/lib.rs
```rust
#[derive(Debug, PartialEq, Eq)]
pub struct Dna {
    sequence: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Rna {
    sequence: String,
}

impl Dna {
    pub fn new(dna: &str) -> Result<Dna, usize> {
        for (index, nucleotide) in dna.chars().enumerate() {
            match nucleotide {
                'A' | 'C' | 'G' | 'T' => {}
                _ => return Err(index),
            }
        }
        Ok(Dna {
            sequence: dna.to_string(),
        })
    }

    pub fn into_rna(self) -> Rna {
        let sequence: String = self
            .sequence
            .chars()
            .map(|nucleotide| match nucleotide {
                'G' => 'C',
                'C' => 'G',
                'T' => 'A',
                'A' => 'U',
                _ => unreachable!(),
            })
            .collect();
        Rna { sequence }
    }
}

impl Rna {
    pub fn new(rna: &str) -> Result<Rna, usize> {
        for (index, nucleotide) in rna.chars().enumerate() {
            match nucleotide {
                'A' | 'C' | 'G' | 'U' => {}
                _ => return Err(index),
            }
        }
        Ok(Rna {
            sequence: rna.to_string(),
        })
    }
}
```

Cargo.toml doesn't require changes since no new dependencies are needed.

```toml
[package]
name = "rna_transcription"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```

**Explanation of the implementation:**

- **Structs:** I added a private `sequence: String` field to both `Dna` and `Rna` so they can hold their validated nucleotide data. The derived `PartialEq`/`Eq`/`Debug` still work since `String` implements these.

- **`Dna::new` / `Rna::new`:** Both iterate over `chars().enumerate()`, which yields the *character* index (matching the "char index, not utf8" requirement). Any nucleotide outside the valid set (`ACGT` for DNA, `ACGU` for RNA) returns `Err(index)` at the first occurrence. Empty strings are valid.

- **`into_rna`:** Maps each DNA nucleotide to its RNA complement. The `_ => unreachable!()` arm is safe because `Dna::new` guarantees only valid DNA nucleotides are stored, so `into_rna` never receives anything else.