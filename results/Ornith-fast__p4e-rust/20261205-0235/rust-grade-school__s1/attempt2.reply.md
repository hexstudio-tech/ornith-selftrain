The error is that `.cloned()` on a `&BTreeSet<String>` yields a `BTreeSet<String>`, not a `Vec<String>`. I need to collect into a `Vec`.

src/lib.rs
```rust
use std::collections::BTreeMap;
use std::collections::BTreeSet;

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
            .map(|students| students.iter().cloned().collect())
            .unwrap_or_default()
    }
}
```