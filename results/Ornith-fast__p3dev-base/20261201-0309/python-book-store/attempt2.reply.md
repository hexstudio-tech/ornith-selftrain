The tests expect the total to be returned in **cents** (e.g., `5560` not `55.60`). I'll remove the division by 100.

```python
def total(basket):
    """Calculate the total price of a basket of books from a 5-book series,
    applying the maximum possible discount. The price is returned in cents."""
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
    return total_cents
```