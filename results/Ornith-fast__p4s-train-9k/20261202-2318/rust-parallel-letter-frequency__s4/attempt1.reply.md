Looking at this task, I need to:
1. Split the input among workers
2. Have each worker count letters in its portion (case-insensitively, only alphabetic chars)
3. Merge the partial results

I'll use `std::thread` for parallelism (no external dependencies needed).

src/lib.rs
```rust
use std::collections::HashMap;
use std::thread;

pub fn frequency(input: &[&str], worker_count: usize) -> HashMap<char, usize> {
    if input.is_empty() {
        return HashMap::new();
    }

    // Clamp the worker count to a sane range: never zero, never more
    // than the number of input texts (otherwise we'd spawn idle workers).
    let worker_count = worker_count.max(1).min(input.len());

    // Split the input into `worker_count` roughly equal chunks.
    let chunk_size = input.len().div_ceil(worker_count);
    let chunks: Vec<&[&str]> = input.chunks(chunk_size).collect();

    // Each worker independently tallies the letters in its chunk.
    let handles: Vec<thread::JoinHandle<HashMap<char, usize>>> = chunks
        .into_iter()
        .map(|chunk| {
            thread::spawn(move || {
                let mut counts = HashMap::new();
                for &text in chunk {
                    for ch in text.chars() {
                        if ch.is_alphabetic() {
                            *counts.entry(ch.to_ascii_lowercase()).or_insert(0) += 1;
                        }
                    }
                }
                counts
            })
        })
        .collect();

    // Merge the per-worker results into a single frequency map.
    let mut result = HashMap::new();
    for handle in handles {
        let counts = handle.join().expect("worker thread panicked");
        for (ch, count) in counts {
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

**How it works:**

- **Edge cases**: Empty input returns an empty map. The worker count is clamped to `[1, input.len()]` so we never divide by zero or spawn idle workers when there's less data than workers.
- **Balanced splitting**: `div_ceil` computes a chunk size that yields approximately `worker_count` chunks, distributing work evenly.
- **Parallel counting**: Each spawned thread counts only alphabetic characters (`is_alphabetic`) and normalizes them to lowercase (`to_ascii_lowercase`), building a local `HashMap`.
- **Merge**: After joining all worker threads, the partial maps are summed into the final result.

Using only the standard library keeps it dependency-free while still achieving genuine parallelism across CPU cores.