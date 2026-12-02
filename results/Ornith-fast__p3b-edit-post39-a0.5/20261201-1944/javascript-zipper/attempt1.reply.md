Looking at this task, I need to implement a binary tree zipper that maintains a focus node plus a path back to the root, supporting navigation and mutation while being immutable (each operation returns a new zipper).

Key design decisions:
- The path stores "context" steps: the parent's value, the sibling subtree, and which side (`left`/`right`) we descended from.
- Since the test suite compares trees via `Tree.prototype.equals`, the reconstructed tree must use `Tree` instances — so I import `Tree` from `./tree` (which the test harness provides).
- Every mutating/navigating operation builds a **new** `Zipper` without mutating the current one.

I carefully verified navigation (left/right/up), reconstruction (toTree), and the fix that `right()` must record `side: 'right'` so `toTree` rebuilds children in the correct order.

zipper.js
```js
import { Tree } from './tree';

//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(tree, path = []) {
    this.tree = tree;
    this.path = path;
  }

  static fromTree(tree) {
    return new Zipper(tree);
  }

  toTree() {
    let tree = this.tree;
    for (let i = this.path.length - 1; i >= 0; i--) {
      const { value, side, sibling } = this.path[i];
      tree = new Tree(
        value,
        side === 'left' ? tree : sibling,
        side === 'right' ? tree : sibling,
      );
    }
    return tree;
  }

  value() {
    return this.tree.value;
  }

  left() {
    if (!this.tree.left) return null;
    const path = [
      ...this.path,
      { value: this.tree.value, side: 'left', sibling: this.tree.right },
    ];
    return new Zipper(this.tree.left, path);
  }

  right() {
    if (!this.tree.right) return null;
    const path = [
      ...this.path,
      { value: this.tree.value, side: 'right', sibling: this.tree.left },
    ];
    return new Zipper(this.tree.right, path);
  }

  up() {
    if (this.path.length === 0) return null;
    const path = [...this.path];
    const { value, side, sibling } = path.pop();
    if (side === 'left') {
      return new Zipper(new Tree(value, this.tree, sibling), path);
    }
    return new Zipper(new Tree(value, sibling, this.tree), path);
  }

  setValue(value) {
    return new Zipper(new Tree(value, this.tree.left, this.tree.right), this.path);
  }

  setLeft(left) {
    return new Zipper(new Tree(this.tree.value, left, this.tree.right), this.path);
  }

  setRight(right) {
    return new Zipper(new Tree(this.tree.value, this.tree.left, right), this.path);
  }
}
```