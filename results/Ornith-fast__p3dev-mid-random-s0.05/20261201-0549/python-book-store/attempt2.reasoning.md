The tests expect integer results in cents (e.g., `5560` for `$55.60`, `1600` for `$16.00`). My code returns floats like `55.6` and `16.0`. I need to return an integer number of cents.

Looking at the expected values:
- `55.6` → expected `5560` (cents)
- `81.2` → expected `8120`
- `51.2` → expected `5120`
- `16.0` → expected `1600`

So I need to return the price in cents as an integer. Since all prices are multiples of $0.01 (cents), I should compute in cents.

Let me reconsider. The base price is $8 = 800 cents. Discounts:
- 1 book: 0% → 800 cents
- 2 books: 5% → 2 * 800 * 0.95 = 1520 cents
- 3 books: 10% → 3 * 800 * 0.90 = 2160 cents
- 4 books: 20% → 4 * 800 * 0.80 = 2560 cents
- 5 books: 25% → 5 * 800 * 0.75 = 3000 cents

Let me verify: `test_two_each_of_first_four_books_and_one_copy_each_of_rest` expects `5560`.

Basket: `[1, 1, 2, 2, 3, 3, 4, 4, 5]` = counts `[2,2,2,2,1]`.

Optimal grouping: two groups of 4 + one group of 1? Let's see. Total 9 books.
- Option: {4,4,1}: 2560 + 2560 + 800 = 5920
- Option: {4,3,2}: 2560 + 2160 + 1520 = 6240
- Option: {5,4}: 3000 + 2560 = 5560 ✓

So the answer is 5560 cents. 

So I just need to return integer cents. Let me rewrite using integer arithmetic.

Let me make group_price return cents as integers.

```python
from functools import lru_cache
from itertools import combinations
from collections import Counter


def total(basket):
    base_price = 800  # cents
    discounts = {
        1: 0,
        2: 5,
        3: 10,
        4: 20,
        5: 25,
    }

    def group_price(size):
        return base_price * size * (100 - discounts[size]) // 100

    counts = Counter(basket)
    start_state = tuple(sorted(counts.values(), reverse=True))

    @lru_cache(maxsize=None)
    def min_price(state):
        if not state:
            return 0

        m = len(state)
        best = float('inf')

        for other_size in range(0, m):
            for combo in combinations(range(1, m), other_size):
                chosen = (0,) + combo
                remaining = list(state)
                for idx in chosen:
                    remaining[idx] -= 1
                new_state = tuple(sorted(
                    (c for c in remaining if c > 0), reverse=True
                ))
                cost = group_price(len(chosen)) + min_price(new_state)
                if cost < best:
                    best = cost

        return best

    return min_price(start_state)
```

Let me verify group_price returns integers:
- size 1: 800 * 1 * 100 // 100 = 800 ✓
- size 2: 800 * 2 * 95 // 100 = 1600 * 95 // 100 = 152000 // 100 = 1520 ✓
- size 3: 800 * 3 * 90 // 100 = 2400 * 90 // 100 = 216000 // 100 = 2160 ✓
- size 4: 800 * 4 * 80 // 100 = 3200 * 80 // 100 = 256000 // 100 = 2560 ✓
- size 5: 800 * 5 * 75 // 100 = 4000 * 75 // 100 = 300000 // 100 = 3000 ✓

All integers. Good.

But wait, I should double check the `best = float('inf')` comparison with integer costs. That's fine in Python.

Actually, let me return an int explicitly to be safe. `min_price` returns either `0` (int) or `best` (int after comparison). Since all costs are ints and we take min, best will be an int. Good.

Let me finalize.