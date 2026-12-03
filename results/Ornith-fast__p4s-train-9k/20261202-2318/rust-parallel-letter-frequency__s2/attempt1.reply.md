Looking at this task, I need to implement parallel letter frequency counting using `std::thread` (no external dependencies needed).

Key considerations:
- Count letters case-insensitively, ignoring non-letters (including Unicode)
- Split work across `worker_count` threads
- Handle edge cases: empty input, `worker_count == 0`, and a single large string (must split by characters, not just strings, so a single big string still gets parallelized)

Here's my solution:

src/lib.rs
```rust
use std::collections::HashMap;
use std::thread;

pub fn frequency(input: &[&str], worker_count: usize) -> HashMap<char, usize> {
    let mut result: HashMap<char, usize> = HashMap::new();

    // Nothing to do for empty input or a disabled worker pool.
    if input.is_empty() || worker_count == 0 {
        return result;
    }

    // Flatten every line into a single stream of characters so that work is
    // divided evenly even when the input is a single very long string.
    let all_chars: Vec<char> = input.iter().flat_map(|line| line.chars()).collect();

    if all_chars.is_empty() {
        return result;
    }

    // Split the characters into roughly equal chunks, one per worker.
    let chunk_size = (all_chars.len() + worker_count - 1) / worker_count;
    let chunks: Vec<&[char]> = all_chars.chunks(chunk_size).collect();

    // Spawn one worker thread per chunk; each counts letters independently.
    let handles: Vec<thread::JoinHandle<HashMap<char, usize>>> = chunks
        .into_iter()
        .map(|chunk| {
            thread::spawn(move || {
                let mut local_counts: HashMap<char, usize> = HashMap::new();
                for ch in chunk {
                    if ch.is_alphabetic() {
                        // `to_lowercase` handles multi-char Unicode mappings.
                        for lower in ch.to_lowercase() {
                            *local_counts.entry(lower).or_insert(0) += 1;
                        }
                    }
                }
                local_counts
            })
        })
        .collect();

    // Merge the partial results produced by each worker.
    for handle in handles {
        let local_counts = handle.join().expect("worker thread panicked");
        for (ch, count) in local_counts {
            *result.entry(ch).or_insert(0) += count;
        }
    }

    result
}
```

Cargo.toml
```toml
[package]
name = "parallel_letter_frequency"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```

How this works:
- **Work division**: All characters are flattened and split into `worker_count` contiguous chunks, so even a single huge string is distributed across threads (a naive split-by-string approach would leave a single big string on one worker).
- **Parallel counting**: Each thread builds its own `HashMap` (no locking needed), counting only alphabetic characters in lowercase.
- **Combining**: Results are joined and merged into the final map.

Using only the standard library keeps it dependency-free and portable across toolchains.