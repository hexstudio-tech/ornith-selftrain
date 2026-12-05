# Solution

I'll implement a `Matrix` struct that stores only the parsed rows, deriving columns on-the-fly using iterators to satisfy both challenges.

src/lib.rs
```rust
pub struct Matrix {
    rows: Vec<Vec<u32>>,
}

impl Matrix {
    pub fn new(input: &str) -> Self {
        let rows = input
            .lines()
            .map(|line| {
                line.split_whitespace()
                    .map(|num| num.parse().unwrap())
                    .collect()
            })
            .collect();

        Matrix { rows }
    }

    pub fn row(&self, row_no: usize) -> Option<Vec<u32>> {
        self.rows.get(row_no.checked_sub(1)?).cloned()
    }

    pub fn column(&self, col_no: usize) -> Option<Vec<u32>> {
        let col_idx = col_no.checked_sub(1)?;
        self.rows
            .iter()
            .map(|row| row.get(col_idx).copied())
            .collect::<Option<Vec<u32>>>()
    }
}
```

## Explanation

**Storage (`new`)**: I parse the input into a single `Vec<Vec<u32>>` of rows using iterators only — `lines()` splits on newlines, `split_whitespace()` splits each row into number strings, and `parse()` converts them. No `for` loops are used.

**`row`**: Uses `checked_sub(1)` to convert the 1-indexed input to a 0-indexed slice index. This elegantly handles the invalid case (`row_no == 0`), because `checked_sub` returns `None`, and the `?` propagates it out of the function. Otherwise `get()` returns `Option<&Vec<u32>>`, and `cloned()` produces `Option<Vec<u32>>`.

**`column`**: Also uses `checked_sub(1)` for the 1-indexed to 0-indexed conversion. Then it maps over every row, pulling out the value at `col_idx` via `get().copied()` (yielding `Option<u32>`). The key trick is `.collect::<Option<Vec<u32>>>()` — the `FromIterator<Option<B>>` implementation collects a stream of `Option<u32>` into `Some(vec)` only if *every* element is `Some`, and yields `None` as soon as any row lacks that column index. This naturally handles:
- Invalid column requests (out of bounds) → `None`
- Ragged rows → `None`

This satisfies both challenges: no `for` loops (pure iterators), and only a single `rows` data structure is stored — columns are computed on demand rather than duplicated.