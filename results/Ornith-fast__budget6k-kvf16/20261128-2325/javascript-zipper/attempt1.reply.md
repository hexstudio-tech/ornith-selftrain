Looking at this task, I need to implement a Zipper for a binary tree. The key idea is to store:
- The current focus node (`tree`)
- A `focusPath` (list of "contexts") that lets me reconstruct the path back to the root

Each context captures the parent's value, which side the current node is on, and the sibling subtree.

Let me trace through the logic to make sure `left()`/`right()` set the context `side` correctly (describing where the *current* node went), and that `toTree()`/`up()` rebuild correctly.

```javascript
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(tree, focusPath) {
    this.tree = tree;
    this.focusPath = focusPath;
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    let node = this.tree;
    for (let i = this.focusPath.length - 1; i >= 0; i--) {
      const context = this.focusPath[i];
      if (context.side === 'left') {
        node = { value: context.value, left: node, right: context.sibling };
      } else {
        node = { value: context.value, left: context.sibling, right: node };
      }
    }
    return node;
  }

  value() {
    return this.tree.value;
  }

  left() {
    if (!this.tree.left) return null;
    const context = { value: this.tree.value, side: 'left', sibling: this.tree.right };
    return new Zipper(this.tree.left, [...this.focusPath, context]);
  }

  right() {
    if (!this.tree.right) return null;
    const context = { value: this.tree.value, side: 'right', sibling: this.tree.left };
    return new Zipper(this.tree.right, [...this.focusPath, context]);
  }

  up() {
    if (this.focusPath.length === 0) return null;
    const context = this.focusPath[this.focusPath.length - 1];
    const newPath = this.focusPath.slice(0, -1);
    let node;
    if (context.side === 'left') {
      node = { value: context.value, left: this.tree, right: context.sibling };
    } else {
      node = { value: context.value, left: context.sibling, right: this.tree };
    }
    return new Zipper(node, newPath);
  }

  setValue(newValue) {
    const node = { value: newValue, left: this.tree.left, right: this.tree.right };
    return new Zipper(node, this.focusPath);
  }

  setLeft(newLeft) {
    const node = { value: this.tree.value, left: newLeft, right: this.tree.right };
    return new Zipper(node, this.focusPath);
  }

  setRight(newRight) {
    const node = { value: this.tree.value, left: this.tree.left, right: newRight };
    return new Zipper(node, this.focusPath);
  }
}
```