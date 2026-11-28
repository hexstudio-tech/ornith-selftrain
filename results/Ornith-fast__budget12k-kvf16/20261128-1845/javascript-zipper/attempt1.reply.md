Looking at this task, I need to implement a Zipper for a binary tree. A zipper stores the current focus node plus a "path" (context) of ancestors needed to reconstruct the full tree and navigate upward.

Let me trace through the design:
- Each navigation frame stores the parent node, which side we descended, and the sibling
- `toTree()` walks the path back up, reattaching nodes to reconstruct the tree
- All mutating operations return new zippers (purely functional), copying only the path on the stack

```js
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(node, path = []) {
    this.node = node;
    this.path = path;
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    let current = this.node;
    // Walk back up to the root, reattaching each node to its parent.
    for (let i = this.path.length - 1; i >= 0; i--) {
      const frame = this.path[i];
      if (frame.side === 'left') {
        current = { ...frame.parent, left: current };
      } else {
        current = { ...frame.parent, right: current };
      }
    }
    return current;
  }

  value() {
    return this.node.value;
  }

  left() {
    if (!this.node.left) return null;
    const frame = { parent: this.node, side: 'left', sibling: this.node.right };
    return new Zipper(this.node.left, [...this.path, frame]);
  }

  right() {
    if (!this.node.right) return null;
    const frame = { parent: this.node, side: 'right', sibling: this.node.left };
    return new Zipper(this.node.right, [...this.path, frame]);
  }

  up() {
    if (this.path.length === 0) return null;
    const frame = this.path[this.path.length - 1];
    const newPath = this.path.slice(0, this.path.length - 1);
    if (frame.side === 'left') {
      return new Zipper({ ...frame.parent, left: this.node }, newPath);
    }
    return new Zipper({ ...frame.parent, right: this.node }, newPath);
  }

  setValue(newValue) {
    return new Zipper({ ...this.node, value: newValue }, this.path);
  }

  setLeft(newLeft) {
    return new Zipper({ ...this.node, left: newLeft }, this.path);
  }

  setRight(newRight) {
    return new Zipper({ ...this.node, right: newRight }, this.path);
  }
}
```