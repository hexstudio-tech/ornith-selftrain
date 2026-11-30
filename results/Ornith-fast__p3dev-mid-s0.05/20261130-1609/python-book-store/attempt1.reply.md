Looking at this problem, I need to:

1. Count copies of each book
2. Greedily form the largest possible groups
3. Apply the key optimization: whenever a group of 5 and a group of 3 exist, replace them with two groups of 4 (since two groups of 4 is cheaper than a 5+3)

Let me verify with the example:
- Counts `[2,2,2,1,1]` → groups `[5, 3]`
- Optimize → `[4, 4]`
- `25.60 + 25.60 = 51.20` ✓

```python
def total(basket):
    # Count the number of copies of each of the 5 books
    counts = [0] * 5
    for book in basket:
        counts[book] += 1

    # Process groups greedily (largest first)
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

    # Price per group based on number of different books
    prices = {
        1: 1 * 8.0,
        2: 2 * 8 * 0.95,
        3: 3 * 8 * 0.90,
        4: 4 * 8 * 0.80,
        5: 5 * 8 * 0.75,
    }

    return round(sum(prices[g] for g in groups), 2)
```