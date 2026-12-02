# Analysis

A binary-tree zipper needs to track two things:
1. The **focus** — the current node
2. The **path** back to the root — a list of context entries recording, at each ancestor, whether we descended left/right, what the sibling was, and the parent node.

This lets us navigate (`left`, `right`, `up`) and reconstruct the full tree (`toTree`) while keeping everything immutable (modifying operations build new nodes).

# Solution

zipper.js
```js
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(tree, path = []) {
    this.tree = tree; // the focus node
    this.path = path; // array of context entries from root to focus
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    // Walk back up the path, rebuilding each ancestor along the way.
    let tree = this.tree;
    for (const ctx of this.path) {
      if (ctx.dir === 'left') {
        tree = { value: ctx.parent.value, left: tree, right: ctx.sibling };
      } else {
        tree = { value: ctx.parent.value, left: ctx.sibling, right: tree };
      }
    }
    return tree;
  }

  value() {
    return this.tree.value;
  }

  left() {
    if (!this.tree.left) return null;
    return new Zipper(this.tree.left, [
      { dir: 'left', sibling: this.tree.right, parent: this.tree },
      ...this.path,
    ]);
  }

  right() {
    if (!this.tree.right) return null;
    return new Zipper(this.tree.right, [
      { dir: 'right', sibling: this.tree.left, parent: this.tree },
      ...this.path,
    ]);
  }

  up() {
    if (this.path.length === 0) return null;
    const [top, ...rest] = this.path;
    return new Zipper(top.parent, rest);
  }

  setValue(value) {
    return new Zipper({ ...this.tree, value }, this.path);
  }

  setLeft(tree) {
    return new Zipper({ ...this.tree, left: tree }, this.path);
  }

  setRight(tree) {
    return new Zipper({ ...this.tree, right: tree }, this.path);
  }
}
```

## How it works

- **`fromTree`** creates a zipper with the focus on the root and an empty path.
- **`left`/`right`** push a context entry `{ dir, sibling, parent }` onto the path and move the focus to the child (returning `null` if the child doesn't exist).
- **`up`** pops the top context entry, restoring the parent as the focus.
- **`setValue`/`setLeft`/`setRight`** build a new focus node (spreading the old one and overriding the relevant field), leaving the path untouched — this keeps operations purely functional.
- **`toTree`** reconstructs the whole tree by walking the path upward, reattaching each child and its sibling under the recorded parent value.