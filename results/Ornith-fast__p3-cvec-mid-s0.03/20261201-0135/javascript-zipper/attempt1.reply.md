zipper.js
```js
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
    let z = this;
    while (z.path.length > 0) {
      z = z.up();
    }
    return z.node;
  }

  value() {
    return this.node.value;
  }

  left() {
    if (!this.node.left) return null;
    const frame = {
      direction: 'left',
      value: this.node.value,
      sibling: this.node.right,
    };
    return new Zipper(this.node.left, [frame, ...this.path]);
  }

  right() {
    if (!this.node.right) return null;
    const frame = {
      direction: 'right',
      value: this.node.value,
      sibling: this.node.left,
    };
    return new Zipper(this.node.right, [frame, ...this.path]);
  }

  up() {
    if (this.path.length === 0) return null;
    const [frame, ...rest] = this.path;
    const node = {
      value: frame.value,
      left: frame.direction === 'left' ? this.node : frame.sibling,
      right: frame.direction === 'right' ? this.node : frame.sibling,
    };
    return new Zipper(node, rest);
  }

  setValue(value) {
    return new Zipper({ ...this.node, value }, this.path);
  }

  setLeft(left) {
    return new Zipper({ ...this.node, left }, this.path);
  }

  setRight(right) {
    return new Zipper({ ...this.node, right }, this.path);
  }
}
```