from collections import deque


def measure(bucket_one, bucket_two, goal, start_bucket):
    # --- input validation ---
    if bucket_one <= 0 or bucket_two <= 0:
        raise ValueError("Bucket capacities must be positive integers.")

    if goal <= 0:
        raise ValueError("Goal must be a positive integer.")

    if goal > max(bucket_one, bucket_two):
        raise ValueError(
            "Goal ({}) cannot exceed the largest bucket capacity "
            "({}).".format(goal, max(bucket_one, bucket_two))
        )

    start = start_bucket.lower()
    if start not in ("one", "two"):
        raise ValueError("start_bucket must be either 'one' or 'two'.")

    # States that violate the "no starting bucket empty, other full" rule.
    if start == "one":
        forbidden = {(0, bucket_two)}
    else:
        forbidden = {(bucket_one, 0)}

    # --- breadth-first search ---
    start_state = (0, 0)
    visited = {start_state}
    queue = deque([(start_state, 0)])

    while queue:
        (b1, b2), moves = queue.popleft()

        # goal check: an action that produces this state counts as `moves + 1`
        if b1 == goal:
            return (moves + 1, "one", b2)
        if b2 == goal:
            return (moves + 1, "two", b1)

        # all six possible actions
        candidates = [
            (bucket_one, b2),  # fill bucket one
            (b1, bucket_two),  # fill bucket two
            (0, b2),           # empty bucket one
            (b1, 0),           # empty bucket two
            # pour bucket one into bucket two
            (b1 - min(b1, bucket_two - b2), b2 + min(b1, bucket_two - b2)),
            # pour bucket two into bucket one
            (b1 + min(b2, bucket_one - b1), b2 - min(b2, bucket_one - b1)),
        ]

        for state in candidates:
            if state in visited or state in forbidden:
                continue
            visited.add(state)
            queue.append((state, moves + 1))

    raise ValueError(
        "No solution exists for the given buckets, goal, and starting bucket."
    )
