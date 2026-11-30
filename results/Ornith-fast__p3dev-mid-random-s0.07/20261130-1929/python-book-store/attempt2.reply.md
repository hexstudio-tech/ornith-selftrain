The tests expect the price to be returned as an **integer number of cents** (e.g., `1600`, not `16.0`), not a float. I just need to remove the `/ 100` conversion.

```python
from collections import Counter


def total(basket):
    """Return the lowest possible price for a basket of books in the series."""
    # Price of a group of `size` distinct books, in cents.
    group_price = {
        1: 800,
        2: 1520,   # 2 * 8 * 0.95
        3: 2160,   # 3 * 8 * 0.90
        4: 2560,   # 4 * 8 * 0.80
        5: 3000,   # 5 * 8 * 0.75
    }

    counts = Counter(basket)

    # Greedily build the largest possible groups of distinct books.
    group_sizes = []
    while counts:
        group_sizes.append(len(counts))
        for book in list(counts):
            counts[book] -= 1
            if counts[book] == 0:
                del counts[book]

    # The only case where the greedy grouping isn't optimal is when it
    # produces a group of 5 and a group of 3; replacing each such pair
    # with two groups of 4 saves money.
    swaps = min(group_sizes.count(5), group_sizes.count(3))
    counts_of_size = {size: group_sizes.count(size) for size in range(1, 6)}
    counts_of_size[5] -= swaps
    counts_of_size[3] -= swaps
    counts_of_size[4] += 2 * swaps

    total_cents = sum(counts_of_size[size] * group_price[size] for size in range(1, 6))

    return total_cents
```