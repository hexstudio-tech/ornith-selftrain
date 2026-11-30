## Analysis

This is a shortest-path problem best solved with **Breadth-First Search (BFS)**. Each state is a tuple `(amount_in_bucket_one, amount_in_bucket_two)`. We explore all reachable states level by level, guaranteeing the minimum number of actions.

**Key rules to encode:**
- First action is always filling the start bucket (counts as 1 action)
- Forbidden state: starting bucket empty AND other bucket full
- 6 possible moves from any state: fill A, fill B, empty A, empty B, pour A→B, pour B→A

Let me verify with the example (buckets 3, 5; start "one"; goal 1): fill(3,0) → pour(0,3) → fill(3,3) → pour(1,5) = **4 actions**, bucket one has 1, bucket two has 5. ✓

```python
path/to/two_bucket.py
```

```python
from collections import deque


def measure(bucket_one, bucket_two, goal, start_bucket):
    """Measure the goal amount using BFS over bucket states.

    Returns a tuple of (actions, goal_bucket, other_bucket_amount).
    """
    if start_bucket not in ("one", "two"):
        raise ValueError("start_bucket must be 'one' or 'two'.")

    # The goal can never exceed the capacity of the larger bucket.
    if goal > max(bucket_one, bucket_two):
        raise ValueError(
            "The goal amount must be less than or equal to the size of the "
            "larger bucket."
        )

    # A goal of 0 requires no actions at all.
    if goal == 0:
        raise ValueError("The goal amount must be greater than zero.")

    # Determine the starting state and the forbidden state.
    # The forbidden state is: starting bucket empty, other bucket full.
    if start_bucket == "one":
        start = (bucket_one, 0)
        forbidden = (0, bucket_two)
    else:
        start = (0, bucket_two)
        forbidden = (bucket_one, 0)

    # BFS: queue holds (state, number_of_actions).
    visited = {start}
    queue = deque([(start, 1)])

    while queue:
        (b1, b2), actions = queue.popleft()

        # Check whether the goal has been reached in either bucket.
        if b1 == goal:
            return (actions, "one", b2)
        if b2 == goal:
            return (actions, "two", b1)

        # Generate every valid next state.
        candidates = [
            (bucket_one, b2),   # fill bucket one
            (b1, bucket_two),   # fill bucket two
            (0, b2),            # empty bucket one
            (b1, 0),            # empty bucket two
            (b1 - min(b1, bucket_two - b2), b2 + min(b1, bucket_two - b2)),  # pour one -> two
            (b1 + min(b2, bucket_one - b1), b2 - min(b2, bucket_one - b1)),  # pour two -> one
        ]

        for state in candidates:
            if state in visited or state == forbidden:
                continue
            visited.add(state)
            queue.append((state, actions + 1))

    raise ValueError(
        "It is impossible to measure the goal amount using these buckets."
    )
```

**How it works:**
1. **Validation** — rejects invalid bucket names, goals larger than the biggest bucket, and a zero goal with meaningful `ValueError` messages.
2. **Initialization** — the first fill of the start bucket is enqueued with a count of `1`, and the forbidden state is recorded.
3. **BFS traversal** — each state expands into up to 6 neighbors. Because BFS explores states in order of increasing action count, the first time we pop a state matching the goal, we have the minimum number of actions.
4. **Forbidden state** — any transition that would leave the starting bucket empty and the other full is skipped, per rule 3.
5. **Impossibility** — if the queue empties without reaching the goal, a `ValueError` is raised.