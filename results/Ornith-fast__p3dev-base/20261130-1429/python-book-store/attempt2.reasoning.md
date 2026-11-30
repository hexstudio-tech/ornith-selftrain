The tests expect the return value to be in cents (integer), not dollars. For example, `test_two_of_the_same_book` expects `1600` for 2 books, and my code returns `16.0`. So I should return the integer cents value.

Let me fix the code to return integer cents.