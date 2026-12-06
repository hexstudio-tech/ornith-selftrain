The errors are because I'm using `&str` (borrowed) references but then trying to mutate them. The core problem is that `deps` is `BTreeMap<&str, usize>` and I'm trying to mutate through a `&` reference. Since the keys are borrowed from the input slices, I can't mutate the map through a shared reference.

Let me rethink the approach. I should use indices or owned `String` keys, or use a different structure.

The cleanest approach: map each task name to an index, then use vectors indexed by index. This avoids the lifetime/mutation issues entirely.

Let me rewrite:

1. Build a map from name -> index.
2. `deps: Vec<usize>` for outstanding needs count.
3. `dependents: Vec<Vec<usize>>` reverse adjacency.
4. Run Kahn's algorithm using indices.
5. Convert back to names.

Let me rewrite the whole thing.

Actually, the issue with `unwrap_or(&[])` is that `&[]` infers to an empty array `[_; 0]` rather than `Vec<&str>`. I can fix that with `unwrap_or(&Vec::<&str>::new())` or use `match`. But the bigger issue is mutation through `&` references.

Let me use indices approach.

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

pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    let (order, deps, dependents) = build_graph(tasks, needs)?;
    // order: Vec<&str> in byte order
    // deps: Vec<usize>
    // dependents: Vec<Vec<usize>>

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
        let mut names: Vec<String> = (0..order.len())
            .filter(|&i| deps[i] != 0)
            .map(|&i| order[i].to_string())
            .collect();
        names.sort();
        return Err(PlanError::Cycle(names));
    }

    Ok(result)
}

pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let (order, mut deps, dependents) = build_graph(tasks, needs)?;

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
        let mut names: Vec<String> = (0..order.len())
            .filter(|&i| deps[i] != 0)
            .map(|&i| order[i].to_string())
            .collect();
        names.sort();
        return Err(PlanError::Cycle(names));
    }

    Ok(batches)
}

fn build_graph<'a, 'b>(
    tasks: &'b [&'a str],
    needs: &'b [(&'a str, &'a str)],
) -> Result<(Vec<&'a str>, Vec<usize>, Vec<Vec<usize>>), PlanError> {
    let task_set: BTreeSet<&'a str> = tasks.iter().copied().collect();

    for &(a, b) in needs {
        if !task_set.contains(a) {
            return Err(PlanError::UnknownTask(a.to_string()));
        }
        if !task_set.contains(b) {
            return Err(PlanError::UnknownTask(b.to_string()));
        }
    }

    let need_set: BTreeSet<(&'a str, &'a str)> = needs.iter().copied().collect();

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
```

Wait, there's a subtlety with the cycle detection. When I decrement `deps[dep]` during processing, tasks that are part of a cycle will never reach 0, so their `deps[i]` will remain > 0. But there's a subtle issue: in the `plan` function, after the loop, I check `deps[i] != 0`. But during the Kahn's algorithm, I decrement deps for tasks that get processed. Tasks in a cycle never get processed, so their deps stay positive. However, tasks that depend on cycle tasks also never get processed... but their deps might have been decremented if some of their dependencies were processed. Let me think.

Actually the standard approach: a task is "done-able" iff it can be topologically ordered. Tasks in a cycle or depending on a cycle never reach in-degree 0. So after Kahn's, the remaining tasks (with deps > 0) are exactly those that can never be done. That's what the spec wants: "`names` lists all of them, sorted" — all tasks that can never be done.

Wait, let me re-read: "some tasks can never be done, because they need each other (a task that needs itself included) or need such tasks." Yes, so it's all tasks that can never be done, which is exactly the set with remaining in-degree > 0 after Kahn's algorithm. 

But wait — there's a subtlety. The `deps` count is decremented as we process. For a task that depends on a cycle task, its deps count starts at some value, gets decremented for the non-cycle dependencies that are processed, but never reaches 0 because the cycle dependency never gets processed. So it remains > 0. Good, it's correctly identified as never-doable.

So the detection is correct.

Let me double check the `plan` cycle detection. After the loop, `result.len() != order.len()` means there's a cycle. Then I collect all `i` with `deps[i] != 0`. But wait — during processing, I decrement deps for processed tasks' dependents. A task that's processed has deps[i] == 0 already (that's when it was pushed). So processed tasks have deps[i] == 0. Unprocessed tasks have deps[i] > 0. So the filter is correct.

Actually, let me reconsider. When I pop `Reverse(i)`, deps[i] is 0 (it was set to 0 when pushed). Then I decrement its dependents. So after the loop, all processed tasks have deps == 0, all unprocessed have deps > 0. Good.

For `batches`, similar logic. `processed` counts total tasks processed. If `processed != order.len()`, there's a cycle. The remaining tasks with deps > 0 are the never-doable ones.

Hmm, but there's a subtle issue with batches: I decrement deps as I go. After the loop, tasks in cycles and depending on cycles have deps > 0. Correct.

Let me also double check: the `order` is in byte order because BTreeSet<&str> iterates in sorted order (byte order for &str). Good.

Now let me verify the byte order sorting. BTreeSet<&str> uses Ord for &str, which is lexicographic by bytes. That matches "byte order". Good.

Let me also reconsider the `plan` ordering requirement: "When more tasks could come next, the one with the smallest name (in byte order) comes first." Using a BinaryHeap<Reverse<usize>> where indices correspond to byte-ordered names means the smallest index = smallest name. Good.

Now, one concern: in `plan`, I use `BinaryHeap<Reverse<usize>>`. Reverse makes it a min-heap based on index. Since order is byte-sorted, smallest index = smallest name. Good.

Let me finalize. Let me remove the unused `BTreeSet` import if not needed — it is used in build_graph. `BTreeMap` used. `BinaryHeap` used. `Reverse` used. `Error` used. `fmt` used. Good.

Let me write the final version.

Actually, I realize I should double-check: does the empty needs case work? If needs is empty, deps all 0, current = all tasks sorted, one batch. processed == order.len(). Good.

Let me also verify the UnknownTask ordering: "The pairs are checked in order, the first name of a pair before the second." My loop checks `a` then `b` for each pair in order. Good.

Let me write the final code.