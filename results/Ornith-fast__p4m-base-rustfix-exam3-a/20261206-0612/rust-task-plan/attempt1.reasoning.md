Let me analyze this task carefully.

We have a task scheduling problem. We need to implement two functions:
1. `plan(tasks, needs)` - returns a topological ordering (Kahn's algorithm with lexicographic tie-breaking)
2. `batches(tasks, needs)` - returns tasks grouped in rounds (also Kahn's algorithm but in batches)

Errors:
1. `PlanError::UnknownTask(name)` - a name used in `needs` is not in `tasks`. Checked in order, first name of a pair before second.
2. `PlanError::Cycle(names)` - some tasks can never be done. Names sorted.

Let me think about the data structures.

`tasks`: a list of names (duplicates count once). So I need to deduplicate.

`needs`: a list of pairs `(a, b)` meaning "a needs b". A pair listed twice counts once.

So `a needs b` means b must come before a.

For `plan`:
- Every task once, each one after all the tasks it needs.
- When more tasks could come next, the one with the smallest name (byte order) comes first.

This is Kahn's algorithm with a min-heap (or sorted selection) for tie-breaking.

For `batches`:
- Grouped in rounds.
- First round: every task that needs nothing.
- Each next round: every task whose needs are all in earlier rounds.
- Each round is sorted.

Let me think about the error checking order.

1. First check for UnknownTask. Iterate through needs in order. For each pair (a, b), check a first, then b. If either is not in tasks, return UnknownTask with the first missing one.

Wait, let me re-read: "The pairs are checked in order, the first name of a pair before the second". So for pair index 0, check a then b. Then pair index 1, check a then b. Return the first unknown.

2. Then check for Cycle.

Let me think about how to represent the graph.

Let me build a set of tasks (deduplicated). Actually, I need to preserve... no, the output should have every task once. So I deduplicate.

Let me create a mapping from name to index, or just work with the deduplicated sorted list.

Actually, let me think. For `plan`, the tie-breaking is by smallest name in byte order. For `batches`, each round is sorted.

Let me use a `HashSet<&str>` or `HashSet<String>` for tasks.

Let me think about the approach.

First, deduplicate tasks. Let me create a `HashSet<&str>` of task names.

Actually, since we need byte order comparison and we're dealing with `&str`, I can use a `BTreeSet<&str>` which keeps things sorted. But I also need to handle the "every task once" requirement.

Let me think about `needs`. Each pair (a, b) means a needs b, so b must be done before a. So there's an edge b -> a (b is a prerequisite for a).

For `plan`:
- Compute in-degree of each node (number of prerequisites).
- Actually, in-degree here: a needs b means b must come first. So a has an incoming edge from b. In-degree of a = number of tasks a needs.
- Start with nodes that have in-degree 0 (need nothing).
- Use a min-heap by name.
- Pop the smallest, add to result, then for each node that depends on it (i.e., a depends on popped node), decrement in-degree, and if it becomes 0, push to heap.

Wait, let me be careful. Let me define:
- `needs_of[a]` = set of tasks that a needs (prerequisites of a).
- `dependents[b]` = set of tasks that need b (i.e., tasks a such that a needs b).

In-degree of a = |needs_of[a]|.

Kahn's algorithm:
- Queue (min-heap) starts with all a where in-degree is 0.
- Pop smallest, append to result.
- For each d in dependents[popped]: decrement in-degree of d, if 0, push d.

If result has fewer tasks than total, there's a cycle.

For cycle detection: the tasks involved in a cycle are those that never reach in-degree 0. But wait, the cycle error should list "all of them" - tasks that can never be done because they need each other. 

Hmm, let me re-read: "some tasks can never be done, because they need each other (a task that needs itself included) or need such tasks. names lists all of them, sorted."

So the cycle error lists all tasks that can never be done. These are tasks that are part of a cycle or depend (transitively) on a cycle.

Wait, "need such tasks" - so if a task needs a task that's in a cycle, it also can never be done. So the set is: all tasks that are not in the result of Kahn's algorithm (i.e., all tasks that never reached in-degree 0).

Let me verify: In Kahn's algorithm, if we can't process all nodes, the remaining nodes are exactly those that are part of a cycle or downstream of a cycle. Because a node can only be processed if all its prerequisites are processed. If a node isn't processed, it means some prerequisite chain leads to a cycle.

So the cycle names = all tasks not in the result.

Let me double check with the self-loop case: task a needs a. Then in-degree of a is 1 (needs itself). It never reaches 0. So it's in the cycle set. Good.

Now, let me think about the order of checks. First UnknownTask, then Cycle. So even if there's a cycle, if there's an unknown task, we return UnknownTask first.

Let me now think about how to handle the deduplication and the "every task once" for the plan output.

Let me write the code.

```rust
use std::collections::{BTreeSet, HashSet, VecDeque};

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
    // Deduplicate tasks
    let task_set: BTreeSet<&str> = tasks.iter().copied().collect();
    
    // Check for unknown tasks
    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }
    
    // Build graph
    // needs_of[a] = set of prerequisites
    // dependents[b] = set of tasks that need b
    let mut needs_of: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut dependents: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut need_pairs: HashSet<(&str, &str)> = HashSet::new();
    
    for &(a, b) in needs {
        if need_pairs.insert((a, b)) {
            needs_of.entry(a).or_default().insert(b);
            dependents.entry(b).or_default().insert(a);
        }
    }
    
    // ... Kahn's algorithm
}
```

Wait, I need to be careful about deduplicating needs. "a pair listed twice counts once". So I dedupe pairs.

Let me use a HashSet for pairs to dedupe.

Let me reconsider. Let me use indices for efficiency, but since this is small, I can use names directly. Let me use names.

Actually, let me reconsider the structure. Let me use a HashMap from name to a set of prerequisites.

Let me rewrite:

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

fn build_graph<'a>(
    tasks: &'a [&'a str],
    needs: &[(&'a str, &'a str)],
) -> Result<BTreeSet<&'a str>, PlanError> {
    let task_set: BTreeSet<&str> = tasks.iter().copied().collect();
    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }
    Ok(task_set)
}
```

Hmm, let me just write each function separately for clarity, but share the validation.

Actually, let me think about the overall structure. Both functions need:
1. Deduplicate tasks.
2. Validate unknown tasks.
3. Build the graph (dedup needs).

Let me write a helper that returns the validated task set and the deduplicated needs.

Let me think about whether to use indices. Since we need byte-order sorting and output as strings, working with `&str` is fine. But for Kahn's algorithm, I'll use a BTreeSet or a BinaryHeap.

For `plan`, I'll use a BinaryHeap (max-heap by default, so I need Reverse) or a BTreeSet as the queue.

Let me use a BTreeSet<&str> as the "ready" set. Pop the smallest.

```rust
pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    let task_set: BTreeSet<&str> = tasks.iter().copied().collect();
    
    // Validate
    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }
    
    // Build graph
    let mut needs_of: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut dependents: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut seen_pairs: HashSet<(&str, &str)> = HashSet::new();
    
    for &(a, b) in needs {
        if seen_pairs.insert((a, b)) {
            needs_of.entry(a).or_default().insert(b);
            dependents.entry(b).or_default().insert(a);
        }
    }
    
    // In-degree
    let mut indegree: HashMap<&str, usize> = HashMap::new();
    for &t in &task_set {
        indegree.insert(t, needs_of.get(t).map(|s| s.len()).unwrap_or(0));
    }
    
    // Ready set
    let mut ready: BTreeSet<&str> = BTreeSet::new();
    for &t in &task_set {
        if indegree[t] == 0 {
            ready.insert(t);
        }
    }
    
    let mut result: Vec<String> = Vec::new();
    while let Some(t) = ready.pop_first() {
        result.push(t.to_string());
        for &d in dependents.get(t).unwrap_or(&HashSet::new()) {
            let deg = indegree.get_mut(d).unwrap();
            *deg -= 1;
            if *deg == 0 {
                ready.insert(d);
            }
        }
    }
    
    if result.len() != task_set.len() {
        // Cycle: all tasks not in result
        let result_set: HashSet<&str> = result.iter().map(|s| s.as_str()).collect();
        let mut cycle: Vec<String> = task_set.iter()
            .filter(|t| !result_set.contains(*t))
            .cloned()
            .collect();
        cycle.sort();
        return Err(PlanError::Cycle(cycle));
    }
    
    Ok(result)
}
```

Wait, task_set is a BTreeSet so it's already sorted, so `cycle` will be sorted. But let me sort anyway to be safe.

For `batches`:

```rust
pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let task_set: BTreeSet<&str> = tasks.iter().copied().collect();
    
    // Validate
    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }
    
    // Build graph
    let mut needs_of: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut seen_pairs: HashSet<(&str, &str)> = HashSet::new();
    
    for &(a, b) in needs {
        if seen_pairs.insert((a, b)) {
            needs_of.entry(a).or_default().insert(b);
        }
    }
    
    // Remaining needs to track
    let mut remaining: HashMap<&str, usize> = HashMap::new();
    for &t in &task_set {
        remaining.insert(t, needs_of.get(t).map(|s| s.len()).unwrap_or(0));
    }
    
    let mut done: HashSet<&str> = HashSet::new();
    let mut batches: Vec<Vec<String>> = Vec::new();
    
    loop {
        // Find all tasks whose needs are all done and not yet done
        let mut round: Vec<&str> = Vec::new();
        for &t in &task_set {
            if done.contains(t) {
                continue;
            }
            let needs = needs_of.get(t).unwrap_or(&HashSet::new());
            if needs.iter().all(|n| done.contains(n)) {
                round.push(t);
            }
        }
        
        if round.is_empty() {
            // No more can be done - cycle
            let mut cycle: Vec<String> = task_set.iter()
                .filter(|t| !done.contains(*t))
                .cloned()
                .collect();
            cycle.sort();
            return Err(PlanError::Cycle(cycle));
        }
        
        round.sort();
        let round_strings: Vec<String> = round.iter().map(|s| s.to_string()).collect();
        for &t in &round {
            done.insert(t);
        }
        batches.push(round_strings);
    }
}
```

Wait, there's a subtlety. The first round has "every task that needs nothing". A task that needs nothing has needs_of empty, so `needs.iter().all(...)` is true (vacuously). Good.

Each next round has "every task whose needs are all in earlier rounds". Since `done` accumulates all previously done tasks, this is correct.

But wait, there's a subtle issue. Consider a task t that needs b. In round 1, b is done. In round 2, t becomes available. But what if t also is needed... no. Let me re-check. The condition is that all needs are in `done`. Since we add the entire round to done at once, a task in the current round won't be considered available just because another task in the same round is done. That's correct - each round's tasks are computed based on previously completed rounds only.

Actually wait, let me re-read: "each next round has every task whose needs are all in earlier rounds." So yes, needs must be in earlier (completed) rounds, not the current round. My implementation adds the whole round to `done` after computing it. Good.

Let me double check the cycle detection in batches. If round is empty but there are still un-done tasks, that means those tasks have unmet needs that form a cycle. The cycle names = all un-done tasks. Good.

Now let me reconsider: is it possible that round is empty but all tasks are done? No, because if all tasks are done, we'd have exited... actually no. Let me think. If round is empty, we return an error. But if all tasks are done, then in the next iteration, no task is un-done, so round is empty, and we'd return an error incorrectly!

Wait, let me trace. Suppose all tasks can be done. We process rounds until all are done. After the last round, `done` contains all tasks. Then we loop again: round is empty (no un-done tasks). We return Cycle error. That's wrong!

I need to check if all tasks are done before checking if round is empty. Let me fix:

```rust
loop {
    if done.len() == task_set.len() {
        break;
    }
    let mut round: Vec<&str> = Vec::new();
    for &t in &task_set {
        if done.contains(t) {
            continue;
        }
        let needs = needs_of.get(t).unwrap_or(&HashSet::new());
        if needs.iter().all(|n| done.contains(n)) {
            round.push(t);
        }
    }
    
    if round.is_empty() {
        // cycle
        ...
    }
    ...
}
```

Good. Similarly, I should double check the plan function - it doesn't have this issue because it processes until ready is empty, and then checks if result length matches.

Actually wait, let me reconsider the plan function's cycle detection. After the while loop, if result.len() != task_set.len(), there's a cycle. The un-done tasks are those not in result. That's correct.

But hold on, let me reconsider. In the plan function, could there be a case where result has all tasks but... no. If all tasks are processed, result.len() == task_set.len(). If not, cycle. Good.

Let me reconsider the batches function once more. Actually, let me reconsider whether I even need the `remaining` HashMap. I don't think I used it. Let me remove it. Actually I declared it but didn't use it. Let me remove.

Let me also reconsider: for the plan function, do I need `needs_of` and `dependents`? Yes. For batches, I only need `needs_of`.

Let me reconsider the deduplication of needs. I use `seen_pairs` HashSet. That handles dedup.

Now, let me reconsider the validation order more carefully. "The pairs are checked in order, the first name of a pair before the second". So for each pair (a, b) in order, check a, then check b. Return the first unknown found. My implementation does this. Good.

Let me reconsider: what if a task name appears in `tasks` but also there's an unknown in needs. We return UnknownTask. Good.

Now, one more consideration: the `PlanError` should be "a standard error, comparable with ==". The derive `PartialEq, Eq` handles comparison. "printing as `unknown task: deploy` or `cycle among: a, b, c`". My Display impl handles this.

Wait, the task says "PlanError is a standard error, comparable with ==". "standard error" probably means it implements `std::error::Error`. Let me add that. Actually, "standard error" might just mean it's a standard Rust error type. Let me add `impl std::error::Error` to be safe, and the Display impl.

Hmm, but the original enum doesn't have Display or Error impl. The task says "printing as ...". So I need Display. Let me add both Display and Error impls.

Let me reconsider whether the derive should include anything else. The task says "comparable with ==" so PartialEq and Eq. Already there.

Let me now also think: should the cycle names be sorted in byte order? Yes, "sorted". BTreeSet iteration is sorted, and I sort explicitly. Good.

Let me reconsider the edge case: a task that needs itself. needs = [(a, a)]. task_set = {a}. Validation: a is in tasks, ok. Graph: needs_of[a] = {a}, dependents[a] = {a}. indegree[a] = 1. ready is empty. result is empty. result.len() (0) != task_set.len() (1). Cycle = [a]. Good.

For batches: needs_of[a] = {a}. Round 1: a needs a, a not done, so round empty. But done.len() (0) != task_set.len() (1), so we don't break. Round empty -> cycle [a]. Good.

Let me reconsider another case. tasks = [a, b], needs = [(a, b)]. a needs b, so b before a. 
- plan: needs_of[a] = {b}, needs_of[b] = {}. indegree[a] = 1, indegree[b] = 0. ready = {b}. Pop b, result = [b], decrement a's indegree to 0, ready = {a}. Pop a, result = [b, a]. Output [b, a]. Correct.
- batches: Round 1: b needs nothing, done. a needs b (not done), not in round. Round = [b]. Round 2: a needs b (done), round = [a]. Output [[b], [a]]. Correct.

Let me reconsider tie-breaking in plan. tasks = [b, a, c], needs = []. All in-degree 0. ready = {a, b, c} (BTreeSet sorted). Pop a, pop b, pop c. Result = [a, b, c]. Correct - smallest first.

Let me reconsider batches with the same. Round 1: all need nothing. Round = [a, b, c] sorted. Output [[a, b, c]]. Correct.

Now let me reconsider a more complex case for batches. tasks = [a, b, c, d], needs = [(a, c), (b, c), (c, d)]. 
- c needs d, a needs c, b needs c.
- Round 1: d needs nothing. a needs c (not done), b needs c (not done), c needs d (not done). Round = [d]. done = {d}.
- Round 2: c needs d (done). a needs c (not done), b needs c (not done). Round = [c]. done = {d, c}.
- Round 3: a needs c (done), b needs c (done). Round = [a, b]. done = {d, c, a, b}.
- Round 4: empty, but done.len() == 4 == task_set.len(), break.
- Output: [[d], [c], [a, b]]. Correct.

Now let me think about the imports. I need `std::collections::{BTreeSet, HashMap, HashSet}`.

Let me also reconsider: the function signatures take `&[&str]` and `&[(&str, &str)]`. I use `&str` references. Good.

Let me reconsider whether I should collect tasks into a BTreeSet or preserve order. The output for plan is sorted by the algorithm (Kahn with min selection). For batches, each round is sorted. So I don't need original task order. BTreeSet is fine.

Wait, but there's a subtle issue with deduplication. If tasks has duplicates, BTreeSet handles it. Good.

Let me also reconsider: what if `tasks` is empty? Then task_set is empty. needs must be empty too (otherwise unknown task). plan returns []. batches returns []. Good.

Let me reconsider the Display format once more. "unknown task: deploy" - so `unknown task: {name}`. "cycle among: a, b, c" - so `cycle among: {names joined by ", "}`. My impl does this. Good.

Now let me write the complete file.

Actually, let me reconsider using indices vs names for cleanliness. Names with references can be a bit messy with lifetimes, but it works. Let me keep it simple with names.

Actually, let me reconsider potential borrow issues. In the plan function, `task_set` is a `BTreeSet<&str>` borrowing from `tasks`. `needs_of` and `dependents` use `&str` keys. These all borrow from `tasks`/`needs`. Since `tasks` and `needs` are function parameters with the same lifetime, this should be fine.

Let me reconsider the `seen_pairs` - it stores `(&str, &str)`. HashSet of tuples of &str. That's fine as long as &str is Hash + Eq, which it is.

Let me also double-check: `needs_of.entry(a).or_default().insert(b)` - a and b are &str. Good.

Let me reconsider the indegree computation. I iterate over task_set and for each, get needs_of. Good.

Let me reconsider: in the while loop, `dependents.get(t).unwrap_or(&HashSet::new())` - t is &str. Good.

Let me write it out.

Actually, let me reconsider one thing about the cycle detection for `plan`. The problem says "names lists all of them, sorted" where "them" = tasks that can never be done. In Kahn's algorithm, the nodes not processed are exactly those in cycles or reachable-from... wait, no. Let me think again.

Actually, in Kahn's algorithm, a node is processed only after all its prerequisites are processed. If a node is not processed, it means at least one of its prerequisites was never processed, which propagates back to a cycle. So the unprocessed nodes are: nodes in cycles + nodes that (transitively) depend on cycle nodes. 

Hmm wait, but "need such tasks" - a task that needs a task in a cycle also can never be done. So yes, all unprocessed nodes. My detection (task_set minus result) captures exactly these. Good.

Let me verify with an example. tasks = [a, b, c], needs = [(a, b), (b, a), (c, a)]. 
- a needs b, b needs a (cycle between a and b), c needs a.
- indegree: a = 1 (needs b), b = 1 (needs a), c = 1 (needs a).
- ready is empty. result empty.
- Cycle = [a, b, c]. All three can never be done. Correct - c needs a which is in a cycle.

Good.

Now, let me also reconsider: is the order of cycle detection vs unknown task detection correct? We validate unknown tasks first (returning UnknownTask if any), then do the topological sort and detect cycles. Good.

But wait, there's a subtle ordering issue. What if there's both an unknown task AND a cycle? We return UnknownTask. Good, that matches "checked in this order: 1. UnknownTask, 2. Cycle".

Let me also reconsider: what if a pair references an unknown task but that task is not part of any cycle? We still return UnknownTask. Good.

Let me finalize the code.

Actually, let me reconsider whether I need to handle the case where the same task appears multiple times in `needs` with the same pair. Dedup handles it. What about different pairs that create the same edge? Pairs are (a, b), so (a, b) is unique. Dedup of pairs handles it.

Let me also think: could there be a pair (a, b) and (a, b) again? seen_pairs dedups. Good.

Let me write the final code.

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
    let task_set: BTreeSet<&str> = tasks.iter().copied().collect();

    // 1. Unknown task check
    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }

    // Build the dependency graph, deduplicating needs.
    let mut needs_of: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut dependents: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut seen: HashSet<(&str, &str)> = HashSet::new();
    for &(a, b) in needs {
        if seen.insert((a, b)) {
            needs_of.entry(a).or_default().insert(b);
            dependents.entry(b).or_default().insert(a);
        }
    }

    // Kahn's algorithm with lexicographic tie-breaking.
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
        if let Some(deps) = dependents.get_mut(t) {
            for &d in deps {
                let deg = indegree.get_mut(d).unwrap();
                *deg -= 1;
                if *deg == 0 {
                    ready.insert(d);
                }
            }
        }
    }

    if result.len() != task_set.len() {
        let done: HashSet<&str> = result.iter().map(String::as_str).collect();
        let mut cycle: Vec<String> = task_set
            .iter()
            .filter(|t| !done.contains(*t))
            .cloned()
            .collect();
        cycle.sort();
        return Err(PlanError::Cycle(cycle));
    }

    Ok(result)
}

pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let task_set: BTreeSet<&str> = tasks.iter().copied().collect();

    // 1. Unknown task check
    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }

    // Build the dependency graph, deduplicating needs.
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
            let mut cycle: Vec<String> = task_set
                .iter()
                .filter(|t| !done.contains(*t))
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

Wait, there's a borrow issue with `dependents.get_mut(t)` and then iterating `deps` while modifying `indegree`. Let me check. `deps` is a mutable borrow of `dependents[t]`. I iterate over `deps` (immutable use of deps), and modify `indegree` (a different map). That's fine since they're different maps. But `deps` is a `&mut HashSet<&str>`, and I'm iterating with `for &d in deps`. Iterating a &mut HashSet by value reference... `for &d in deps` - this iterates over `&mut HashSet`, which is not IntoIterator directly. Hmm.

Actually, `for &d in deps` where `deps: &mut HashSet<&str>`. Does `&mut HashSet` implement IntoIterator? Yes, `impl IntoIterator for &mut HashSet<T>` exists (since Rust 1.61 or so? Actually `&mut HashSet` implements IntoIterator). Let me check. Actually, `&mut HashSet<T>` implements `IntoIterator<Item = &T>`. So `for &d in deps` would give `d: &str` via pattern `&d`. That works.

But wait, to be safe, let me use `deps.iter()` instead:

```rust
if let Some(deps) = dependents.get_mut(t) {
    for &d in deps.iter() {
        ...
    }
}
```

Hmm, `deps.iter()` gives `impl Iterator<Item = &&str>`. So `for &d in deps.iter()` gives `d: &str`. Good.

Actually, let me reconsider. `dependents.get_mut(t)` returns `Option<&mut HashSet<&str>>`. Then `deps.iter()` where deps is `&mut HashSet<&str>`. `&mut HashSet::iter()`... Actually `HashSet::iter` takes `&self`, so `deps.iter()` works with `&mut HashSet` (auto-ref). It returns `Iter<&str>` yielding `&&str`? No. `HashSet<&str>::iter()` yields `&&str`? Let me think. `HashSet<T>::iter(&self) -> Iter<'_, T>` where `Iter` yields `&T`. So for `T = &str`, it yields `&&str`. So `for &d in deps.iter()` gives `d: &str`. Good.

Alternatively, I can avoid get_mut and just clone or use a different approach. But this should work.

Actually, to be safe and clear, let me collect the dependents first:

```rust
while let Some(t) = ready.pop_first() {
    result.push(t.to_string());
    let mut to_process: Vec<&str> = dependents.get(t).map(|s| s.iter().copied().collect()).unwrap_or_default();
    for d in to_process {
        let deg = indegree.get_mut(d).unwrap();
        *deg -= 1;
        if *deg == 0 {
            ready.insert(d);
        }
    }
}
```

This avoids the borrow issue entirely. `dependents.get(t)` returns `Option<&HashSet<&str>>`. `.map(|s| s.iter().copied().collect())` collects into `Vec<&str>`. Then I iterate. This is cleaner.

Let me use this approach.

Actually, I realize I should double check `ready.pop_first()`. `BTreeSet::pop_first` returns `Option<T>`. For `BTreeSet<&str>`, it returns `Option<&str>`. Good. This is stable since Rust 1.59.

Let me also reconsider `task_set.iter()` for BTreeSet<&str>. It yields `&&str`. So `.cloned()` gives `&str`? `.cloned()` on `Iterator<Item = &&str>` gives `Iterator<Item = &str>`. Good. Then `.filter(...)` and `.cloned()` again... wait I have two cloned calls. Let me re-check.

```rust
let mut cycle: Vec<String> = task_set
    .iter()  // Item = &&str
    .filter(|t| !done.contains(*t))  // t: &&str, *t: &str
    .cloned()  // Item = &str
    .collect();  // Vec<&str>
```

Wait, `filter` closure takes `&Item` = `&&&str`. So `t: &&&str`. `*t: &&str`. `done.contains(*t)` - done is `HashSet<&str>`, contains takes `&str`... `*t` is `&&str`, not `&str`. Hmm, mismatch.

Let me reconsider. `task_set.iter()` yields `&&str` (because task_set is `BTreeSet<&str>`, and `.iter()` yields `&T` = `&&str`).

`filter` receives `&Item` = `&(&&str)` = `&&&str`. So the closure param `t: &&&str`.

`*t: &&str`. `done.contains(*t)`: `contains(&self, x: &T)` where T = &str, so `contains(&x: &str)`. So I need to pass `&str`. `*t` is `&&str`. So I need `**t`? No wait.

Hmm, let me reconsider. `done: HashSet<&str>`. `done.contains(x)` where the signature is `fn contains(&self, x: &T) -> bool` with `T = &str`. So `x: &&str`. So `done.contains(*t)` where `*t: &&str`. That matches! `x: &&str`. 

Wait, `contains(&self, x: &T)`. T = &str. So `x: &T = &&str`. And `*t` where `t: &&&str`, `*t: &&str`. So `done.contains(*t)` passes `&str`... no. `*t: &&str`. And `x: &&str`. Match! Good.

Hmm wait, let me redo this. `t: &&&str`. `*t: &&str`. `done.contains(x)` needs `x: &&str`. `*t` is `&&str`. So `done.contains(*t)` works. 

Then `.cloned()` on `Iterator<Item = &&str>` (after filter, item is still `&&str`)... wait. `filter` doesn't change the item type. After `.iter()`, item is `&&str`. After `.filter(...)`, item is still `&&

Time is up. Stop thinking and write the final answer now.