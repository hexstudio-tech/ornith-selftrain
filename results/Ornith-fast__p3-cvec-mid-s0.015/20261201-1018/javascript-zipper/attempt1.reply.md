Looking at this task, I need to implement a Zipper for a binary tree that maintains a focus node plus a path (list of "frames") back to the root.

Each frame stores the parent's value, both children (one being the sibling), and which side the focus is on. Operations create new zipper instances without mutating the tree.

zipper.js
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
    for (let i = this._path.length - 1; i >= 0; i--) {
      const frame = this._path[i];
      if (frame.side === 'left') {
        frame.left = node;
      } else {
        frame.right = node;
      }
      node = {
        value: frame.value,
        left: frame.left,
        right: frame.right,
      };
    }
    return node;
  }

  value() {
    return this._node.value;
  }

  left() {
    if (!this._node.left) {
      return null;
    }
    const frame = {
      value: this._node.value,
      left: this._node.left,
      right: this._node.right,
      side: 'left',
    };
    return new Zipper(this._node.left, [...this._path, frame]);
  }

  right() {
    if (!this._node.right) {
      return null;
    }
    const frame = {
      value: this._node.value,
      left: this._node.left,
      right: this._node.right,
      side: 'right',
    };
    return new Zipper(this._node.right, [...this._path, frame]);
  }

  up() {
    if (this._path.length === 0) {
      return null;
    }
    const frame = this._path[this._path.length - 1];
    const parent = {
      value: frame.value,
      left: frame.side === 'left' ? this._node : frame.left,
      right: frame.side === 'right' ? this._node : frame.right,
    };
    return new Zipper(parent, this._path.slice(0, -1));
  }

  setValue(value) {
    const node = {
      value,
      left: this._node.left,
      right: this._node.right,
    };
    return new Zipper(node, this._path);
  }

  setLeft(left) {
    const node = {
      value: this._node.value,
      left,
      right: this._node.right,
    };
    return new Zipper(node, this._path);
  }

  setRight(right) {
    const node = {
      value: this._node.value,
      left: this._node.left,
      right,
    };
    return new Zipper(node, this._path);
  }
}
```