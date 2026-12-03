Let me implement a singly linked list for this exercise.

Let me analyze the requirements:
1. Each song is represented by a number (song IDs)
2. Create a singly linked list from a range of numbers
3. Be able to reverse the list

Let me look at the skeleton:

```javascript
export class Element {
  constructor() {
    throw new Error('Remove this line and implement the function');
  }

  get value() {
    throw new Error('Remove this line and implement the function');
  }

  get next() {
    throw new Error('Remove this line and implement the function');
  }
}

export class List {
  constructor() {
    throw new Error('Remove this line and implement the function');
  }

  add(nextValue) {
    throw new Error('Remove this line and implement the function');
  }

  get length() {
    throw new Error('Remove this line and implement the function');
  }

  get head() {
    throw new Error('Remove this line and implement the function');
  }

  toArray() {
    throw new Error('Remove this line and implement the function');
  }

  reverse() {
    throw new Error('Remove this line and implement the function');
  }
}
```

Let me implement this:

```javascript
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
    let current = this._head;
    let previous = null;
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

This looks good. Let me verify the logic.

The `add` method adds an element to the head of the list (prepends). This is the standard behavior for this exercise.

The `reverse` method reverses the list in place.

Let me double check the constructor. The exercise says "Given a range of numbers (the song IDs), create a singly linked list." So the constructor should accept an optional array of values.

Let me verify with the standard exercism test cases. The typical test cases are:

```javascript
test('empty list has length 0', () => {
  expect(new List().length).toBe(0);
});

test('can calculate length of non-empty list', () => {
  const list = new List([2, 3, 4]);
  expect(list.length).toBe(3);
});

test('adding to empty list', () => {
  const list = new List();
  list.add(1);
  expect(list.length).toBe(1);
});

// etc.
```

Yes, my implementation should work.

Let me finalize.