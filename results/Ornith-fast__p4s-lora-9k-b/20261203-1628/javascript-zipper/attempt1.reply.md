# Zipper for Binary Tree

The zipper stores the focus node plus a "path" of frames describing how to reach it from the root. Each frame records the parent's value, the direction we came from, and the sibling subtree.

path/to/file.js
```js
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(tree, path) {
    this._tree = tree;
    this._path = path;
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    let current = this._tree;
    const path = [...this._path];
    while (path.length > 0) {
      const frame = path.pop();
      if (frame.dir === 'left') {
        current = { value: frame.value, left: current, right: frame.sibling };
      } else {
        current = { value: frame.value, left: frame.sibling, right: current };
      }
    }
    return current;
  }

  value() {
    return this._tree.value;
  }

  left() {
    if (!this._tree.left) return null;
    const frame = {
      dir: 'left',
      value: this._tree.value,
      sibling: this._tree.right,
    };
    return new Zipper(this._tree.left, [...this._path, frame]);
  }

  right() {
    if (!this._tree.right) return null;
    const frame = {
      dir: 'right',
      value: this._tree.value,
      sibling: this._tree.left,
    };
    return new Zipper(this._tree.right, [...this._path, frame]);
  }

  up() {
    if (this._path.length === 0) return null;
    const frame = this._path[this._path.length - 1];
    let parent;
    if (frame.dir === 'left') {
      parent = { value: frame.value, left: this._tree, right: frame.sibling };
    } else {
      parent = { value: frame.value, left: frame.sibling, right: this._tree };
    }
    return new Zipper(parent, this._path.slice(0, -1));
  }

  setValue(newValue) {
    return new Zipper({ ...this._tree, value: newValue }, this._path);
  }

  setLeft(newLeft) {
    return new Zipper({ ...this._tree, left: newLeft }, this._path);
  }

  setRight(newRight) {
    return new Zipper({ ...this._tree, right: newRight }, this._path);
  }
}
```