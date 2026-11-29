The bug is in `toTree()`. I store the path with the closest parent context at index 0 (front), and both `left()`/`right()` prepend (`[ctx, ...this._path]`) and `up()` use `_path[0]` correctly. But `toTree()` uses `path.pop()`, which removes from the *end* (the root context), reconstructing the tree in the wrong order. It should use `path.shift()` to start from the closest parent.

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
      const ctx = path.shift();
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