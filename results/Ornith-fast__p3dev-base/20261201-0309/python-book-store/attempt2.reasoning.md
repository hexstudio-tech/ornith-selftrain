The tests expect the total to be returned in cents (e.g., 5560, not 55.60). So I should not divide by 100. Let me fix that.

Looking at the test cases:
- `test_two_of_the_same_book`: `[2, 2]` expects 1600 (which is 2 × 800 cents = 1600 cents)
- `test_two_each_of_first_four_books_and_one_copy_each_of_rest`: expects 5560

So the price is in cents, and I should return the total in cents without dividing by 100.

Let me update the code to return `total_cents` directly.