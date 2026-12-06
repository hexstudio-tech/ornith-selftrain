Looking at this task, I need to implement:
1. `plan` - topological sort (Kahn's algorithm) with lexicographic tie-breaking
2. `batches` - level-by-level topological grouping
3. Error validation for unknown tasks (in order) and cycles

Let me write the complete implementation.

src/lib.rs
```rust
use std::collections::{BTreeSet, HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    UnknownTask(String),
    Cycle(Vec<String>),
}

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlanError::UnknownTask(name) => write!(f, "unknown task: {}", name),
            PlanError::Cycle(names) => {
                let joined = names.join(", ");
                write!(f, "cycle among: {}", joined)
            }
        }
    }
}

impl std::error::Error for PlanError {}

pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    // Deduplicate tasks (order doesn't matter for the output; it's sorted by the algorithm).
    let task_set: BTreeSet<&str> = tasks.iter().copied().collect();

    // 1. Unknown task check: pairs checked in order, first name before second.
    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }

    // Build the dependency graph, deduplicating needs ("a needs b").
    let mut needs_of: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut dependents: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut seen: HashSet<(&str, &str)> = HashSet::new();
    for &(a, b) in needs {
        if seen.insert((a, b)) {
            needs_of.entry(a).or_default().insert(b);
            dependents.entry(b).or_default().insert(a);
        }
    }

    // Kahn's algorithm with lexicographic tie-breaking (smallest name first).
    let mut indegree: HashMap<&str, usize> = HashMap::new();
    for &t in &task_set {
        indegree.insert(t, needs_of.get(t).map(|s| s.len()).unwrap_or(0));
    }

    let mut ready: BTreeSet<&str> = BTreeSet::new();
    for &t in &task_set {
        if indegree[t] == 0 {
            ready.insert(t);
        }
    }

    let mut result: Vec<String> = Vec::new();
    while let Some(t) = ready.pop_first() {
        result.push(t.to_string());
        let mut to_process: Vec<&str> = dependents
            .get(t)
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default();
        for d in to_process {
            let deg = indegree.get_mut(d).unwrap();
            *deg -= 1;
            if *deg == 0 {
                ready.insert(d);
            }
        }
    }

    // If not everything was produced, the leftovers form cycles (or depend on cycles).
    if result.len() != task_set.len() {
        let done: HashSet<&str> = result.iter().map(String::as_str).collect();
        let mut cycle: Vec<String> = task_set
            .iter()
            .filter(|t| !done.contains(**t))
            .cloned()
            .collect();
        cycle.sort();
        return Err(PlanError::Cycle(cycle));
    }

    Ok(result)
}

pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let task_set: BTreeSet<&str> = tasks.iter().copied().collect();

    // 1. Unknown task check: pairs checked in order, first name before second.
    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }

    // Build the dependency graph, deduplicating needs ("a needs b").
    let mut needs_of: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut seen: HashSet<(&str, &str)> = HashSet::new();
    for &(a, b) in needs {
        if seen.insert((a, b)) {
            needs_of.entry(a).or_default().insert(b);
        }
    }

    let mut done: HashSet<&str> = HashSet::new();
    let mut batches: Vec<Vec<String>> = Vec::new();

    while done.len() < task_set.len() {
        // Every task whose needs are all already completed.
        let mut round: Vec<&str> = Vec::new();
        for &t in &task_set {
            if done.contains(t) {
                continue;
            }
            let ns = needs_of.get(t).unwrap_or(&HashSet::new());
            if ns.iter().all(|n| done.contains(n)) {
                round.push(t);
            }
        }

        if round.is_empty() {
            // Nothing left could be scheduled: the rest are stuck in cycles.
            let mut cycle: Vec<String> = task_set
                .iter()
                .filter(|t| !done.contains(**t))
                .cloned()
                .collect();
            cycle.sort();
            return Err(PlanError::Cycle(cycle));
        }

        round.sort();
        for &t in &round {
            done.insert(t);
        }
        batches.push(round.iter().map(|s| s.to_string()).collect());
    }

    Ok(batches)
}
```

Key design decisions:

- **Task deduplication**: I collect tasks into a `BTreeSet<&str>`, which both deduplicates and keeps them sorted (useful for the cycle-name output).
- **Needs deduplication**: A `HashSet<(&str, &str)>` ensures a pair listed twice counts once.
- **Error ordering**: Unknown-task validation runs first, iterating pairs in order and checking the first element before the second.
- **`plan`**: Kahn's algorithm using a `BTreeSet` as the ready-queue so the smallest available name is always picked next.
- **`batches`**: Repeatedly collects all tasks whose prerequisites are already done into a round (each round sorted), stopping only when all tasks are placed; an empty round with leftovers signals a cycle.
- **Cycle names**: Both functions report every task that could never be scheduled (those in a cycle or transitively depending on one), sorted.
- **`Display`/`Error`**: Added so `PlanError` prints as `unknown task: deploy` / `cycle among: a, b, c` and is a standard error.