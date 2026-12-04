Looking at the failing tests, the issue is that my `toTree()` reconstruction and the frame storage aren't correctly preserving the tree structure through the path. Let me rewrite using a cleaner, correct approach where each node carries its own context.

zipper.js
```javascript
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(node, path) {
    this.node = node;
    this.path = path;
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    let node = this.node;
    let path = this.path;
    while (path.length > 0) {
      const { value, side, sibling } = path[path.length - 1];
      if (side === 'left') {
        node = { value, left: sibling, right: node };
      } else {
        node = { value, left: node, right: sibling };
      }
      path = path.slice(0, path.length - 1);
    }
    return node;
  }

  value() {
    return this.node.value;
  }

  left() {
    if (!this.node.left) return null;
    const frame = {
      value: this.node.value,
      side: 'right',
      sibling: this.node.right,
    };
    return new Zipper(this.node.left, [...this.path, frame]);
  }

  right() {
    if (!this.node.right) return null;
    const frame = {
      value: this.node.value,
      side: 'left',
      sibling: this.node.left,
    };
    return new Zipper(this.node.right, [...this.path, frame]);
  }

  up() {
    if (this.path.length === 0) return null;
    const { value, side, sibling } = this.path[this.path.length - 1];
    const newNode =
      side === 'left'
        ? { value, left: sibling, right: this.node }
        : { value, left: this.node, right: sibling };
    return new Zipper(newNode, this.path.slice(0, this.path.length - 1));
  }

  setValue(value) {
    return new Zipper(
      { value, left: this.node.left, right: this.node.right },
      this.path,
    );
  }

  setLeft(left) {
    return new Zipper(
      { value: this.node.value, left, right: this.node.right },
      this.path,
    );
  }

  setRight(right) {
    return new Zipper(
      { value: this.node.value, left: this.node.left, right },
      this.path,
    );
  }
}
```