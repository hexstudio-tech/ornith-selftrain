The error occurs because `thread::spawn` requires a `'static' closure, but `chunk` borrows from `input` which only lives inside the function. The fix is to use `std::thread::scope`, which allows spawned threads to borrow local data safely.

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
    // Using `thread::scope` lets the spawned threads borrow `chunk`,
    // which itself borrows from `input`, because the scope guarantees
    // every thread finishes before the function returns.
    let mut result = HashMap::new();
    thread::scope(|scope| {
        let handles: Vec<thread::JoinHandle<HashMap<char, usize>>> = chunks
            .into_iter()
            .map(|chunk| {
                scope.spawn(move || {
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
        for handle in handles {
            let counts = handle.join().expect("worker thread panicked");
            for (ch, count) in counts {
                *result.entry(ch).or_insert(0) += count;
            }
        }
    });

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

**What changed and why:**

- **`thread::scope`** replaces `thread::spawn`. The `E0521` error happened because `thread::spawn`'s closure must be `'static` (owning all data it captures), but `chunk` is a borrowed slice referencing `input`, which doesn't outlive the function.
- `thread::scope` provides `scope.spawn`, which permits closures to borrow from the enclosing function's scope. The scope's contract guarantees all spawned threads complete before `scope` returns, so the borrows are always valid — satisfying the borrow checker without needing to clone or own the input.
- No new dependencies were added; the standard library handles both parallelism and the scoping guarantee.