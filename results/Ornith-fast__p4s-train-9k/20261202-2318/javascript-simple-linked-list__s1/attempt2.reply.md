Looking at the failures, I can see two issues:

1. **`add` receives an `Element`** but my implementation wraps it in a new `Element`, so `list.head.value` returns the whole object instead of the number.
2. **`reverse` tries to set `current.next`**, but `next` is getter-only.

The fix: make `add` accept an `Element` and create a new node from its value, and have `reverse` build a new `List` (avoiding mutation of getter-only properties).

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
      this.add(new Element(value));
    }
  }

  add(element) {
    this._head = new Element(element.value, this._head);
    this._length += 1;
    return this._head;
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
    const reversed = new List();
    let current = this._head;
    while (current !== null) {
      reversed.add(current);
      current = current.next;
    }
    return reversed;
  }
}
```

## Summary of changes

- **`Element`**: unchanged — stores `_value` and `_next` with getters.
- **`List` constructor**: builds an empty list, then adds each value (creating `Element`s from the raw numbers).
- **`add`**: now takes an `Element`, extracts its value, and prepends a new node — so `list.head.value` returns the actual value (e.g. `1`) rather than the wrapper object.
- **`reverse`**: constructs and returns a new reversed `List` by walking the original and prepending each `Element`. This avoids mutating the getter-only `next` property, fixing the `TypeError`, while leaving the original list intact.