Looking at this problem, I need to implement a binary tree zipper. The key idea is to keep track of a "focus" node plus a "path" of frames describing how to get back to the root. Each frame stores the parent's value, which side we descended from, and the sibling subtree.

Let me verify my approach with a mental trace:
- Going `left()`/`right()` pushes a frame capturing the parent value and the opposite-side sibling.
- Going `up()` pops a frame and rebuilds the parent node.
- `toTree()` walks the path back up, rebuilding each parent.
- `setValue`/`setLeft`/`setRight` create a new tree node (immutably) while keeping the same path.

```
path/to/file
```

zipper.js
```js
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
    return new Zipper(tree, []);
  }

  toTree() {
    let node = this.tree;
    for (let i = this.path.length - 1; i >= 0; i--) {
      const frame = this.path[i];
      if (frame.side === 'left') {
        node = { value: frame.value, left: node, right: frame.sibling };
      } else {
        node = { value: frame.value, left: frame.sibling, right: node };
      }
    }
    return node;
  }

  value() {
    return this.tree.value;
  }

  left() {
    if (!this.tree.left) return null;
    const frame = { value: this.tree.value, side: 'left', sibling: this.tree.right };
    return new Zipper(this.tree.left, [...this.path, frame]);
  }

  right() {
    if (!this.tree.right) return null;
    const frame = { value: this.tree.value, side: 'right', sibling: this.tree.left };
    return new Zipper(this.tree.right, [...this.path, frame]);
  }

  up() {
    if (this.path.length === 0) return null;
    const frame = this.path[this.path.length - 1];
    const parent = frame.side === 'left'
      ? { value: frame.value, left: this.tree, right: frame.sibling }
      : { value: frame.value, left: frame.sibling, right: this.tree };
    return new Zipper(parent, this.path.slice(0, -1));
  }

  setValue(newValue) {
    return new Zipper({ ...this.tree, value: newValue }, this.path);
  }

  setLeft(newLeft) {
    return new Zipper({ ...this.tree, left: newLeft }, this.path);
  }

  setRight(newRight) {
    return new Zipper({ ...this.tree, right: newRight }, this.path);
  }
}
```