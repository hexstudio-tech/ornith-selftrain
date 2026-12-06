Let me analyze this task carefully.

We need to implement two functions over the same input:
- `tasks`: a list of names (a name listed twice counts once)
- `needs`: a list of pairs `(a, b)` meaning "`a` needs `b`" (a pair listed twice counts once)

Two functions:
1. `plan(tasks, needs) -> Result<Vec<String>, PlanError>`: every task once, each one after all the tasks it needs. When more tasks could come next, the one with the smallest name (in byte order) comes first. This is a topological sort with lexicographic tie-breaking (Kahn's algorithm with a min-heap / sorted selection).

2. `batches(tasks, needs) -> Result<Vec<Vec<String>>, PlanError>`: the tasks grouped in rounds. The first round has every task that needs nothing; each next round has every task whose needs are all in earlier rounds. Each round is sorted.

Errors, checked in this order:
1. `PlanError::UnknownTask(name)`: a name used in `needs` is not in `tasks`. The pairs are checked in order, the first name of a pair before the second;
2. `PlanError::Cycle(names)`: some tasks can never be done, because they need each other (a task that needs itself included) or need such tasks. `names` lists all of them, sorted.

`PlanError` is a standard error, comparable with `==`, printing as `unknown task: deploy` or `cycle among: a, b, c`.

So `PlanError` needs:
- `#[derive(Debug, PartialEq, Eq)]` for comparability
- `#[derive(Debug, thiserror::Error)]` or manual `std::error::Error` impl and `Display`
- Display: `unknown task: {name}` and `cycle among: {names joined by ", "}`

Wait, "standard error" - this likely means it should implement `std::error::Error`. Let me implement `Display` and `Error` manually, plus derive `Debug, PartialEq, Eq`.

Let me think about the Display format:
- `unknown task: deploy` -> `PlanError::UnknownTask(name)` prints as `unknown task: {name}`
- `cycle among: a, b, c` -> `PlanError::Cycle(names)` prints as `cycle among: {names joined by ", "}`

Let me write the implementation.

First, let me set up the error type:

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

Now the shared logic. Let me think about how to do this cleanly.

First, validate and build the dependency graph.

Step 1: Build a set of valid task names.
Step 2: Check each pair in `needs` in order. For each pair `(a, b)`, check `a` first, then `b`. If either is not in `tasks`, return `UnknownTask`.

Wait, "The pairs are checked in order, the first name of a pair before the second". So for pair index 0, check `a` then `b`. Then pair index 1, check `a` then `b`. Return the first unknown found.

Step 3: Build the graph. Dedupe pairs.

For `plan`: topological sort with lexicographic ordering.

For `batches`: round-based grouping.

Then cycle detection. A cycle exists if there's a set of tasks that can never be done.

Let me think about how to detect cycles and get all tasks involved in cycles.

Approach: Do a topological sort (Kahn's algorithm). Tasks that remain unprocessed (never reach in-degree 0) are part of cycles (or depend on cycles). Actually, in Kahn's algorithm, if we can't process all nodes, the remaining nodes are exactly those that are in cycles or depend on cycles (transitively need a cyclic node).

Wait, let me reconsider. The problem says: "some tasks can never be done, because they need each other (a task that needs itself included) or need such tasks." So a task is in the "cycle" set if it can never be done. This includes tasks that directly are in a cycle AND tasks that transitively depend on a cyclic task.

Actually, let me reconsider. "they need each other ... or need such tasks". So the set includes:
- Tasks in a cycle (need each other)
- Tasks that need such tasks (transitively depend on cyclic tasks)

So the set of "can never be done" tasks = tasks that cannot be topologically ordered = tasks remaining after Kahn's algorithm.

Let me verify with Kahn's algorithm: We start with nodes of in-degree 0. Process them, decrementing in-degrees of their dependents. If at the end, some nodes have in-degree > 0, they can never be done. These are exactly the tasks that are in cycles or depend on cyclic tasks.

Yes, that's correct. Kahn's algorithm leaves exactly the nodes involved in or downstream of cycles.

So both `plan` and `batches` can use Kahn's algorithm.

Let me think about the graph representation. `a` needs `b` means `b` must come before `a`. So there's an edge from `b` to `a` (b is a prerequisite of a).

For Kahn's algorithm, I need:
- in-degree of each node = number of prerequisites (tasks it needs)
- adjacency: for each node `b`, the list of nodes `a` that need `b` (dependents)

Let me define:
- `needs_of[a]` = set of tasks that `a` needs (prerequisites). in-degree of `a` = |needs_of[a]|.
- `needed_by[b]` = list of tasks that need `b`.

Let me use HashMap<String, HashSet<String>> or index-based.

Since names are `&str` and we convert to `String`, let me use a map from name to index, or just work with String keys.

Let me use indices for efficiency and correctness.

```rust
fn build_graph(tasks: &[&str], needs: &[(&str, &str)]) -> Result<(Vec<String>, HashMap<usize, HashSet<usize>>, HashMap<usize, Vec<usize>>), PlanError> {
    // dedupe tasks
    let mut unique: Vec<String> = tasks.iter().map(|s| s.to_string()).collect();
    unique.sort();
    unique.dedup();
    
    // map name -> index
    let mut name_to_index: HashMap<String, usize> = HashMap::new();
    for (i, name) in unique.iter().enumerate() {
        name_to_index.insert(name.clone(), i);
    }
    
    // check unknown tasks
    for (a, b) in needs {
        if !name_to_index.contains_key(*a) {
            return Err(PlanError::UnknownTask((*a).to_string()));
        }
        if !name_to_index.contains_key(*b) {
            return Err(PlanError::UnknownTask((*b).to_string()));
        }
    }
    
    // build graph
    let n = unique.len();
    let mut needs_of: Vec<HashSet<usize>> = vec![HashSet::new(); n];
    let mut needed_by: Vec<Vec<usize>> = vec![Vec::new(); n];
    
    for (a, b) in needs {
        let ai = *name_to_index.get(*a).unwrap();
        let bi = *name_to_index.get(*b).unwrap();
        // a needs b: edge b -> a
        if needs_of[ai].insert(bi) {
            needed_by[bi].push(ai);
        }
    }
    
    Ok((unique, needs_of, needed_by))
}
```

Wait, I need to be careful. The check for unknown tasks: "The pairs are checked in order, the first name of a pair before the second". So iterate through needs in order, for each pair check `a` then `b`. Return first unknown.

Now for `plan`:

```rust
pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    let (unique, needs_of, needed_by) = build_graph(tasks, needs)?;
    let n = unique.len();
    
    // in-degree = number of needs
    let mut indegree: Vec<usize> = needs_of.iter().map(|s| s.len()).collect();
    
    // use a sorted structure (min-heap) for available tasks
    use std::collections::BinaryHeap;
    use std::cmp::Ordering;
    
    // BinaryHeap is a max-heap, so we reverse ordering to get min-heap by name.
    // Actually, we want smallest name first. Byte order comparison.
    let mut available: BinaryHeap<&str> = BinaryHeap::new();
    // But BinaryHeap with &str compares by byte order? Default Ord for &str is lexicographic by bytes. Yes.
    // BinaryHeap is max-heap, so it pops the largest. We want smallest first, so we need Reverse.
    
    // Hmm, let me just use a simpler approach with a sorted Vec or a BinaryHeap<Reverse>.
    
    ...
}
```

Actually, let me use `BinaryHeap<Reverse<&str>>` for a min-heap by string.

Wait, but `&str` comparison - I need to make sure it's byte order. Rust's `str::cmp` compares byte by byte (lexicographically by bytes). And `&str` derefs to `str` for Ord. So `Reverse<&str>` gives us a min-heap.

Actually, let me reconsider. `BinaryHeap` pops the largest element. If I want smallest first, I wrap in `Reverse`. So `BinaryHeap<Reverse<&str>>` pops the smallest `&str` first. 

Let me write:

```rust
use std::collections::{BinaryHeap, HashSet, HashMap};
use std::cmp::Reverse;

pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    let (unique, needs_of, needed_by) = build_graph(tasks, needs)?;
    let n = unique.len();
    
    let mut indegree: Vec<usize> = needs_of.iter().map(|s| s.len()).collect();
    
    let mut available: BinaryHeap<Reverse<&str>> = BinaryHeap::new();
    for i in 0..n {
        if indegree[i] == 0 {
            available.push(Reverse(unique[i].as_str()));
        }
    }
    
    let mut result = Vec::with_capacity(n);
    while let Some(Reverse(name)) = available.pop() {
        // find index of name
        // Hmm, I need the index to get needed_by. Let me store index instead.
    }
}
```

Hmm, I need the index to know the dependents. Let me store index in the heap and compare by the name. Let me create a helper.

Actually, let me just keep track of index and use a custom comparison. Or, I can use a `BTreeSet<(String, usize)>` for available tasks, which naturally sorts by name then index. That gives smallest name first.

Let me use `BTreeSet<(String, usize)>`:

```rust
use std::collections::BTreeSet;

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
    // cycle
    let mut cyclic: Vec<String> = (0..n).filter(|&i| indegree[i] > 0).map(|i| unique[i].clone()).collect();
    cyclic.sort();
    return Err(PlanError::Cycle(cyclic));
}

Ok(result)
```

Wait, `unique` is already sorted and deduped, so `cyclic` will already be sorted. But sorting again is harmless. Actually, since I iterate `0..n` in order and `unique` is sorted, `cyclic` is already sorted. But let me sort to be safe. Actually it's fine.

Now `batches`:

```rust
pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let (unique, needs_of, needed_by) = build_graph(tasks, needs)?;
    let n = unique.len();
    
    // in-degree
    let mut indegree: Vec<usize> = needs_of.iter().map(|s| s.len()).collect();
    
    // current round: tasks with indegree 0
    let mut current: Vec<usize> = (0..n).filter(|&i| indegree[i] == 0).collect();
    
    let mut batches: Vec<Vec<String>> = Vec::new();
    let mut done = 0;
    
    while !current.is_empty() {
        // sort current round by name
        current.sort_by(|&a, &b| unique[a].cmp(&unique[b]));
        let mut next = Vec::new();
        for &idx in &current {
            let name = unique[idx].clone();
            batches.push(vec![name]);  // hmm, need to collect per round
        }
        // Actually let me build the round properly.
        ...
    }
}
```

Let me restructure:

```rust
pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let (unique, needs_of, needed_by) = build_graph(tasks, needs)?;
    let n = unique.len();
    
    let mut indegree: Vec<usize> = needs_of.iter().map(|s| s.len()).collect();
    
    let mut current: Vec<usize> = (0..n).filter(|&i| indegree[i] == 0).collect();
    current.sort_by(|&a, &b| unique[a].cmp(&unique[b]));
    
    let mut batches: Vec<Vec<String>> = Vec::new();
    
    while !current.is_empty() {
        let mut next = Vec::new();
        let mut round = Vec::new();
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
    
    if batches.iter().map(|b| b.len()).sum::<usize>() != n {
        // cycle
        let mut cyclic: Vec<String> = (0..n).filter(|&i| indegree[i] > 0).map(|i| unique[i].clone()).collect();
        cyclic.sort();
        return Err(PlanError::Cycle(cyclic));
    }
    
    Ok(batches)
}
```

Wait, there's an issue. If `n == 0` (no tasks), then `current` is empty, the loop doesn't execute, `batches` is empty, and `sum == 0 == n`, so we return `Ok(vec![])`. That seems right - no tasks means no rounds.

Hmm, but wait. Let me reconsider the cycle check. After Kahn's, if some nodes have indegree > 0, they're in cycles. The total processed = n - (cyclic count). So `batches` total != n means cycle. Good.

Actually, let me double check: the sum of all round lengths equals the number of processed nodes. If that's less than n, there's a cycle. Yes.

But actually, I realize I should double-check the indegree decrement logic. When I process a node `idx`, I decrement indegree of its dependents `dep`. But I need to make sure each edge is only counted once. Since `needed_by` is built with dedup (I only push to `needed_by[bi]` when `needs_of[ai].insert(bi)` succeeds), each edge appears once. Good.

Wait, but there's a subtle issue. In the batches function, I iterate `needed_by[idx]` and decrement. Since each edge is unique, this is fine.

Let me reconsider the `build_graph` dedup. For pair `(a, b)`, `a` needs `b`. Edge is `b -> a`. `needs_of[ai]` contains `bi`. `needed_by[bi]` contains `ai`. If the same pair appears twice, `needs_of[ai].insert(bi)` returns false the second time, so we don't add duplicate. Good.

But what about self-loops? `a` needs `a`. Then `ai == bi`. `needs_of[ai].insert(ai)` - inserts, returns true. `needed_by[ai].push(ai)`. So indegree of `ai` is at least 1 (from itself). It'll never reach 0. So it's detected as a cycle. Good. And "a task that needs itself included" - yes, it's in the cyclic set.

Now let me reconsider the error order. The task says errors are checked in this order:
1. UnknownTask
2. Cycle

So first check all unknown tasks (in pair order), then check for cycles. My `build_graph` checks unknown tasks first during construction. Then `plan` and `batches` check for cycles after. Good.

But wait, there's a subtle ordering issue. In `build_graph`, I check unknown tasks while building. But I build the graph incrementally. Let me make sure I check ALL unknown tasks before building anything, or at least in the right order.

Actually, the check happens in the loop over `needs` in order. For each pair, check `a` then `b`. Return first unknown. This is done before building the graph edges. Let me make sure the unknown check loop is separate and comes first.

Let me rewrite `build_graph`:

```rust
fn build_graph(tasks: &[&str], needs: &[(&str, &str)]) -> Result<(Vec<String>, Vec<HashSet<usize>>, Vec<Vec<usize>>), PlanError> {
    // dedupe tasks, keep sorted
    let mut unique: Vec<String> = tasks.iter().map(|s| s.to_string()).collect();
    unique.sort();
    unique.dedup();
    
    let mut name_to_index: HashMap<String, usize> = HashMap::new();
    for (i, name) in unique.iter().enumerate() {
        name_to_index.insert(name.clone(), i);
    }
    
    // check unknown tasks in order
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
        if needs_of[ai].insert(bi) {
            needed_by[bi].push(ai);
        }
    }
    
    Ok((unique, needs_of, needed_by))
}
```

This looks good.

Now, one concern: the `plan` function. Let me reconsider whether the topological order with lexicographic tie-breaking is correct.

"every task once, each one after all the tasks it needs. When more tasks could come next, the one with the smallest name (in byte order) comes first."

Yes, this is Kahn's algorithm with a min-heap (smallest name first). My implementation uses `BTreeSet<(String, usize)>` and pops the smallest. Good.

Let me trace through an example. Tasks: ["b", "a", "c"]. Needs: [("c", "a")] meaning c needs a.
- unique sorted: ["a", "b", "c"]
- indices: a=0, b=1, c=2
- c needs a: edge a -> c. needs_of[2] = {0}, needed_by[0] = [2]
- indegree: a=0, b=0, c=1
- available: a(0), b(1) [both indegree 0]
- pop smallest: "a" (index 0). result = ["a"]. needed_by[0] = [2]. indegree[2] = 0. available: b(1), c(2).
- pop smallest: "b" (index 1). result = ["a", "b"]. needed_by[1] = []. available: c(2).
- pop: "c" (index 2). result = ["a", "b", "c"]. 
- Output: ["a", "b", "c"]. Correct.

Another example. Tasks: ["a", "b"]. Needs: [("a", "b")] meaning a needs b.
- unique: ["a", "b"]
- a needs b: edge b -> a. needs_of[0] = {1}, needed_by[1] = [0]
- indegree: a=1, b=0
- available: b(1)
- pop: "b". result = ["b"]. needed_by[1] = [0]. indegree[0] = 0. available: a(0).
- pop: "a". result = ["a", "b"].
- Output: ["b", "a"]. Correct (b before a).

Now batches for the same. Tasks: ["a", "b"], needs: [("a", "b")].
- current (indegree 0): [b(1)]. sorted: [1].
- round: ["b"]. needed_by[1] = [0]. indegree[0] = 0. next = [0].
- batches: [["b"]]. current = [0]. sorted: [0].
- round: ["a"]. needed_by[0] = []. next = [].
- batches: [["b"], ["a"]]. current = [].
- sum = 2 = n. Return [["b"], ["a"]]. Correct.

Now let me think about the Display format again. "cycle among: a, b, c" - names joined by ", ". My implementation: `names.join(", ")`. Good.

"unknown task: deploy" -> `write!(f, "unknown task: {name}")`. Good.

Now, "standard error" - I'll implement `std::error::Error`. Let me also derive `Debug, PartialEq, Eq`.

Let me also think: should I derive `Clone`? Not required. Let me keep it minimal but functional.

Actually, the problem says "comparable with ==" which means `PartialEq`. And "printing as ..." which means `Display`. And "standard error" which means implements `std::error::Error`. Let me add all.

Let me also consider: do I need `#[derive(Debug)]`? For `std::error::Error`, the trait requires `Debug`. So I need `Debug` derived or implemented. Let me derive it.

Let me write the full file:

```rust
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap, HashSet};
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

Wait, I have an unused import `Ordering`. Let me remove it. Actually I use `unique[a].cmp(&unique[b])` which returns `Ordering` but I don't reference `Ordering` directly. So remove the import.

Let me double check the `unique` is already sorted, so `cyclic` collected by iterating `0..n` in order is already sorted. But to be safe and match "sorted", let me sort it. Actually since `unique` is sorted ascending and I iterate in index order, the cyclic list is already sorted ascending. So no need to sort. But it doesn't hurt. Let me leave it as is (already sorted).

Hmm wait, actually let me reconsider. Is `unique` guaranteed sorted? Yes, I sort it. And I iterate `0..n` in ascending index order, and `unique[i]` is ascending. So `cyclic` is ascending sorted. Good.

Now let me reconsider the batches cycle detection. Actually, I realize there might be an issue: what if `n == 0`? Then `current` is empty, loop doesn't run, `batches` is empty, `processed = 0 = n`, return `Ok(vec![])`. Good.

What if there are tasks but no needs? Then all tasks have indegree 0, one round with all tasks sorted. Good.

Let me reconsider: the problem says "The first round has every task that needs nothing". A task "needs nothing" means it has no prerequisites. My `current` initially contains all tasks with indegree 0 (no needs). Good.

"each next round has every task whose needs are all in earlier rounds". So a task goes in round k+1 if all its needs are in rounds 1..k. My Kahn's approach: a task is added to `next` when its last remaining need is processed (indegree reaches 0). Since I process round by round, a task is added to the next round exactly when all its needs have been processed in previous rounds. 

But wait, there's a subtlety. Consider task `x` needs `a` and `b`. `a` is in round 1, `b` is in round 2. When is `x` added? `x`'s indegree starts at 2. When `a` is processed (round 1), indegree becomes 1. When `b` is processed (round 2), indegree becomes 0, so `x` is added to `next` (round 3). So `x` is in round 3. Correct - both `a` (round 1) and `b` (round 2) are in earlier rounds.

But here's the thing: in round 2, when I process `b`, I decrement `x`'s indegree and add `x` to `next`. But `next` becomes round 3. So `x` is in round 3. Good.

But hold on - what if in round 2, I process some task and `x`'s indegree reaches 0, so `x` goes to round 3. But what if `x`'s indegree reaches 0 during round 1 (because both needs were in... no, if both needs are in round 1, then during round 1 processing, `x`'s indegree reaches 0 and `x` goes to `next` = round 2). Correct.

OK so the round-based Kahn's correctly assigns each task to the round = (max round of its needs) + 1. This matches "each next round has every task whose needs are all in earlier rounds" - specifically the earliest round in which all needs are satisfied.

Wait, let me re-read: "each next round has every task whose needs are all in earlier rounds." This is a bit ambiguous. Does it mean the earliest such round? Let me think. If task `x` needs `a` (round 1) and `b` (round 2), then:
- After round 1: `x`'s needs are not all in earlier rounds (b not done).
- After round 2: `x`'s needs are all in earlier rounds (a in round 1, b in round 2).
- So `x` goes in round 3.

My algorithm assigns `x` to round 3. Correct.

But could there be an interpretation where `x` goes in a later round? No, "each next round has every task whose needs are all in earlier rounds" - the natural reading is that a task appears in the earliest round where all its needs have been covered. My algorithm does this. Good.

Actually, let me reconsider. The phrase "each next round has every task whose needs are all in earlier rounds" - this defines round k+1 as containing every task whose needs are all in rounds 1..k. But this is a recursive definition. Let me think about whether it's well-defined.

Round 1: tasks with no needs.
Round 2: tasks whose needs are all in round 1 (i.e., all needs in round 1). But a task with no needs is already in round 1. So round 2 = tasks with all needs in round 1, excluding those already placed (round 1). Since round 1 tasks have no needs, they're not in round 2.
Round 3: tasks whose needs are all in rounds 1-2.

This is exactly Kahn's algorithm by rounds. My implementation matches. Good.

Hmm, but wait. There's a subtle issue with the recursive definition. "each next round has every task whose needs are all in earlier rounds". If we interpret "earlier rounds" as ALL earlier rounds (1 to k), then round k+1 = tasks whose needs ⊆ rounds 1..k. This is what I compute. A task is in the earliest round k such that all its needs are in rounds 1..k-1. Yes.

Let me verify with my algorithm once more. My algorithm: task x is added to round k+1 when its last need is processed in round k. The last need is processed in round max(round of each need). So x is in round (max(round of needs)) + 1. And all needs are in rounds ≤ max(round of needs) < k+1. So all needs are in earlier rounds. And it's the earliest such round because x can't be in an earlier round (its need in the max round isn't done yet). Correct.

Great, the algorithm is correct.

Now let me reconsider potential edge cases:
1. Empty tasks, empty needs: returns Ok(vec![]) for both. Good.
2. Duplicate tasks: deduped. Good.
3. Duplicate needs: deduped. Good.
4. Self-loop: detected as cycle. Good.
5. Unknown task in needs: returns UnknownTask. Good.

Let me reconsider the unknown task check order once more. "The pairs are checked in order, the first name of a pair before the second". So for needs = [(x, a), (b, y)] where x and y are unknown, we return UnknownTask(x) because pair 0's first name x is checked before pair 1. And within a pair, first name before second. My loop: for each (a,b) in needs, check a then b. Returns first unknown. Correct.

Now, one more consideration: what if a task name appears in `tasks` but also... no, that's fine.

What if `needs` references a task not in `tasks`? UnknownTask. Good.

Let me also think: should the `UnknownTask` check consider tasks that appear only in `needs` but the check is only for names in `needs`? Yes, "a name used in `needs` is not in `tasks`". So only names in `needs` are checked. Names in `tasks` are all valid. Good.

Now let me reconsider the Display. The problem says printing as `unknown task: deploy` or `cycle among: a, b, c`. My Display matches.

Let me also make sure I handle the `Eq` properly. `String` implements `Eq`, `Vec<String>` implements `Eq`. So `#[derive(PartialEq, Eq)]` works. Good.

Let me reconsider whether I need `Clone`. Not required by the task. But it might be nice. Let me not add it to keep minimal, unless needed. Actually, it doesn't hurt to add `Clone`. But the task doesn't require it. Let me keep it minimal. Actually, let me add `Clone` for completeness and potential test needs. Hmm, but the signature doesn't need it. Let me leave it off to be clean. Actually, I'll add it since it's harmless and might help tests. Let me think... The task says "comparable with ==". So `PartialEq` is needed. "standard error" - `std::error::Error`. Display. Debug (for Error). Let me add `Clone` too, it's common. I'll add it.

Actually, let me not over-think. I'll derive `Debug, PartialEq, Eq, Clone`.

Let me finalize the code.

Actually, wait. Let me reconsider the `plan` function's use of `BTreeSet<(String, usize)>`. The comparison is by `(String, usize)` tuple, which compares first by String (byte order) then by usize. Since names are unique (deduped), the usize tiebreaker never matters. So it's effectively sorted by name in byte order. Good.

`pop_first()` returns the smallest element. Good.

Let me also double-check: `unique[i].as_str()` vs `unique[i].clone()`. In `plan`, I clone the name into the result and into the BTreeSet. That's fine.

Let me reconsider efficiency. For large inputs, cloning strings is a bit wasteful but correct. For this task, correctness matters more. I could optimize by using indices throughout and converting at the end, but the BTreeSet needs the name for sorting. Let me keep the clone approach for clarity. Actually, I could store `(usize)` in the BTreeSet and use a comparator... but BTreeSet needs the full ordering. I could use `BTreeSet<usize>` with a custom comparator via `BTreeSetFromIter` (nightly) - not available. So I'll stick with `(String, usize)`. It's fine.

Alternatively, I could use a `BinaryHeap<Reverse<&str>>` but I need the index. Let me think... Actually, I could maintain a separate map from name to index, but that's more complex. The BTreeSet approach is clean. Let me keep it.

Hmm, actually there's an even simpler approach for `plan`: use a `BinaryHeap` of `Reverse<usize>` but with a comparator that compares by name

Time is up. Stop thinking and write the final answer now.