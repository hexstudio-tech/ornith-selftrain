The tests failed:
```
FAIL ./connect.spec.js
  Judging a game of connect
    ✓ an empty board has no winner (1 ms)
    ✓ X can win on a 1x1 board (1 ms)
    ✓ O can win on a 1x1 board
    ✓ only edges does not make a winner
    ✕ illegal diagonal does not make a winner (7 ms)
    ✕ nobody wins crossing adjacent angles (1 ms)
    ✓ X wins crossing from left to right
    ✓ X wins with left-hand dead end fork
    ✓ X wins with right-hand dead end fork
    ✕ O wins crossing from top to bottom (1 ms)
    ✓ X wins using a convoluted path
    ✓ X wins using a spiral path (1 ms)

  ● Judging a game of connect › illegal diagonal does not make a winner

    expect(received).toEqual(expected) // deep equality

    Expected: ""
    Received: "X"

      37 |       '    X X O O',
      38 |     ];
    > 39 |     expect(new Board(board).winner()).toEqual('');
         |                                       ^
      40 |   });
      41 |
      42 |   test('nobody wins crossing adjacent angles', () => {

      at Object.toEqual (connect.spec.js:39:39)

  ● Judging a game of connect › nobody wins crossing adjacent angles

    expect(received).toEqual(expected) // deep equality

    Expected: ""
    Received: "X"

      48 |       '    . . O .',
      49 |     ];
    > 50 |     expect(new Board(board).winner()).toEqual('');
         |                                       ^
      51 |   });
      52 |
      53 |   test('X wins crossing from left to right', () => {

      at Object.toEqual (connect.spec.js:50:39)

  ● Judging a game of connect › O wins crossing from top to bottom

    expect(received).toEqual(expected) // deep equality

    Expected: "O"
    Received: "X"

      80 |       '    . O X .',
      81 |     ];
    > 82 |     expect(new Board(board).winner()).toEqual('O');
         |                                       ^
      83 |   });
      84 |
      85 |   test('X wins using a convoluted path', () => {

      at Object.toEqual (connect.spec.js:82:39)

Test Suites: 1 failed, 1 total
Tests:       3 failed, 9 passed, 12 total
Snapshots:   0 total
Time:        0.322 s, estimated 1 s
Ran all test suites.

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.