The task is to implement RNA transcription in Rust. Let me analyze the requirements.

I need to implement:
1. `Dna` struct with `new` and `into_rna` methods
2. `Rna` struct with `new` method

The DNA nucleotides are A, C, G, T.
The RNA nucleotides are A, C, G, U.

Complement mapping:
- G -> C
- C -> G
- T -> A
- A -> U

The `new` functions return `Result<Self, usize>` where usize is the index of the first invalid character.

Let me implement this.

For `Dna::new`, I need to validate that all characters are in {A, C, G, T}, and return the index of the first invalid one.

For `Dna::into_rna`, I need to convert the DNA to RNA. Since the internal representation just needs to guarantee validity, I can use a private field.

Let me think about the design. The structs currently have no fields. I need to add private fields to hold the data. Let me use a `String` field to store the sequence.

Actually, let me think. The `Dna` struct needs to store the DNA sequence. The `Rna` struct needs to store the RNA sequence.

Let me add a `String` field to each.

```rust
#[derive(Debug, PartialEq, Eq)]
pub struct Dna {
    sequence: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Rna {
    sequence: String,
}
```

Now for `Dna::new`:

```rust
impl Dna {
    pub fn new(dna: &str) -> Result<Dna, usize> {
        for (i, c) in dna.chars().enumerate() {
            match c {
                'A' | 'C' | 'G' | 'T' => {}
                _ => return Err(i),
            }
        }
        Ok(Dna { sequence: dna.to_string() })
    }

    pub fn into_rna(self) -> Rna {
        let sequence = self.chars().map(|c| match c {
            'G' => 'C',
            'C' => 'G',
            'T' => 'A',
            'A' => 'U',
            _ => unreachable!(),
        }).collect::<String>();
        Rna { sequence }
    }
}
```

Wait, I need to be careful with char indices vs utf8 bytes. The problem says "char index, not utf8". Since all valid nucleotides are ASCII, this doesn't matter much, but let me use `.chars().enumerate()` to get char indices.

For `Rna::new`:

```rust
impl Rna {
    pub fn new(rna: &str) -> Result<Rna, usize> {
        for (i, c) in rna.chars().enumerate() {
            match c {
                'A' | 'C' | 'G' | 'U' => {}
                _ => return Err(i),
            }
        }
        Ok(Rna { sequence: rna.to_string() })
    }
}
```

Let me double check the return types. The `into_rna` returns `Rna` (not `Result<Rna, _>`), which is correct since every valid DNA has a valid RNA.

Let me reconsider whether I should store the sequence at all. The `new` functions need to validate. The `into_rna` needs to transform. For transformation, I could just iterate over the original DNA's characters. But since `self` is consumed, I can iterate over `self.sequence.chars()`.

Actually, I could store the sequence as a String, which makes PartialEq work nicely (derived).

Let me write the complete file.

Actually, I realize I could simplify. Since the structs just need to be valid, and PartialEq/Eq are derived, storing the String is fine.

Let me also consider: could I avoid storing the data? The problem is that `into_rna` needs to produce an Rna. If I don't store the DNA sequence, I can't produce the RNA sequence. So I need to store it. Well, actually I could store the RNA sequence directly during into_rna... but into_rna takes `self` (Dna). So Dna needs to store its sequence.

Let me finalize.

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
        Ok(Dna { sequence: dna.to_string() })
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
        Ok(Rna { sequence: rna.to_string() })
    }
}
```

This looks good. Let me verify the logic once more.

DNA validation: A, C, G, T are valid. ✓
RNA validation: A, C, G, U are valid. ✓
Complement: G->C, C->G, T->A, A->U. ✓
Error returns char index. ✓

I think this is complete. Let me write out the files.

I only need to change src/lib.rs. Cargo.toml doesn't need changes.

Let me present the final answer.