## Analysis

A **Zipper** for a binary tree needs to track:
1. The current **focus** node (the subtree we're "pointing" at)
2. The **context** (path back to the root) — a list of frames, each capturing the parent's value, which side we descended from, and the sibling subtree that stays put.

Navigation (`left`/`right`/`up`) returns a *new* Zipper (immutability), and `toTree()` reconstructs the full tree by walking the context back up. `setValue`/`setLeft`/`setRight` build a new node sharing the unchanged branches.

Here is my implementation:

zipper.js
```js
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(tree, context) {
    this.tree = tree;
    this.context = context;
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    let current = this.tree;
    let context = this.context;
    while (context.length > 0) {
      const frame = context[context.length - 1];
      if (frame.side === 'left') {
        current = { value: frame.value, left: current, right: frame.sibling };
      } else {
        current = { value: frame.value, left: frame.sibling, right: current };
      }
      context = context.slice(0, context.length - 1);
    }
    return current;
  }

  value() {
    return this.tree.value;
  }

  left() {
    if (!this.tree.left) return null;
    const frame = { value: this.tree.value, side: 'left', sibling: this.tree.right };
    return new Zipper(this.tree.left, [...this.context, frame]);
  }

  right() {
    if (!this.tree.right) return null;
    const frame = { value: this.tree.value, side: 'right', sibling: this.tree.left };
    return new Zipper(this.tree.right, [...this.context, frame]);
  }

  up() {
    if (this.context.length === 0) return null;
    const frame = this.context[this.context.length - 1];
    let parent;
    if (frame.side === 'left') {
      parent = { value: frame.value, left: this.tree, right: frame.sibling };
    } else {
      parent = { value: frame.value, left: frame.sibling, right: this.tree };
    }
    return new Zipper(parent, this.context.slice(0, this.context.length - 1));
  }

  setValue(newValue) {
    const newTree = { value: newValue, left: this.tree.left, right: this.tree.right };
    return new Zipper(newTree, this.context);
  }

  setLeft(newLeft) {
    const newTree = { value: this.tree.value, left: newLeft, right: this.tree.right };
    return new Zipper(newTree, this.context);
  }

  setRight(newRight) {
    const newTree = { value: this.tree.value, left: this.tree.left, right: newRight };
    return new Zipper(newTree, this.context);
  }
}
```

### How it works

- **`fromTree`** creates a Zipper with the whole tree as focus and an empty context.
- **`left`/`right`** descend, recording a frame `{ value, side, sibling }` describing the parent and the untouched sibling. They return `null` when the child doesn't exist.
- **`up`** pops the top frame and rebuilds the parent node, returning `null` at the root.
- **`toTree`** walks the context back up, rebuilding each parent so the focus node ends up as the root of the reconstructed tree.
- **`setValue`/`setLeft`/`setRight`** produce a new node reusing the untouched branches, leaving the original tree immutable.

All navigation/mutation methods return brand-new `Zipper` instances, preserving the purely-functional contract.