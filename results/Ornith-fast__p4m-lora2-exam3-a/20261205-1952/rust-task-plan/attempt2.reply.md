The errors stem from trying to mutate a `BTreeMap<&str, usize>` through a shared reference (borrowed keys can't be mutated), plus the `unwrap_or(&[])` type inference issue and the `&str` sizing issue. I'll refactor to map task names to integer indices and use vectors, which avoids all these problems.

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

fn build_graph<'a, 'b>(
    tasks: &'b [&'a str],
    needs: &'b [(&'a str, &'a str)],
) -> Result<(Vec<&'a str>, Vec<usize>, Vec<Vec<usize>>), PlanError> {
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

    // Names in byte order.
    let order: Vec<&'a str> = task_set.iter().copied().collect();
    let index: BTreeMap<&'a str, usize> = order.iter().copied().enumerate().collect();

    let mut deps: Vec<usize> = vec![0; order.len()];
    let mut dependents: Vec<Vec<usize>> = vec![Vec::new(); order.len()];
    for &(a, b) in &need_set {
        let ia = index[&a];
        let ib = index[&b];
        deps[ia] += 1;
        dependents[ib].push(ia);
    }

    Ok((order, deps, dependents))
}

fn cycle_error(order: &[&str], deps: &[usize]) -> PlanError {
    let mut names: Vec<String> = deps
        .iter()
        .enumerate()
        .filter(|&(_, &d)| d != 0)
        .map(|(i, _)| order[i].to_string())
        .collect();
    names.sort();
    PlanError::Cycle(names)
}

pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    let (order, deps, dependents) = build_graph(tasks, needs)?;

    // Kahn's algorithm, always picking the smallest available name (byte order).
    let mut heap: BinaryHeap<Reverse<usize>> = BinaryHeap::new();
    for i in 0..order.len() {
        if deps[i] == 0 {
            heap.push(Reverse(i));
        }
    }

    let mut result = Vec::with_capacity(order.len());
    while let Some(Reverse(i)) = heap.pop() {
        result.push(order[i].to_string());
        for &dep in &dependents[i] {
            deps[dep] -= 1;
            if deps[dep] == 0 {
                heap.push(Reverse(dep));
            }
        }
    }

    if result.len() != order.len() {
        return Err(cycle_error(&order, &deps));
    }

    Ok(result)
}

pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let (order, mut deps, dependents) = build_graph(tasks, needs)?;

    // Layered Kahn's algorithm: each round is the set of tasks whose needs
    // are all satisfied by earlier rounds.
    let mut current: Vec<usize> = (0..order.len())
        .filter(|&i| deps[i] == 0)
        .collect();
    current.sort();

    let mut batches = Vec::new();
    let mut processed = 0usize;

    while !current.is_empty() {
        let mut next: Vec<usize> = Vec::new();
        for &t in &current {
            processed += 1;
            for &dep in &dependents[t] {
                deps[dep] -= 1;
                if deps[dep] == 0 {
                    next.push(dep);
                }
            }
        }
        next.sort();
        batches.push(next.iter().map(|&i| order[i].to_string()).collect::<Vec<_>>());
        current = next;
    }

    if processed != order.len() {
        return Err(cycle_error(&order, &deps));
    }

    Ok(batches)
}
```