Looking at this task, I need to:

1. Add private fields to `Dna` and `Rna` structs to store their sequences
2. Implement validation in `new` methods that returns the index of the first invalid nucleotide
3. Implement `into_rna` that maps DNA nucleotides to RNA complements

Let me verify the logic:
- DNA valid: `A`, `C`, `G`, `T`
- RNA valid: `A`, `C`, `G`, `U`
- Mapping: `G→C`, `C→G`, `T→A`, `A→U`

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
        for (i, c) in dna.chars().enumerate() {
            match c {
                'A' | 'C' | 'G' | 'T' => {}
                _ => return Err(i),
            }
        }
        Ok(Dna {
            sequence: dna.to_string(),
        })
    }

    pub fn into_rna(self) -> Rna {
        let sequence = self
            .sequence
            .chars()
            .map(|c| match c {
                'G' => 'C',
                'C' => 'G',
                'T' => 'A',
                'A' => 'U',
                _ => unreachable!(),
            })
            .collect::<String>();
        Rna { sequence }
    }
}

impl Rna {
    pub fn new(rna: &str) -> Result<Rna, usize> {
        for (i, c) in rna.chars().enumerate() {
            match c {
                'A' | 'C' | 'G' | 'U' => {}
                _ => return Err(i),
            }
        }
        Ok(Rna {
            sequence: rna.to_string(),
        })
    }
}
```

Cargo.toml doesn't need any changes.

The implementation:
- **Private fields** (`sequence: String`) guarantee that only valid sequences can be constructed, since `new` validates before creating the struct.
- **`new` methods** iterate through characters using `.chars().enumerate()` to return the correct **char index** of the first invalid nucleotide (not UTF-8 byte index).
- **`into_rna`** consumes the `Dna` and maps each nucleotide to its complement. Since a valid DNA always produces a valid RNA, it returns `Rna` directly (no `Result` needed). The `_ => unreachable!()` branch is safe because `Dna::new` already guarantees only valid nucleotides are stored.