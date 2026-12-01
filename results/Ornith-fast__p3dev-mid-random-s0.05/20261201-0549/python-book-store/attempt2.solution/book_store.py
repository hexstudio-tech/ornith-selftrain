# book_store.py
from functools import lru_cache
from itertools import combinations
from collections import Counter


def total(basket):
    base_price = 800  # price of one book, in cents
    discounts = {
        1: 0,
        2: 5,
        3: 10,
        4: 20,
        5: 25,
    }

    def group_price(size):
        return base_price * size * (100 - discounts[size]) // 100

    # Count how many copies of each distinct book we have.
    # Only the counts matter, so we work with a sorted tuple of counts.
    counts = Counter(basket)
    start_state = tuple(sorted(counts.values(), reverse=True))

    @lru_cache(maxsize=None)
    def min_price(state):
        if not state:
            return 0

        m = len(state)
        best = float('inf')

        # Try forming a group that contains the book with the highest count.
        # (That book must be in some group; we can always call that group the
        # current one, so this pruning never discards an optimal solution.)
        # `combo` selects the other members of the group from indices 1..m-1.
        for other_size in range(0, m):
            for combo in combinations(range(1, m), other_size):
                chosen = (0,) + combo
                remaining = list(state)
                for idx in chosen:
                    remaining[idx] -= 1
                # Drop zero counts and re-sort to canonicalize the state.
                new_state = tuple(sorted(
                    (c for c in remaining if c > 0), reverse=True
                ))
                cost = group_price(len(chosen)) + min_price(new_state)
                if cost < best:
                    best = cost

        return best

    return int(min_price(start_state))
