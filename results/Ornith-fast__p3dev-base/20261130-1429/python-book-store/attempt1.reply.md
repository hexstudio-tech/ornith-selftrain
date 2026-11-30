Looking at this problem, I need to:

1. Count how many of each distinct book are in the basket
2. Greedily form groups (each group takes one of each available distinct book)
3. Apply the key optimization: a group of 5 + group of 3 ($51.60) is more expensive than two groups of 4 ($51.20), so swap those pairs

Let me verify the discount math in integer cents to avoid floating-point issues:
- 1 book: 800, 2 books: 1520, 3 books: 2160, 4 books: 2560, 5 books: 3000

The only suboptimal pairing is `5+3 → 4+4` (verified by checking all small group-size combinations).

path/to/book_store.py
```python
def total(basket):
    """Calculate the total price of a basket of books, maximizing the discount.

    Books of the same series are numbered 1..5. Group discounts apply to
    groups of *distinct* titles:
        1 book  ->  0% off
        2 books ->  5% off
        3 books -> 10% off
        4 books -> 20% off
        5 books -> 25% off

    The greedy strategy of always forming the largest possible group is
    optimal except for the well-known case where a group of 5 and a group of
    3 should instead become two groups of 4 (cheaper by $0.40).
    """
    # Prices per group in integer cents (avoids floating-point rounding).
    group_price = {
        1: 800,
        2: int(round(2 * 800 * 0.95)),   # 1520
        3: int(round(3 * 800 * 0.90)),   # 2160
        4: int(round(4 * 800 * 0.80)),   # 2560
        5: int(round(5 * 800 * 0.75)),   # 3000
    }

    # Count copies of each distinct book.
    counts = list(_counts(basket).values())

    # Greedily peel off groups: each group takes one copy of every distinct
    # book that is still available.
    group_sizes = []
    while any(c > 0 for c in counts):
        size = 0
        for i in range(len(counts)):
            if counts[i] > 0:
                counts[i] -= 1
                size += 1
        group_sizes.append(size)

    # The only beneficial transformation is replacing a (5, 3) pair with two
    # (4, 4) groups.
    swaps = min(group_sizes.count(5), group_sizes.count(3))

    total_cents = sum(group_price[size] for size in group_sizes)
    total_cents += swaps * (2 * group_price[4] - group_price[5] - group_price[3])

    return total_cents / 100.0


def _counts(basket):
    """Return a mapping of each distinct book to the number of its copies."""
    counts = {}
    for book in basket:
        counts[book] = counts.get(book, 0) + 1
    return counts
```

**How it works:**

- `_counts` tallies how many copies of each distinct title are in the basket.
- The greedy loop repeatedly removes one copy of every available distinct title, forming the largest possible set each time. This naturally produces the maximum-discount groupings.
- The `swaps` step applies the single known improvement: whenever a group of 5 coexists with a group of 3, converting them into two groups of 4 saves $0.40.
- The final total is accumulated in cents and converted back to dollars, avoiding floating-point drift.

For the example basket `[1,1,2,2,3,3,4,5]`, greedy yields groups of sizes `[5, 3]`; the swap converts these to `[4, 4]`, giving `2560 + 2560 = 5120` cents = **$51.20**, matching the expected maximum discount.