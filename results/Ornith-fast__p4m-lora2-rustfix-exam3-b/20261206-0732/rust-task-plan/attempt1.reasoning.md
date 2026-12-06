Let me analyze this task carefully.

We need to implement two functions over the same input:
- `tasks`: a list of names (a name listed twice counts once)
- `needs`: a list of pairs `(a, b)` meaning "`a` needs `b`" (a pair listed twice counts once)

Two functions:
1. `plan(tasks, needs) -> Result<Vec<String>, PlanError>`: topological sort where every task appears once, each after all tasks it needs. When more tasks could come next, pick the one with the smallest name (byte order). This is like Kahn's algorithm with a min-heap (lexicographic by byte order).

2. `batches(tasks, needs) -> Result<Vec<Vec<String>>, PlanError>`: topological levels. First round has every task that needs nothing; each next round has every task whose needs are all in earlier rounds. Each round is sorted.

Errors, checked in this order:
1. `PlanError::UnknownTask(name)`: a name used in `needs` is not in `tasks`. The pairs are checked in order, the first name of a pair before the second.
2. `PlanError::Cycle(names)`: some tasks can never be done, because they need each other (a task that needs itself included) or need such tasks. `names` lists all of them, sorted.

`PlanError` is a standard error, comparable with `==`, printing as `unknown task: deploy` or `cycle among: a, b, c`.

"standard error" - this likely means it should implement `std::error::Error` and `Display`. Let me add those derives/impls.

Let me think about the details.

First, the `PlanError` enum. It needs:
- `Debug` (for `?` formatting)
- `Clone`
- `PartialEq`, `Eq`
- `Display` implementing the custom formatting
- `std::error::Error`

Let me write:

```rust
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
            PlanError::Cycle(names) => {
                let joined = names.join(", ");
                write!(f, "cycle among: {}", joined)
            }
        }
    }
}

impl std::error::Error for PlanError {}
```

Now for the functions.

Let me think about the algorithm.

First, build a set of tasks (deduplicated). Then validate `needs`:
- For each pair `(a, b)` in order, check `a` is in tasks and `b` is in tasks. The first name of a pair before the second. So check `a` first, then `b`. Return `UnknownTask(name)` for the first missing one.

Wait, let me re-read: "The pairs are checked in order, the first name of a pair before the second". So iterate over pairs in order. For each pair, check the first name (`a`), then the second name (`b`). Return the first unknown.

Then check for cycles. A cycle is a set of tasks that can never be done. This includes self-loops (a task that needs itself).

Let me think about how to detect which tasks are involved in cycles. A task can be done if all its needs can be done. Tasks involved in cycles are those that cannot be done. Actually, the set of tasks that "can never be done" is exactly the tasks that are part of a cycle or depend (transitively) on a cycle.

Wait, let me reconsider. "some tasks can never be done, because they need each other (a task that needs itself included) or need such tasks." So a task can never be done if it needs (transitively) a task that's in a cycle. Actually more precisely: a task can be done iff all its transitive needs can be done. Tasks that can't be done are those that transitively depend on a cycle.

Hmm, but the `names` should list "all of them" - all tasks that can never be done.

Let me think. In a directed graph where edge `a -> b` means "a needs b", a task can be completed iff there's no path from it to a cycle. Actually, a task can be completed iff it's not part of any cycle and doesn't transitively depend on a cycle.

So the set of "uncompletable" tasks = tasks that are on a path leading into a cycle (including the cycle itself).

Let me think about how to compute this. 

Approach: Use Kahn's algorithm. Compute in-degrees... wait, let me set up the graph correctly.

Edge `a -> b` means "a needs b". For topological ordering where each task comes after its needs, we process tasks whose needs are all done first. So `b` (the need) must come before `a`. 

Let me define: for task `a`, `needs(a)` = set of tasks `a` needs. Task `a` can be done after all tasks in `needs(a)`.

In Kahn's algorithm for this: a task is "ready" when all its needs have been completed. So we start with tasks that have no needs (empty needs set). Then we remove them, and tasks whose needs are now all satisfied become ready.

The tasks that never become ready are the ones involved in cycles (or depending on cycles).

Let me implement Kahn's algorithm:
- Compute for each task the set of its needs.
- Compute a "remaining needs count" for each task.
- Queue of tasks with 0 remaining needs.
- Process: pop a task, add to result, then for each task that needs it, decrement its remaining count; if it reaches 0, add to queue.

Wait, I need reverse edges. Let me define:
- `needs[a]` = set of tasks a needs.
- `needed_by[b]` = set of tasks that need b (reverse).

For Kahn's:
- `remaining[a]` = number of needs of a not yet completed.
- Initialize queue with all `a` where `remaining[a] == 0`.
- Pop `a`, append to result. For each `c` in `needed_by[a]`, decrement `remaining[c]`; if 0, push.

After Kahn's, if result doesn't contain all tasks, the remaining tasks (those not in result) are the ones in cycles or depending on cycles. These are the `names` for the Cycle error.

Wait, but there's a subtlety. Let me reconsider what "cycle" means here. The problem says "some tasks can never be done, because they need each other (a task that needs itself included) or need such tasks." So yes, the set of tasks that can never be done.

Let me verify with Kahn's: tasks that never reach remaining 0 are exactly those that can never be completed. Yes.

So the Cycle error names = tasks not produced by Kahn's algorithm, sorted.

Now for `plan`, we need the topological order with lexicographic tie-breaking. Use a binary heap (min-heap) instead of a FIFO queue.

For `batches`, we need levels. Round 1 = tasks with no needs. Round 2 = tasks whose needs are all in round 1. Etc. Each round sorted. This is essentially the "longest path level" of each task.

Let me think about batches. The level of a task = 1 + max(level of its needs), or 1 if no needs. Tasks in cycles never get a level.

For batches, we can compute levels via Kahn's:
- Round 1: tasks with remaining 0.
- When we process a task at level L, for each successor c, decrement remaining[c]; if it reaches 0, c goes to level L+1.

Actually, let me think. In Kahn's, when a task's remaining count reaches 0, all its needs have been processed. The level of the task = max level of its needs + 1. 

Let me track level for each task. When processing task `a` (which has level L_a), for each successor `c` in `needed_by[a]`, decrement remaining[c]. If remaining[c] reaches 0, then level[c] = max over needs of level + 1. But we need to track the max level among needs.

Alternative: process level by level. 

Round-based:
- current_round = tasks with remaining 0.
- While current_round not empty:
  - Sort current_round, add to batches.
  - next_round = [].
  - For each task a in current_round: for each c in needed_by[a], decrement remaining[c]; if remaining[c] == 0, add c to next_round.
  - current_round = next_round.

This gives levels correctly because a task is added to next_round only when all its needs are in earlier rounds. And since we process round by round, the level is correct.

Let me verify: task c needs a and b. a is in round 1, b is in round 1. When we process round 1, we decrement remaining[c] for both a and b, so remaining[c] reaches 0 during round 1 processing, and c is added to round 2. Good.

What if a is in round 1 and b is in round 2? Then when processing round 1, remaining[c] decremented once (for a), still > 0. When processing round 2, remaining[c] decremented for b, reaches 0, added to round 3. Good.

So the round-based approach works.

Now, let me think about the data structures. I'll use `HashMap` and `BTreeMap`/`BTreeSet` for ordering.

Since names are `&str`, I'll convert to `String` for storage, or use `&str` references. Let me use `String` to be safe, or use the references directly. Actually, since tasks is `&[&str]`, I can use `&str` as keys. But for the output I need `String`. Let me use `String` keys internally for simplicity, or `&str`. Let me use `&str` for the graph and convert at the end.

Hmm, actually let me just use `String` throughout to avoid lifetime issues.

Let me write helper to build the graph.

```rust
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap};
use std::cmp::Ordering;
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
```

Wait, the task says "PlanError is a standard error". This means it should implement `std::error::Error`. Let me add that.

Now for the functions. Let me create a shared helper to build the graph and validate.

```rust
fn build_graph(tasks: &[&str], needs: &[(&str, &str)]) -> Result<(BTreeSet<String>, BTreeMap<String, BTreeSet<String>>, BTreeMap<String, BTreeSet<String>>), PlanError> {
    // tasks set
    let task_set: BTreeSet<String> = tasks.iter().map(|s| s.to_string()).collect();
    
    // needs[a] = set of tasks a needs
    let mut needs_map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // needed_by[b] = set of tasks that need b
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
    
    // Ensure all tasks are in the maps (even with no needs)
    for t in &task_set {
        needs_map.entry(t.clone()).or_default();
        needed_by.entry(t.clone()).or_default();
    }
    
    Ok((task_set, needs_map, needed_by))
}
```

Wait, there's a subtlety with self-loops. If `a` needs `a`, then `a` is in `needs[a]`. This creates a cycle. Kahn's algorithm will never complete `a` because `a` needs itself. Let me verify: remaining[a] includes a itself. When we process... a never becomes ready because it needs itself which never completes. Good, so self-loops are handled naturally.

But wait, in `needed_by`, if a needs a, then needed_by[a] contains a. So when we process a (if we could), we'd decrement remaining[a]. But a never gets processed. Good.

Now, one concern: the `needs` map should not contain duplicate entries (a pair listed twice counts once). Using BTreeSet handles dedup.

Let me now write the plan function using Kahn's with a min-heap.

```rust
pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    let (task_set, needs_map, needed_by) = build_graph(tasks, needs)?;
    
    // remaining count
    let mut remaining: BTreeMap<String, usize> = BTreeMap::new();
    for t in &task_set {
        remaining.insert(t.clone(), needs_map[t].len());
    }
    
    // min-heap of ready tasks
    let mut heap: BinaryHeap<&String> = BinaryHeap::new();
    // BinaryHeap is max-heap, so we reverse ordering for min-heap
    for t in &task_set {
        if remaining[t] == 0 {
            heap.push(t);
        }
    }
    
    let mut result = Vec::new();
    while let Some(a) = heap.pop() {
        result.push(a.clone());
        // successors
        let succs: Vec<String> = needed_by[a].iter().cloned().collect();
        for c in succs {
            let r = remaining.get_mut(&c).unwrap();
            *r -= 1;
            if *r == 0 {
                heap.push(&c);
            }
        }
    }
    
    if result.len() != task_set.len() {
        // cycle
        let mut cycle_names: Vec<String> = task_set.iter()
            .filter(|t| !result.contains(*t))
            .cloned()
            .collect();
        cycle_names.sort();
        return Err(PlanError::Cycle(cycle_names));
    }
    
    Ok(result)
}
```

Wait, `BinaryHeap<&String>` with default ordering is a max-heap (largest first). For min-heap, I want smallest name first. So I need to reverse the ordering. Let me use a custom comparator or wrap in `Reverse`.

Actually, `BinaryHeap` pops the largest element. For a min-heap by string, I want to pop the smallest. So I should push `Reverse(&String)` or use a custom ordering.

Let me use `Reverse`. But `Reverse` needs `Ord`. `&String` implements `Ord` (compares by byte order via `str`'s Ord). Actually `&String` compares by the `String`'s Ord which is lexicographic byte order. Good.

Wait, does `&String` implement `Ord`? `String` implements `Ord`. `&T` implements `Ord` where `T: Ord`. So `&String: Ord`. And `Reverse(&String)` implements `Ord` too. Let me use `Reverse`.

Actually, let me reconsider. `BinaryHeap<Reverse<&String>>`. Pop gives `Reverse(&String)`, unwrap to get `&String`.

Hmm, but there's a lifetime issue. The heap holds references to strings in `task_set` or `remaining` or `needed_by`. Let me make sure the references are valid. When I push `&c` where `c` is a local `String`, that reference is invalid after the loop iteration! Let me be careful.

Let me restructure. I'll push references to elements that live long enough. The `task_set` is a `BTreeSet<String>` that lives for the whole function. So I can push `&String` references to `task_set` elements. But when I pop `c` and want to push it again, `c` is a local clone. 

Better approach: store indices or use owned strings in the heap. Let me use `BinaryHeap<Reverse<String>>` which owns the strings. That avoids lifetime issues.

```rust
use std::cmp::Reverse;
let mut heap: BinaryHeap<Reverse<String>> = BinaryHeap::new();
for t in &task_set {
    if remaining[t] == 0 {
        heap.push(Reverse(t.clone()));
    }
}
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
```

This is cleaner. `Reverse<String>` gives min-heap by String ordering (byte order). Good.

Now for batches:

```rust
pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let (task_set, needs_map, needed_by) = build_graph(tasks, needs)?;
    
    let mut remaining: BTreeMap<String, usize> = BTreeMap::new();
    for t in &task_set {
        remaining.insert(t.clone(), needs_map[t].len());
    }
    
    let mut batches: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = task_set.iter()
        .filter(|t| remaining[t] == 0)
        .cloned()
        .collect();
    current.sort();
    
    let mut done = 0usize;
    while !current.is_empty() {
        batches.push(current.clone());
        done += current.len();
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
    
    if done != task_set.len() {
        let mut cycle_names: Vec<String> = task_set.iter()
            .filter(|t| !done_set contains...)
            .cloned()
            .collect();
        ...
    }
}
```

Hmm, I need to track which tasks are done. Let me use a `BTreeSet<String>` for done tasks. Actually, `done` count tells me how many are done. If `done != task_set.len()`, there's a cycle. For the cycle names, I need to find tasks not done.

Let me track a `done` set:

```rust
let mut done_set: BTreeSet<String> = BTreeSet::new();
while !current.is_empty() {
    batches.push(current.clone());
    for a in &current {
        done_set.insert(a.clone());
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
    let mut cycle_names: Vec<String> = task_set.iter()
        .filter(|t| !done_set.contains(*t))
        .cloned()
        .collect();
    cycle_names.sort();
    return Err(PlanError::Cycle(cycle_names));
}
```

Since `task_set` is a BTreeSet, iterating gives sorted order, so `cycle_names` is already sorted. But I'll sort anyway for safety.

Wait, there's a subtle issue with the batches algorithm. When I decrement `remaining[c]` and it reaches 0, I add `c` to `next`. But `next` is processed as the next round. This is correct because `c`'s needs are all in earlier rounds (all tasks in current and previous rounds).

But wait, there's a subtle issue: within a single round processing, could a task be added to `next` multiple times? No, because `remaining[c]` reaches 0 exactly once. Good.

Also, could a task be in `current` and also added to `next` in the same iteration? No, because if `c` is in `current`, its remaining is already 0, and we only add to `next` when remaining reaches 0 during decrement. Since we process each task once, and remaining only decreases, this is fine.

Hmm wait, actually there's a subtle issue. Let me reconsider. When processing round `current`, I decrement remaining for successors. A successor `c` might have remaining reach 0 and be added to `next`. But what if `c` was already in `current`? That can't happen because if `c` is in `current`, its remaining was 0 at the start of this round, and we don't decrement it again (we only decrement successors of tasks in current). Actually, could `c` be both in `current` and a successor of another task in `current`? If `c` is in current, remaining[c] = 0. For `c` to be a successor of `a` (in current), `a` needs `c`. But then when we processed the round before, `c` would have been a successor of `a`... hmm, this is getting complicated. Let me think.

Actually, if `c` is in `current` (remaining[c] = 0), it means all of c's needs are in earlier rounds. If `a` is also in `current` and `a` needs `c`, then `c` is a need of `a`, so `c` must be in an earlier round (before current). But `c` is in current, contradiction. So `c` can't be in current if `a` (in current) needs `c`. Good, no double-processing.

Wait, unless there's a self-loop. If `c` needs `c`, then remaining[c] >= 1 always, so `c` never enters current. So no issue.

OK the algorithm is correct.

Now let me reconsider the error checking order. The problem says errors are checked in this order:
1. UnknownTask
2. Cycle

So first check all needs for unknown tasks, then check for cycles. My `build_graph` checks UnknownTask first (during iteration), then the cycle check happens after. Good.

Let me also double check: "The pairs are checked in order, the first name of a pair before the second". So for pair `(a, b)`, check `a` first, then `b`. In my loop, I check `a` then `b`. And I iterate pairs in order. So the first unknown encountered (in pair order, then within pair a before b) is returned. Good.

Let me now also handle the edge case: what if `tasks` is empty? Then `task_set` is empty, no needs (or needs would be unknown). If needs is empty, plan returns empty vec, batches returns empty vec. Good.

Let me reconsider the `build_graph` function. I iterate over `needs` and check unknown tasks. But I should check unknown tasks BEFORE building the graph? Actually, order matters. Let me check unknown tasks first for all pairs, then build. Actually, my current approach checks during building, which is fine as long as I check all pairs in order. Let me keep it but make sure the check happens before any cycle logic.

Actually, there's a subtle issue. If I build the graph and encounter an unknown task, I return immediately. But what if there's an unknown task AND a cycle? The UnknownTask should be reported first. Since I check unknown tasks during graph building (before cycle detection), this is correct.

But wait, what if a pair has an unknown task but I've already added some edges? That doesn't matter because I return immediately on the first unknown task.

Let me reconsider: should I check ALL pairs for unknown tasks before adding any edges? The problem says "The pairs are checked in order, the first name of a pair before the second". So I just need to find the first unknown. My approach finds it correctly.

Let me refine build_graph to check unknown tasks cleanly:

```rust
fn build_graph(tasks: &[&str], needs: &[(&str, &str)]) -> Result<(BTreeSet<String>, BTreeMap<String, BTreeSet<String>>, BTreeMap<String, BTreeSet<String>>), PlanError> {
    let task_set: BTreeSet<String> = tasks.iter().map(|s| s.to_string()).collect();
    
    let mut needs_map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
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
    
    for t in &task_set {
        needs_map.entry(t.clone()).or_default();
        needed_by.entry(t.clone()).or_default();
    }
    
    Ok((task_set, needs_map, needed_by))
}
```

This looks good.

Now, one concern: the `needs` map should not contain duplicate entries (a pair listed twice counts once). Using BTreeSet handles dedup.

Let me now write the full lib.rs.

Actually, let me reconsider whether I need `use std::cmp::Reverse`. Yes for the min-heap.

Let me also double-check the Display format. "printing as `unknown task: deploy` or `cycle among: a, b, c`". So `cycle among: a, b, c` with comma-space separator. My `names.join(", ")` gives "a, b, c". Good.

Let me also make sure `PlanError` derives are correct: `Debug, Clone, PartialEq, Eq`. The task gives these. I'll add `Display` and `Error` impls.

Now let me reconsider: "PlanError is a standard error, comparable with ==". So it needs `PartialEq` and `Eq` (already derived). "printing as ..." needs `Display`. "standard error" needs `std::error::Error`. Let me add all.

Let me write the final code.

```rust
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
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

    let mut needs_map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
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

    for t in &task_set {
        needs_map.entry(t.clone()).or_default();
        needed_by.entry(t.clone()).or_default();
    }

    Ok((task_set, needs_map, needed_by))
}

pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    let (task_set, needs_map, needed_by) = build_graph(tasks, needs)?;

    let mut remaining: BTreeMap<String, usize> = BTreeMap::new();
    for t in &task_set {
        remaining.insert(t.clone(), needs_map[t].len());
    }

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
            .filter(|t| !result.contains(*t))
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
            for c in &needed_by[a] {
                let r = remaining.get_mut(c).unwrap();
                *r -= 1;
                if *r == 0 {
                    current.push... 
                }
            }
        }
        ...
    }
}
```

Wait, I have a bug. In the batches loop, I'm iterating over `current` and pushing to `current` at the same time. That's a borrow issue and logic issue. Let me use a separate `next` vector.

Let me rewrite:

```rust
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
            .filter(|t| !done_set.contains(*t))
            .cloned()
            .collect();
        cycle_names.sort();
        return Err(PlanError::Cycle(cycle_names));
    }

    Ok(batches)
}
```

This is cleaner. Let me double check the borrow: `remaining.get_mut(c)` where `c` is `&String` from `&needed_by[a]`. `needed_by[a]` borrows `needed_by` immutably, and `remaining.get_mut(c)` borrows `remaining` mutably. These are different maps, so no conflict. Good.

Wait, `for c in &needed_by[a]` - here `c` is `&String`. Then `remaining.get_mut(c)` takes `&String`... `get_mut` takes `&Q` where `K: Borrow<Q>`. `String: Borrow<String>`, so `get_mut(&String)` works. Actually `get_mut` signature is `get_mut(&mut self, k: &Q) -> Option<&mut V>`. So I pass `&c` which is `&&String`? No. `c` is `&String`, so `&c` is `&&String`. Hmm.

Let me think. `for c in &needed_by[a]` iterates over `&String` values, so `c: &String`. Then `remaining.get_mut(c)` - `get_mut` expects `&Q`. If I pass `c` which is `&String`, then `Q = String`, and it works because `String: Borrow<String>`. So `remaining.get_mut(c)` with `c: &String` works. Good, no double reference.

Wait, let me double-check. `get_mut(&mut self, k: &Q)`. I call `remaining.get_mut(c)` where `c: &String`. So `k = c = &String`, meaning `&Q = &String`, so `Q = String`. And we need `K: Borrow<Q>` i.e. `String: Borrow<String>`. Yes. Good.

Similarly in plan: `for c in succs` where `succs: Vec<String>`, so `c: String`. Then `remaining.get_mut(&c)` - `&c: &String`, `Q = String`. Good.

Let me also check `needed_by[&a]` in plan. `a: String` (from `Reverse(a)`). `needed_by[&a]` - indexing with `&String`, `K = String`, `Q = String`, `String: Borrow<String>`. Good.

And `needs_map[t]` where `t: &String` from `for t in &task_set`. `needs_map[t]` - `t: &String`, indexing. Good.

Now let me reconsider the plan function's use of `remaining[t]` where `t: &String`. `remaining[t]` uses `Index`, which requires `K: Borrow<Q>`. `t: &String`, so `Q = String`, `String: Borrow<String>`. Good.

Let me also verify the `contains` in the cycle detection for plan: `!result.contains(*t)`. `result: Vec<String>`, `*t: String`. `contains` takes `&String`... `result.contains(*t)` - `*t: String`, `contains` expects `&Q` where `T: PartialEq<Q>`. Hmm, `contains(&self, x: &T)`. So it expects `&String`. `*t` is `String`, not `&String`. So I need `result.contains(&*t)` or `result.contains(t)` where `t: &String`. Wait, `t: &String` from `task_set.iter()` which yields `&String`. So `*t: String`. `result.contains(*t)` would pass `String` but `contains` wants `&String`. Let me use `result.contains(t)` where `t: &String`. Actually `contains` signature: `pub fn contains(&self, x: &T) -> bool`. So `x: &T = &String`. `t: &String`, so `result.contains(t)` works. Let me fix that.

Actually wait, in the filter closure `|t| !result.contains(*t)`, `t: &String`. `result.contains(*t)` - `*t: String`. `contains` wants `&String`. So this won't compile. Let me use `result.contains(t)` — but `t: &String`, and `contains` wants `&T = &String`. So `result.contains(t)` passes `t: &String`. 

Hmm, but actually there's subtlety. `Vec<String>::contains` has signature `fn contains(&self, x: &String) -> bool`. So I pass `&String`. `t` is `&String`, so `result.contains(t)` works directly. Let me use that.

Let me revise:
```rust
let mut cycle_names: Vec<String> = task_set
    .iter()
    .filter(|t| !result.contains(t))
    .cloned()
    .collect();
```
Here `t: &String`, `result.contains(t)` where `t: &String`. Good.

For batches, `done_set.contains(*t)` - `done_set: BTreeSet<String>`, `contains` wants `&String`. `*t: String`. So `done_set.contains(*t)` won't compile. Use `done_set.contains(t)` where `t: &String`. Let me fix.

```rust
let mut cycle_names: Vec<String> = task_set
    .iter()
    .filter(|t| !done_set.contains(t))
    .cloned()
    .collect();
```

Good.

Now let me reconsider: do I even need the `done_set` in batches, or can I just use the count? I use `done_set.len() != task_set.len()`. But I could track a count. Let me keep `done_set` for finding the cycle names. Actually, I can compute cycle names as tasks not in any batch. Let

Time is up. Stop thinking and write the final answer now.