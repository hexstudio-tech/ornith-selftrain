Looking at this task, I need to:
1. Add `Display` and `std::error::Error` impls to `PlanError`
2. Implement a shared graph builder with validation
3. Implement `plan` using Kahn's algorithm with a min-heap (lexicographic tie-break)
4. Implement `batches` using round-based topological levels

Let me trace through the key details: error checking order (UnknownTask before Cycle, pairs checked in order, first name before second), deduplication via sets, self-loops creating cycles, and byte-order string comparison.

src/lib.rs
```rust
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    UnknownTask(String),
    Cycle(Vec<String>),
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlanError::UnknownTask(name) => write!(f, "unknown task: {}", name),
            PlanError::Cycle(names) => write!(f, "cycle among: {}", names.join(", ")),
        }
    }
}

impl std::error::Error for PlanError {}

fn build_graph(
    tasks: &[&str],
    needs: &[(&str, &str)],
) -> Result<
    (
        BTreeSet<String>,
        BTreeMap<String, BTreeSet<String>>,
        BTreeMap<String, BTreeSet<String>>,
    ),
    PlanError,
> {
    let task_set: BTreeSet<String> = tasks.iter().map(|s| s.to_string()).collect();

    // needs_map[a] = set of tasks that `a` needs
    let mut needs_map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // needed_by[b] = set of tasks that need `b`
    let mut needed_by: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
        needs_map.entry(a.to_string()).or_default().insert(b.to_string());
        needed_by.entry(b.to_string()).or_default().insert(a.to_string());
    }

    // Ensure every task appears in the maps even if it has no needs/dependents.
    for t in &task_set {
        needs_map.entry(t.clone()).or_default();
        needed_by.entry(t.clone()).or_default();
    }

    Ok((task_set, needs_map, needed_by))
}

pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    let (task_set, needs_map, needed_by) = build_graph(tasks, needs)?;

    // Number of unfinished needs for each task.
    let mut remaining: BTreeMap<String, usize> = BTreeMap::new();
    for t in &task_set {
        remaining.insert(t.clone(), needs_map[t].len());
    }

    // Min-heap (by byte order) of tasks whose needs are all satisfied.
    let mut heap: BinaryHeap<Reverse<String>> = BinaryHeap::new();
    for t in &task_set {
        if remaining[t] == 0 {
            heap.push(Reverse(t.clone()));
        }
    }

    let mut result = Vec::with_capacity(task_set.len());
    while let Some(Reverse(a)) = heap.pop() {
        result.push(a.clone());
        let succs: Vec<String> = needed_by[&a].iter().cloned().collect();
        for c in succs {
            let r = remaining.get_mut(&c).unwrap();
            *r -= 1;
            if *r == 0 {
                heap.push(Reverse(c));
            }
        }
    }

    if result.len() != task_set.len() {
        let mut cycle_names: Vec<String> = task_set
            .iter()
            .filter(|t| !result.contains(t))
            .cloned()
            .collect();
        cycle_names.sort();
        return Err(PlanError::Cycle(cycle_names));
    }

    Ok(result)
}

pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let (task_set, needs_map, needed_by) = build_graph(tasks, needs)?;

    let mut remaining: BTreeMap<String, usize> = BTreeMap::new();
    for t in &task_set {
        remaining.insert(t.clone(), needs_map[t].len());
    }

    let mut batches: Vec<Vec<String>> = Vec::new();
    let mut done_set: BTreeSet<String> = BTreeSet::new();

    let mut current: Vec<String> = task_set
        .iter()
        .filter(|t| remaining[t] == 0)
        .cloned()
        .collect();
    current.sort();

    while !current.is_empty() {
        batches.push(current.clone());
        for a in &current {
            done_set.insert(a.clone());
        }
        let mut next: Vec<String> = Vec::new();
        for a in &current {
            for c in &needed_by[a] {
                let r = remaining.get_mut(c).unwrap();
                *r -= 1;
                if *r == 0 {
                    next.push(c.clone());
                }
            }
        }
        next.sort();
        current = next;
    }

    if done_set.len() != task_set.len() {
        let mut cycle_names: Vec<String> = task_set
            .iter()
            .filter(|t| !done_set.contains(t))
            .cloned()
            .collect();
        cycle_names.sort();
        return Err(PlanError::Cycle(cycle_names));
    }

    Ok(batches)
}
```