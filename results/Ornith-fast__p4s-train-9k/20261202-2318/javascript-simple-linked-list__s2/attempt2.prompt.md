The tests failed:
```
ect(list.toArray()).toEqual([10, 9, 8, 7, 6, 5, 4, 3, 2, 1]);

      at Object.toEqual (simple-linked-list.spec.js:111:32)

  ● Lists with multiple elements › can convert longer list to an array

    expect(received).toEqual(expected) // deep equality

    - Expected  - 9
    + Received  + 9

      Array [
    -   10,
    -   9,
    -   8,
    -   7,
    -   6,
    -   5,
    -   4,
    -   3,
    -   2,
        1,
    +   2,
    +   3,
    +   4,
    +   5,
    +   6,
    +   7,
    +   8,
    +   9,
    +   10,
      ]

      112 |   });
      113 |   test('can convert longer list to an array', () => {
    > 114 |     expect(list.toArray()).toEqual([10, 9, 8, 7, 6, 5, 4, 3, 2, 1]);
          |                            ^
      115 |   });
      116 |   test('can be reversed', () => {
      117 |     const twoList = new List([1, 2]);

      at Object.toEqual (simple-linked-list.spec.js:114:28)

  ● Lists with multiple elements › can be reversed

    expect(received).toEqual(expected) // deep equality

    - Expected  - 1
    + Received  + 1

      Array [
    -   1,
        2,
    +   1,
      ]

      116 |   test('can be reversed', () => {
      117 |     const twoList = new List([1, 2]);
    > 118 |     expect(twoList.reverse().toArray()).toEqual([1, 2]);
          |                                         ^
      119 |   });
      120 |   test('can be reversed when it has more elements', () => {
      121 |     const threeList = new List([1, 2, 3]);

      at Object.toEqual (simple-linked-list.spec.js:118:41)

  ● Lists with multiple elements › can be reversed when it has more elements

    expect(received).toEqual(expected) // deep equality

    - Expected  - 2
    + Received  + 2

      Array [
    -   1,
    -   2,
        3,
    +   2,
    +   1,
      ]

      120 |   test('can be reversed when it has more elements', () => {
      121 |     const threeList = new List([1, 2, 3]);
    > 122 |     expect(threeList.reverse().toArray()).toEqual([1, 2, 3]);
          |                                           ^
      123 |   });
      124 |   test('can reverse with many elements', () => {
      125 |     expect(list.reverse().toArray()).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);

      at Object.toEqual (simple-linked-list.spec.js:122:43)

  ● Lists with multiple elements › can reverse with many elements

    expect(received).toEqual(expected) // deep equality

    - Expected  - 9
    + Received  + 9

      Array [
    -   1,
    -   2,
    -   3,
    -   4,
    -   5,
    -   6,
    -   7,
    -   8,
    -   9,
        10,
    +   9,
    +   8,
    +   7,
    +   6,
    +   5,
    +   4,
    +   3,
    +   2,
    +   1,
      ]

      123 |   });
      124 |   test('can reverse with many elements', () => {
    > 125 |     expect(list.reverse().toArray()).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
          |                                      ^
      126 |   });
      127 |   test('can reverse a reversal', () => {
      128 |     expect(list.reverse().reverse().toArray()).toEqual([

      at Object.toEqual (simple-linked-list.spec.js:125:38)

  ● Lists with multiple elements › can reverse a reversal

    expect(received).toEqual(expected) // deep equality

    - Expected  - 9
    + Received  + 9

      Array [
    -   10,
    -   9,
    -   8,
    -   7,
    -   6,
    -   5,
    -   4,
    -   3,
    -   2,
        1,
    +   2,
    +   3,
    +   4,
    +   5,
    +   6,
    +   7,
    +   8,
    +   9,
    +   10,
      ]

      126 |   });
      127 |   test('can reverse a reversal', () => {
    > 128 |     expect(list.reverse().reverse().toArray()).toEqual([
          |                                                ^
      129 |       10, 9, 8, 7, 6, 5, 4, 3, 2, 1,
      130 |     ]);
      131 |   });

      at Object.toEqual (simple-linked-list.spec.js:128:48)

Test Suites: 1 failed, 1 total
Tests:       12 failed, 11 passed, 23 total
Snapshots:   0 total
Time:        0.282 s, estimated 1 s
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