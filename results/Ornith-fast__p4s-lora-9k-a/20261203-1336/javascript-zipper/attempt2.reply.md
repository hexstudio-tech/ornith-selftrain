Looking at the failing tests, I can see the issue is in `toTree()`. The path frames are stored with the most recent (closest to focus) at index 0, but my loop reconstructs the tree in the wrong order — it processes the oldest frame first instead of the newest. This causes the focus node to be attached to the wrong parent.

Let me trace through: starting at root (1) → left (2) → right (3). The path is `[frame_right, frame_left]`. To reconstruct, I must start from the frame closest to the focus (frame_right, index 0) and work up to the root. My loop went the opposite direction.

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