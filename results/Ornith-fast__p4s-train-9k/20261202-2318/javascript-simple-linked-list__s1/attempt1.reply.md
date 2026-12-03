# Simple Linked List Implementation

I'll implement the singly linked list with an `Element` class (node) and a `List` class that manages the nodes.

simple-linked-list.js
```javascript
//
// This is only a SKELETON file for the 'Simple Linked List' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Element {
  constructor(value, next = null) {
    this._value = value;
    this._next = next;
  }

  get value() {
    return this._value;
  }

  get next() {
    return this._next;
  }
}

export class List {
  constructor(values = []) {
    this._head = null;
    this._length = 0;
    for (const value of values) {
      this.add(value);
    }
  }

  add(nextValue) {
    const element = new Element(nextValue, this._head);
    this._head = element;
    this._length += 1;
    return element;
  }

  get length() {
    return this._length;
  }

  get head() {
    return this._head;
  }

  toArray() {
    const result = [];
    let current = this._head;
    while (current !== null) {
      result.push(current.value);
      current = current.next;
    }
    return result;
  }

  reverse() {
    let previous = null;
    let current = this._head;
    while (current !== null) {
      const next = current.next;
      current.next = previous;
      previous = current;
      current = next;
    }
    this._head = previous;
    return this;
  }
}
```

## Explanation

- **`Element`**: Each node stores a `value` and a pointer to the `next` node. `next` defaults to `null` for the last element.

- **`List` constructor**: Accepts an optional array of song IDs (e.g., a range of numbers) and builds the list by adding each value.

- **`add(nextValue)`**: Prepends a new `Element` to the front of the list (O(1)), updating the `head` and incrementing `length`.

- **`length`** and **`head`**: Return the cached length and the current head node.

- **`toArray()`**: Walks the list from head to tail, collecting values into a plain array.

- **`reverse()`**: Reverses the list in place by rewiring each node's `next` pointer to point to the previous node, then sets `head` to the last node processed. Returns `this` for chaining.