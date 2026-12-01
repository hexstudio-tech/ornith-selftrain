Looking at this task, I need to implement a Zipper for a binary tree. The key design decisions:

1. **Tree node shape**: `{ value, left, right }` (standard exercism format)
2. **Zipper state**: current `node` + a `path` of context frames
3. **Context frame**: records the parent's `value`, which `side` we came from, and the `sibling` subtree — enabling reconstruction via `toTree()`
4. **Immutability**: navigation/mutation methods return new `Zipper` instances

Let me verify my logic with a trace: going `left()` from node 1 stores `{side:'left', value:1, sibling:3's-subtree}`; `up()` rebuilds the parent by placing the current node back as the left child and the sibling as the right child.

```javascript
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(node, path) {
    this._node = node;
    this._path = path;
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    let node = this._node;
    const path = [...this._path];
    while (path.length > 0) {
      const frame = path.pop();
      if (frame.side === 'left') {
        node = {
          value: frame.value,
          left: node,
          right: frame.sibling,
        };
      } else {
        node = {
          value: frame.value,
          left: frame.sibling,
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
    const frame = {
      side: 'left',
      value: this._node.value,
      sibling: this._node.right,
    };
    return new Zipper(this._node.left, [...this._path, frame]);
  }

  right() {
    if (!this._node.right) return null;
    const frame = {
      side: 'right',
      value: this._node.value,
      sibling: this._node.left,
    };
    return new Zipper(this._node.right, [...this._path, frame]);
  }

  up() {
    if (this._path.length === 0) return null;
    const path = [...this._path];
    const frame = path.pop();
    const node = {
      value: frame.value,
      left: frame.side === 'left' ? this._node : frame.sibling,
      right: frame.side === 'right' ? this._node : frame.sibling,
    };
    return new Zipper(node, path);
  }

  setValue(value) {
    return new Zipper({ ...this._node, value }, this._path);
  }

  setLeft(left) {
    return new Zipper({ ...this._node, left }, this._path);
  }

  setRight(right) {
    return new Zipper({ ...this._node, right }, this._path);
  }
}
```