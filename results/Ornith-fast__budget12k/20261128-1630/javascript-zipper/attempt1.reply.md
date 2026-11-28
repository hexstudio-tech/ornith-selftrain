Looking at this task, I need to implement a Zipper for a binary tree. Let me think through the design:

- A **binary tree node** has `value`, `left`, and `right`.
- A **Zipper** holds the current `focus` node plus a `path` of breadcrumbs leading back to the root.
- Each **breadcrumb** stores the parent's `value`, the `sibling` (the other child), and which `side` we descended on — enough to reconstruct the parent when going `up`.
- Every mutating/moving operation returns a **new** Zipper (purely functional).

Let me trace through the logic to verify: going `left` records a breadcrumb with the parent's value and the right sibling; `up` pops it and rebuilds the parent with the current node on the correct side. `toTree` walks breadcrumbs bottom-up to rebuild the whole tree.

zipper.js
```js
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

const makeNode = (value, left, right) => ({ value, left, right });

export class Zipper {
  constructor(focus, path) {
    this.focus = focus;
    this.path = path;
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    let current = this.focus;
    for (let i = this.path.length - 1; i >= 0; i--) {
      const b = this.path[i];
      current = b.side === 'left'
        ? makeNode(b.value, current, b.sibling)
        : makeNode(b.value, b.sibling, current);
    }
    return current;
  }

  value() {
    return this.focus.value;
  }

  left() {
    if (!this.focus.left) {
      return null;
    }
    const b = { value: this.focus.value, sibling: this.focus.right, side: 'left' };
    return new Zipper(this.focus.left, [...this.path, b]);
  }

  right() {
    if (!this.focus.right) {
      return null;
    }
    const b = { value: this.focus.value, sibling: this.focus.left, side: 'right' };
    return new Zipper(this.focus.right, [...this.path, b]);
  }

  up() {
    if (this.path.length === 0) {
      return null;
    }
    const path = this.path.slice();
    const b = path.pop();
    const parent = b.side === 'left'
      ? makeNode(b.value, this.focus, b.sibling)
      : makeNode(b.value, b.sibling, this.focus);
    return new Zipper(parent, path);
  }

  setValue(value) {
    return new Zipper(makeNode(value, this.focus.left, this.focus.right), this.path);
  }

  setLeft(left) {
    return new Zipper(makeNode(this.focus.value, left, this.focus.right), this.path);
  }

  setRight(right) {
    return new Zipper(makeNode(this.focus.value, this.focus.left, right), this.path);
  }
}
```