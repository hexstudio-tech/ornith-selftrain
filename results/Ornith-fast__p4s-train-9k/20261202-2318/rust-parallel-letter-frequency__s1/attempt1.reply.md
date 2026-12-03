Looking at this task, I need to:
1. Split the input into chunks and process them in parallel using threads
2. Count only alphabetic letters, normalizing to lowercase (handling Unicode case folding)
3. Merge the per-worker results

I'll use `thread::scope` which allows scoped threads to safely borrow from the enclosing scope (avoiding `'static` lifetime issues).

src/lib.rs
```rust
use std::collections::HashMap;
use std::thread;

pub fn frequency(input: &[&str], worker_count: usize) -> HashMap<char, usize> {
    if input.is_empty() {
        return HashMap::new();
    }

    // Guard against zero workers and avoid spawning more workers than chunks.
    let worker_count = worker_count.max(1).min(input.len());
    let chunk_size = (input.len() + worker_count - 1) / worker_count;

    let mut result: HashMap<char, usize> = HashMap::new();

    thread::scope(|scope| {
        let mut handles = Vec::with_capacity(worker_count);

        for chunk in input.chunks(chunk_size) {
            handles.push(scope.spawn(move || {
                let mut local_map: HashMap<char, usize> = HashMap::new();
                for text in chunk {
                    for c in text.chars() {
                        if c.is_alphabetic() {
                            // Fold to lowercase (handles Unicode case folding).
                            let mut lower = c.to_lowercase();
                            if let Some(first) = lower.next() {
                                *local_map.entry(first).or_insert(0) += 1;
                            }
                        }
                    }
                }
                local_map
            }));
        }

        for handle in handles {
            let local_map = handle
                .join()
                .expect("worker thread panicked");
            for (c, count) in local_map {
                *result.entry(c).or_insert(0) += count;
            }
        }
    });

    result
}
```