Looking at this task, I need to implement a singly linked list with `Element` and `List` classes.

Let me analyze the required behavior:
- `Element`: holds a value and a reference to the next element (defaults to `undefined` when not provided)
- `List`: supports construction from an array, adding to the front, getting length/head, converting to array, and reversing

Key semantic detail: when constructing `new List([1, 2, 3])`, the resulting list has head value `3`, so `toArray()` returns `[3, 2, 1]`. This means `add()` inserts at the front.

simple-linked-list.js
```javascript
//
// This is only a SKELETON file for the 'Simple Linked List' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Element {
  constructor(value, next = undefined) {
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
    this._head = undefined;
    this._length = 0;
    for (const value of values) {
      this.add(value);
    }
  }

  add(nextValue) {
    this._head = new Element(nextValue, this._head);
    this._length += 1;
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
    while (current !== undefined) {
      result.push(current.value);
      current = current.next;
    }
    return result;
  }

  reverse() {
    const reversed = new List();
    let current = this._head;
    while (current !== undefined) {
      reversed.add(current.value);
      current = current.next;
    }
    return reversed;
  }
}
```