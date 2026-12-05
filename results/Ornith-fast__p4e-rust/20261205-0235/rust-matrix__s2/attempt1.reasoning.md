Let me solve this Rust exercise. I need to implement a Matrix struct that stores a matrix of numbers and can return rows and columns.

Let me think about the design:

1. `Matrix` struct should store the input in a single data structure (not two copies).
2. I'll store the rows as `Vec<Vec<u32>>` or `Vec<u32>` with dimensions.

Let me think about the challenges:
- Without `for` loops, use iterators.
- Without holding two separate copies - so I store rows, and compute columns on the fly.

Let me design:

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
                    .map(|s| s.parse::<u32>().unwrap())
                    .collect::<Vec<u32>>()
            })
            .collect::<Vec<Vec<u32>>>();
        
        Matrix { rows }
    }

    pub fn row(&self, row_no: usize) -> Option<Vec<u32>> {
        self.rows.get(row_no - 1).cloned()
    }

    pub fn column(&self, col_no: usize) -> Option<Vec<u32>> {
        self.rows
            .iter()
            .map(|row| row.get(col_no - 1).copied())
            .collect()
    }
}
```

Wait, let me think about the 1-indexed nature. The row and column are 1-indexed. So `row_no - 1` gives the 0-indexed position.

For `row`, I return `self.rows.get(row_no - 1).cloned()`. This handles invalid numbers (out of range) by returning None.

For `column`, I iterate over each row and get the element at `col_no - 1`. If any row doesn't have that column, `.get()` returns None. But with `.map()` and `.copied()`, if one row is shorter, it would panic... no wait, `.get()` returns None and `.copied()` turns None into None. So the map produces `Option<u32>` for each row. Then `.collect()` into `Vec<u32>`... but `Vec<Option<u32>>`? No, collecting `Option<u32>` into `Vec<u32>` won't work directly.

Let me use `.collect::<Option<Vec<u32>>>()` instead. That collects an iterator of `Option<T>` into `Option<Vec<T>>`, returning None if any element is None.

```rust
pub fn column(&self, col_no: usize) -> Option<Vec<u32>> {
    self.rows
        .iter()
        .map(|row| row.get(col_no - 1).copied())
        .collect::<Option<Vec<u32>>>()
}
```

This is cleaner. Let me verify with the example.

For the example:
```
9 8 7
5 3 2
6 6 7
```

rows = [[9,8,7],[5,3,2],[6,6,7]]

row(1) = rows.get(0) = Some([9,8,7]) ✓
row(2) = rows.get(1) = Some([5,3,2]) ✓
row(3) = rows.get(2) = Some([6,6,7]) ✓

column(1) = rows.iter().map(|row| row.get(0).copied()).collect()
  = [9, 5, 6] ✓
column(2) = [8, 3, 6] ✓
column(3) = [7, 2, 7] ✓

Great.

Now, let me think about edge cases. What if `row_no` is 0? Then `row_no - 1` underflows since it's usize. Hmm. `0 - 1` for usize would panic in debug mode or wrap in release. Let me handle this. Actually, the tests probably use 1-indexed valid values. But to be safe, I could use `row_no.checked_sub(1)`.

Let me use checked_sub to be safe:

```rust
pub fn row(&self, row_no: usize) -> Option<Vec<u32>> {
    self.rows.get(row_no.checked_sub(1)?).cloned()
}
```

Hmm, but `get` takes a usize. If `checked_sub` returns None, the `?` returns None from the function. 

```rust
pub fn column(&self, col_no: usize) -> Option<Vec<u32>> {
    let col = col_no.checked_sub(1)?;
    self.rows
        .iter()
        .map(|row| row.get(col).copied())
        .collect::<Option<Vec<u32>>>()
}
```

This handles the edge case of 0 or invalid indices.

Let me finalize the code.

Actually, let me reconsider whether to store rows as `Vec<Vec<u32>>`. The challenge says "without having to hold two separate copies of the input". Storing rows as `Vec<Vec<u32>>` is one copy. Computing columns on the fly is fine. So this is good.

Let me write the final code.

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
                    .map(|s| s.parse::<u32>().unwrap())
                    .collect::<Vec<u32>>()
            })
            .collect::<Vec<Vec<u32>>>();

        Matrix { rows }
    }

    pub fn row(&self, row_no: usize) -> Option<Vec<u32>> {
        self.rows.get(row_no.checked_sub(1)?).cloned()
    }

    pub fn column(&self, col_no: usize) -> Option<Vec<u32>> {
        let col_no = col_no.checked_sub(1)?;
        self.rows
            .iter()
            .map(|row| row.get(col_no).copied())
            .collect::<Option<Vec<u32>>>()
    }
}
```

This looks good. Let me double check the parse. The input uses spaces as separators. `split_whitespace()` handles multiple spaces. Good.

Let me verify the whole thing compiles conceptually. Yes, this should work.

I'll present the final lib.rs content.