Looking at this task, I need to implement a `School` roster with:
- Adding students to grades (with duplicate detection returning an error)
- Getting students in a grade
- Getting all grades
- Getting a full sorted roster

Since the task requires indicating errors when a student is added more than once, `add` must return a `Result`, and a `roster()` method is needed for the full sorted list. I'll use a `BTreeMap` so grades stay naturally ordered.

src/lib.rs
```rust
use std::collections::BTreeMap;

pub struct School {
    students: BTreeMap<u32, Vec<String>>,
}

impl School {
    pub fn new() -> School {
        School {
            students: BTreeMap::new(),
        }
    }

    pub fn add(&mut self, grade: u32, student: &str) -> Result<(), &'static str> {
        // A student cannot be enrolled in more than one grade / added more than once.
        for enrolled in self.students.values() {
            if enrolled.iter().any(|s| s == student) {
                return Err("student already enrolled");
            }
        }

        self.students.entry(grade).or_default().push(student.to_string());
        Ok(())
    }

    pub fn grades(&self) -> Vec<u32> {
        self.students.keys().cloned().collect()
    }

    // If `grade` returned a reference, `School` would be forced to keep a `Vec<String>`
    // internally to lend out. By returning an owned vector of owned `String`s instead,
    // the internal structure can be completely arbitrary. The tradeoff is that some data
    // must be copied each time `grade` is called.
    pub fn grade(&self, grade: u32) -> Vec<String> {
        let mut students = self.students.get(&grade).cloned().unwrap_or_default();
        students.sort();
        students
    }

    pub fn roster(&self) -> Vec<String> {
        let mut result = Vec::new();
        // `BTreeMap` iterates keys in ascending order, so grades come out sorted.
        for students in self.students.values() {
            let mut sorted = students.clone();
            sorted.sort();
            result.extend(sorted);
        }
        result
    }
}
```

Cargo.toml
```toml
[package]
name = "grade_school"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]

[lints.clippy]
new_without_default = "allow"
```