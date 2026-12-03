The error occurs because `thread::spawn` requires a `'static` lifetime, but my threads borrowed `all_chars` which gets dropped at the end of the function. I need to give each thread ownership of its own data instead of a reference.

The fix: convert the borrowed chunks into owned `Vec<char>` so they can be moved into the threads.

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
    // Take ownership of each chunk so it can be moved into a thread (threads
    // require `'static` data, so borrowed slices would not work here).
    let chunks: Vec<Vec<char>> = all_chars.chunks(chunk_size).map(|c| c.to_vec()).collect();

    // Spawn one worker thread per chunk; each counts letters independently.
    let handles: Vec<thread::JoinHandle<HashMap<char, usize>>> = chunks
        .into_iter()
        .map(|chunk| {
            thread::spawn(move || {
                let mut local_counts: HashMap<char, usize> = HashMap::new();
                for ch in &chunk {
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