The tests use book IDs starting from 1 (1-indexed), and expect the price in cents (integer). Let me fix the code.

Book IDs are 1-5, so I need `counts = [0] * 5` and index by `book - 1`.

Also, the expected results are in cents (e.g., 1600 for two books = $16.00). So I need to return cents as integer.

Let me rewrite.