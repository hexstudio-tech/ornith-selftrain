Looking at this task, I need to implement a topological sort (`plan`) with lexicographic tie-breaking and a level-based grouping (`batches`), with proper error handling.

Key design decisions:
- Use `BTreeSet`/`BTreeMap` for automatic deduplication and byte-order ordering (Rust's `String` ordering is byte-lexicographic).
- Kahn's algorithm with a min-heap (`BinaryHeap<Reverse<String>>`) for `plan`, and round-by-round processing for `batches`.
- The "can never be done" set (for cycles) is computed as the tasks left after Kahn's algorithm.

src/lib.rs
```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    UnknownTask(String),
    Cycle(Vec<String>),
}

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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
    let task_set: BTreeSet<String> = tasks.iter().copied().map(|s| s.to_string()).collect();

    // Error 1: unknown task, checked pair by pair, first name before second.
    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }

    // needs_of[a] = set of tasks that `a` needs (its prerequisites)
    // adj[b]     = set of tasks that need `b` (out-edges, b must precede them)
    let mut needs_of: BTreeMap<String, BTreeSet<String>> =
        task_set.iter().map(|t| (t.clone(), BTreeSet::new())).collect();
    let mut adj: BTreeMap<String, BTreeSet<String>> =
        task_set.iter().map(|t| (t.clone(), BTreeSet::new())).collect();

    for &(a, b) in needs {
        needs_of.get_mut(a).unwrap().insert(b.to_string());
        adj.get_mut(b).unwrap().insert(a.to_string());
    }

    Ok((task_set, needs_of, adj))
}

pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    let (task_set, needs_of, adj) = build_graph(tasks, needs)?;

    let mut indegree: BTreeMap<String, usize> = BTreeMap::new();
    for t in &task_set {
        indegree.insert(t.clone(), needs_of[t].len());
    }

    // Kahn's algorithm with a min-heap so the smallest available name comes first.
    let mut heap: BinaryHeap<Reverse<String>> = BinaryHeap::new();
    for t in &task_set {
        if indegree[t] == 0 {
            heap.push(Reverse(t.clone()));
        }
    }

    let mut result: Vec<String> = Vec::new();
    while let Some(Reverse(node)) = heap.pop() {
        result.push(node.clone());
        if let Some(successors) = adj.get(&node) {
            for s in successors {
                let d = indegree.get_mut(s).unwrap();
                *d -= 1;
                if *d == 0 {
                    heap.push(Reverse(s.clone()));
                }
            }
        }
    }

    if result.len() != task_set.len() {
        let mut cycle_names: Vec<String> =
            task_set.iter().cloned().filter(|t| !result.contains(t)).collect();
        cycle_names.sort();
        return Err(PlanError::Cycle(cycle_names));
    }

    Ok(result)
}

pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let (task_set, needs_of, adj) = build_graph(tasks, needs)?;

    let mut indegree: BTreeMap<String, usize> = BTreeMap::new();
    for t in &task_set {
        indegree.insert(t.clone(), needs_of[t].len());
    }

    let mut rounds: Vec<Vec<String>> = Vec::new();
    let mut done: BTreeSet<String> = BTreeSet::new();

    while done.len() < task_set.len() {
        // Every unfinished task whose needs are all already done.
        let mut round: Vec<String> = task_set
            .iter()
            .cloned()
            .filter(|t| !done.contains(t) && indegree[t] == 0)
            .collect();

        if round.is_empty() {
            // Remaining tasks can never be done -> cycle.
            let mut cycle_names: Vec<String> =
                task_set.iter().cloned().filter(|t| !done.contains(t)).collect();
            cycle_names.sort();
            return Err(PlanError::Cycle(cycle_names));
        }

        round.sort();
        for t in &round {
            done.insert(t.clone());
        }
        rounds.push(round);

        for t in &round {
            if let Some(successors) = adj.get(t) {
                for s in successors {
                    let d = indegree.get_mut(s).unwrap();
                    *d -= 1;
                }
            }
        }
    }

    Ok(rounds)
}
```