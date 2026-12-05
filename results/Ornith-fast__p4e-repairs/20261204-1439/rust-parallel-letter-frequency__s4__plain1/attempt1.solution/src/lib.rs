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
        // `scope.spawn` yields `ScopedJoinHandle`, hence the inferred type.
        let handles: Vec<_> = chunks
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
