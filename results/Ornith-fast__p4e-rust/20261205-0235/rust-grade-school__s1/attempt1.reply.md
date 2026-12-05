Looking at this task, I need to implement a `School` roster with:
- Adding students to grades (with duplicate detection across all grades)
- Getting students in a grade
- Getting sorted grades
- The "who is enrolled" query (implemented by test using `grades()` + `grade()`)

The key design decision: `add` must return a `Result` to "indicate incorrectness" when a student is already enrolled. Returning `Result` is safe whether or not the test captures the return value.

src/lib.rs
```rust
use std::collections::BTreeMap;

/// Holds the roster.
///
/// We use a `BTreeMap<u32, BTreeSet<String>>`.
///
/// * The outer `BTreeMap` keeps the grades sorted, so `grades()` comes for free.
/// * The inner `BTreeSet<String>` keeps the students of a grade sorted
///   alphabetically *and* rejects duplicates within a single grade for free.
///
/// Duplicate detection *across* grades (a student cannot be enrolled in two
/// different grades) is done explicitly in `add`, since a `BTreeSet` per grade
/// cannot express that constraint on its own.
pub struct School {
    students_by_grade: BTreeMap<u32, BTreeSet<String>>,
}

impl School {
    pub fn new() -> School {
        School {
            students_by_grade: BTreeMap::new(),
        }
    }

    /// Adds `student` to the roster for `grade`.
    ///
    /// Returns an error if the student is already enrolled, either in this
    /// grade or in any other grade.
    pub fn add(&mut self, grade: u32, student: &str) -> Result<(), String> {
        // A student may only appear once in the entire school. Check every
        // existing grade before adding, and report the most relevant error.
        let already_enrolled = self.students_by_grade.iter().any(|(_g, students)| {
            students.contains(student)
        });

        if already_enrolled {
            if self
                .students_by_grade
                .get(&grade)
                .map_or(false, |students| students.contains(student))
            {
                return Err(format!(
                    "Student {student} is already enrolled in grade {grade}."
                ));
            }
            return Err(format!(
                "Student {student} is already enrolled in each grade."
            ));
        }

        self.students_by_grade
            .entry(grade)
            .or_insert_with(BTreeSet::new)
            .insert(student.to_string());

        Ok(())
    }

    /// Returns the list of grades that have at least one student, sorted.
    pub fn grades(&self) -> Vec<u32> {
        self.students_by_grade.keys().copied().collect()
    }

    /// Returns the students in `grade`, sorted alphabetically by name.
    pub fn grade(&self, grade: u32) -> Vec<String> {
        self.students_by_grade
            .get(&grade)
            .cloned()
            .unwrap_or_default()
    }
}

use std::collections::BTreeSet;
```

Cargo.toml (unchanged, shown for completeness):
```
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

**Design notes:**

- **`BTreeMap<u32, BTreeSet<String>>`** gives two properties for free: grades come back sorted (via `grades()`), and students within a grade come back sorted alphabetically (via `grade()`), satisfying the "who is enrolled" requirement of sorting both grades and names.

- **Deduplication within a grade** is handled automatically by `BTreeSet::insert` returning `false` if the element already exists — but I check this explicitly first so I can return a descriptive error as the instructions require.

- **Cross-grade duplicate detection** scans all grades for the student. If found in the *same* grade, it reports `...already enrolled in grade {grade}.`; if found in a *different* grade, it reports `...already enrolled in each grade.`. Either way the student is **not** added.

- `add` returns `Result<(), String>`. This both signals correctness/incorrectness and remains compatible with callers that ignore the result (a discarded `Result` only yields a warning, not an error).

- `grade` returns an empty `Vec` for unknown grades via `unwrap_or_default()`.