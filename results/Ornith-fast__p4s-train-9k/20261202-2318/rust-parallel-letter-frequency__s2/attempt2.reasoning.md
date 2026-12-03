The error is because `thread::spawn` requires `'static` lifetime, but the threads borrow `all_chars` which is dropped at the end of the function. I need to either move the data into the threads or restructure.

The simplest fix: instead of creating references to chunks and moving them into threads, I should move ownership of the chunk data into the threads. Since `Vec<char>` can be split into owned `Vec<char>` chunks, I can use `into_iter` to consume `all_chars` and give each thread owned slices or vectors.

Let me use `chunks_mut` won't work with move. Better approach: convert into owned chunks.

Option 1: Use `all_chars.into_iter().chunks(chunk_size)` which yields owned slices? No, chunks on an iterator of owned elements... Actually `IntoChunks` is not stable.

Option 2: Collect into `Vec<Vec<char>>`.

Let me do:
```rust
let all_chars: Vec<char> = input.iter().flat_map(|line| line.chars()).collect();
...
let chunk_size = (all_chars.len() + worker_count - 1) / worker_count;
let chunks: Vec<Vec<char>> = all_chars.chunks(chunk_size).map(|c| c.to_vec()).collect();
```

Wait, but `chunks` returns slices referencing `all_chars`. If I map to `to_vec()`, I get owned `Vec<char>`, which can be moved into threads. That works.

Alternatively, I can just move `all_chars` into the threads directly. Let me restructure:

```rust
let all_chars: Vec<char> = input.iter().flat_map(|line| line.chars()).collect();

if all_chars.is_empty() {
    return result;
}

let chunk_size = (all_chars.len() + worker_count - 1) / worker_count;
let chunks: Vec<Vec<char>> = all_chars.chunks(chunk_size).map(|c| c.to_vec()).collect();

let handles: Vec<thread::JoinHandle<HashMap<char, usize>>> = chunks
    .into_iter()
    .map(|chunk| {
        thread::spawn(move || {
            let mut local_counts: HashMap<char, usize> = HashMap::new();
            for ch in &chunk {
                if ch.is_alphabetic() {
                    for lower in ch.to_lowercase() {
                        *local_counts.entry(lower).or_insert(0) += 1;
                    }
                }
            }
            local_counts
        })
    })
    .collect();
```

This moves owned `Vec<char>` into each thread. That fixes the lifetime issue.

Let me write the complete file.