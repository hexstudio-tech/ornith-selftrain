# Solution

I'll implement the `Element` class to hold a value and a reference to the next node, and the `List` class with the required operations.

Key design decisions:
- `add` prepends to the head (most recently added becomes head), matching the exercise semantics.
- The `List` constructor iterates the input array in reverse so that `toArray()` returns elements in their original order.
- `reverse()` builds a new list by prepending each value, which naturally produces the reversed order.

simple-linked-list.js
```js
//
// This is only a SKELETON file for the 'Simple Linked List' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Element {
  constructor(value, next = null) {
    this._value = value
    this._next = next
  }

  get value() {
    return this._value
  }

  get next() {
    return this._next
  }
}

export class List {
  constructor(values = []) {
    this._head = null
    this._length = 0
    for (let i = values.length - 1; i >= 0; i--) {
      this.add(values[i])
    }
  }

  add(nextValue) {
    this._head = new Element(nextValue, this._head)
    this._length++
  }

  get length() {
    return this._length
  }

  get head() {
    return this._head
  }

  toArray() {
    const result = []
    let current = this._head
    while (current !== null) {
      result.push(current.value)
      current = current.next
    }
    return result
  }

  reverse() {
    const newList = new List()
    let current = this._head
    while (current !== null) {
      newList.add(current.value)
      current = current.next
    }
    return newList
  }
}
```