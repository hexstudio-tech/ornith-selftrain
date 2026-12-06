Let me analyze this task carefully.

We need to implement two functions over the same input:
- `tasks`: a list of names (a name listed twice counts once)
- `needs`: a list of pairs `(a, b)` meaning "`a` needs `b`" (a pair listed twice counts once)

Two functions:
1. `plan(tasks, needs) -> Result<Vec<String>, PlanError>`: topological sort with lexicographic tie-breaking (smallest name in byte order comes first).
2. `batches(tasks, needs) -> Result<Vec<Vec<String>>, PlanError>`: grouped in rounds (Kahn's algorithm by levels).

Errors checked in this order:
1. `PlanError::UnknownTask(name)`: a name used in `needs` is not in `tasks`. The pairs are checked in order, the first name of a pair before the second.
2. `PlanError::Cycle(names)`: some tasks can never be done, because they need each other (a task that needs itself included) or need such tasks. `names` lists all of them, sorted.

`PlanError` is a standard error, comparable with `==`, printing as `unknown task: deploy` or `cycle among: a, b, c`.

Let me think about the details.

First, `tasks` is a list of names, duplicates count once. So we need to deduplicate.

`needs` is a list of pairs, duplicates count once.

Let me think about the error checking order:
1. First check for UnknownTask. For each pair in order, check the first name, then the second name. If either is not in `tasks`, return `UnknownTask(name)`.

Wait, let me re-read: "The pairs are checked in order, the first name of a pair before the second". So for each pair `(a, b)`, we check `a` first, then `b`. If `a` is unknown, return `UnknownTask(a)`. If `a` is known but `b` is unknown, return `UnknownTask(b)`.

2. Then check for Cycle. `names` lists all tasks that can never be done. These are tasks involved in cycles or that depend (transitively) on cycles.

Actually, let me think. "some tasks can never be done, because they need each other (a task that needs itself included) or need such tasks."

So a task can never be done if it's part of a cycle, or if it transitively needs a task that's part of a cycle.

Wait, let me think again. If `a` needs `b`, and `b` needs `c`, and `c` needs `b` (cycle between b and c), then `a` can never be done either because `b` and `c` can never be done.

So the set of "can never be done" tasks = tasks that are in a cycle OR transitively depend on a task in a cycle.

Hmm, but actually let me reconsider. The tasks that can be done are those whose dependencies can all be satisfied. A task can be done if all its needs can be done. So the tasks that can never be done are those that either:
- Are in a cycle, or
- Need (transitively) a task that can never be done.

Let me think about how to compute this.

Actually, the standard approach: do a topological sort. If we can't topologically sort all tasks, then there's a cycle. The tasks that can't be done are those remaining after Kahn's algorithm (tasks with remaining in-degree).

Wait, but Kahn's algorithm: we start with tasks that have no needs (in-degree 0). We remove them, decrement in-degrees, and repeat. The tasks that remain at the end (never reached in-degree 0) are the ones that can never be done.

Let me define the graph. `a` needs `b` means `b` must come before `a`. So there's an edge from `b` to `a` (b must be done before a). In-degree of `a` = number of needs of `a`.

Kahn's algorithm:
- Compute in-degree of each node = number of distinct needs.
- Queue all nodes with in-degree 0.
- While queue not empty: pop a node, add to result, for each node that needs it (out-edges), decrement in-degree, if 0 add to queue.
- If result doesn't contain all nodes, the remaining nodes are in cycles or depend on cycles.

For `plan`, we want lexicographic order among available tasks. So use a priority queue (min-heap) instead of a regular queue.

For `batches`, we want rounds. Each round = all tasks with in-degree 0 at that point (after removing previous rounds).

Let me now think about the details.

First, deduplicate `tasks`. Let me use a `BTreeSet` or `HashMap`. Since we need byte-order comparison, `BTreeSet<String>` or `BTreeMap` would work well because `BTreeSet` uses `Ord` which for `String` is byte-order (lexicographic by bytes). Actually, Rust's `String`/`str` `Ord` is lexicographic by bytes. Let me verify: yes, `str` implements `Ord` by comparing bytes lexicographically.

Let me use a `BTreeMap<String, ...>` or just a `BTreeSet<String>` for the set of tasks, and a `BTreeMap<String, BTreeSet<String>>` for the needs (adjacency).

Let me think about the structure.

```rust
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::BinaryHeap;
use std::cmp::Ordering;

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
```

Now for the functions.

Let me build the set of tasks first.

```rust
let task_set: BTreeSet<String> = tasks.iter().map(|s| s.to_string()).collect();
```

Wait, `tasks` is `&[&str]`. So `tasks.iter()` gives `&&str`. Let me handle that.

```rust
let task_set: BTreeSet<String> = tasks.iter().copied().map(|s| s.to_string()).collect();
```

Actually `tasks.iter()` yields `&&str`, `.copied()` would need `&str: Copy`, which it is. So `.copied()` gives `&str`. Then `.map(|s| s.to_string())`.

Now check for UnknownTask.

```rust
for &(a, b) in needs {
    if !task_set.contains(a) {
        return Err(PlanError::UnknownTask(a.to_string()));
    }
    if !task_set.contains(b) {
        return Err(PlanError::UnknownTask(b.to_string()));
    }
}
```

Wait, the order: "The pairs are checked in order, the first name of a pair before the second". So for each pair, check `a` first, then `b`. Yes, that's what I have.

Now build the graph.

```rust
// needs_of[a] = set of tasks that a needs
let needs_of: BTreeMap<String, BTreeSet<String>> = task_set.iter().map(|t| (t.clone(), BTreeSet::new())).collect();
// adj[b] = set of tasks that need b (out-edges)
let adj: BTreeMap<String, BTreeSet<String>> = task_set.iter().map(|t| (t.clone(), BTreeSet::new())).collect();

for &(a, b) in needs {
    needs_of.get_mut(&a).unwrap().insert(b.to_string());
    adj.get_mut(&b).unwrap().insert(a.to_string());
}
```

Wait, pairs listed twice count once. Since we use `BTreeSet`, duplicates are automatically handled.

Now compute in-degrees.

```rust
let mut indegree: BTreeMap<String, usize> = BTreeMap::new();
for t in &task_set {
    indegree.insert(t.clone(), needs_of[t].len());
}
```

For `plan` (lexicographic topological sort):

```rust
use std::collections::BinaryHeap;
use std::cmp::Reverse;

let mut result: Vec<String> = Vec::new();
// min-heap
let mut heap: BinaryHeap<Reverse<String>> = BinaryHeap::new();
for t in &task_set {
    if indegree[t] == 0 {
        heap.push(Reverse(t.clone()));
    }
}
while let Some(Reverse(node)) = heap.pop() {
    result.push(node.clone());
    // for each task that needs node
    let mut successors: Vec<String> = adj[&node].iter().cloned().collect();
    successors.sort();
    for s in successors {
        let d = indegree.get_mut(&s).unwrap();
        *d -= 1;
        if *d == 0 {
            heap.push(Reverse(s));
        }
    }
}

if result.len() != task_set.len() {
    // cycle
    let mut cycle_names: Vec<String> = task_set.iter().cloned().filter(|t| !result.contains(t)).collect();
    cycle_names.sort();
    return Err(PlanError::Cycle(cycle_names));
}

Ok(result)
```

Wait, `adj[&node]` — I need to make sure the key exists. Since all tasks are in `adj`, it should be fine. But indexing a `BTreeMap` with `[]` panics if the key doesn't exist. Since `node` is a task, it's in `adj`. OK.

Actually, let me use `.get(&node).cloned().unwrap_or_default()` to be safe.

For `batches`:

```rust
let mut indegree: BTreeMap<String, usize> = BTreeMap::new();
for t in &task_set {
    indegree.insert(t.clone(), needs_of[t].len());
}

let mut batches: Vec<Vec<String>> = Vec::new();
let mut done: BTreeSet<String> = BTreeSet::new();
while done.len() < task_set.len() {
    // find all tasks with indegree 0 not yet done
    let mut round: Vec<String> = task_set.iter().cloned()
        .filter(|t| !done.contains(t) && indegree[t] == 0)
        .collect();
    if round.is_empty() {
        // cycle
        let mut cycle_names: Vec<String> = task_set.iter().cloned()
            .filter(|t| !done.contains(t))
            .collect();
        cycle_names.sort();
        return Err(PlanError::Cycle(cycle_names));
    }
    round.sort();
    for t in &round {
        done.insert(t.clone());
    }
    batches.push(round);
    // decrement indegree of successors
    for t in &round {
        for s in &adj[t] {
            indegree.insert(s.clone(), indegree[s] - 1);
        }
    }
}

Ok(batches)
```

Hmm wait, there's a subtlety. Let me reconsider. In `batches`, each round has every task whose needs are all in earlier rounds. So round 0 = tasks with no needs. Round 1 = tasks whose needs are all in round 0. Etc.

My approach: compute indegree = number of needs. Round = tasks with indegree 0 not yet done. Then remove them and decrement. This is correct.

But wait, I need to be careful. Let me re-examine. The number of needs of a task = size of `needs_of[a]`. Since `needs_of` uses a `BTreeSet`, duplicates are removed. Good.

Let me reconsider the cycle detection for `batches`. If at some point no task has indegree 0 but there are still unfinished tasks, those remaining tasks form (or depend on) a cycle. So return `Cycle` with those tasks sorted.

Actually, the remaining tasks (not done) are exactly the tasks that can never be done. Let me double check: after Kahn's algorithm, the remaining tasks are those that couldn't be placed. These are tasks in cycles or depending on cycles. Yes.

Let me reconsider whether the `plan` and `batches` should share code. They could, but let me keep them separate for clarity, or factor out the cycle detection.

Actually, let me think about whether I can compute the "can never be done" set once and reuse. But the error checking is the same for both, so let me just compute it in each.

Hmm, actually, let me reconsider. Let me factor out a helper that does the topological analysis.

Let me reconsider the whole thing. Let me write a helper that:
1. Builds task set.
2. Checks UnknownTask.
3. Builds graph.
4. Returns the graph structures.

Then `plan` and `batches` use it.

Actually, let me just write it cleanly.

Let me reconsider the byte-order requirement. "the one with the smallest name (in byte order) comes first." Rust's `String`/`str` `PartialOrd`/`Ord` compares lexicographically by bytes. So `BTreeSet<String>` and `BinaryHeap<Reverse<String>>` both use byte order. Good.

Wait, let me double-check: Rust's `str` comparison. From the docs: "The default comparison method for `str` is lexicographic, based on the byte values of the UTF-8 encoding." Yes. So `BTreeSet` orders by byte order. Good.

Now let me reconsider the `plan` function's tie-breaking. "When more tasks could come next, the one with the smallest name (in byte order) comes first." This is exactly a min-heap based Kahn's algorithm. Good.

Let me also double check: the `plan` output should have "every task once". Since we deduplicate tasks and each task is added once, good.

Let me reconsider the cycle names. "names lists all of them, sorted." Sorted in byte order. `BTreeSet` iteration gives sorted order, so filtering from `task_set` gives sorted order. Good.

Let me now also think about edge cases:
- Empty tasks: `plan` returns `Ok(vec![])`, `batches` returns `Ok(vec![])`.
- A task that needs itself: `(a, a)`. Then `needs_of[a] = {a}`, indegree of `a` = 1. It never reaches 0. So it's a cycle. Good. And it's included in cycle names.

Wait, but there's a subtlety with self-loops and the adjacency. If `a` needs `a`, then `adj[a]` contains `a`. When we process `a`... but `a` never gets processed because indegree is 1. So it stays. Good.

But wait, in the `plan` function, when we pop `a` and look at successors, we'd decrement `a`'s indegree. But `a` never gets popped because its indegree never reaches 0 (it starts at 1 and the only way to decrement is if `a` is processed, which requires indegree 0). So it's fine.

Hmm, but actually let me reconsider. If `a` needs `a`, indegree[a] = 1. It's never added to the heap. So it's never popped. So it remains in the result check. Good.

Let me reconsider the UnknownTask check for self-loops. `(a, a)` where `a` is in tasks. Both checks pass. Good.

Now, let me reconsider: what if a pair has the same name twice but it's a valid task? Like `(a, a)`. That's a self-loop, handled as cycle.

Let me also think: what if `needs` is empty? Then no UnknownTask, no cycle (assuming tasks exist). `plan` returns tasks sorted (since all have indegree 0, min-heap gives sorted order). `batches` returns one round with all tasks sorted.

Wait, is that right? If `needs` is empty, all tasks have indegree 0. `plan` min-heap pops them in sorted order. Good. `batches` round 0 = all tasks sorted. Good.

Let me now write the code.

Actually, let me reconsider the structure to avoid duplication. Let me create a helper.

```rust
fn build_graph(tasks: &[&str], needs: &[(&str, &str)]) -> Result<(BTreeSet<String>, BTreeMap<String, BTreeSet<String>>, BTreeMap<String, BTreeSet<String>>), PlanError> {
    let task_set: BTreeSet<String> = tasks.iter().copied().map(|s| s.to_string()).collect();
    
    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }
    
    let mut needs_of: BTreeMap<String, BTreeSet<String>> = task_set.iter().map(|t| (t.clone(), BTreeSet::new())).collect();
    let mut adj: BTreeMap<String, BTreeSet<String>> = task_set.iter().map(|t| (t.clone(), BTreeSet::new())).collect();
    
    for &(a, b) in needs {
        needs_of.get_mut(&a.to_string()).unwrap().insert(b.to_string());
        adj.get_mut(&b.to_string()).unwrap().insert(a.to_string());
    }
    
    Ok((task_set, needs_of, adj))
}
```

Hmm, `a.to_string()` in the loop — `a` is `&str`. Let me just use `a` directly with `.to_string()`.

Actually, let me reconsider. In the loop `for &(a, b) in needs`, `a` and `b` are `&str`. `needs_of.get_mut(&a)` — `get_mut` takes `&Q` where `Q: Borrow<str>`. Since `a: &str` and the key is `String`, `get_mut(&a)` — hmm, `&a` is `&&str`. Let me think. `BTreeMap<String, _>::get_mut` signature is `pub fn get_mut<Q>(&mut self, k: &Q) -> Option<&mut V> where String: Borrow<Q>, Q: Ord`. So we need `&Q` where `String: Borrow<Q>`. `String: Borrow<str>`, so `Q = str`, and we pass `&str`. So `needs_of.get_mut(a)` where `a: &str` works. Good.

Let me rewrite:

```rust
for &(a, b) in needs {
    needs_of.get_mut(a).unwrap().insert(b.to_string());
    adj.get_mut(b).unwrap().insert(a.to_string());
}
```

`needs_of.get_mut(a)` — `a: &str`, so this is `get_mut(&str)`. Good. `.insert(b.to_string())` inserts the owned string. Good.

Now for `plan`:

```rust
pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    let (task_set, needs_of, adj) = build_graph(tasks, needs)?;
    
    let mut indegree: BTreeMap<String, usize> = BTreeMap::new();
    for t in &task_set {
        indegree.insert(t.clone(), needs_of[t].len());
    }
    
    use std::collections::BinaryHeap;
    use std::cmp::Reverse;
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
        let mut cycle_names: Vec<String> = task_set.iter().cloned()
            .filter(|t| !result.contains(t))
            .collect();
        cycle_names.sort();
        return Err(PlanError::Cycle(cycle_names));
    }
    
    Ok(result)
}
```

Wait, `indegree[t]` — indexing with `t: &String`. `BTreeMap<String, usize>::index` takes `&String`. `t` is `&String` (from `for t in &task_set` where `task_set: BTreeSet<String>`, so `t: &String`). Good.

For `batches`:

```rust
pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let (task_set, needs_of, adj) = build_graph(tasks, needs)?;
    
    let mut indegree: BTreeMap<String, usize> = BTreeMap::new();
    for t in &task_set {
        indegree.insert(t.clone(), needs_of[t].len());
    }
    
    let mut batches: Vec<Vec<String>> = Vec::new();
    let mut done: BTreeSet<String> = BTreeSet::new();
    
    while done.len() < task_set.len() {
        let mut round: Vec<String> = task_set.iter().cloned()
            .filter(|t| !done.contains(t) && indegree[t] == 0)
            .collect();
        
        if round.is_empty() {
            let mut cycle_names: Vec<String> = task_set.iter().cloned()
                .filter(|t| !done.contains(t))
                .collect();
            cycle_names.sort();
            return Err(PlanError::Cycle(cycle_names));
        }
        
        round.sort();
        for t in &round {
            done.insert(t.clone());
        }
        batches.push(round);
        
        for t in &round {
            if let Some(successors) = adj.get(t) {
                for s in successors {
                    let d = indegree.get_mut(s).unwrap();
                    *d -= 1;
                }
            }
        }
    }
    
    Ok(batches)
}
```

Let me double check the `indegree[t]` in the filter. `t` is `&String`. `indegree[t]` — indexing. Good.

Hmm, one concern: in the `batches` loop, I compute `round` by filtering. But I decrement indegrees after processing the round. Let me trace through.

Round 0: tasks with indegree 0. These are tasks with no needs. Correct.
After round 0: for each task in round 0, decrement indegree of tasks that need it. So a task in round 1 has all its needs in round 0, meaning its indegree was decremented to 0 after round 0. Correct.

Wait, let me double-check. Task `x` needs `a` and `b`. `a` and `b` are in round 0. After round 0, `x`'s indegree is decremented twice (once for `a`, once for `b`), from 2 to 0. So in round 1, `x` has indegree 0. Correct.

But what if `x` needs `a` (round 0) and `c` (round 1)? After round 0, `x`'s indegree is 1 (decremented once for `a`). After round 1, `x`'s indegree is 0 (decremented for `c`). So `x` is in round 2. Correct.

Good.

Now let me reconsider the cycle detection in `batches`. If there's a cycle, some tasks never reach indegree 0. So `round` becomes empty while `done.len() < task_set.len()`. Then we return `Cycle` with the remaining tasks. Correct.

Let me reconsider whether the remaining tasks are exactly the "can never be done" tasks. Yes, because a task is only added to `done` when its indegree reaches 0, which requires all its needs to be done. If a task is never added, it can never be done. And the remaining tasks are exactly those never added. Correct.

Now, let me reconsider the `plan` cycle detection. `result` contains all tasks that were successfully ordered. If `result.len() != task_set.len()`, the missing tasks are the ones that can never be done. Correct.

Let me reconsider: are the cycle names the same for both functions? Yes, both compute the set of tasks that can never be done. Good.

Now let me reconsider the Display implementation. "printing as `unknown task: deploy` or `cycle among: a, b, c`". 

For `UnknownTask("deploy")`: "unknown task: deploy". 
For `Cycle(vec!["a", "b", "c"])`: "cycle among: a, b, c". 

`names.join(", ")` gives "a, b, c". So `write!(f, "cycle among: {}", names.join(", "))`. Good.

Let me also make sure `PlanError` is a "standard error". This means it should implement `std::error::Error`. I've added `impl std::error::Error for PlanError {}`. And `Display`. Good.

"comparable with `==`" — it derives `PartialEq, Eq`. Good.

Let me reconsider the imports. I need:
- `std::collections::BTreeMap`
- `std::collections::BTreeSet`
- `std::collections::BinaryHeap`
- `std::cmp::Reverse`

Let me put them at the top.

Actually, `Reverse` is in `std::cmp`. Let me import it.

Let me reconsider whether I need `BinaryHeap` to be a max-heap with `Reverse` for min-heap behavior. `BinaryHeap` is a max-heap by default. `Reverse(x)` reverses the ordering, so the largest `Reverse` = smallest `x` is on top. So `pop()` gives the smallest `String`. Good.

Let me now also reconsider: the problem says "a name listed twice counts once" for tasks. My `BTreeSet` handles that. "a pair listed twice counts once" for needs. My `BTreeSet` in `needs_of` and `adj` handles that. Good.

Let me reconsider the UnknownTask check once more. "a name used in `needs` is not in `tasks`." So we only check names in `needs`, not in `tasks` (though tasks are the universe). "The pairs are checked in order, the first name of a pair before the second." So iterate pairs in order, check `a` then `b`. Good.

Wait, one more consideration. Should the UnknownTask check happen before or after deduplication? It doesn't matter for correctness since we check against `task_set` which is deduplicated. The order of checking is based on `needs` order. Good.

Let me also think: what if `needs` contains a pair where `a` appears multiple times across different pairs? Like `(a, b)` and `(a, c)`. Both are checked. If `b` is unknown, we return `UnknownTask(b)` when processing the first pair. Good.

Let me reconsider: what if the same unknown name appears in multiple pairs? We return on the first occurrence. Good.

Now let me write the final code.

Actually, let me reconsider the helper function signature and whether to inline. Let me keep the helper for cleanliness.

Let me reconsider potential issues with `needs_of[t].len()` where `t: &String`. `needs_of` is `BTreeMap<String, BTreeSet<String>>`. `needs_of[t]` indexes with `&String`. Good.

Let me also double check: in `build_graph`, I create `needs_of` and `adj` with all tasks having empty sets. Then I populate them. Good.

Let me reconsider: do I even need `needs_of`? For `plan` and `batches`, I need indegree = number of needs = `needs_of[a].len()`. And I need `adj` for successors. So yes, I need both. Actually, indegree = `needs_of[a].len()`. Alternatively, indegree = number of edges into `a` = `adj... ` no. Let me think.

`adj[b]` = set of tasks that need `b`. So the number of tasks needing `a` = `adj[a].len()`. Hmm, but indegree of `a` (in the sense of "number of prerequisites") = number of needs of `a` = `needs_of[a].len()`.

In Kahn's algorithm, in-degree = number of incoming edges. If edge is `b -> a` (b must come before a), then incoming edges to `a` = edges from `b` where `b` is a need of `a` = `needs_of[a].len()`. So indegree of `a` = `needs_of[a].len()`. And successors of `b` = `adj[b]` = tasks that need `b`. When we process `b`, we decrement indegree of tasks in `adj[b]`. Correct.

So I need both `needs_of` (for initial indegree) and `adj` (for successors). Good.

Actually, I realize I could compute indegree directly from `adj`: indegree of `a` = number of edges pointing to `a`. Edge `b -> a` exists iff `a` needs `b`, i.e., `a ∈ adj[b]`. So the number of edges pointing to `a` = number of `b` such that `a ∈ adj[b]` = `needs_of[a].len()`. Same thing. So I do need `needs_of` for indegree, or I could count. Let me just use `needs_of`.

Alternatively, indegree of `a` = count of `b` in tasks such that `(a, b) ∈ needs`. That's `needs_of[a].len()`. OK.

Let me finalize.

Actually, let me reconsider using `BTreeMap` vs `HashMap`. For deterministic ordering and byte-order comparison, `BTreeMap`/`BTreeSet` are ideal. Good.

Let me write the final code.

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
) -> Result<(BTreeSet<String>, BTreeMap<String, BTreeSet<String>>, BTreeMap<String, BTreeSet<String>>), PlanError> {
    let task_set: BTreeSet<String> = tasks.iter().copied().map(|s| s.to_string()).collect();

    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }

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
        let mut round: Vec<String> = task_set
            .iter()
            .cloned()
            .filter(|t| !done.contains(t) && indegree[t] == 0)
            .collect();

        if round.is_empty() {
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

Wait, there's a subtle issue with `indegree[t]` in the filter for `batches`. `t` is `&String` (from `task_set.iter().cloned()`... no wait). Let me look: `.filter(|t| ...)` where `t: &String`. `indegree[t]` — indexing `BTreeMap<String, usize>` with `&String`. Good.

Hmm, but actually in the filter closure, `t` is `&String` because the iterator yields `String` and `filter` gives `&String`. So `indegree[t]` indexes with `&String`. Good. And `done.contains(t)` — `contains` takes `&Q` where `String: Borrow<Q>`. `t: &String`, so `Q = String`, `String: Borrow<String>`. Good.

Let me double check `adj.get(t)` in the successor loop. `t: &String` (from `for t in &round` where `round: Vec<String>`, so `t: &String`). `adj.get(t)` — `get` takes `&Q`. `t: &String`, so `Q = String`. Good.

And `indegree.get_mut(s)` where `s: &String` (from `for s in successors` where `successors: &BTreeSet<String>`, so `s: &String`). `get_mut` takes `&Q`. Good.

Let me reconsider the `plan` function's `adj.get(&node)`. `node: String` (from `Reverse(node)`). `adj.get(&node)` — `get` takes `&Q`. `&node: &String`, so `Q = String`. Good.

Now, let me reconsider a potential issue: in `plan`, when I do `heap.push(Reverse(s.clone()))`, `s: &String`, `s.clone(): String`. Good.

Let me reconsider the edge case where `tasks` is empty and `needs` is empty. `task_set` is empty. `build_graph` returns empty sets. `plan`: `indegree` empty, heap empty, `result` empty, `result.len() == 0 == task_set.len() == 0`. Returns `Ok(vec![])`. Good. `batches`: `done.len() == 0 == task_set.len() == 0`, loop doesn't execute, returns `Ok(vec![])`. Good.

Edge case: `tasks = ["a"]`, `needs = [("a", "a")]`. `task_set = {a}`. UnknownTask check: `a` in tasks, `a` in tasks. OK. `needs_of[a] = {a}`, `adj[a] = {a}`. indegree[a] = 1. heap empty (no indegree 0). result empty. `result.len() = 0 != 1`. Cycle: cycle_names = {a}. Returns `Err(Cycle(["a"]))`. Good.

Edge case: `tasks = ["a", "b"]`, `needs = [("a", "b")]`. `a` needs `b`. indegree[a] = 1, indegree[b] = 0. heap = {b}. Pop b, result = [b]. successors of b = {a}, decrement indegree[a] to 0, push a. Pop a, result = [b, a]. Returns `Ok([b, a])`. Good.

Edge case for batches: `tasks = ["a", "b"]`, `needs = [("a", "b")]`. Round 0: tasks with indegree 0 = {b}. round = [b]. done = {b}. rounds = [[b]]. Decrement indegree of successors of b = {a}, indegree[a] = 0. Round 1: tasks with indegree 0 not done = {a}. round = [a]. done = {a, b}. rounds = [[b], [a]]. done.len() = 2 = task_set.len(). Loop ends. Returns `Ok([[b], [a]])`. Good.

Now let me reconsider the tie-breaking in `plan` more carefully. Suppose `tasks = ["c", "a", "b"]`, `needs = []`. All indegree

Time is up. Stop thinking and write the final answer now.