Looking at the test failures, I can see the issue. When constructing a `List` from an array, the first element of the array should become the head (since `add` prepends). My code iterated the array in reverse, which inverted the order incorrectly.

The test `new List([1,2,...,10]).toArray()` should give `[10, 9, ..., 1]`, meaning iterating forward and prepending each element is correct.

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
    for (let i = 0; i < values.length; i++) {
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