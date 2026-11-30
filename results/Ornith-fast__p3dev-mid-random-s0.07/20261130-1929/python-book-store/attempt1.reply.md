# Analysis

This is the classic "Book Store" optimization problem. The key insight is that the **greedy approach** (always forming the largest possible group of distinct books) is optimal *except* for one special case:

- A group of 5 + group of 3 = $30.00 + $21.60 = **$51.60**
- Two groups of 4 = $25.60 + $25.60 = **$51.20** ← cheaper!

So whenever the greedy decomposition produces a group of 5 and a group of 3, we should replace each such pair with two groups of 4. This is the *only* case where splitting beats the greedy result (verified by checking all group-size totals).

I compute prices in **cents** to avoid floating-point errors, then convert back.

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

    return total_cents / 100
```

**Verification with the example** (2,2,2,1,1):
- Greedy forms groups `[5, 3]`
- One swap converts them to two groups of 4
- Result: `2 × 2560 = 5120` cents = **$51.20** ✓