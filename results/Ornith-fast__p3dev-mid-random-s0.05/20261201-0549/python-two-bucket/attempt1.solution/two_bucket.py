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
