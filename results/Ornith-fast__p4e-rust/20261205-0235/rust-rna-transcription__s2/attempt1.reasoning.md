Let me analyze this task. I need to implement the RNA transcription exercise in Rust.

The task is to:
1. Create a `Dna` struct that validates DNA input (only A, C, G, T allowed)
2. Create an `Rna` struct that validates RNA input (only A, C, G, U allowed)
3. `Dna::new()` should return `Result<Dna, usize>` where usize is the index of first invalid nucleotide
4. `Dna::into_rna()` should transform DNA into RNA
5. `Rna::new()` should return `Result<Rna, usize>`

Let me implement this.

For DNA:
- Valid nucleotides: A, C, G, T
- Complement mapping: G->C, C->G, T->A, A->U

For RNA:
- Valid nucleotides: A, C, G, U

Let me write the code.

```rust
#[derive(Debug, PartialEq, Eq)]
pub struct Dna(String);

#[derive(Debug, PartialEq, Eq)]
pub struct Rna(String);

impl Dna {
    pub fn new(dna: &str) -> Result<Dna, usize> {
        for (i, c) in dna.chars().enumerate() {
            match c {
                'A' | 'C' | 'G' | 'T' => {}
                _ => return Err(i),
            }
        }
        Ok(Dna(dna.to_string()))
    }

    pub fn into_rna(self) -> Rna {
        let rna = self.0
            .chars()
            .map(|c| match c {
                'G' => 'C',
                'C' => 'G',
                'T' => 'A',
                'A' => 'U',
                _ => unreachable!(),
            })
            .collect::<String>();
        Rna(rna)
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
        Ok(Rna(rna.to_string()))
    }
}
```

This looks good. Let me double-check the requirements.

The error type `usize` represents the index of the first invalid character (char index, not utf8). Using `chars().enumerate()` gives char indices, which is correct.

Let me verify the mapping again:
- `G` -> `C`
- `C` -> `G`
- `T` -> `A`
- `A` -> `U`

Yes, my implementation is correct.

Let me finalize.