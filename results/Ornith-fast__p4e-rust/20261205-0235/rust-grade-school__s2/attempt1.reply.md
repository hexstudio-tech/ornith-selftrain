Looking at this task, I need to implement a `School` struct that tracks students by grade. Key requirements:
- Prevent adding the same student twice (return a result indicating correctness)
- Keep students sorted alphabetically within a grade
- Keep grades sorted numerically
- `grades()` returns sorted grades, `grade()` returns sorted students

I'll use a `BTreeMap<u32, Vec<String>>` which automatically keeps grades sorted, and I'll sort student names on insertion. The `add` method needs to return `bool` to "indicate that this is incorrect" when a duplicate is attempted.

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

    pub fn add(&mut self, grade: u32, student: &str) -> bool {
        let grade_students = self.students.entry(grade).or_default();
        if grade_students.iter().any(|s| s.as_str() == student) {
            return false;
        }
        grade_students.push(student.to_string());
        grade_students.sort();
        true
    }

    pub fn grades(&self) -> Vec<u32> {
        self.students.keys().copied().collect()
    }

    // If `grade` returned a reference, `School` would be forced to keep a `Vec<String>`
    // internally to lend out. By returning an owned vector of owned `String`s instead,
    // the internal structure can be completely arbitrary. The tradeoff is that some data
    // must be copied each time `grade` is called.
    pub fn grade(&self, grade: u32) -> Vec<String> {
        self.students.get(&grade).cloned().unwrap_or_default()
    }
}
```

Cargo.toml doesn't need any changes, so I'm leaving it as-is.