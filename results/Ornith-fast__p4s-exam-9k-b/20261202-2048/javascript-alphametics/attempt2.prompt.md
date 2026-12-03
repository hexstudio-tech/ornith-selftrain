The tests failed:
```
ique value for each letter
    ✕ leading zero solution is invalid
    ✕ puzzle with four letters
    ✕ puzzle with six letters (1 ms)
    ✕ puzzle with seven letters
    ✕ puzzle with eight letters
    ✕ puzzle with ten letters
    ✕ puzzle with ten letters and 199 addends

  ● Solve the alphametics puzzle › puzzle with three letters

    Invalid input

       7 |   const parts = input.split('=');
       8 |   if (parts.length !== 2) {
    >  9 |     throw new Error('Invalid input');
         |           ^
      10 |   }
      11 |
      12 |   const words = parts[0]

      at solve (alphametics.js:9:11)
      at Object.<anonymous> (alphametics.spec.js:11:17)

  ● Solve the alphametics puzzle › solution must have unique value for each letter

    Invalid input

       7 |   const parts = input.split('=');
       8 |   if (parts.length !== 2) {
    >  9 |     throw new Error('Invalid input');
         |           ^
      10 |   }
      11 |
      12 |   const words = parts[0]

      at solve (alphametics.js:9:11)
      at Object.<anonymous> (alphametics.spec.js:16:17)

  ● Solve the alphametics puzzle › leading zero solution is invalid

    Invalid input

       7 |   const parts = input.split('=');
       8 |   if (parts.length !== 2) {
    >  9 |     throw new Error('Invalid input');
         |           ^
      10 |   }
      11 |
      12 |   const words = parts[0]

      at solve (alphametics.js:9:11)
      at Object.<anonymous> (alphametics.spec.js:21:17)

  ● Solve the alphametics puzzle › puzzle with four letters

    Invalid input

       7 |   const parts = input.split('=');
       8 |   if (parts.length !== 2) {
    >  9 |     throw new Error('Invalid input');
         |           ^
      10 |   }
      11 |
      12 |   const words = parts[0]

      at solve (alphametics.js:9:11)
      at Object.<anonymous> (alphametics.spec.js:32:17)

  ● Solve the alphametics puzzle › puzzle with six letters

    Invalid input

       7 |   const parts = input.split('=');
       8 |   if (parts.length !== 2) {
    >  9 |     throw new Error('Invalid input');
         |           ^
      10 |   }
      11 |
      12 |   const words = parts[0]

      at solve (alphametics.js:9:11)
      at Object.<anonymous> (alphametics.spec.js:45:17)

  ● Solve the alphametics puzzle › puzzle with seven letters

    Invalid input

       7 |   const parts = input.split('=');
       8 |   if (parts.length !== 2) {
    >  9 |     throw new Error('Invalid input');
         |           ^
      10 |   }
      11 |
      12 |   const words = parts[0]

      at solve (alphametics.js:9:11)
      at Object.<anonymous> (alphametics.spec.js:59:17)

  ● Solve the alphametics puzzle › puzzle with eight letters

    Invalid input

       7 |   const parts = input.split('=');
       8 |   if (parts.length !== 2) {
    >  9 |     throw new Error('Invalid input');
         |           ^
      10 |   }
      11 |
      12 |   const words = parts[0]

      at solve (alphametics.js:9:11)
      at Object.<anonymous> (alphametics.spec.js:74:17)

  ● Solve the alphametics puzzle › puzzle with ten letters

    Invalid input

       7 |   const parts = input.split('=');
       8 |   if (parts.length !== 2) {
    >  9 |     throw new Error('Invalid input');
         |           ^
      10 |   }
      11 |
      12 |   const words = parts[0]

      at solve (alphametics.js:9:11)
      at Object.<anonymous> (alphametics.spec.js:91:17)

  ● Solve the alphametics puzzle › puzzle with ten letters and 199 addends

    Invalid input

       7 |   const parts = input.split('=');
       8 |   if (parts.length !== 2) {
    >  9 |     throw new Error('Invalid input');
         |           ^
      10 |   }
      11 |
      12 |   const words = parts[0]

      at solve (alphametics.js:9:11)
      at Object.<anonymous> (alphametics.spec.js:109:17)

Test Suites: 1 failed, 1 total
Tests:       9 failed, 9 total
Snapshots:   0 total
Time:        0.339 s, estimated 4 s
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