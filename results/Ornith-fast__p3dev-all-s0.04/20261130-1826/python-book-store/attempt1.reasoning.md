This is the classic "Book Store" problem (also known as the Kwik E Mart / Harry Potter books problem).

Let me think about the approach.

The price per book is $8.

Discounts:
- 1 book: 0%
- 2 books: 5%
- 3 books: 10%
- 4 books: 20%
- 5 books: 25%

The key insight: we need to group the books into sets, maximizing the discount.

The approach:
1. Count the number of each book.
2. Greedily form groups, but with a special case for the tricky scenario.

The classic greedy approach:
- While there are books:
  - Count the frequency of each book.
  - Form a group with the number of distinct books equal to the number of distinct books available (pick one of each).
  - Remove those from the counts.

However, this greedy approach has a known flaw: when you have two sets of 4, it's better than one set of 5 and one set of 3.

The fix: after greedy grouping, replace any (5, 3) pair with (4, 4).

Let me implement this.

```python
def total(basket):
    PRICE = 8
    
    # Discounts per group size
    discounts = {
        1: 0.0,
        2: 0.05,
        3: 0.10,
        4: 0.20,
        5: 0.25,
    }
    
    # Count books
    counts = {}
    for book in basket:
        counts[book] = counts.get(book, 0) + 1
    
    # Greedy grouping
    groups = []
    while counts:
        # Number of distinct books
        n = len(counts)
        # Form a group
        group = []
        for book in list(counts.keys()):
            group.append(book)
            counts[book] -= 1
            if counts[book] == 0:
                del counts[book]
        groups.append(n)
    
    # Handle the special case: replace (5, 3) with (4, 4)
    count_3 = groups.count(3)
    count_5 = groups.count(5)
    swaps = min(count_3, count_5)
    
    for _ in range(swaps):
        groups.remove(3)
        groups.remove(5)
        groups.append(4)
        groups.append(4)
    
    # Calculate total
    total_price = 0.0
    for size in groups:
        total_price += size * PRICE * (1 - discounts[size])
    
    # Round to 2 decimal places
    return round(total_price, 2)
```

Let me verify with the example.

Basket: 2, 2, 2, 1, 1 (books 1-5)

Counts: {1:2, 2:2, 3:2, 4:1, 5:1}

Iteration 1: n=5, group of 5.
Counts: {1:1, 2:1, 3:1, 4:0, 5:0} → {1:1, 2:1, 3:1}

Iteration 2: n=3, group of 3.
Counts: {1:0, 2:0, 3:0} → {}

groups = [5, 3]

count_3 = 1, count_5 = 1, swaps = 1.

After: groups = [4, 4]

Price:
4 × 8 × 0.80 = 25.60
4 × 8 × 0.80 = 25.60
Total = 51.20

Correct!

Let me also verify the first example grouping (5 + 3):
5 × 8 × 0.75 = 30.00
3 × 8 × 0.90 = 21.60
Total = 51.60

But our algorithm gives 51.20 which is the better discount. 

Let me finalize the code.