Looking at the diff, the issue is in `toTree()`. The path is stored from the focus upward (path[0] is the closest ancestor), but I was iterating from the end of the array downward, which reconstructed the tree in the wrong order. This caused value 3 to be placed as the left child instead of the right child of value 2.

Let me trace through: after `left().right()`, the path is `[{side:'right', value:2, sibling:null}, {side:'left', value:1, sibling:4}]`. Iterating from the end treats the root frame first while the node is still the deep focus, corrupting the structure. I need to iterate from index 0 upward.

zipper.js
```javascript
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(focus, path) {
    this.focus = focus;
    this.path = path || [];
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    let node = this.focus;
    for (let i = 0; i < this.path.length; i++) {
      const frame = this.path[i];
      if (frame.side === 'left') {
        node = { value: frame.value, left: node, right: frame.sibling };
      } else {
        node = { value: frame.value, left: frame.sibling, right: node };
      }
    }
    return node;
  }

  value() {
    return this.focus.value;
  }

  left() {
    if (!this.focus.left) return null;
    const frame = { side: 'left', value: this.focus.value, sibling: this.focus.right };
    return new Zipper(this.focus.left, [frame, ...this.path]);
  }

  right() {
    if (!this.focus.right) return null;
    const frame = { side: 'right', value: this.focus.value, sibling: this.focus.left };
    return new Zipper(this.focus.right, [frame, ...this.path]);
  }

  up() {
    if (this.path.length === 0) return null;
    const frame = this.path[0];
    let node;
    if (frame.side === 'left') {
      node = { value: frame.value, left: this.focus, right: frame.sibling };
    } else {
      node = { value: frame.value, left: frame.sibling, right: this.focus };
    }
    return new Zipper(node, this.path.slice(1));
  }

  setValue(value) {
    return new Zipper(
      { value, left: this.focus.left, right: this.focus.right },
      this.path,
    );
  }

  setLeft(left) {
    return new Zipper(
      { value: this.focus.value, left, right: this.focus.right },
      this.path,
    );
  }

  setRight(right) {
    return new Zipper(
      { value: this.focus.value, left: this.focus.left, right },
      this.path,
    );
  }
}
```