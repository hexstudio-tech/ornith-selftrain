The tests expect the return value to be an integer (in cents), not a float. For example, `test_two_of_the_same_book` expects `1600`, not `16.0`. So I should return an integer, not divide by 100.

Let me change `return total_cents / 100` to `return total_cents`.