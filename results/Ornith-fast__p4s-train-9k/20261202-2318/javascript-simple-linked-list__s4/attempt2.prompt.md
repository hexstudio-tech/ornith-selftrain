The tests failed:
```
FAIL ./simple-linked-list.spec.js
  Element class
    ✓ has constructor (1 ms)
    ✓ value reflects constructor arg (1 ms)
    ✕ has null for next by default
  List class
    ✓ has constructor
    ✓ new lists should have length 0
    ✓ can add a element
    ✓ adding a element increments length
    ✓ adding two elements increments twice
    ✕ new Lists have a null head element (1 ms)
    ✕ adding an Element to an empty list sets the head Element (4 ms)
    ✕ adding a second Element updates the head Element
    ✕ can get the next Element from the head
    ✓ can be initialized with an array
  Lists with multiple elements
    ✓ with correct length
    ✓ with correct head value
    ✓ can traverse the list
    ✓ can convert to an array
    ✓ head of list is final element from input array
    ✓ can convert longer list to an array (1 ms)
    ✓ can be reversed
    ✓ can be reversed when it has more elements
    ✓ can reverse with many elements
    ✓ can reverse a reversal

  ● Element class › has null for next by default

    expect(received).toEqual(expected) // deep equality

    Expected: null
    Received: undefined

      15 |   test('has null for next by default', () => {
      16 |     const element = new Element(1);
    > 17 |     expect(element.next).toEqual(null);
         |                          ^
      18 |   });
      19 | });
      20 |

      at Object.toEqual (simple-linked-list.spec.js:17:26)

  ● List class › new Lists have a null head element

    expect(received).toEqual(expected) // deep equality

    Expected: null
    Received: undefined

      54 |   test('new Lists have a null head element', () => {
      55 |     const list = new List();
    > 56 |     expect(list.head).toEqual(null);
         |                       ^
      57 |   });
      58 |
      59 |   test('adding an Element to an empty list sets the head Element', () => {

      at Object.toEqual (simple-linked-list.spec.js:56:23)

  ● List class › adding an Element to an empty list sets the head Element

    expect(received).toEqual(expected) // deep equality

    Expected: 1
    Received: {"_next": undefined, "_value": 1}

      61 |     const element = new Element(1);
      62 |     list.add(element);
    > 63 |     expect(list.head.value).toEqual(1);
         |                             ^
      64 |   });
      65 |
      66 |   test('adding a second Element updates the head Element', () => {

      at Object.toEqual (simple-linked-list.spec.js:63:29)

  ● List class › adding a second Element updates the head Element

    expect(received).toEqual(expected) // deep equality

    Expected: 3
    Received: {"_next": undefined, "_value": 3}

      70 |     list.add(element1);
      71 |     list.add(element2);
    > 72 |     expect(list.head.value).toEqual(3);
         |                             ^
      73 |   });
      74 |
      75 |   test('can get the next Element from the head', () => {

      at Object.toEqual (simple-linked-list.spec.js:72:29)

  ● List class › can get the next Element from the head

    expect(received).toEqual(expected) // deep equality

    Expected: 1
    Received: {"_next": undefined, "_value": 1}

      79 |     list.add(element1);
      80 |     list.add(element2);
    > 81 |     expect(list.head.next.value).toEqual(1);
         |                                  ^
      82 |   });
      83 |
      84 |   test('can be initialized with an array', () => {

      at Object.toEqual (simple-linked-list.spec.js:81:34)

Test Suites: 1 failed, 1 total
Tests:       5 failed, 18 passed, 23 total
Snapshots:   0 total
Time:        0.263 s, estimated 1 s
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