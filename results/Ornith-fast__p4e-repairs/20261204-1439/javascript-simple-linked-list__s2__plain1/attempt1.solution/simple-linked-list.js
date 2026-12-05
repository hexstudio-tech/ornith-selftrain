//
// This is only a SKELETON file for the 'Simple Linked List' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Element {
  constructor(value, next = null) {
    this.value = value
    this.next = next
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
    const element = nextValue instanceof Element ? nextValue : new Element(nextValue)
    element.next = this._head
    this._head = element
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
