Looking at this task, I need to:
1. Make `PlanError` a standard error (derive `PartialEq`/`Eq`, impl `Display` + `Error`)
2. Build a dependency graph, validate tasks, then run Kahn's algorithm (with a min-heap for `plan`, layered for `batches`)
3. Detect cycles as all tasks that can never be done (in-degree never reaches 0)

Let me write the implementation.

src/lib.rs
```rust
use std::cmp::Reverse;
use std::collections::{BinaryHeap, BTreeMap, BTreeSet};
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
            PlanError::UnknownTask(name) => write!(f, "unknown task: {}", name),
            PlanError::Cycle(names) => write!(f, "cycle among: {}", names.join(", ")),
        }
    }
}

impl Error for PlanError {}

/// Build the dependency graph, returning the task set, the outstanding-need
/// count per task (`deps`), and the reverse adjacency (`dependents`).
fn build_graph<'a, 'b>(
    tasks: &'b [&'a str],
    needs: &'b [(&'a str, &'a str)],
) -> Result<
    (
        BTreeSet<&'a str>,
        BTreeMap<&'a str, usize>,
        BTreeMap<&'a str, Vec<&'a str>>,
    ),
    PlanError,
> {
    let task_set: BTreeSet<&'a str> = tasks.iter().copied().collect();

    // 1. Unknown task check, in order; first name of a pair before the second.
    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }

    // A pair listed twice counts once.
    let need_set: BTreeSet<(&'a str, &'a str)> = needs.iter().copied().collect();

    let mut deps: BTreeMap<&'a str, usize> =
        task_set.iter().copied().map(|t| (t, 0)).collect();
    let mut dependents: BTreeMap<&'a str, Vec<&'a str>> = BTreeMap::new();
    for &(a, b) in &need_set {
        *deps.get(&a).unwrap() += 1;
        dependents.entry(b).or_default().push(a);
    }

    Ok((task_set, deps, dependents))
}

fn cycle_error(task_set: &BTreeSet<&str>, deps: &BTreeMap<&str, usize>) -> PlanError {
    let mut names: Vec<String> = task_set
        .iter()
        .filter(|&&t| deps[t] != 0)
        .map(|&t| t.to_string())
        .collect();
    names.sort();
    PlanError::Cycle(names)
}

pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    let (task_set, deps, dependents) = build_graph(tasks, needs)?;

    // Kahn's algorithm, always picking the smallest available name (byte order).
    let mut heap: BinaryHeap<Reverse<&str>> = BinaryHeap::new();
    for &t in task_set.iter() {
        if deps[&t] == 0 {
            heap.push(Reverse(t));
        }
    }

    let mut result = Vec::with_capacity(task_set.len());
    while let Some(Reverse(t)) = heap.pop() {
        result.push(t.to_string());
        for &dep in dependents.get(&t).unwrap_or(&[]) {
            *deps.get_mut(&dep).unwrap() -= 1;
            if *deps.get(&dep).unwrap() == 0 {
                heap.push(Reverse(dep));
            }
        }
    }

    if result.len() != task_set.len() {
        return Err(cycle_error(&task_set, &deps));
    }

    Ok(result)
}

pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let (task_set, deps, dependents) = build_graph(tasks, needs)?;

    // Layered Kahn's algorithm: each round is the set of tasks whose needs
    // are all satisfied by earlier rounds.
    let mut current: Vec<&str> = task_set
        .iter()
        .copied()
        .filter(|&&t| deps[t] == 0)
        .collect();
    current.sort();

    let mut batches = Vec::new();
    let mut processed = 0usize;

    while !current.is_empty() {
        let mut next: Vec<&str> = Vec::new();
        for &t in &current {
            processed += 1;
            for &dep in dependents.get(&t).unwrap_or(&[]) {
                *deps.get_mut(&dep).unwrap() -= 1;
                if *deps.get(&dep).unwrap() == 0 {
                    next.push(dep);
                }
            }
        }
        next.sort();
        batches.push(next.iter().map(|&s| s.to_string()).collect::<Vec<_>>());
        current = next;
    }

    if processed != task_set.len() {
        return Err(cycle_error(&task_set, &deps));
    }

    Ok(batches)
}
```