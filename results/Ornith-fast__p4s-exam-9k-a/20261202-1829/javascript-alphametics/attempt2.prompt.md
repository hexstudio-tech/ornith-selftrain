The tests failed:
```
FAIL ./alphametics.spec.js
  Solve the alphametics puzzle
    ✓ puzzle with three letters (1 ms)
    ✕ solution must have unique value for each letter
    ✕ leading zero solution is invalid (5 ms)
    ✓ puzzle with four letters (1 ms)
    ✓ puzzle with six letters (11 ms)
    ✓ puzzle with seven letters (30 ms)
    ✓ puzzle with eight letters (244 ms)
    ✓ puzzle with ten letters (365 ms)
    ✓ puzzle with ten letters and 199 addends (2581 ms)

  ● Solve the alphametics puzzle › solution must have unique value for each letter

    No solution

      77 |   }
      78 |
    > 79 |   throw new Error('No solution');
         |         ^
      80 | };
      81 |

      at solve (alphametics.js:79:9)
      at Object.<anonymous> (alphametics.spec.js:16:17)

  ● Solve the alphametics puzzle › leading zero solution is invalid

    No solution

      77 |   }
      78 |
    > 79 |   throw new Error('No solution');
         |         ^
      80 | };
      81 |

      at solve (alphametics.js:79:9)
      at Object.<anonymous> (alphametics.spec.js:21:17)

Test Suites: 1 failed, 1 total
Tests:       2 failed, 7 passed, 9 total
Snapshots:   0 total
Time:        3.549 s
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