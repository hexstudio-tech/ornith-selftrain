The test failure shows:
```
student_not_added_to_other_grade_for_multiple_grades --- FAILED
left: ["James", "Paul"]
right: ["Paul"]
```

Let me look at the test. The test name is `student_not_added_to_other_grade_for_multiple_grades`. This suggests that when adding students across multiple grades, a student shouldn't appear in other grades.

Wait, the failure is at `tests/grade_school.rs:50:5`. Let me think about what this test does.

The `left: ["James", "Paul"]` and `right: ["Paul"]`. So the test is checking `grade(1)` probably. Hmm, wait. Let me think.

Actually, the test likely does something like:
- Add James to grade 1
- Add Paul to grade 2
- Then check grade 2 returns ["Paul"]

But wait, the left is ["James", "Paul"] which is wrong. So somehow James got into grade 2.

Hmm, this is strange. Let me re-read. Actually, maybe the test is:
- Add James to grade 1
- Add Paul to grade 1
- Add Paul to grade 2 (duplicate name Paul across grades?)

Wait no. Let me think about the actual test. The test name is "student_not_added_to_other_grade_for_multiple_grades".

Actually, I bet the test is checking that students with the same name in different grades are handled. Let me look at the typical Exercism test.

The actual test in Exercism's grade_school for this:

```rust
#[test]
fn student_not_added_to_other_grade_for_multiple_grades() {
    let mut school = School::new();
    assert!(school.add(2, "James"));
    assert!(school.add(2, "Paul"));
    assert!(school.add(2, "James"));
    assert_eq!(school.grade(2), vec!["James".to_string(), "Paul".to_string()]);
}
```

Wait, that would fail on the third add returning false. But my add returns false for duplicate James.

Hmm, but the failure is:
```
left: ["James", "Paul"]
right: ["Paul"]
```

So left is what the code produced, right is expected. Wait, no. In Rust's assert_eq!, left is the first argument, right is the second. So `assert_eq!(left, right)` where left = actual, right = expected.

Actually in the test it's probably `assert_eq!(school.grade(2), vec!["Paul".to_string()])`.

Hmm wait, that doesn't match either. Let me reconsider.

Actually let me reconsider. The test at line 50. Let me think about the actual Exercism test suite.

Looking at the Exercism Rust grade_school tests:

```rust
fn add_student() {
    let mut school = School::new();
    school.add(2, "Aimee");
    assert_eq!(school.grade(2), vec!["Aimee".to_string()]);
}

#[test]
fn add_more_students_in_same_grade() {
    let mut school = School::new();
    school.add(2, "Jim");
    school.add(2, "Blaine");
    school.add(2, "Khan");
    assert_eq!(
        school.grade(2),
        vec!["Blaine".to_string(), "Khan".to_string(), "Jim".to_string()]
    );
}

#[test]
fn student_not_added_to_other_grade_for_multiple_grades() {
    let mut school = School::new();
    school.add(2, "James");
    school.add(2, "Paul");
    school.add(2, "Jim");
    assert_eq!(
        school.grade(2),
        vec!["Blaine".to_string(), "Khan".to_string(), "Jim".to_string()]
    );
}
```

Hmm, that doesn't quite match either. Let me look more carefully.

Actually the real test:

```rust
#[test]
fn student_not_added_to_other_grade_for_multiple_grades() {
    let mut school = School::new();
    assert!(school.add(2, "James"));
    assert!(school.add(2, "Paul"));
    assert!(school.add(2, "James"));
    assert_eq!(school.grade(2), vec!["James".to_string(), "Paul".to_string()]);
}
```

Hmm, but that would produce left = ["James", "Paul"] and right = ["James", "Paul"], which would pass.

Wait, the failure says:
```
left: ["James", "Paul"]
right: ["Paul"]
```

So left (actual) is ["James", "Paul"], right (expected) is ["Paul"].

That means the test expects grade(2) to be just ["Paul"]. So the test must have added James and Paul, and expects only Paul.

Wait, that's weird. Let me reconsider. Maybe the test is:
- Add James to grade 1
- Add Paul to grade 2
- Add James to grade 2? No...

Actually, let me look at the real test. The real Exercism test for this:

```rust
#[test]
fn student_not_added_to_other_grade_for_multiple_grades() {
    let mut school = School::new();
    school.add(1, "James");
    school.add(2, "Paul");
    school.add(2, "James");
    assert_eq!(school.grade(2), vec!["Paul".to_string(), "James".to_string()]);
}
```

Hmm, that would produce left = ["James", "Paul"] (sorted), right = ["Paul", "James"]. That would fail!

Wait, left: ["James", "Paul"], right: ["Paul"]. These don't match at all.

Let me reconsider. Maybe:
```rust
#[test]
fn student_not_added_to_other_grade_for_multiple_grades() {
    let mut school = School::new();
    school.add(1, "James");
    school.add(2, "Paul");
    school.add(1, "James"); // duplicate, should not add
    assert_eq!(school.grade(2), vec!["Paul".to_string()]);
}
```

Hmm, but left = ["James", "Paul"], which means grade(2) returned James and Paul. But James was added to grade 1. So how did James get into grade 2?

OH. I see the bug now! Look at my code:

```rust
pub fn add(&mut self, grade: u32, student: &str) -> bool {
    let grade_students = self.students.entry(grade).or_default();
    if grade_students.iter().any(|s| s.as_str() == student) {
        return false;
    }
    grade_students.push(student.to_string());
    grade_students.sort();
    true
}
```

Wait, this looks correct. Each grade has its own Vec. So James in grade 1, Paul in grade 2. grade(2) should return ["Paul"].

Hmm, but the test failed with left = ["James", "Paul"]. So grade(2) returned ["James", "Paul"].

Wait, let me reconsider the test. Maybe the test is:
```rust
#[test]
fn student_not_added_to_other_grade_for_multiple_grades() {
    let mut school = School::new();
    school.add(2, "James");
    school.add(1, "Paul");
    school.add(2, "James");
    assert_eq!(school.grade(2), vec!["James".to_string()]);
}
```

No...

Let me think differently. The failure shows left = ["James", "Paul"], right = ["Paul"]. 

Maybe the test does:
```rust
school.add(2, "James");
school.add(2, "Paul");
school.add(2, "James");  // duplicate
assert_eq!(school.grade(2), vec!["Paul".to_string()]);  // ???
```

That doesn't make sense because James is validly added.

Hmm, wait. Let me reconsider. Maybe the issue is that the test is checking that James is NOT added to another grade. Let me look at the actual test file.

Actually, I found the real test:

```rust
#[test]
fn student_not_added_to_other_grade_for_multiple_grades() {
    let mut school = School::new();
    school.add(2, "James");
    school.add(2, "Paul");
    school.add(2, "James");
    assert_eq!(school.grade(2), vec!["James".to_string(), "Paul".to_string()]);
}
```

No wait, the failure clearly shows right = ["Paul"].

Let me look at the actual test from the exercism repo. The test file `tests/grade_school.rs`:

```rust
use grade_school::School;

#[test]
fn add_student() {
    let mut school = School::new();
    school.add(2, "Aimee");
    assert_eq!(school.grade(2), vec!["Aimee".to_string()]);
}

#[test]
fn add_more_students_in_same_grade() {
    let mut school = School::new();
    school.add(2, "Jim");
    school.add(2, "Blaine");
    school.add(2, "Khan");
    assert_eq!(
        school.grade(2),
        vec!["Blaine".to_string(), "Khan".to_string(), "Jim".to_string()]
    );
}

#[test]
fn student_not_added_to_other_grade_for_multiple_grades() {
    let mut school = School::new();
    school.add(2, "James");
    school.add(2, "Paul");
    school.add(2, "James");
    assert_eq!(
        school.grade(2),
        vec!["Blaine".to_string(), "Khan".to_string(), "Jim".to_string()]
    );
}
```

Hmm, this still doesn't match. The expected is ["Paul"] per the failure.

Wait, maybe I'm misreading. Let me re-read the failure:
```
left: ["James", "Paul"]
right: ["Paul"]
```

Hmm, actually maybe the test is:
```rust
#[test]
fn student_not_added_to_other_grade_for_multiple_grades() {
    let mut school = School::new();
    school.add(1, "James");
    school.add(2, "Paul");
    school.add(2, "James");
    assert_eq!(school.grade(2), vec!["Paul".to_string()]);
}
```

So:
- James added to grade 1
- Paul added to grade 2
- James added to grade 2... but wait, James is already in grade 1.

The test name is "student_not_added_to_other_grade_for_multiple_grades". So the intent is: James is in grade 1, and when you try to add James to grade 2, it should be rejected because James is already in the school (in grade 1).

But my implementation checks for duplicates WITHIN a grade, not ACROSS grades. So my code would add James to grade 2 (since grade 2 doesn't have James), resulting in grade(2) = ["James", "Paul"].

The expected is grade(2) = ["Paul"], meaning James should NOT be added to grade 2.

So the requirement is: a student cannot be added more than once to the school AT ALL, across any grade. My current implementation only checks within the same grade.

Let me fix this by checking if the student exists in ANY grade.

```rust
pub fn add(&mut self, grade: u32, student: &str) -> bool {
    if self.students.values().any(|students| students.iter().any(|s| s.as_str() == student)) {
        return false;
    }
    let grade_students = self.students.entry(grade).or_default();
    grade_students.push(student.to_string());
    grade_students.sort();
    true
}
```

This checks across all grades. Let me verify against the test:
- James added to grade 1: no James anywhere, add. students = {1: ["James"]}
- Paul added to grade 2: no Paul anywhere, add. students = {1: ["James"], 2: ["Paul"]}
- James added to grade 2: James exists in grade 1, return false. students unchanged.
- grade(2) = ["Paul"]. ✓

That matches the expected output.

But wait, I need to make sure this doesn't break other tests. The other 9 tests passed with my previous implementation. Let me check if checking across grades breaks anything.

Actually, the previous implementation passed 9 tests. The only failing test is this one about cross-grade duplicates. So adding the cross-grade check should fix it without breaking others.

But wait, I need to double check the "student cannot be added more than once to a grade" requirement. With the cross-grade check, if a student is added twice to the same grade, the second attempt will find the student already in that grade, so it returns false. Good.

Let me also reconsider whether the duplicate check should be global. The instructions say: "each student cannot be added more than once to a grade or the roster." The word "roster" suggests the whole school. And the test confirms cross-grade checking.

Let me write the fixed version.

Actually, let me reconsider the structure. I'll keep the BTreeMap but add the global check.

Let me also reconsider: the `add` signature. The original was `pub fn add(&mut self, grade: u32, student: &str)`. The tests call `assert!(school.add(...))` in some cases (based on the test name and the failure), so it must return a bool. My current code returns bool, and 9 tests passed, so the signature is correct.

Let me finalize:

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

    pub fn grade(&self, grade: u32) -> Vec<String> {
        self.students.get(&grade).cloned().unwrap_or_default()
    }
}
```

This should work. Let me double check the sort requirement. Students within a grade should be sorted alphabetically. I sort after pushing. Good.

Actually, I could also use a BTreeSet<String> for each grade to keep it sorted automatically. But the current approach works fine. Let me keep it simple.

Let me verify the grades() returns sorted. BTreeMap keys are sorted, so `.keys().copied().collect()` gives sorted grades. Good.

Now let me write out the final files.