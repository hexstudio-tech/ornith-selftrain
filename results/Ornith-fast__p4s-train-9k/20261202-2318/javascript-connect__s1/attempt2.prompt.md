The tests failed:
```
FAIL ./connect.spec.js
  Judging a game of connect
    ✕ an empty board has no winner (2 ms)
    ✓ X can win on a 1x1 board
    ✓ O can win on a 1x1 board
    ✕ only edges does not make a winner
    ✕ illegal diagonal does not make a winner
    ✕ nobody wins crossing adjacent angles (1 ms)
    ✓ X wins crossing from left to right
    ✓ X wins with left-hand dead end fork
    ✕ X wins with right-hand dead end fork
    ✓ O wins crossing from top to bottom
    ✕ X wins using a convoluted path
    ✓ X wins using a spiral path

  ● Judging a game of connect › an empty board has no winner

    expect(received).toEqual(expected) // deep equality

    Expected: ""
    Received: null

      11 |       '    . . . . .',
      12 |     ];
    > 13 |     expect(new Board(board).winner()).toEqual('');
         |                                       ^
      14 |   });
      15 |
      16 |   test('X can win on a 1x1 board', () => {

      at Object.toEqual (connect.spec.js:13:39)

  ● Judging a game of connect › only edges does not make a winner

    expect(received).toEqual(expected) // deep equality

    Expected: ""
    Received: null

      26 |   test('only edges does not make a winner', () => {
      27 |     const board = ['O O O X', ' X . . X', '  X . . X', '   X O O O'];
    > 28 |     expect(new Board(board).winner()).toEqual('');
         |                                       ^
      29 |   });
      30 |
      31 |   test('illegal diagonal does not make a winner', () => {

      at Object.toEqual (connect.spec.js:28:39)

  ● Judging a game of connect › illegal diagonal does not make a winner

    expect(received).toEqual(expected) // deep equality

    Expected: ""
    Received: null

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
    Received: null

      48 |       '    . . O .',
      49 |     ];
    > 50 |     expect(new Board(board).winner()).toEqual('');
         |                                       ^
      51 |   });
      52 |
      53 |   test('X wins crossing from left to right', () => {

      at Object.toEqual (connect.spec.js:50:39)

  ● Judging a game of connect › X wins with right-hand dead end fork

    expect(received).toEqual(expected) // deep equality

    Expected: "X"
    Received: null

      69 |   test('X wins with right-hand dead end fork', () => {
      70 |     const board = ['. . X X', ' X X . .', '  . X X .', '   O O O O'];
    > 71 |     expect(new Board(board).winner()).toEqual('X');
         |                                       ^
      72 |   });
      73 |
      74 |   test('O wins crossing from top to bottom', () => {

      at Object.toEqual (connect.spec.js:71:39)

  ● Judging a game of connect › X wins using a convoluted path

    expect(received).toEqual(expected) // deep equality

    Expected: "X"
    Received: null

      91 |       '    O O O O O',
      92 |     ];
    > 93 |     expect(new Board(board).winner()).toEqual('X');
         |                                       ^
      94 |   });
      95 |
      96 |   test('X wins using a spiral path', () => {

      at Object.toEqual (connect.spec.js:93:39)

Test Suites: 1 failed, 1 total
Tests:       6 failed, 6 passed, 12 total
Snapshots:   0 total
Time:        0.333 s, estimated 1 s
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