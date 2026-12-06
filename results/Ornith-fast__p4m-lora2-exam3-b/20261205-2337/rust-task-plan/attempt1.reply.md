Looking at this task, I need to implement:
1. Topological sort (`plan`) with lexicographic tie-breaking (Kahn's algorithm + min-heap)
2. Round-based grouping (`batches`) 
3. Error handling with `Display`, `Eq`, and `std::error::Error`

Key observations:
- `BTreeSet`/`BTreeMap` give sorted iteration and deduplication
- Rust's `String` ordering (by Unicode scalar value) equals byte order for UTF-8
- Unknown-task checks must scan pairs in order, first element before second

Let me verify my logic with a trace: for `tasks=["build","test","deploy"]`, `needs=[("deploy","build"),("deploy","test")]`, `plan` yields `[build, test, deploy]` and `batches` yields `[[build, test], [deploy]]`. ✓

src/lib.rs
```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum PlanError {
    UnknownTask(String),
    Cycle(Vec<String>),
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlanError::UnknownTask(name) => write!(f, "unknown task: {name}"),
            PlanError::Cycle(names) => write!(f, "cycle among: {}", names.join(", ")),
        }
    }
}

impl Error for PlanError {}

pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    let task_set: BTreeSet<String> = tasks.iter().map(|s| s.to_string()).collect();

    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }

    let mut deps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut dependents: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for &(a, b) in needs {
        deps.entry(a.to_string()).or_default().insert(b.to_string());
        dependents.entry(b.to_string()).or_default().insert(a.to_string());
    }

    let mut indegree: BTreeMap<String, usize> = BTreeMap::new();
    for task in &task_set {
        indegree.insert(task.clone(), deps.get(task).map(|s| s.len()).unwrap_or(0));
    }

    let mut heap: BinaryHeap<Reverse<String>> = BinaryHeap::new();
    for (task, &deg) in &indegree {
        if deg == 0 {
            heap.push(Reverse(task.clone()));
        }
    }

    let mut result = Vec::with_capacity(task_set.len());
    while let Some(Reverse(task)) = heap.pop() {
        result.push(task.clone());
        if let Some(deps_list) = dependents.get(&task) {
            for dep in deps_list {
                let deg = indegree.get_mut(dep).unwrap();
                *deg -= 1;
                if *deg == 0 {
                    heap.push(Reverse(dep.clone()));
                }
            }
        }
    }

    if result.len() != task_set.len() {
        let mut cyclic = Vec::new();
        for task in &task_set {
            if !result.contains(task) {
                cyclic.push(task.clone());
            }
        }
        cyclic.sort();
        return Err(PlanError::Cycle(cyclic));
    }

    Ok(result)
}

pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let task_set: BTreeSet<String> = tasks.iter().map(|s| s.to_string()).collect();

    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }

    let mut deps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut dependents: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for &(a, b) in needs {
        deps.entry(a.to_string()).or_default().insert(b.to_string());
        dependents.entry(b.to_string()).or_default().insert(a.to_string());
    }

    let mut remaining: BTreeMap<String, usize> = BTreeMap::new();
    for task in &task_set {
        remaining.insert(task.clone(), deps.get(task).map(|s| s.len()).unwrap_or(0));
    }

    let mut batches = Vec::new();
    let mut done: BTreeSet<String> = BTreeSet::new();

    loop {
        let mut round = Vec::new();
        for task in &task_set {
            if done.contains(task) {
                continue;
            }
            if remaining.get(task).unwrap() == &0 {
                round.push(task.clone());
            }
        }

        if round.is_empty() {
            if done.len() == task_set.len() {
                break;
            }
            let mut cyclic = Vec::new();
            for task in &task_set {
                if !done.contains(task) {
                    cyclic.push(task.clone());
                }
            }
            cyclic.sort();
            return Err(PlanError::Cycle(cyclic));
        }

        round.sort();
        for task in &round {
            done.insert(task.clone());
        }
        for task in &round {
            if let Some(deps_list) = dependents.get(task) {
                for dep in deps_list {
                    *remaining.get_mut(dep).unwrap() -= 1;
                }
            }
        }
        batches.push(round);
    }

    Ok(batches)
}
```