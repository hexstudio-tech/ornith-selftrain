Let me analyze this task carefully.

We need to implement two functions:
1. `plan(tasks, needs)` - topological sort with lexicographic ordering (Kahn's algorithm with a priority queue / smallest name first)
2. `batches(tasks, needs)` - grouped in rounds (also Kahn's algorithm but grouping by levels)

Errors:
1. `PlanError::UnknownTask(name)` - a name used in `needs` is not in `tasks`. Checked in order, first name of pair before second.
2. `PlanError::Cycle(names)` - some tasks can never be done. `names` sorted.

`PlanError` needs to be:
- A standard error (impl `std::error::Error`)
- Comparable with `==` (derive `PartialEq`, `Eq`)
- Printing as `unknown task: deploy` or `cycle among: a, b, c` (impl `Display`)

Let me think about the details.

First, `PlanError`:
```rust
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

impl std::error::Error for PlanError {}
```

Wait, the task says `PlanError` is a standard error. Let me add `std::error::Error`.

Now for the functions.

Let me think about the data structures.

`tasks`: a list of names (a name listed twice counts once). So we need to deduplicate.

`needs`: a list of pairs `(a, b)` meaning "`a` needs `b`". A pair listed twice counts once.

So `a` needs `b` means `b` must be done before `a`. In topological terms, edge from `b` to `a` (b must come before a).

Let me think about the graph. For `plan`, we want each task once, each one after all the tasks it needs. So if `a` needs `b`, then `b` comes before `a`.

For Kahn's algorithm:
- Compute in-degree of each node. In-degree of `a` = number of tasks `a` needs (that haven't been done).
- Actually, let me think. Edge `b -> a` means `b` must come before `a`. In-degree of `a` counts edges coming into `a`, which is the number of dependencies `a` has.
- Start with nodes that have in-degree 0 (no dependencies).
- Use a priority queue (min-heap) to always pick the smallest name.

Let me build:
- `task_set`: set of all tasks (deduplicated).
- For each pair `(a, b)` in `needs`:
  - Check `a` is in tasks, else return `UnknownTask(a)`.
  - Check `b` is in tasks, else return `UnknownTask(b)`.
  - Add edge `b -> a`.

Wait, the order of checking: "The pairs are checked in order, the first name of a pair before the second". So for pair `(a, b)`, check `a` first, then `b`.

Let me re-read: "a name used in `needs` is not in `tasks`. The pairs are checked in order, the first name of a pair before the second".

So iterate over pairs in order. For each pair `(a, b)`, first check if `a` is known, then check if `b` is known. Return the first unknown.

Now for building the graph:
- `deps[a]` = set of tasks that `a` needs (i.e., `b` such that `(a, b)` is a need). This gives in-degree.
- `dependents[b]` = set of tasks that need `b` (i.e., `a` such that `(a, b)` is a need). This is for Kahn's algorithm.

Let me use `HashMap<String, BTreeSet<String>>` or similar. Since we need deterministic ordering, `BTreeSet` is good.

Actually, let me think about deduplication of needs. "a pair listed twice counts once". So if `(a, b)` appears twice, it counts once. Using a set for edges handles this.

Let me code:

```rust
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::error::Error;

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
```

Now the functions.

Let me write a helper to build the graph and check for unknown tasks.

```rust
fn build_graph(tasks: &[&str], needs: &[(&str, &str)]) -> Result<(BTreeSet<String>, BTreeMap<String, BTreeSet<String>>), PlanError> {
    let task_set: BTreeSet<String> = tasks.iter().map(|s| s.to_string()).collect();
    
    // deps[a] = set of b's that a needs
    let mut deps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // dependents[b] = set of a's that need b
    let mut dependents: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    
    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
        deps.entry(a.to_string()).or_default().insert(b.to_string());
        dependents.entry(b.to_string()).or_default().insert(a.to_string());
    }
    
    Ok((task_set, deps))
}
```

Hmm wait, but I need to be careful. Let me reconsider. Actually, let me just do everything inline in each function to keep it clean, or use helpers.

Let me think about `plan`:

```rust
pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    let task_set: BTreeSet<String> = tasks.iter().map(|s| s.to_string()).collect();
    
    // Check for unknown tasks first
    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }
    
    // Build graph
    // deps[a] = set of tasks a needs
    let mut deps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut dependents: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for &(a, b) in needs {
        deps.entry(a.to_string()).or_default().insert(b.to_string());
        dependents.entry(b.to_string()).or_default().insert(a.to_string());
    }
    
    // Kahn's algorithm with min-heap
    // in-degree = number of deps
    use std::collections::BinaryHeap;
    use std::cmp::Ordering;
    
    // We want a min-heap, so reverse
    let mut heap: BinaryHeap<&str> = BinaryHeap::new();
    // Actually let's use String and reverse
    
    // Compute in-degree
    let mut indegree: BTreeMap<String, usize> = BTreeMap::new();
    for task in &task_set {
        indegree.insert(task.clone(), deps.get(task).map(|s| s.len()).unwrap_or(0));
    }
    
    // Add all with indegree 0
    let mut heap: BinaryHeap<String, ...> 
    ...
}
```

Hmm, `BinaryHeap` is a max-heap by default. To make it a min-heap, I can use `Reverse`. Let me use `BinaryHeap<Reverse<String>>`.

Actually, let me think about byte order. "the one with the smallest name (in byte order) comes first". `String` comparison in Rust is by Unicode scalar values, which for ASCII is byte order. But for non-ASCII... hmm. Let me think. Actually, `str`'s `PartialOrd` compares by Unicode scalar values (bytes for UTF-8... no). Let me think.

Actually, Rust's `str` comparison is lexicographic by Unicode scalar value. For UTF-8 bytes, this is NOT the same as byte order in general. For example, a multi-byte character... Actually, UTF-8 has the property that byte-wise comparison gives the same order as scalar value comparison. Let me verify.

UTF-8 has the property that byte-wise comparison gives the same order as scalar value comparison. This is a well-known property of UTF-8. So comparing strings as bytes (via `&[u8]` comparison) gives the same order as comparing by Unicode scalar values (which is what `str`'s `Ord` does). So `String`'s default `Ord` is equivalent to byte order. 

Wait, let me double check. The property of UTF-8: "UTF-8 has the property that strings can be sorted by treating them as byte strings." Yes, this is true. UTF-8 is designed so that byte-wise lexicographic ordering of UTF-8 encoded strings matches the ordering of the Unicode code points. So `String`'s default ordering (by scalar value) equals byte order. Good, so I can just use `String`'s default `Ord`.

Let me use `BinaryHeap<Reverse<String>>`.

```rust
use std::collections::BinaryHeap;
use std::cmp::Reverse;

let mut heap: BinaryHeap<Reverse<String>> = BinaryHeap::new();
for (task, &deg) in &indegree {
    if deg == 0 {
        heap.push(Reverse(task.clone()));
    }
}

let mut result = Vec::new();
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
    // cycle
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
```

Wait, `task_set` is a `BTreeSet` so it's already sorted. `cyclic` would be in sorted order if I iterate over `task_set` in order. But let me sort anyway to be safe.

Now for `batches`:

The tasks grouped in rounds. The first round has every task that needs nothing; each next round has every task whose needs are all in earlier rounds. Each round is sorted.

So this is like Kahn's algorithm but grouping by levels.

```rust
pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let task_set: BTreeSet<String> = tasks.iter().map(|s| s.to_string()).collect();
    
    // Check for unknown tasks
    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }
    
    // deps[a] = set of tasks a needs
    let mut deps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for &(a, b) in needs {
        deps.entry(a.to_string()).or_default().insert(b.to_string());
    }
    
    // remaining deps count
    let mut remaining: BTreeMap<String, usize> = BTreeMap::new();
    for task in &task_set {
        remaining.insert(task.clone(), deps.get(task).map(|s| s.len()).unwrap_or(0));
    }
    
    let mut batches = Vec::new();
    let mut done: BTreeSet<String> = BTreeSet::new();
    
    loop {
        // Find all tasks whose remaining deps are all done
        let mut round = Vec::new();
        for task in &task_set {
            if done.contains(task) {
                continue;
            }
            let dep_count = remaining.get(task).unwrap();
            if *dep_count == 0 {
                round.push(task.clone());
            }
        }
        
        if round.is_empty() {
            // Either all done or cycle
            if done.len() == task_set.len() {
                break; // all done
            } else {
                // cycle
                let mut cyclic = Vec::new();
                for task in &task_set {
                    if !done.contains(task) {
                        cyclic.push(task.clone());
                    }
                }
                cyclic.sort();
                return Err(PlanError::Cycle(cyclic));
            }
        }
        
        round.sort();
        for task in &round {
            done.insert(task.clone());
        }
        // decrement remaining for dependents
        for task in &round {
            // find tasks that need this task
            for (a, deps_set) in &deps {
                if deps_set.contains(task) {
                    *remaining.get_mut(a).unwrap() -= 1;
                }
            }
        }
        batches.push(round);
    }
    
    Ok(batches)
}
```

Hmm, this is a bit inefficient but fine for the task. Let me optimize the decrement part. Actually, let me build a `dependents` map too.

Actually, let me reconsider. Let me build `dependents[b]` = set of `a` that need `b`. Then when a task `b` is done, decrement remaining for all `a` in `dependents[b]`.

Let me rewrite:

```rust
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
            } else {
                let mut cyclic = Vec::new();
                for task in &task_set {
                    if !done.contains(task) {
                        cyclic.push(task.clone());
                    }
                }
                cyclic.sort();
                return Err(PlanError::Cycle(cyclic));
            }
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

This looks good. Let me double-check the logic.

For `batches`, the first round has every task that needs nothing. A task "needs nothing" means `deps[task]` is empty, so `remaining[task] == 0`. Good.

Each next round has every task whose needs are all in earlier rounds. So after removing done tasks, a task is in the next round if all its deps are done, i.e., `remaining[task] == 0`. Good.

Each round is sorted. Good.

Now, edge case: what if there are no tasks? Then `task_set` is empty. `plan` returns empty vec. `batches` returns empty vec (the loop: round is empty, done.len() == task_set.len() == 0, break). Good.

Let me reconsider the cycle detection for `plan`. After Kahn's, if `result.len() != task_set.len()`, there's a cycle. The cyclic tasks are those not in `result`. Good.

Wait, but there's a subtlety. What if a task is not involved in any need but... no, all tasks are in `task_set`. If a task has no deps, it will be processed. The only tasks not processed are those in cycles (or depending on cycles). Actually, tasks that depend on a cycle won't be processed either, because their remaining count never reaches 0. So the cyclic set includes all tasks that can never be done, which matches "some tasks can never be done, because they need each other... or need such tasks." Good.

Let me reconsider: "Cycle(names): some tasks can never be done, because they need each other (a task that needs itself included) or need such tasks. names lists all of them, sorted."

So `names` = all tasks that can never be done. That's exactly the tasks not in the result. Good.

Now let me reconsider the unknown task check order. "The pairs are checked in order, the first name of a pair before the second". So for pair `(a, b)`, check `a` first. My code does that. Good.

But wait, there's a subtle issue. What if the same unknown task appears in multiple pairs? We return the first one encountered. Since we iterate pairs in order and check `a` before `b`, the first unknown in this scanning order is returned. Good.

Let me also double check: should the unknown task check happen before building the graph? Yes, and I do it in a separate loop first. Actually, I could combine, but separate is clearer. Let me keep it separate for clarity, but actually I realize I should make sure the check is done before any graph processing. Yes.

Hmm, wait. Let me reconsider whether I should deduplicate tasks. "a name listed twice counts once". Using `BTreeSet<String>` deduplicates. Good. And the output of `plan` should have every task once. Good.

Let me reconsider the ordering in `plan`. "When more tasks could come next, the one with the smallest name (in byte order) comes first." This is the standard lexicographic topological sort (Kahn's with min-heap). Good.

Let me reconsider `batches` sorting. "Each round is sorted." Sorted in byte order. `round.sort()` sorts strings lexicographically (by scalar value = byte order as discussed). Good.

Now, let me reconsider whether `batches` should produce empty rounds. No, we break when round is empty. Good.

Let me also think: what if `needs` is empty but `tasks` is non-empty? Then all tasks have no deps, all in first round. `plan` returns sorted tasks. `batches` returns one round with all tasks sorted. Good.

Let me reconsider the `Display` format. "printing as `unknown task: deploy` or `cycle among: a, b, c`". So `unknown task: {name}` and `cycle among: {names joined by ", "}`. My code does `write!(f, "unknown task: {name}")` and `write!(f, "cycle among: {}", names.join(", "))`. Good.

Now, "PlanError is a standard error". This means it should implement `std::error::Error`. I have `impl Error for PlanError {}`. Good. Also "comparable with `==`" means `PartialEq` and `Eq`. I derive those. Good.

Let me also add `Debug` derive for completeness (needed for `Error` trait? Actually `Error` requires `Debug + Display`. So I need `Debug`. I derive it). Good.

Let me now also think about whether I need `use std::error::Error;`. Yes.

Let me reconsider the imports. I use:
- `std::collections::BTreeMap`
- `std::collections::BTreeSet`
- `std::collections::BinaryHeap`
- `std::cmp::Reverse`
- `std::fmt`
- `std::error::Error`

Let me write the full file.

Actually, let me reconsider the `plan` function's use of `BinaryHeap<Reverse<String>>`. Let me make sure the min-heap works. `BinaryHeap` is a max-heap, so the largest element is popped first. `Reverse(String)` makes the smallest `String` the largest `Reverse`, so it's popped first. Good.

Let me write it out.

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

Wait, there's a subtle issue with `remaining.get(task).unwrap()`. Since all tasks are in `remaining`, this is fine. But let me double check. `remaining` is populated for all tasks in `task_set`. And we iterate over `task_set`. So `remaining.get(task)` is always `Some`. Good.

Let me reconsider the `indegree` map. I populate it for all tasks. Then in the loop I use `indegree.get_mut(dep).unwrap()`. `dep` is a task (since all deps are valid tasks). So it's fine.

Hmm, actually there might be an issue. Let me reconsider. In `plan`, I build `indegree` from `deps`. But `deps` only contains entries for tasks that appear as `a` in some need. Tasks that don't appear as `a` won't have a `deps` entry, so `deps.get(task)` returns `None`, and I use `unwrap_or(0)`. Good.

Let me trace through an example.

Example: tasks = ["build", "test", "deploy"], needs = [("deploy", "build"), ("deploy", "test")].

task_set = {build, deploy, test}.

Unknown check: all present. Good.

deps:
- deploy -> {build, test}
dependents:
- build -> {deploy}
- test -> {deploy}

indegree:
- build -> 0
- deploy -> 2
- test -> 0

heap starts with build, test (in-degree 0). Min-heap: Reverse("build") and Reverse("test"). "build" < "test", so "build" popped first.

Pop build. result = [build]. dependents[build] = {deploy}. decrement deploy's indegree to 1. Not 0.

Pop test. result = [build, test]. dependents[test] = {deploy}. decrement deploy's indegree to 0. Push Reverse("deploy").

Pop deploy. result = [build, test, deploy]. dependents[deploy] = {}.

result.len() = 3 = task_set.len(). Return [build, test, deploy]. Correct!

batches:
remaining:
- build -> 0
- deploy -> 2
- test -> 0

Round 1: build (remaining 0), test (remaining 0). round = [build, test]. sorted. done = {build, test}.
Decrement: build in dependents -> deploy: remaining[deploy] = 1. test in dependents -> deploy: remaining[deploy] = 0.
batches = [[build, test]].

Round 2: deploy (remaining 0). round = [deploy]. done = {build, test, deploy}.
Decrement: deploy in dependents -> none.
batches = [[build, test], [deploy]].

Round 3: round empty, done.len() == 3 == task_set.len(), break.

Return [[build, test], [deploy]]. Correct!

Let me trace a cycle example.

tasks = ["a", "b"], needs = [("a", "b"), ("b", "a")].

task_set = {a, b}.

Unknown check: all present.

deps: a -> {b}, b -> {a}.
indegree: a -> 1, b -> 1.

heap: empty (no in-degree 0).

result = []. result.len() = 0 != 2. cyclic = [a, b]. Return Cycle([a, b]). Correct!

batches:
remaining: a -> 1, b -> 1.
Round 1: no task with remaining 0. round empty. done.len() = 0 != 2. cyclic = [a, b]. Return Cycle([a, b]). Correct!

Let me trace a self-cycle.

tasks = ["a"], needs = [("a", "a")].

task_set = {a}.

Unknown check: a present.

deps: a -> {a}. (BTreeSet, so only one entry even though... well it's one pair.)
indegree: a -> 1.

heap: empty. result = []. cyclic = [a]. Return Cycle([a]). Correct!

Now unknown task example.

tasks = ["build", "deploy"], needs = [("deploy", "test")].

task_set = {build, deploy}.

Unknown check: a = "deploy" present. b = "test" not present. Return UnknownTask("test"). Correct!

Let me check the order: "The pairs are checked in order, the first name of a pair before the second". So for a single pair, check "deploy" first (present), then "test" (absent). Return "test". Good.

What if needs = [("missing", "build"), ("deploy", "test")]? First pair: a = "missing" not present. Return UnknownTask("missing"). Good, first pair checked first.

Now let me reconsider one thing: the problem says "a name listed twice counts once" for tasks. My `BTreeSet` handles that. And "a pair listed twice counts once" for needs. My `BTreeSet` for deps/dependents handles that (inserting same pair twice just keeps one). Good.

Wait, but there's a subtle issue with deduplication of needs and the indegree count. If `(a, b)` appears twice, `deps[a]` has `b` once (BTreeSet), so indegree counts it once. Good.

Let me reconsider: what if `needs` has `(a, b)` and `(a, b)` again. The unknown check loop iterates twice but same result. The graph building inserts twice but BTreeSet dedups. Good.

Now, let me reconsider whether the output of `plan` should be sorted when there are no dependencies. E.g., tasks = ["c", "a", "b"], needs = []. task_set = {a, b, c} (BTreeSet sorted). indegree all 0. heap gets a, b, c. Pop a, b, c in order. result = [a, b, c]. Correct (smallest first).

Now let me reconsider the byte order issue once more. The problem explicitly says "byte order". Rust's `String`/`str` `Ord` compares by Unicode scalar values. For UTF-8, scalar value order == byte order. So it's fine. But to be extra safe, should I compare by bytes? Let me think about whether there's any case where they differ.

UTF-8 byte order vs code point order: UTF-8 is constructed such that the byte-wise ordering of encoded strings equals the code point ordering. This is a deliberate design property. So `String::cmp` (which uses scalar value = code point order) equals byte order. I'm confident. So using default `Ord` is correct.

Actually, let me double-check with a concrete example. Consider '€' (U+20AC), UTF-8 = 0xE2 0x82 0xAC. And 'a' (U+0061), UTF-8 = 0x61. Code point order: 0x61 < 0x20AC, so 'a' < '€'. Byte order: 0x61 < 0xE2, so 'a' < '€'. Same. Good.

Consider two multi-byte: '€' (0xE2 0x82 0xAC) and '汉' (U+6C34, UTF-8 = 0xE6 0xB8 0xB4). Code point: 0x20AC < 0x6C34. Byte: 0xE2 < 0xE6. Same. Good.

Great, so default ordering is fine.

Let me also double check: the problem says names are `String` in the error. `UnknownTask(String)`, `Cycle(Vec<String>)`. My code uses `String`. Good.

Now let me reconsider: should I worry about the case where `tasks` contains duplicates but `needs` references them? No issue, BTreeSet dedups.

Let me reconsider potential borrow issues. In `plan`, `indegree.get_mut(dep)` while iterating `deps_list` (which comes from `dependents.get(&task)`). These are different maps, so no borrow conflict. Good.

Actually wait, `dependents.get(&task)` returns a reference into `dependents`. Then I iterate `deps_list` and call `indegree.get_mut(dep)`. `indegree` and `dependents` are different maps, so no conflict. Good.

In `batches`, similar. `dependents.get(task)` returns reference, iterate, `remaining.get_mut(dep)`. Different maps. Good.

Let me also reconsider: in `batches`, I do `for task in &round { done.insert(task.clone()); }` then `for task in &round { ... remaining.get_mut(dep) ... }`. This is fine.

Actually, I realize I could simplify by combining, but it's fine.

Let me reconsider the loop termination in `batches`. Each iteration either breaks (all done) or returns (cycle) or adds a round. Since each round adds at least one task to `done`, and `done` is bounded by `task_set.len()`, the loop terminates. Good.

Now, let me reconsider whether there could be an issue with `remaining.get(task).unwrap()` panicking. Since `remaining` has all tasks, and we iterate `task_set`, it's always `Some`. Good.

Let me also handle the empty tasks case for `batches`. tasks = [], needs = []. task_set = {}. Loop: round empty, done.len() = 0 = task_set.len(), break. Return []. Good.

tasks = [], needs = [("a", "b")]. Unknown check: a = "a" not in task_set (empty). Return UnknownTask("a"). Good.

Alright, I think the implementation is correct. Let me also reconsider whether I should use `to_string()` or `to_owned()`. Both work. `to_string()` is fine.

Let me reconsider the `Display` for `Cycle`. `names.join(", ")`. If names = ["a", "b", "c"], result = "a, b, c". So "cycle among: a, b, c". Correct.

Let me finalize.

Actually, let me reconsider one more time the requirement: "PlanError is a standard error, comparable with ==, printing as ...". 

"standard error" - implements `std::error::Error`. ✓
"comparable with ==" - `PartialEq` + `Eq`. ✓ (derived)
"printing as" - `Display`. ✓

I think I should also make sure `Debug` is derived (needed for `Error` which requires `Debug`). ✓

Let me write the final file.

Actually, I want to reconsider whether the `Error` trait impl needs anything. `std::error::Error` requires `Debug + Display`. I have both. The default methods (source etc.) are fine. So `impl Error for PlanError {}` is sufficient.

Let me also think about whether I need `#[derive(Debug)]` explicitly or if it's there. The original has `pub enum PlanError { ... }` without derives. I need to add `#[derive(Debug, PartialEq, Eq)]`.

Let me write the final version.

One more consideration: the problem says "Reply with the COMPLETE new content of every file you change." So I only change `src/lib.rs`. Let me provide that.

Let me also double-check: do I need to worry about `needs` pairs where `a == b` (self-loop) for the unknown check? If `a == b` and it's a valid task, no unknown error. Then it's a self-cycle. Handled. If `a == b` and not a valid task, unknown error on `a` (which equals `b`, checked first). Good.

Let me finalize the code.

Actually, let me reconsider the efficiency of `batches`. The inner loop `for (a, deps_set) in &deps` is O(E) per task. But I replaced it with `dependents.get(task)`. Let me re-examine my final code... Yes, I use

Time is up. Stop thinking and write the final answer now.