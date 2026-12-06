Looking at this task, I need to:

1. Define `PlanError` with `Display` (custom format), `std::error::Error`, and `PartialEq`/`Eq`
2. Build a shared graph (dedup tasks, validate `needs` in order, dedup edges)
3. `plan`: Kahn's algorithm with lexicographic tie-breaking (min by name)
4. `batches`: round-based Kahn's algorithm
5. Cycle detection: nodes that can never be ordered (Kahn's remainder)

Let me verify my understanding with examples, then write the implementation.

src/lib.rs
```rust
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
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

impl std::error::Error for PlanError {}

/// Build the dependency graph, returning the sorted unique task names plus,
/// for each task, the set of tasks it needs and the list of tasks that need it.
///
/// Edges are `(b -> a)` meaning "a needs b", so b must be done before a.
fn build_graph(
    tasks: &[&str],
    needs: &[(&str, &str)],
) -> Result<(Vec<String>, Vec<HashSet<usize>>, Vec<Vec<usize>>), PlanError> {
    let mut unique: Vec<String> = tasks.iter().map(|s| s.to_string()).collect();
    unique.sort();
    unique.dedup();

    let mut name_to_index: HashMap<String, usize> = HashMap::new();
    for (i, name) in unique.iter().enumerate() {
        name_to_index.insert(name.clone(), i);
    }

    // Check unknown tasks in order: each pair's first name before its second.
    for (a, b) in needs {
        if !name_to_index.contains_key(*a) {
            return Err(PlanError::UnknownTask((*a).to_string()));
        }
        if !name_to_index.contains_key(*b) {
            return Err(PlanError::UnknownTask((*b).to_string()));
        }
    }

    let n = unique.len();
    let mut needs_of: Vec<HashSet<usize>> = vec![HashSet::new(); n];
    let mut needed_by: Vec<Vec<usize>> = vec![Vec::new(); n];

    for (a, b) in needs {
        let ai = *name_to_index.get(*a).unwrap();
        let bi = *name_to_index.get(*b).unwrap();
        // Deduplicate edges: only record each (a needs b) once.
        if needs_of[ai].insert(bi) {
            needed_by[bi].push(ai);
        }
    }

    Ok((unique, needs_of, needed_by))
}

pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    let (unique, needs_of, needed_by) = build_graph(tasks, needs)?;
    let n = unique.len();

    let mut indegree: Vec<usize> = needs_of.iter().map(|s| s.len()).collect();

    // Available tasks, smallest name first.
    let mut available: BTreeSet<(String, usize)> = BTreeSet::new();
    for i in 0..n {
        if indegree[i] == 0 {
            available.insert((unique[i].clone(), i));
        }
    }

    let mut result = Vec::with_capacity(n);
    while let Some((name, idx)) = available.pop_first() {
        result.push(name);
        for &dep in &needed_by[idx] {
            indegree[dep] -= 1;
            if indegree[dep] == 0 {
                available.insert((unique[dep].clone(), dep));
            }
        }
    }

    if result.len() != n {
        // Remaining tasks can never be ordered: they are in or depend on a cycle.
        let cyclic: Vec<String> = (0..n)
            .filter(|&i| indegree[i] > 0)
            .map(|i| unique[i].clone())
            .collect();
        return Err(PlanError::Cycle(cyclic));
    }

    Ok(result)
}

pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let (unique, needs_of, needed_by) = build_graph(tasks, needs)?;
    let n = unique.len();

    let mut indegree: Vec<usize> = needs_of.iter().map(|s| s.len()).collect();

    let mut current: Vec<usize> = (0..n).filter(|&i| indegree[i] == 0).collect();
    current.sort_by(|&a, &b| unique[a].cmp(&unique[b]));

    let mut batches: Vec<Vec<String>> = Vec::new();

    while !current.is_empty() {
        let mut next = Vec::new();
        let mut round = Vec::with_capacity(current.len());
        for &idx in &current {
            round.push(unique[idx].clone());
            for &dep in &needed_by[idx] {
                indegree[dep] -= 1;
                if indegree[dep] == 0 {
                    next.push(dep);
                }
            }
        }
        batches.push(round);
        current = next;
        if !current.is_empty() {
            current.sort_by(|&a, &b| unique[a].cmp(&unique[b]));
        }
    }

    let processed: usize = batches.iter().map(|b| b.len()).sum();
    if processed != n {
        let cyclic: Vec<String> = (0..n)
            .filter(|&i| indegree[i] > 0)
            .map(|i| unique[i].clone())
            .collect();
        return Err(PlanError::Cycle(cyclic));
    }

    Ok(batches)
}
```