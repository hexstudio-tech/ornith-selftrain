The errors are about the `filter` closures. In `filter`, the closure receives a reference to the item. Since we're iterating over a `BTreeSet<String>`, the item is `String`, and the closure receives `&String`. But then `remaining[t]` tries to use `&String` as a key, which requires `Borrow<&String>`.

Let me fix these.

Line 116: `.filter(|t| remaining[t] == 0)` — here `t` is `&String`. I need to dereference: `remaining[*t]` or `remaining[t.as_str()]` or `remaining.get(t)`.

Actually, `remaining` is `BTreeMap<String, usize>`. Indexing with `&str` works because `Borrow<str>` is implemented. So `remaining[t.as_str()]` would work. Or `remaining[*t]` since `*t` is `String` and `Borrow<String>`... actually indexing with `String` works too via `Borrow<String>`.

Wait, `remaining[t]` where `t: &String`. The `Index` trait for `BTreeMap` requires `K: Borrow<Q>` where the index type is `Q`. So `remaining[&String]` requires `String: Borrow<&String>` which fails. 

Let me use `remaining[t.as_str()]` — `t.as_str()` gives `&str`, and `String: Borrow<str>` is implemented. Good.

For line 143: `.filter(|t| !done_set.contains(t))` — `t` is `&String`, and `contains` takes `&Q` where `T: Borrow<Q>`. So `done_set.contains(t)` where `t: &String` means `Q = String`, needs `String: Borrow<String>` which is fine... wait the error says "consider borrowing here: `done_set.contains(&t)`". 

Actually the issue: `t` is `&&String`? No. Let me think. `task_set.iter()` yields `&String`. `.filter(|t| ...)` — the closure receives `&String` (a reference to the item yielded). Wait, `filter` receives `&Self::Item`. `Self::Item` is `&String`. So the closure receives `&&String`. So `t: &&String`.

Then `done_set.contains(t)` — `contains` takes `&Q`. `t` is `&&String`, so `&Q = &&String`? No, `contains(t)` passes `t` which is `&&String`, so it's taking `&Q = &&String`... hmm. Actually `contains(&self, x: &Q)`. We pass `t: &&String`. So `&Q = &&String` means `Q = &String`. Then needs `String: Borrow<&String>` which fails.

The fix suggested is `done_set.contains(&t)` — `&t` is `&(&String)` = `&&String`? No wait. `t: &&String`, `&t: &&&String`? Hmm, that doesn't seem right either.

Wait let me reconsider. Actually `iter()` on `BTreeSet<String>` yields `&String`. The `Iterator::filter` method signature is `fn filter<P>(self, predicate: P) where P: FnMut(&Self::Item) -> bool`. So the predicate receives `&Self::Item` = `&&String`. So inside the closure, `t: &&String`.

`done_set.contains(t)` — `contains(&self, x: &Q) where T: Borrow<Q>`. We pass `t` which is `&&String`. So `x: &Q` and `x = t = &&String`, so `&Q = &&String`, thus `Q = &String`. Need `String: Borrow<&String>` — fails.

The fix `done_set.contains(&t)`: `&t = &&&String`? No. `t: &&String`, so `&t: &&&String`? That's three references. Hmm.

Wait, actually let me recount. `task_set` is `BTreeSet<String>`. `task_set.iter()` yields items of type `&String`. So `Self::Item = &String`. The filter closure gets `&Self::Item = &&String`. So `t: &&String`.

Hmm, but the suggested fix is `done_set.contains(&t)`. `&t` where `t: &&String` gives `&&&String`. That's even more references. That can't be right.

Wait, maybe I'm miscounting. Let me reconsider. Actually maybe the compiler is being helpful and the actual type is different. Let me just use a cleaner approach.

Let me rewrite to avoid these issues. I'll iterate differently.

For line 116:
```rust
let mut current: Vec<String> = task_set
    .iter()
    .filter(|t| remaining[*t] == 0)
    .cloned()
    .collect();
```
Here `t: &&String` (from filter). `*t: &String`. `remaining[*t]` — indexing with `&String`, needs `String: Borrow<&String>` — fails.

Hmm. Let me use `remaining[t.as_str()]`. `t: &&String`, `t.as_str()` — does `&&String` have `as_str`? `as_str` is on `String` and `&String` via deref. `t.as_str()` where `t: &&String` — method resolution: `as_str` takes `&self` where self is `String`. So `t.as_str()` needs `t: &String`. We have `t: &&String`. Deref coercion: `&&String` -> `&String` -> `String`. Actually method call auto-refs/derefs. `t.as_str()` — the receiver is `t`, type `&&String`. It tries to find `as_str`. `as_str(&self)` where `Self = String`. So it needs `&String` receiver... `t` is `&&String`, deref to `&String`, that's `&String` which matches `&self`. So `t.as_str()` gives `&str`. Good.

So `remaining[t.as_str()]` works.

Alternatively, simpler: change the iteration to not use filter's double reference. Let me just collect into a Vec first or use a different approach.

Actually, the cleanest fix: use `remaining.get(*t) == Some(&0)` or just index properly.

Let me reconsider the whole thing. I'll write it more carefully.

For the `plan` function, the heap initialization:
```rust
let mut heap: BinaryHeap<Reverse<String>> = BinaryHeap::new();
for t in &task_set {
    if remaining[t] == 0 {
        heap.push(Reverse(t.clone()));
    }
}
```
Here `for t in &task_set` — `t: &String`. `remaining[t]` — indexing with `&String`, needs `Borrow<&String>` — fails! Wait, but the error didn't mention this line. Let me check... The errors were at line 116 and 143. Line with `for t in &task_set` — hmm.

Wait, actually `remaining[t]` where `t: &String`. `Index<&String>` requires `String: Borrow<&String>`. That should fail too. But the error only reported 116 and 143. Let me look at my line numbers.

Hmm, actually maybe the compiler stopped at 2 errors. Let me just fix all of them.

Let me rewrite using `remaining[t.as_str()]` everywhere I index with a `&String`, or use `remaining[*t]`... no.

Actually the cleanest: since `remaining` is keyed by `String`, I can index with `&str` via `Borrow<str>`. So `remaining[t.as_str()]`.

Let me rewrite the whole file carefully.

```rust
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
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
) -> Result<(BTreeSet<String>, BTreeMap<String, BTreeSet<String>>, BTreeMap<String, BTreeSet<String>>), PlanError> {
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
        remaining.insert(t.clone(), needs_map[t.as_str()].len());
    }

    let mut heap: BinaryHeap<Reverse<String>> = BinaryHeap::new();
    for t in &task_set {
        if remaining[t.as_str()] == 0 {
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
            .filter(|t| !result.contains(t))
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
        remaining.insert(t.clone(), needs_map[t.as_str()].len());
    }

    let mut batches: Vec<Vec<String>> = Vec::new();
    let mut done_set: BTreeSet<String> = BTreeSet::new();

    let mut current: Vec<String> = task_set
        .iter()
        .filter(|t| remaining[t.as_str()] == 0)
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
            .filter(|t| !done_set.contains(t))
            .cloned()
            .collect();
        cycle_names.sort();
        return Err(PlanError::Cycle(cycle_names));
    }

    Ok(batches)
}
```

Wait, for the filter closures:
- `.filter(|t| remaining[t.as_str()] == 0)` — `t: &&String` (from iter + filter). `t.as_str()` — `t: &&String`, method resolution finds `as_str` on `String` via deref. Gives `&str`. `remaining[&str]` works. Good.
- `.filter(|t| !done_set.contains(t))` — `t: &&String`. `done_set.contains(t)` — `contains(&self, x: &Q)`. `t: &&String`, so `x = t`, `&Q = &&String`? No wait, `contains` takes `x: &Q`. We pass `t` of type `&&String`. So `x: &Q = &&String`, meaning `&Q = &&String`, `Q = &String`. Need `String: Borrow<&String>` — fails.

Hmm. So `done_set.contains(t)` still fails. The suggested fix was `done_set.contains(&t)`. Let me check: `&t` where `t: &&String` gives `&&&String`. That's `&Q = &&&String`, `Q = &&String`. Need `String: Borrow<&&String>` — fails worse.

Wait, I'm confusing myself. Let me carefully think about what `t` is.

`task_set.iter()` — `Iter` yields `&String`. So `Item = &String`.

`.filter(|t| ...)` — `Iterator::filter` calls the predicate with `&Self::Item`. `Self::Item = &String`. So predicate gets `&(&String) = &&String`. So `t: &&String`.

`done_set.contains(t)` — `contains(&self, x: &Q) where T: Borrow<Q>`. We pass `t: &&String`. So `x: &Q` must unify with `&&String`. `x` has type `&Q`. So `&Q = &&String` → `Q = &String`. Bound: `String: Borrow<&String>`. Not implemented. Error.

To fix: we want `Q = String`, so we need `x: &String`. We have `t: &&String`. So we need `&String` = `t`? No, `t` is `&&String`. We need to deref once: `*t: &String`. So `done_set.contains(*t)` — `*t: &String`, passed as `x: &Q`, `&Q = &String`, `Q = String`. Bound `String: Borrow<String>` — implemented. 

So the fix is `done_set.contains(*t)`, not `&t`.

Hmm, but the compiler suggested `&t`. Let me re-read: "help: consider borrowing here: `done_set.contains(&t)`". 

Wait, maybe the compiler's `t` is `&String` not `&&String`. Let me reconsider. Actually maybe the compiler is right and I'm wrong about the double reference.

Hmm, actually wait. Let me reconsider `filter`. The signature:
```rust
fn filter<P>(self, predicate: P) -> Filter<Self, P>
where
    P: FnMut(&Self::Item) -> bool,
```
Yes, predicate takes `&Self::Item`. `Self::Item = &String`. So `&Self::Item = &&String`. So `t: &&String`.

But the compiler suggested `&t`. If `t: &&String`, `&t: &&&String`. That doesn't help.

Unless... the compiler's suggestion is based on a different inference. Actually, the compiler's "help" suggestions aren't always correct. Let me just use `*t`.

Actually, wait. Let me reconsider. Maybe I should just avoid the ambiguity entirely by using a cleaner iteration.

Let me use `.iter().cloned()` to get owned strings first, then filter:

```rust
let mut cycle_names: Vec<String> = task_set
    .iter()
    .cloned()
    .filter(|t| !done_set.contains(t))
    .collect();
```
Now `t: &String` (from cloned iterator yielding String, filter gets `&String`). `done_set.contains(t)` — `t: &String`, `x: &Q = &String`, `Q = String`. Bound `String: Borrow<String>` — implemented. 

So the fix is to `.cloned()` before `.filter()`. That's clean.

Similarly for the other filter:
```rust
task_set
    .iter()
    .filter(|t| remaining[t.as_str()] == 0)
    .cloned()
    .collect();
```
Here `t: &&String`. `remaining[t.as_str()]` — `t.as_str()` gives `&str`. Works. But to be safe and consistent, let me reorder to `.cloned().filter(...)`:
```rust
task_set
    .cloned()
    .filter(|t| remaining[&t] == 0)
    .collect();
```
Now `t: &String`. `remaining[&t]` — indexing with `&String`, `String: Borrow<&String>`? No. Hmm. `remaining[&t]` where `&t: &String`. Index `&String` needs `Borrow<&String>`. Fails.

Let me use `remaining[t.as_str()]`:
```rust
task_set
    .cloned()
    .filter(|t| remaining[t.as_str()] == 0)
    .collect();
```
`t: &String`. `t.as_str(): &str`. `remaining[&str]` works. Good.

OK let me just be consistent and use `.cloned().filter(|t| ...)`.

Let me rewrite:

For plan's cycle detection:
```rust
let mut cycle_names: Vec<String> = task_set
    .cloned()
    .filter(|t| !result.contains(t))
    .collect();
```
`t: &String`. `result.contains(t)` — `result: Vec<String>`, `contains(&self, x: &T)`. `t: &String`, `x: &String`. Works. Good.

For batches' initial current:
```rust
let mut current: Vec<String> = task_set
    .cloned()
    .filter(|t| remaining[t.as_str()] == 0)
    .collect();
```
Good.

For batches' cycle detection:
```rust
let mut cycle_names: Vec<String> = task_set
    .cloned()
    .filter(|t| !done_set.contains(t))
    .collect();
```
`t: &String`. `done_set.contains(t)` — works. Good.

Now the other indexing issues. In the `remaining` insertion loop:
```rust
for t in &task_set {
    remaining.insert(t.clone(), needs_map[t.as_str()].len());
}
```
`t: &String`. `needs_map[t.as_str()]` — `t.as_str(): &str`. Works.

In the heap init:
```rust
for t in &task_set {
    if remaining[t.as_str()] == 0 {
        heap.push(Reverse(t.clone()));
    }
}
```
Good.

In batches remaining loop: same as plan.

Let me also double check `needed_by[&a]` — `a: String`, `&a: &String`. `needed_by[&a]` — indexing with `&String`, needs `String: Borrow<&String>`. Fails! 

Hmm. `needed_by` is `BTreeMap<String, BTreeSet<String>>`. Indexing with `&String` requires `Borrow<&String>`. Fails.

Let me use `needed_by[a.as_str()]` or `&needed_by[&a]`... Let me use `needed_by[a.as_str()]`. `a: String`, `a.as_str(): &str`. `needed_by[&str]` works.

Actually in plan:
```rust
let succs: Vec<String> = needed_by[&a].iter().cloned().collect();
```
`a: String` (popped from heap). `needed_by[&a]` — indexing with `&String`. Fails. Use `needed_by[a.as_str()]`.

In batches:
```rust
for c in &needed_by[a] {
```
`a: &String` (from `for a in &current`). `needed_by[a]` — indexing with `&String`. Fails. Use `needed_by[a.as_str()]`. Or `&needed_by[a.as_str()]`.

Let me rewrite these.

Actually, a cleaner approach for indexing: since the key is `String` and I have a `&String`, I can do `&needed_by[a]` if I make the index type work. But `Borrow<&String>` isn't implemented. The simplest is to use `as_str()` to get `&str` which has `Borrow<str>` implemented for `String`.

Let me finalize. Let me rewrite the whole file cleanly.

Actually, I realize there might be an even simpler approach: use `get` instead of indexing. But `get` returns `Option`, and I'd need to unwrap. Indexing with `&str` is cleanest.

Let me write the final version:

```rust
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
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
        remaining.insert(t.clone(), needs_map[t.as_str()].len());
    }

    let mut heap: BinaryHeap<Reverse<String>> = BinaryHeap::new();
    for t in &task_set {
        if remaining[t.as_str()] == 0 {
            heap.push(Reverse(t.clone()));
        }
    }

    let mut result = Vec::with_capacity(task_set.len());
    while let Some(Reverse(a)) = heap.pop() {
        result.push(a.clone());
        let succs: Vec<String> = needed_by[a.as_str()].iter().cloned().collect();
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
            .cloned()
            .filter(|t| !result.contains(t))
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
        remaining.insert(t.clone(), needs_map[t.as_str()].len());
    }

    let mut batches: Vec<Vec<String>> = Vec::new();
    let mut done_set: BTreeSet<String> = BTreeSet::new();

    let mut current: Vec<String> = task_set
        .cloned()
        .filter(|t| remaining[t.as_str()] == 0)
        .collect();
    current.sort();

    while !current.is_empty() {
        batches.push(current.clone());
        for a in &current {
            done_set.insert(a.clone());
        }
        let mut next: Vec<String> = Vec::new();
        for a in &current {
            for c in &needed_by[a.as_str()] {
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
            .cloned()
            .filter(|t| !done_set.contains(t))
            .collect();
        cycle_names.sort();
        return Err(PlanError::Cycle(cycle_names));
    }

    Ok(batches)
}
```

Let me double-check each indexing operation:
1. `needs_map[t.as_str()]` in build_graph — no, build_graph doesn't index needs_map. It uses `.entry().or_default().insert()`. Good.
2. `remaining.insert(t.clone(), needs_map[t.as_str()].len())` — `t.as_str(): &str`, `needs_map[&str]` works. Good.
3. `remaining[t.as_str()] == 0` — works.
4. `needed_by[a.as_str()]` in plan — `a: String`, `a.as_str(): &str`, works.
5. `remaining.get_mut(&c)` — `c: String`, `&c: &String`, `get_mut` takes `&Q` where `T: Borrow<Q>`. `&c: &String`, `Q = String`, `String: Borrow<String>` works. Good.
6. `done_set.contains(t)` in filter — `t: &String`, works.
7. `remaining[t.as_str()]` in batches filter — works.
8. `&needed_by[a.as_str()]` in batches — `a: &String`, `a.as_str(): &str`, works.

All good. Let me also verify `task_set.contains(a)` where `a: &str` — `contains(&self, x: &Q)`, `a: &str`, so `x: &Q = &str`, `Q = str`, `String: Borrow<str>` works. Good.

Now let me verify the logic once more.

For `plan`:
- Build graph: task_set (dedup via BTreeSet), needs_map (a -> set of b it needs), needed_by (b -> set of a that need b).
- Error check: for each pair in order, check a first then b. Good.
- remaining[a] = number of needs of a.
- Kahn's algorithm with min-heap. Pop smallest name. Good.
- If result length != task_set length, there's a cycle. Collect all tasks not in result, sort. Good.

For `batches`:
- Same graph.
- Round 1: tasks with remaining == 0.
- Each round, decrement remaining for successors, those reaching 0 go to next round.
- Sort each round. Good.
- If done_set length != task_set length, cycle. Good.

Wait, one concern: in `batches`, when I decrement `remaining` for successors, I need to make sure each edge is processed exactly once. Since each task appears in exactly one `current` round, and I iterate `needed_by[a]` for each `a` in current, each edge (a -> c) is processed once when a is in its round. Good.

But wait, there's a subtle issue. `needed_by[a]` contains all tasks that need `a`... no wait. Let me recheck. `needed_by[b]` = set of tasks that need `b`. So `needed_by[a]` = set of tasks that need `a` = successors of `a` in the "depends on" direction. When `a` is done, we decrement remaining for each task that depends on `a`. Yes, that's correct. Because `remaining[c]` counts how many of `c`'s needs are unfinished. When `a` (a need of `c`) is done, decrement `remaining[c]`. And `a` is a need of `c` means `c` is in `needed_by[a]`. Correct.

Let me verify with an example. `needs = [(a, b)]` means "a needs b". So `needs_map[a] = {b}`, `needed_by[b] = {a}`. `remaining[a] = 1`, `remaining[b] = 0`. Round 1: {b}. Process b: `needed_by[b] = {a}`, decrement `remaining[a]` to 0. Round 2: {a}. Correct.

Now, the cycle detection. If there's a cycle, some tasks never reach remaining 0, so they never appear in current, done_set never includes them. Good.

Let me also double check the self-loop case. `needs = [(a, a)]`. `needs_map[a] = {a}` (set, so just {a}). `needed_by[a] = {a}`. `remaining[a] = 1`. No task has remaining 0, so current is empty, batches is empty, done_set empty. If task_set has more than 0 tasks, cycle detected. Good.

For plan: remaining[a] = 1, heap empty, result empty, result.len() (0) != task_set.len() (1), cycle. Good.

Everything looks correct. Let me also make sure the `Display` format matches: "unknown task: deploy" and "cycle among: a, b, c". My impl: `write!(f, "unknown task: {}", name)` and `write!(f, "cycle among: {}", names.join(", "))`. Good.

Now let me reconsider whether the error checking order is fully correct. The task says:

"1. `PlanError::UnknownTask(name)`: a name used in `needs` is not in `tasks`. The pairs are checked in order, the first name of a pair before the second;"

My code checks `a` then `b` for each pair, iterating pairs in order. Good.

"2. `PlanError::Cycle(names)`: ..." — checked after all UnknownTask checks. Since build_graph returns UnknownTask error before any cycle detection, and cycle detection happens in plan/batches after build_graph succeeds. Good.

One more thing: the task says errors are "checked in this order". So UnknownTask is checked first (during graph building), then Cycle. My implementation does this correctly.

Let me finalize the code.

Actually, let me reconsider one edge case for the cycle names in `plan`. The task says "names lists all of them, sorted." My code collects all tasks not in result and sorts. But is "not in result" exactly the set of tasks involved in cycles? In a DAG with Kahn's algorithm, the tasks not produced are exactly those that are part of or downstream of cycles. Wait, no. Kahn's algorithm produces tasks in topological order. Tasks not produced are those that can't be ordered, which includes cycle members AND tasks that depend on cycle members.

Hmm, but the task says "names lists all of them" where "them" refers to "some tasks can never be done, because they need each other... or need such tasks." So it includes tasks that need cycle members. So "not in result" is correct — it's all tasks that can never be done.

Let me re-read: "Cycle(names): some tasks can never be done, because they need each other (a task that needs itself included) or need such tasks. names lists all of them, sorted."

"all of them" = all tasks that can never be done. A task can never be done if it's in a cycle or depends on something that can never be done. So yes, "not in result" captures exactly these. Good.

Same for batches. Good.

I'm confident in the solution. Let me write it out.