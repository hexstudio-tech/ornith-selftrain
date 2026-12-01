Looking at this problem, I need to find the minimum number of actions to reach a target volume using BFS (breadth-first search), since BFS naturally finds the shortest path.

Key considerations:
- Each state is `(bucket_one_content, bucket_two_content)`
- The first fill counts as action #1
- The special rule forbids reaching a state where the starting bucket is empty and the other is full
- I'll validate the goal is achievable (divisible by GCD and within capacity)

Let me trace through the example (buckets 3, 5, goal 5, start "bucket one"):
- Fill bucket one → (3, 0) [action 1]
- Pour 1→2 → (0, 3) [action 2]
- Fill bucket one → (3, 3) [action 3]
- Pour 1→2 → (1, 5) [action 4] → bucket two has 5 = goal! ✓

```python
from collections import deque
from math import gcd


def measure(bucket_one, bucket_two, goal, start_bucket):
    """
    Determine how many actions are required to measure `goal` liters.

    Returns a tuple: (number_of_actions, bucket_with_goal, liters_in_other_bucket)
    """
    if start_bucket not in ("bucket one", "bucket two"):
        raise ValueError("start_bucket must be 'bucket one' or 'bucket two'.")

    # A goal is only measurable if it fits and is a multiple of the GCD of the
    # two bucket capacities.
    if goal > max(bucket_one, bucket_two) or goal % gcd(bucket_one, bucket_two) != 0:
        raise ValueError(
            "The goal cannot be measured using two buckets of given sizes."
        )

    # The first action is always filling the starting bucket.
    if start_bucket == "bucket one":
        start_state = (bucket_one, 0)
    else:
        start_state = (0, bucket_two)

    # BFS: queue holds (state, actions_taken).
    queue = deque([(start_state, 1)])
    visited = {start_state}

    while queue:
        (b1, b2), actions = queue.popleft()

        # Have we reached the goal?
        if b1 == goal:
            return (actions, "bucket one", b2)
        if b2 == goal:
            return (actions, "bucket two", b1)

        # Generate all six possible next actions.
        next_states = []

        # Fill each bucket.
        next_states.append((bucket_one, b2))
        next_states.append((b1, bucket_two))

        # Empty each bucket.
        next_states.append((0, b2))
        next_states.append((b1, 0))

        # Pour bucket one into bucket two.
        pour = min(b1, bucket_two - b2)
        next_states.append((b1 - pour, b2 + pour))

        # Pour bucket two into bucket one.
        pour = min(b2, bucket_one - b1)
        next_states.append((b1 + pour, b2 - pour))

        for state in next_states:
            # Rule: never arrive at a state where the starting bucket is empty
            # and the other bucket is full.
            if start_bucket == "bucket one":
                if state[0] == 0 and state[1] == bucket_two:
                    continue
            else:  # start_bucket == "bucket two"
                if state[0] == bucket_one and state[1] == 0:
                    continue

            if state not in visited:
                visited.add(state)
                queue.append((state, actions + 1))

    raise ValueError(
        "The goal cannot be measured using two buckets of given sizes."
    )
```

**How it works:**

1. **Validation** — The goal must fit within the larger bucket and be a multiple of `gcd(bucket_one, bucket_two)` (a necessary condition for the two-bucket problem). Otherwise we raise a `ValueError`.

2. **BFS initialization** — The starting state already reflects the first fill (counted as action 1).

3. **Goal check** — When we dequeue a state, we check if either bucket holds the goal and return `(actions, winning_bucket, other_bucket_content)`.

4. **Neighbor generation** — All 6 legal actions (2 fills, 2 empties, 2 pours) are generated.

5. **Special rule enforcement** — States that would leave the starting bucket empty while the other is full are skipped.

6. **Termination** — If the queue empties without finding the goal, a `ValueError` is raised.