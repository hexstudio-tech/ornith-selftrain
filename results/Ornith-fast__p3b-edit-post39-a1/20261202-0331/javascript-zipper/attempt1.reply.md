Looking at this task, I need to implement a Zipper for a binary tree. The key idea is to represent the zipper as the current focus node plus a "path" of breadcrumbs that let me navigate back up to the root and reconstruct the full tree.

Each breadcrumb records the parent's value, whether we descended left or right, and the sibling subtree. This lets me:
- Navigate down (`left`/`right`) by pushing breadcrumbs
- Navigate up (`up`) by popping breadcrumbs and reconstructing the parent
- Reconstruct the whole tree (`toTree`) by walking back up
- Mutate (`setValue`/`setLeft`/`setRight`) by creating new immutable nodes along the path

Here's my implementation:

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
    const path = [...this._path];
    while (path.length > 0) {
      const { value, side, subtree } = path.pop();
      if (side === 'left') {
        node = { value, left: node, right: subtree };
      } else {
        node = { value, left: subtree, right: node };
      }
    }
    return node;
  }

  value() {
    return this._node.value;
  }

  left() {
    if (!this._node.left) return null;
    const breadcrumb = {
      value: this._node.value,
      side: 'left',
      subtree: this._node.right,
    };
    return new Zipper(this._node.left, [...this._path, breadcrumb]);
  }

  right() {
    if (!this._node.right) return null;
    const breadcrumb = {
      value: this._node.value,
      side: 'right',
      subtree: this._node.left,
    };
    return new Zipper(this._node.right, [...this._path, breadcrumb]);
  }

  up() {
    if (this._path.length === 0) return null;
    const { value, side, subtree } = this._path[this._path.length - 1];
    const newPath = this._path.slice(0, this._path.length - 1);
    const node = {
      value,
      left: side === 'left' ? this._node : subtree,
      right: side === 'right' ? this._node : subtree,
    };
    return new Zipper(node, newPath);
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