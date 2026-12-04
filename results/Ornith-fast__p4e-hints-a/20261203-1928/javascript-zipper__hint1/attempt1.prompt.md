The tests failed:
```
FAIL ./zipper.spec.js
  Zipper
    ✓ data is retained (1 ms)
    ✓ left, right and value (1 ms)
    ✓ dead end
    ✕ tree from deep focus (2 ms)
    ✓ traversing up from top
    ✓ left, right and up
    ✓ setValue
    ✓ setValue after traversing up
    ✓ setLeft with leaf
    ✓ setRight with null (1 ms)
    ✓ setRight with subtree
    ✕ setValue on deep focus
    ✓ left returns a new Zipper
    ✓ right returns a new Zipper
    ✓ setValue returns a new Zipper
    ✓ setRight returns a new Zipper
    ✓ setLeft returns a new Zipper
    ✓ up returns a new Zipper
    ✓ should return same zipper from different paths

  ● Zipper › tree from deep focus

    expect(received).toEqual(expected) // deep equality

    - Expected  - 3
    + Received  + 3

      Object {
    -   "left": Object {
        "left": null,
        "right": Object {
    +     "left": Object {
            "left": null,
            "right": null,
            "value": 3,
    -     },
    -     "value": 2,
          },
          "right": Object {
            "left": null,
            "right": null,
            "value": 4,
          },
          "value": 1,
    +   },
    +   "value": 2,
      }

      39 |
      40 |   test('tree from deep focus', () => {
    > 41 |     expect(zipper.left().right().toTree()).toEqual(t1);
         |                                            ^
      42 |   });
      43 |
      44 |   test('traversing up from top', () => {

      at Object.toEqual (zipper.spec.js:41:44)

  ● Zipper › setValue on deep focus

    expect(received).toEqual(expected) // deep equality

    - Expected  - 3
    + Received  + 3

      Object {
    -   "left": Object {
        "left": null,
        "right": Object {
    +     "left": Object {
            "left": null,
            "right": null,
            "value": 5,
    -     },
    -     "value": 2,
          },
          "right": Object {
            "left": null,
            "right": null,
            "value": 4,
          },
          "value": 1,
    +   },
    +   "value": 2,
      }

      71 |
      72 |   test('setValue on deep focus', () => {
    > 73 |     expect(zipper.left().right().setValue(5).toTree()).toEqual(t6);
         |                                                        ^
      74 |   });
      75 |
      76 |   test('left returns a new Zipper', () => {

      at Object.toEqual (zipper.spec.js:73:56)

Test Suites: 1 failed, 1 total
Tests:       2 failed, 17 passed, 19 total
Snapshots:   0 total
Time:        0.258 s, estimated 1 s
Ran all test suites.

```
A reviewer read your last answer and left these notes:
- zipper.js, line 18: which end of `path` is the parent of the focus? Compare with `up()`.

Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.