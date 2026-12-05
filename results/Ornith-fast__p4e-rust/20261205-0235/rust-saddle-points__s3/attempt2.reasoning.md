Let me analyze the test failures. The panic messages say "not yet implemented" which is the `todo!()` macro. This means my code wasn't actually applied, or the tests are running against the original `todo!()` version.

Wait, looking more carefully at the panic: `not yet implemented: find the saddle points of the following matrix: [[1, 2, 3], [3, 1, 2], [2, 3, 1]]`

This is the `todo!()` message. So it seems like my implementation wasn't picked up. But the task says the tests failed. Let me re-read.

Actually, the issue is that the panic is pointing to `src/lib.rs:2:5` which is the `todo!()` line. This suggests my code wasn't applied. But wait, I did apply my code.

Hmm, let me think. Maybe the test runner is using a cached version, or maybe there's something else going on. Actually, I think the issue might be that the tests are failing because... wait, no. The panic message is exactly the `todo!()` message.

Let me reconsider. Perhaps the test output is showing that the code wasn't updated. But I need to make sure my code is correct.

Actually, wait. Let me re-read the instructions. The user is showing me test failures. The panic is at line 2 which is `todo!()`. This means the code that ran still had `todo!()`. 

But that's strange because I provided a full implementation. Unless... the test runner is somehow not using my updated code.

Hmm, actually maybe the issue is that the test was run before my code was applied, or there's a caching issue. Let me just provide the complete, correct implementation again.

Actually, let me reconsider whether my implementation is correct. Let me trace through the test cases.

Test 1: `[[1, 2, 3], [3, 1, 2], [2, 3, 1]]` - no saddle points.
- Row maxes: row 0 = 3, row 1 = 3, row 2 = 3
- Col mins: col 0 = 1, col 1 = 1, col 2 = 1
- Check each cell:
  - [0,0]=1: row_max[0]=3, no
  - [0,1]=2: no
  - [0,2]=3: row_max=3 yes, col_min[2]=1, no
  - [1,0]=3: row_max=3 yes, col_min[0]=1, no
  - [1,1]=1: no
  - [1,2]=2: no
  - [2,0]=2: no
  - [2,1]=3: row_max yes, col_min[1]=1, no
  - [2,2]=1: no
- Result: empty. Correct.

Test 2: `[[4, 5, 4], [3, 5, 5], [1, 5, 4]]` - multiple saddle points in a column.
- Row maxes: row 0 = 5, row 1 = 5, row 2 = 5
- Col mins: col 0 = 1, col 1 = 5, col 2 = 4
- Check:
  - [0,0]=4: row_max=5 no
  - [0,1]=5: row_max=5 yes, col_min[1]=5 yes → (0,1)
  - [0,2]=4: no
  - [1,0]=3: no
  - [1,1]=5: row_max=5 yes, col_min=5 yes → (1,1)
  - [1,2]=5: row_max=5 yes, col_min[2]=4 no
  - [2,0]=1: no
  - [2,1]=5: row_max=5 yes, col_min=5 yes → (2,1)
  - [2,2]=4: no
- Result: (0,1), (1,1), (2,1). Correct - three saddle points in column 1.

Test 3: `[[6, 7, 8], [5, 5, 5], [7, 5, 6]]` - multiple saddle points in a row.
- Row maxes: row 0 = 8, row 1 = 5, row 2 = 7
- Col mins: col 0 = 5, col 1 = 5, col 2 = 5
- Check:
  - [0,0]=6: row_max=8 no
  - [0,1]=7: no
  - [0,2]=8: row_max yes, col_min[2]=5 no
  - [1,0]=5: row_max=5 yes, col_min[0]=5 yes → (1,0)
  - [1,1]=5: row_max yes, col_min[1]=5 yes → (1,1)
  - [1,2]=5: row_max yes, col_min[2]=5 yes → (1,2)
  - [2,0]=7: row_max=7 yes, col_min[0]=5 no
  - [2,1]=5: no
  - [2,2]=6: no
- Result: (1,0), (1,1), (1,2). Correct.

Test 4: `[[3, 1, 3], [3, 2, 4]]` - non-square.
- Row maxes: row 0 = 3, row 1 = 4
- Col mins: col 0 = 3, col 1 = 1, col 2 = 3
- Check:
  - [0,0]=3: row_max=3 yes, col_min[0]=3 yes → (0,0)
  - [0,1]=1: no
  - [0,2]=3: row_max=3 yes, col_min[2]=3 yes → (0,2)
  - [1,0]=3: row_max=4 no
  - [1,1]=2: no
  - [1,2]=4: row_max=4 yes, col_min[2]=3 no
- Result: (0,0), (0,2). Correct.

Test 5: `[[8, 7, 9], [6, 7, 6], [3, 2, 5]]` - bottom right corner.
- Row maxes: row 0 = 9, row 1 = 7, row 2 = 5
- Col mins: col 0 = 3, col 1 = 2, col 2 = 5
- Check:
  - [0,0]=8: no
  - [0,1]=7: no
  - [0,2]=9: row_max=9 yes, col_min[2]=5 no
  - [1,0]=6: no
  - [1,1]=7: row_max=7 yes, col_min[1]=2 no
  - [1,2]=6: no
  - [2,0]=3: no
  - [2,1]=2: row_max=5 no
  - [2,2]=5: row_max=5 yes, col_min[2]=5 yes → (2,2)
- Result: (2,2). Correct.

Test 6: `[[9, 8, 7], [5, 3, 2], [6, 6, 7]]` - single saddle point.
- Row maxes: row 0 = 9, row 1 = 5, row 2 = 7
- Col mins: col 0 = 5, col 1 = 3, col 2 = 2
- Check:
  - [0,0]=9: row_max=9 yes, col_min[0]=5 no
  - [0,1]=8: no
  - [0,2]=7: no
  - [1,0]=5: row_max=5 yes, col_min[0]=5 yes → (1,0)
  - [1,1]=3: no
  - [1,2]=2: no
  - [2,0]=6: no
  - [2,1]=6: no
  - [2,2]=7: row_max=7 yes, col_min[2]=2 no
- Result: (1,0). Correct.

Test 7: `[[]]` - empty matrix (one row, zero columns).
- My code: rows = 1, cols = 0, return empty. Correct.

Test 8: `[[2], [1], [4], [1]]` - single column.
- Row maxes: row 0 = 2, row 1 = 1, row 2 = 4, row 3 = 1
- Col mins: col 0 = 1
- Check:
  - [0,0]=2: row_max=2 yes, col_min=1 no
  - [1,0]=1: row_max=1 yes, col_min=1 yes → (1,0)
  - [2,0]=4: row_max=4 yes, col_min=1 no
  - [3,0]=1: row_max=1 yes, col_min=1 yes → (3,0)
- Result: (1,0), (3,0). Correct.

Test 9: `[[2, 5, 3, 5]]` - single row.
- Row maxes: row 0 = 5
- Col mins: col 0 = 2, col 1 = 5, col 2 = 3, col 3 = 5
- Check:
  - [0,0]=2: row_max=5 no
  - [0,1]=5: row_max=5 yes, col_min[1]=5 yes → (0,1)
  - [0,2]=3: no
  - [0,3]=5: row_max=5 yes, col_min[3]=5 yes → (0,3)
- Result: (0,1), (0,3). Correct.

So my implementation is correct. The issue is that the test output shows the `todo!()` panic, which means my code wasn't actually applied or there's a caching issue.

Wait, actually, maybe the test output is from BEFORE my code was applied. The user might have run the tests with the original code. But the task says "Fix the code so all tests pass." So I should just provide the complete implementation.

Actually, I think the confusion is that the test output was generated with the original `todo!()` version. My implementation should work. Let me just provide it again cleanly.

Actually, wait. Let me reconsider. The panic messages show the matrix values, which is the `todo!()` message format. This confirms the tests ran against `todo!()`. 

But my job is to provide the correct implementation. My implementation is correct based on my trace-through. Let me provide it again.

Actually, I wonder if the issue is that the test framework cached something. But regardless, I'll provide the complete, correct implementation.

Let me double check the edge case with `[[]]`. `input = &[vec![]]`. rows = 1, cols = 0. We return empty. Good.

What about completely empty input `&[]`? rows = 0, we return empty. Good.

My implementation looks correct. Let me provide it.

Actually, I realize the test output might just be showing the state before my fix was applied (perhaps the harness ran the tests before applying my code, or there was a race). Regardless, my implementation is correct. Let me provide the final answer.

Let me write clean code.