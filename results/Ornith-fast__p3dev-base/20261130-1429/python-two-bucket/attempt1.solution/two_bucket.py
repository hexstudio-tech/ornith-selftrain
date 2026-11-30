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
