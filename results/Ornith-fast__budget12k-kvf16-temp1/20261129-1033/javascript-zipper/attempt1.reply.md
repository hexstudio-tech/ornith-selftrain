Looking at this task, I need to implement a Zipper for a binary tree — a purely functional way to navigate and modify a tree by keeping track of the "path" back to the root.

My design:
- **`focus`**: the current node being viewed
- **`parents`**: a list of context steps recording how we got to the focus (each with the parent's `value`, which `side` we descended into, and the `sibling` subtree on the other branch)

Each navigation returns a *new* Zipper (immutable), and `toTree()` reconstructs the full tree by folding the parent context back up.

zipper.js
```js
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(focus, parents = []) {
    this.focus = focus;
    this.parents = parents;
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    // Fold the path back up, rebuilding each parent along the way.
    let tree = this.focus;
    for (let i = this.parents.length - 1; i >= 0; i--) {
      const { value, side, sibling } = this.parents[i];
      if (side === 'left') {
        tree = { value, left: tree, right: sibling };
      } else {
        tree = { value, left: sibling, right: tree };
      }
    }
    return tree;
  }

  value() {
    return this.focus.value;
  }

  left() {
    if (!this.focus.left) return null;
    const newParent = {
      value: this.focus.value,
      side: 'left',
      sibling: this.focus.right,
    };
    return new Zipper(this.focus.left, [newParent, ...this.parents]);
  }

  right() {
    if (!this.focus.right) return null;
    const newParent = {
      value: this.focus.value,
      side: 'right',
      sibling: this.focus.left,
    };
    return new Zipper(this.focus.right, [newParent, ...this.parents]);
  }

  up() {
    if (this.parents.length === 0) return null;
    const [parent, ...rest] = this.parents;
    if (parent.side === 'left') {
      return new Zipper(
        { value: parent.value, left: this.focus, right: parent.sibling },
        rest
      );
    }
    return new Zipper(
      { value: parent.value, left: parent.sibling, right: this.focus },
      rest
    );
  }

  setValue(value) {
    return new Zipper({ ...this.focus, value }, this.parents);
  }

  setLeft(left) {
    return new Zipper({ ...this.focus, left }, this.parents);
  }

  setRight(right) {
    return new Zipper({ ...this.focus, right }, this.parents);
  }
}
```