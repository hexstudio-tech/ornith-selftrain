Looking at this task, I need to implement a binary tree zipper. The key idea is to store:
1. The **focus** (current node)
2. A **path** of contexts that describe how to reconstruct the path back to the root

Each context records the parent's value, the side we came from, and the sibling subtree. This makes navigation and mutation purely functional (returning new zippers).

Let me verify my logic with the `up()` reconstruction: when I descend `left`, the current node becomes the left child and the sibling goes right; `up()` must restore this correctly.

zipper.js
```js
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(node, path) {
    this._node = node;
    this._path = path || [];
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    let node = this._node;
    const path = this._path.slice();
    while (path.length > 0) {
      const ctx = path.pop();
      if (ctx.side === 'left') {
        node = {
          value: ctx.value,
          left: node,
          right: ctx.sibling,
        };
      } else {
        node = {
          value: ctx.value,
          left: ctx.sibling,
          right: node,
        };
      }
    }
    return node;
  }

  value() {
    return this._node.value;
  }

  left() {
    if (!this._node.left) return null;
    const ctx = {
      value: this._node.value,
      side: 'left',
      sibling: this._node.right,
    };
    return new Zipper(this._node.left, [ctx, ...this._path]);
  }

  right() {
    if (!this._node.right) return null;
    const ctx = {
      value: this._node.value,
      side: 'right',
      sibling: this._node.left,
    };
    return new Zipper(this._node.right, [ctx, ...this._path]);
  }

  up() {
    if (this._path.length === 0) return null;
    const ctx = this._path[0];
    const rest = this._path.slice(1);
    const parent = {
      value: ctx.value,
      left: ctx.side === 'left' ? this._node : ctx.sibling,
      right: ctx.side === 'right' ? this._node : ctx.sibling,
    };
    return new Zipper(parent, rest);
  }

  setValue(value) {
    const node = {
      value: value,
      left: this._node.left,
      right: this._node.right,
    };
    return new Zipper(node, this._path);
  }

  setLeft(left) {
    const node = {
      value: this._node.value,
      left: left,
      right: this._node.right,
    };
    return new Zipper(node, this._path);
  }

  setRight(right) {
    const node = {
      value: this._node.value,
      left: this._node.left,
      right: right,
    };
    return new Zipper(node, this._path);
  }
}
```