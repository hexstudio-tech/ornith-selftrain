Looking at this task, I need to implement:
1. `Dna::new()` - validates DNA input (A, C, G, T), returns index of first invalid char
2. `Dna::into_rna()` - transforms DNA to RNA using the complement mapping
3. `Rna::new()` - validates RNA input (A, C, G, U)

The error type `usize` should be the **char index** of the first invalid nucleotide, so I'll use `chars().enumerate()`.

src/lib.rs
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
        let rna = self
            .0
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