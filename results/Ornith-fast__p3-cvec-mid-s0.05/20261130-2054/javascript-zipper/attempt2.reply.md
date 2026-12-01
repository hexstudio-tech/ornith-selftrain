Looking at the failures, the issue is in `toTree()`. When reconstructing the tree, the `left` and `right` children were swapped for both cases. Let me fix it.

path/to/file
```javascript
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(focus, path = []) {
    this.focus = focus;
    this.path = path;
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    let node = this.focus;
    for (let i = this.path.length - 1; i >= 0; i--) {
      const cursor = this.path[i];
      if (cursor.side === 'left') {
        node = { value: cursor.value, left: node, right: cursor.sibling };
      } else {
        node = { value: cursor.value, left: cursor.sibling, right: node };
      }
    }
    return node;
  }

  value() {
    return this.focus.value;
  }

  left() {
    if (!this.focus.left) return null;
    const cursor = { side: 'left', value: this.focus.value, sibling: this.focus.right };
    return new Zipper(this.focus.left, [cursor, ...this.path]);
  }

  right() {
    if (!this.focus.right) return null;
    const cursor = { side: 'right', value: this.focus.value, sibling: this.focus.left };
    return new Zipper(this.focus.right, [cursor, ...this.path]);
  }

  up() {
    if (this.path.length === 0) return null;
    const [top, ...rest] = this.path;
    let node;
    if (top.side === 'left') {
      node = { value: top.value, left: this.focus, right: top.sibling };
    } else {
      node = { value: top.value, left: top.sibling, right: this.focus };
    }
    return new Zipper(node, rest);
  }

  setValue(value) {
    return new Zipper({ ...this.focus, value }, this.path);
  }

  setLeft(node) {
    return new Zipper({ ...this.focus, left: node }, this.path);
  }

  setRight(node) {
    return new Zipper({ ...this.focus, right: node }, this.path);
  }
}
```