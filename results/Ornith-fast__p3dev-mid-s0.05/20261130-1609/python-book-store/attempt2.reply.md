```python
def total(basket):
    # Count the number of copies of each of the 5 books (books are 1-indexed)
    counts = [0] * 5
    for book in basket:
        counts[book - 1] += 1

    # Greedily form groups, largest first (always pick the 5 most-remaining books)
    counts.sort(reverse=True)
    groups = []
    while sum(counts) > 0:
        group_size = 0
        for i in range(5):
            if counts[i] > 0:
                counts[i] -= 1
                group_size += 1
        groups.append(group_size)

    # Optimization: a group of 5 + a group of 3 is more expensive
    # than two groups of 4, so replace every (5, 3) pair with (4, 4).
    done = False
    while not done:
        done = True
        for i in range(len(groups)):
            for j in range(len(groups)):
                if i != j and groups[i] == 5 and groups[j] == 3:
                    groups[i] = 4
                    groups[j] = 4
                    done = False
                    break
            if not done:
                break

    # Price per group (in cents) based on number of different books
    prices = {
        1: 1 * 8 * 100,
        2: 2 * 8 * 0.95 * 100,
        3: 3 * 8 * 0.90 * 100,
        4: 4 * 8 * 0.80 * 100,
        5: 5 * 8 * 0.75 * 100,
    }

    return int(round(sum(prices[g] for g in groups)))
```