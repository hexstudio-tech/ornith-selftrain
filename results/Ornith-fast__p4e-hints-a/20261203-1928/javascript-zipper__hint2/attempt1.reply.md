The reviewer is right. In `left()`/`right()`, the new frame is prepended to `path` (`[frame, ...this.path]`), so `path[0]` is the **parent** of the focus. But `toTree()` iterated from the *end* of the array toward index 0, applying the oldest frame (root) first — the wrong order. It should apply `path[0]` (immediate parent) first, working up to the root at `path[length-1]`.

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
        node = { value: frame.value, left: frame.sibling, right: node };
      } else {
        node = { value: frame.value, left: node, right: frame.sibling };
      }
    }
    return node;
  }

  value() {
    return this.focus.value;
  }

  left() {
    if (!this.focus.left) return null;
    const frame = { side: 'right', value: this.focus.value, sibling: this.focus.right };
    return new Zipper(this.focus.left, [frame, ...this.path]);
  }

  right() {
    if (!this.focus.right) return null;
    const frame = { side: 'left', value: this.focus.value, sibling: this.focus.left };
    return new Zipper(this.focus.right, [frame, ...this.path]);
  }

  up() {
    if (this.path.length === 0) return null;
    const frame = this.path[0];
    let node;
    if (frame.side === 'left') {
      node = { value: frame.value, left: frame.sibling, right: this.focus };
    } else {
      node = { value: frame.value, left: this.focus, right: frame.sibling };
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