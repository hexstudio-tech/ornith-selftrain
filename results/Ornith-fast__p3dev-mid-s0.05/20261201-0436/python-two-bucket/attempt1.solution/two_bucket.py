def measure(bucket_one, bucket_two, goal, start_bucket):
    """
    Determine the number of actions required to measure the goal amount
    of liters using two buckets, following the specified rules.
    """
    # Validate inputs
    if goal > max(bucket_one, bucket_two):
        raise ValueError(
            "The goal cannot be achieved in the given number of actions."
        )

    # Assign capacities and names based on which bucket starts
    if start_bucket == "one":
        cap_start, cap_other = bucket_one, bucket_two
        start_name, other_name = "one", "two"
    elif start_bucket == "two":
        cap_start, cap_other = bucket_two, bucket_one
        start_name, other_name = "two", "one"
    else:
        raise ValueError("start_bucket must be either 'one' or 'two'.")

    # current = liters in the starting bucket, other = liters in the other bucket
    current = 0
    other = 0
    steps = 0

    def pour():
        nonlocal current, other
        amount = min(current, cap_other - other)
        current -= amount
        other += amount

    def empty_other():
        nonlocal other
        other = 0

    while True:
        # Check whether the goal has been reached
        if current == goal:
            return steps, start_name, other
        if other == goal:
            return steps, other_name, current

        # 1) Fill the starting bucket
        current = cap_start
        steps += 1

        # 2) Pour the starting bucket into the other bucket
        pour()
        steps += 1

        # 3) If the starting bucket is empty, empty the other bucket
        if current == 0:
            empty_other()
            steps += 1
