The tests failed:
```
› solution must have unique value for each letter

    expect(received).toBeNull()

    Received: undefined

      14 |   test('solution must have unique value for each letter', () => {
      15 |     const puzzle = 'A == B';
    > 16 |     expect(solve(puzzle)).toBeNull();
         |                           ^
      17 |   });
      18 |
      19 |   test('leading zero solution is invalid', () => {

      at Object.toBeNull (alphametics.spec.js:16:27)

  ● Solve the alphametics puzzle › leading zero solution is invalid

    expect(received).toBeNull()

    Received: undefined

      19 |   test('leading zero solution is invalid', () => {
      20 |     const puzzle = 'ACA + DD == BD';
    > 21 |     expect(solve(puzzle)).toBeNull();
         |                           ^
      22 |   });
      23 |
      24 |   test('puzzle with four letters', () => {

      at Object.toBeNull (alphametics.spec.js:21:27)

  ● Solve the alphametics puzzle › puzzle with four letters

    expect(received).toEqual(expected) // deep equality

    Expected: {"A": 9, "M": 1, "O": 0, "S": 2}
    Received: undefined

      30 |       O: 0,
      31 |     };
    > 32 |     expect(solve(puzzle)).toEqual(expected);
         |                           ^
      33 |   });
      34 |
      35 |   test('puzzle with six letters', () => {

      at Object.toEqual (alphametics.spec.js:32:27)

  ● Solve the alphametics puzzle › puzzle with six letters

    expect(received).toEqual(expected) // deep equality

    Expected: {"A": 0, "E": 2, "L": 1, "N": 7, "O": 4, "T": 9}
    Received: undefined

      43 |       E: 2,
      44 |     };
    > 45 |     expect(solve(puzzle)).toEqual(expected);
         |                           ^
      46 |   });
      47 |
      48 |   test('puzzle with seven letters', () => {

      at Object.toEqual (alphametics.spec.js:45:27)

  ● Solve the alphametics puzzle › puzzle with seven letters

    expect(received).toEqual(expected) // deep equality

    Expected: {"E": 4, "G": 2, "H": 5, "I": 0, "L": 1, "S": 9, "T": 7}
    Received: undefined

      57 |       T: 7,
      58 |     };
    > 59 |     expect(solve(puzzle)).toEqual(expected);
         |                           ^
      60 |   });
      61 |
      62 |   test('puzzle with eight letters', () => {

      at Object.toEqual (alphametics.spec.js:59:27)

  ● Solve the alphametics puzzle › puzzle with eight letters

    expect(received).toEqual(expected) // deep equality

    Expected: {"D": 7, "E": 5, "M": 1, "N": 6, "O": 0, "R": 8, "S": 9, "Y": 2}
    Received: undefined

      72 |       Y: 2,
      73 |     };
    > 74 |     expect(solve(puzzle)).toEqual(expected);
         |                           ^
      75 |   });
      76 |
      77 |   test('puzzle with ten letters', () => {

      at Object.toEqual (alphametics.spec.js:74:27)

  ● Solve the alphametics puzzle › puzzle with ten letters

    expect(received).toEqual(expected) // deep equality

    Expected: {"A": 5, "D": 3, "E": 4, "F": 7, "G": 8, "N": 0, "O": 2, "R": 1, "S": 6, "T": 9}
    Received: undefined

      89 |       T: 9,
      90 |     };
    > 91 |     expect(solve(puzzle)).toEqual(expected);
         |                           ^
      92 |   });
      93 |
      94 |   test('puzzle with ten letters and 199 addends', () => {

      at Object.toEqual (alphametics.spec.js:91:27)

  ● Solve the alphametics puzzle › puzzle with ten letters and 199 addends

    expect(received).toEqual(expected) // deep equality

    Expected: {"A": 1, "E": 0, "F": 5, "H": 8, "I": 7, "L": 2, "O": 6, "R": 3, "S": 4, "T": 9}
    Received: undefined

      107 |       T: 9,
      108 |     };
    > 109 |     expect(solve(puzzle)).toEqual(expected);
          |                           ^
      110 |   });
      111 | });
      112 |

      at Object.toEqual (alphametics.spec.js:109:27)

Test Suites: 1 failed, 1 total
Tests:       9 failed, 9 total
Snapshots:   0 total
Time:        0.324 s, estimated 1 s
Ran all test suites.

```
A reviewer read your last answer and left these notes:
- alphametics.js, line 7: how many parts does this give for the puzzle `I + BB == ILL`?
- alphametics.js, line 43: what is `col` after the last column, and what must be true of the carry there?
- alphametics.js: which value do the tests expect when there is no solution?

Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.