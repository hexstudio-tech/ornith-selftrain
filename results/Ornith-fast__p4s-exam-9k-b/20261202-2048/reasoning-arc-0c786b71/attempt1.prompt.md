This is an ARC-AGI puzzle. Each grid is a list of rows; each number is a colour (0-9).
Find the transformation rule that maps every example input to its output, then apply it to the test input.

Example 1
Input:
[[6, 2, 4, 2], [2, 2, 6, 6], [6, 4, 2, 4]]
Output:
[[4, 2, 4, 6, 6, 4, 2, 4], [6, 6, 2, 2, 2, 2, 6, 6], [2, 4, 2, 6, 6, 2, 4, 2], [2, 4, 2, 6, 6, 2, 4, 2], [6, 6, 2, 2, 2, 2, 6, 6], [4, 2, 4, 6, 6, 4, 2, 4]]

Example 2
Input:
[[5, 5, 9, 9], [9, 5, 5, 5], [5, 7, 5, 7]]
Output:
[[7, 5, 7, 5, 5, 7, 5, 7], [5, 5, 5, 9, 9, 5, 5, 5], [9, 9, 5, 5, 5, 5, 9, 9], [9, 9, 5, 5, 5, 5, 9, 9], [5, 5, 5, 9, 9, 5, 5, 5], [7, 5, 7, 5, 5, 7, 5, 7]]

Example 3
Input:
[[3, 3, 5, 5], [5, 8, 5, 8], [8, 8, 5, 8]]
Output:
[[8, 5, 8, 8, 8, 8, 5, 8], [8, 5, 8, 5, 5, 8, 5, 8], [5, 5, 3, 3, 3, 3, 5, 5], [5, 5, 3, 3, 3, 3, 5, 5], [8, 5, 8, 5, 5, 8, 5, 8], [8, 5, 8, 8, 8, 8, 5, 8]]

Test input:
[[8, 5, 7, 8], [7, 7, 8, 8], [5, 5, 8, 5]]

Give the output grid as JSON on ONE line, e.g. `ANSWER: [[1,2],[3,4]]`.


Think carefully. End your reply with a single final line of the form `ANSWER: <answer>`.