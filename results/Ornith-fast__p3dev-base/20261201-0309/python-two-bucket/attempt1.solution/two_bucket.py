from collections import deque
from math import gcd


def measure(bucket_one, bucket_two, goal, start_bucket):
    """Measure `goal` liters using two buckets, starting by filling `start_bucket`.

    Returns a tuple of (number_of_actions, target_bucket, other_bucket_amount).
    """
    # A goal larger than either bucket can never be reached.
    if goal > max(bucket_one, bucket_two):
        raise ValueError(
            "The goal cannot be larger than the size of either bucket."
        )

    # The amount measurable with two buckets is always a multiple of their gcd.
    if goal and goal % gcd(bucket_one, bucket_two) != 0:
        raise ValueError(
            "The goal is not reachable with the given bucket sizes."
        )

    if start_bucket == "one":
        start_state = (bucket_one, 0)
        # forbidden: starting bucket empty, other bucket full
        forbidden = (0, bucket_two)
    elif start_bucket == "two":
        start_state = (0, bucket_two)
        forbidden = (bucket_one, 0)
    else:
        raise ValueError("start_bucket must be either 'one' or 'two'.")

    # Breadth-first search for the minimum number of actions.
    visited = {start_state}
    queue = deque([(start_state, 1)])  # (state, actions)

    while queue:
        (b1, b2), actions = queue.popleft()

        # Have we reached the goal?
        if b1 == goal:
            return (actions, "one", b2)
        if b2 == goal:
            return (actions, "two", b1)

        # Generate every possible next state.
        candidates = [
            # pour bucket_one -> bucket_two
            (b1 - min(b1, bucket_two - b2), b2 + min(b1, bucket_two - b2)),
            # pour bucket_two -> bucket_one
            (b1 + min(b2, bucket_one - b1), b2 - min(b2, bucket_one - b1)),
            # empty bucket_one
            (0, b2),
            # empty bucket_two
            (b1, 0),
            # fill bucket_one
            (bucket_one, b2),
            # fill bucket_two
            (b1, bucket_two),
        ]

        for state in candidates:
            # Rule: never end in a state where the starting bucket is empty
            # and the other bucket is full.
            if state == forbidden:
                continue
            if state not in visited:
                visited.add(state)
                queue.append((state, actions + 1))

    raise ValueError("It is not possible to reach the goal quantity.")
