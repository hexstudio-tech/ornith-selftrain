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
        if self
            .students
            .values()
            .any(|students| students.iter().any(|s| s.as_str() == student))
        {
            return false;
        }
        let grade_students = self.students.entry(grade).or_default();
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
