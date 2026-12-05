The task is to implement RNA transcription in Rust. Let me analyze what's needed.

We have two structs: `Dna` and `Rna`. Both need `new` functions that validate the input string and return `Result<Self, usize>` where the error is the index of the first invalid character.

For `Dna::new`, valid nucleotides are A, C, G, T.
For `Rna::new`, valid nucleotides are A, C, G, U.

`Dna::into_rna` transforms DNA into RNA by replacing:
- G -> C
- C -> G
- T -> A
- A -> U

The structs currently have no fields. We need to store the actual sequence data. Let me think about the design.

Looking at the derive attributes: `#[derive(Debug, PartialEq, Eq)]`. These are on the structs. We can add fields to the structs.

Let me design the structs to hold the nucleotide data. I'll store the string or a Vec of chars.

Let me write:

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
        for (index, nucleotide) in dna.chars().enumerate() {
            match nucleotide {
                'A' | 'C' | 'G' | 'T' => {}
                _ => return Err(index),
            }
        }
        Ok(Dna { sequence: dna.to_string() })
    }

    pub fn into_rna(self) -> Rna {
        let mut sequence = String::with_capacity(self.sequence.len());
        for nucleotide in self.sequence.chars() {
            let rna_nucleotide = match nucleotide {
                'G' => 'C',
                'C' => 'G',
                'T' => 'A',
                'A' => 'U',
                _ => unreachable!(),
            };
            sequence.push(rna_nucleotide);
        }
        Rna { sequence }
    }
}
```

For `Rna::new`:

```rust
impl Rna {
    pub fn new(rna: &str) -> Result<Rna, usize> {
        for (index, nucleotide) in rna.chars().enumerate() {
            match nucleotide {
                'A' | 'C' | 'G' | 'U' => {}
                _ => return Err(index),
            }
        }
        Ok(Rna { sequence: rna.to_string() })
    }
}
```

Wait, I need to be careful about the `usize` index. The instructions say "char index, not utf8". Using `chars().enumerate()` gives us the char index, which is correct.

Let me also think about whether the tests might compare the sequence content. Since `PartialEq` and `Eq` are derived, comparing `Dna` structs will compare the `sequence` fields. That should be fine.

Let me consider edge cases:
- Empty string should be valid, returning `Ok(Dna { sequence: "" })`.
- Invalid characters return the index.

Let me also think about whether `into_rna` needs to handle the empty case. It does naturally.

Now let me think about whether the struct field order matters for PartialEq. Both structs have a single field, so no issue.

Let me finalize the code.

Actually, let me reconsider the design. Some implementations use `Vec<char>` or store the original string. Storing the string is fine. Let me keep it simple with String.

Actually, I realize I should double check: the `into_rna` consumes self by value, so we can move out the sequence. Since `sequence` is a String, we can move it out of self. Actually we can just do `self.sequence` directly since we own self.

Let me write the final version:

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

This looks good. Let me verify the logic once more.

DNA -> RNA:
- G -> C ✓
- C -> G ✓
- T -> A ✓
- A -> U ✓

The `into_rna` uses `unreachable!()` for any character that isn't one of the DNA nucleotides. Since `Dna::new` guarantees only valid nucleotides are stored, this is safe.

The index counting: `chars().enumerate()` counts Unicode scalar values (chars), which matches "char index, not utf8". Good.

I think this is complete. Let me also make sure I'm not missing anything. The task says only edit src/lib.rs and Cargo.toml. Cargo.toml doesn't need changes since we don't add dependencies.

Let me write out the final answer.

Actually, let me reconsider whether I should keep the `todo!` comments removed. Yes, I'll replace them with actual implementations.

One more consideration: should I worry about the `PartialEq` derive working correctly? The structs now have String fields, and String implements PartialEq and Eq, so the derive works fine.

Let me finalize.