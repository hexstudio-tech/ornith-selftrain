## Approach

This is the classic "Book Store" optimization problem. The strategy:

1. **Count** the frequency of each book.
2. **Greedily** form groups: each group takes one copy of every distinct book currently available.
3. **Fix the known flaw**: a naive greedy can produce a `(5, 3)` pair, but `(4, 4)` is always cheaper. Replace every such pair.

Let me verify with the example: counts `{1:2, 2:2, 3:2, 4:1, 5:1}` → greedy gives `[5, 3]` → swap to `[4, 4]` → `$51.20`. ✓

book_store.py
```python
def total(basket):
    """Calculate the total price of a shopping basket, maximizing the discount."""

    PRICE = 8

    # Discount applied for a group of `size` distinct books
    discounts = {
        1: 0.00,
        2: 0.05,
        3: 0.10,
        4: 0.20,
        5: 0.25,
    }

    # Count how many copies of each book are in the basket
    counts = {}
    for book in basket:
        counts[book] = counts.get(book, 0) + 1

    # Greedily build groups: each group takes one copy of every distinct book
    groups = []
    while counts:
        n = len(counts)  # number of distinct books remaining
        for book in list(counts.keys()):
            counts[book] -= 1
            if counts[book] == 0:
                del counts[book]
        groups.append(n)

    # Optimize: any (5, 3) pair is cheaper as (4, 4)
    swaps = min(groups.count(3), groups.count(5))
    for _ in range(swaps):
        groups.remove(3)
        groups.remove(5)
        groups.append(4)
        groups.append(4)

    # Compute total price
    total_price = 0.0
    for size in groups:
        total_price += size * PRICE * (1 - discounts[size])

    return round(total_price, 2)
```