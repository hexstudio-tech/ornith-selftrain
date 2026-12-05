# Task

# Instructions

Your task is to determine the RNA complement of a given DNA sequence.

Both DNA and RNA strands are a sequence of nucleotides.

The four nucleotides found in DNA are adenine (**A**), cytosine (**C**), guanine (**G**), and thymine (**T**).

The four nucleotides found in RNA are adenine (**A**), cytosine (**C**), guanine (**G**), and uracil (**U**).

Given a DNA strand, its transcribed RNA strand is formed by replacing each nucleotide with its complement:

- `G` -> `C`
- `C` -> `G`
- `T` -> `A`
- `A` -> `U`

~~~~exercism/note
If you want to look at how the inputs and outputs are structured, take a look at the examples in the test suite.
~~~~

# Instructions append

## Notes on Rust implementation

By using private fields in structs with public `new` functions returning
`Option` or `Result` (as here with `DNA::new` & `RNA::new`), we can guarantee
that the internal representation of `DNA` is correct. Because every valid DNA
string has a valid RNA string, we don't need to return a `Result`/`Option` from
`into_rna`.

This explains the type signatures you will see in the tests.

The return types of both `DNA::new()` and `RNA::new()` are `Result<Self, usize>`,
where the error type `usize` represents the index of the first invalid character
(char index, not utf8).


# Editable files

src/lib.rs
```
#[derive(Debug, PartialEq, Eq)]
pub struct Dna;

#[derive(Debug, PartialEq, Eq)]
pub struct Rna;

impl Dna {
    pub fn new(dna: &str) -> Result<Dna, usize> {
        todo!(
            "Construct new Dna from '{dna}' string. If string contains invalid nucleotides return index of first invalid nucleotide"
        );
    }

    pub fn into_rna(self) -> Rna {
        todo!("Transform Dna {self:?} into corresponding Rna");
    }
}

impl Rna {
    pub fn new(rna: &str) -> Result<Rna, usize> {
        todo!(
            "Construct new Rna from '{rna}' string. If string contains invalid nucleotides return index of first invalid nucleotide"
        );
    }
}
```

Cargo.toml
```
[package]
name = "rna_transcription"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.