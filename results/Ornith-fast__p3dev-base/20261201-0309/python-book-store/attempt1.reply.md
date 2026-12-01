# Book Store Problem

This is a classic optimization problem. The naive greedy approach (always forming the largest possible group) fails in one specific case: when you have a group of 5 and a group of 3, splitting them into two groups of 4 gives a bigger discount:

- 5 + 3 books: `5×$6.00 + 3×$7.20 = $51.60`
- 4 + 4 books: `4×$6.40 + 4×$6.40 = $51.20` ← cheaper

So the strategy is: **greedily form the largest groups, then swap any (5,3) pair into (4,4)**.

To avoid floating-point precision issues, I compute everything in integer cents (the discount amounts are exact multiples of cents), then divide by 100 at the end.

```python
def total(basket):
    """Calculate the total price of a basket of books from a 5-book series,
    applying the maximum possible discount."""
    from collections import Counter

    PRICE_CENTS = 800
    # Discount percentages for groups of distinct books of size 1-5
    discounts = {1: 0, 2: 5, 3: 10, 4: 20, 5: 25}

    remaining = dict(Counter(basket))

    # Greedily form groups: each group takes one copy of every distinct book
    # still available, so each group is as large as possible.
    groups = []
    while remaining:
        distinct_books = set(remaining)
        groups.append(len(distinct_books))
        for book in distinct_books:
            remaining[book] -= 1
            if remaining[book] == 0:
                del remaining[book]

    # The only case where the greedy grouping is not optimal is when we have
    # a group of 5 and a group of 3: splitting them into two groups of 4 gives
    # a bigger discount (and preserves the total number of books).
    while 5 in groups and 3 in groups:
        groups.remove(5)
        groups.remove(3)
        groups.append(4)
        groups.append(4)

    total_cents = sum(
        size * PRICE_CENTS * (100 - discounts[size]) // 100 for size in groups
    )
    return total_cents / 100
```

**Verification against the example:**
- Basket `[1,1,2,2,3,3,4,5]` → counts `(2,2,2,1,1)`
- Greedy groups: `[5, 3]`
- Optimize `(5,3)` → `(4,4)`
- Result: `4×800×0.80 + 4×800×0.80 = 2560 + 2560 = 5120` cents = **$51.20** ✓