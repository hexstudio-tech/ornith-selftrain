The error is clear: `.cloned()` on a `&BTreeSet<String>` returns a `BTreeSet<String>`, not a `Vec<String>`. I need to convert to a Vec. Let me use `.cloned().collect::<Vec<_>>()` or just `.iter().cloned().collect()`.

Let me fix the `grade` function.