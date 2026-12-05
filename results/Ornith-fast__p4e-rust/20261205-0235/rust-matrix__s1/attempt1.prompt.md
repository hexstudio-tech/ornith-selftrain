# Task

# Instructions

Given a string representing a matrix of numbers, return the rows and columns of that matrix.

So given a string with embedded newlines like:

```text
9 8 7
5 3 2
6 6 7
```

representing this matrix:

```text
    1  2  3
  |---------
1 | 9  8  7
2 | 5  3  2
3 | 6  6  7
```

your code should be able to spit out:

- A list of the rows, reading each row left-to-right while moving top-to-bottom across the rows,
- A list of the columns, reading each column top-to-bottom while moving from left-to-right.

The rows for our example matrix:

- 9, 8, 7
- 5, 3, 2
- 6, 6, 7

And its columns:

- 9, 5, 6
- 8, 3, 6
- 7, 2, 7

# Instructions append

## Challenges

- Can you implement this solution without using any `for` loops? (i.e. using [iterators][iterators] instead)
- Although it would be relatively straight-forward to have two data structures in `Matrix` (one representing rows and another for columns), can you implement this solution without having to hold two separate copies of the input in your struct?

## Helpful Methods
- [`map()`][map]
- [`filter()`][filter]
- [`lines()`][lines]
- [`split()`][split]
- [`parse()`][parse]

[iterators]: https://doc.rust-lang.org/book/ch13-02-iterators.html
[map]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.map
[filter]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.filter
[lines]: https://doc.rust-lang.org/std/primitive.str.html#method.lines
[split]: https://doc.rust-lang.org/std/primitive.str.html#method.split
[parse]: https://doc.rust-lang.org/std/primitive.str.html#method.parse


# Editable files

src/lib.rs
```
pub struct Matrix {
    // Implement your Matrix struct
}

impl Matrix {
    pub fn new(input: &str) -> Self {
        todo!("Create new method to store the {input}")
    }

    pub fn row(&self, row_no: usize) -> Option<Vec<u32>> {
        todo!("Return the row at {row_no} (1-indexed) or None if the number is invalid")
    }

    pub fn column(&self, col_no: usize) -> Option<Vec<u32>> {
        todo!("Return the column at {col_no} (1-indexed) or None if the number is invalid")
    }
}
```

Cargo.toml
```
[package]
name = "matrix"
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