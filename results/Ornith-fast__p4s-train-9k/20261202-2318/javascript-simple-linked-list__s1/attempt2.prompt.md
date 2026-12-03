The tests failed:
```
ct head value
    ✓ can traverse the list
    ✓ can convert to an array
    ✓ head of list is final element from input array
    ✓ can convert longer list to an array
    ✕ can be reversed
    ✕ can be reversed when it has more elements
    ✕ can reverse with many elements
    ✕ can reverse a reversal

  ● List class › adding an Element to an empty list sets the head Element

    expect(received).toEqual(expected) // deep equality

    Expected: 1
    Received: {"_next": null, "_value": 1}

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
    Received: {"_next": null, "_value": 3}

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
    Received: {"_next": null, "_value": 1}

      79 |     list.add(element1);
      80 |     list.add(element2);
    > 81 |     expect(list.head.next.value).toEqual(1);
         |                                  ^
      82 |   });
      83 |
      84 |   test('can be initialized with an array', () => {

      at Object.toEqual (simple-linked-list.spec.js:81:34)

  ● Lists with multiple elements › can be reversed

    TypeError: Cannot set property next of #<Element> which has only a getter

      58 |     while (current !== null) {
      59 |       const next = current.next;
    > 60 |       current.next = previous;
         |                   ^
      61 |       previous = current;
      62 |       current = next;
      63 |     }

      at List.reverse (simple-linked-list.js:60:19)
      at Object.reverse (simple-linked-list.spec.js:118:20)

  ● Lists with multiple elements › can be reversed when it has more elements

    TypeError: Cannot set property next of #<Element> which has only a getter

      58 |     while (current !== null) {
      59 |       const next = current.next;
    > 60 |       current.next = previous;
         |                   ^
      61 |       previous = current;
      62 |       current = next;
      63 |     }

      at List.reverse (simple-linked-list.js:60:19)
      at Object.reverse (simple-linked-list.spec.js:122:22)

  ● Lists with multiple elements › can reverse with many elements

    TypeError: Cannot set property next of #<Element> which has only a getter

      58 |     while (current !== null) {
      59 |       const next = current.next;
    > 60 |       current.next = previous;
         |                   ^
      61 |       previous = current;
      62 |       current = next;
      63 |     }

      at List.reverse (simple-linked-list.js:60:19)
      at Object.reverse (simple-linked-list.spec.js:125:17)

  ● Lists with multiple elements › can reverse a reversal

    TypeError: Cannot set property next of #<Element> which has only a getter

      58 |     while (current !== null) {
      59 |       const next = current.next;
    > 60 |       current.next = previous;
         |                   ^
      61 |       previous = current;
      62 |       current = next;
      63 |     }

      at List.reverse (simple-linked-list.js:60:19)
      at Object.reverse (simple-linked-list.spec.js:128:17)

Test Suites: 1 failed, 1 total
Tests:       7 failed, 16 passed, 23 total
Snapshots:   0 total
Time:        0.261 s, estimated 1 s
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