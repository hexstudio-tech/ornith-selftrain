Looking at this task, I need to implement a Zipper for a binary tree. The key idea is to maintain a "focus" node plus a "path" of frames that record enough context to navigate back up and reconstruct the tree.

Each frame records: which direction we descended (`left`/`right`), the parent's value, and the sibling subtree.

Let me trace through the logic:
- `left()`/`right()`: descend, pushing a frame with parent value + sibling
- `up()`: pop the frame, rebuild the parent node from focus + sibling
- `toTree()`: walk back up rebuilding the full tree
- `setValue`/`setLeft`/`setRight`: create a new focus node (functional immutability)

zipper.js
```javascript
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

// Safely read a child subtree, treating a missing child as null.
function child(node, dir) {
  return node && node[dir] ? node[dir] : null;
}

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
      const frame = this.path[i];
      if (frame.dir === 'left') {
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
    const l = child(this.focus, 'left');
    if (!l) return null;
    const frame = {
      dir: 'left',
      value: this.focus.value,
      sibling: child(this.focus, 'right'),
    };
    return new Zipper(l, [...this.path, frame]);
  }

  right() {
    const r = child(this.focus, 'right');
    if (!r) return null;
    const frame = {
      dir: 'right',
      value: this.focus.value,
      sibling: child(this.focus, 'left'),
    };
    return new Zipper(r, [...this.path, frame]);
  }

  up() {
    if (this.path.length === 0) return null;
    const frame = this.path[this.path.length - 1];
    const node =
      frame.dir === 'left'
        ? { value: frame.value, left: this.focus, right: frame.sibling }
        : { value: frame.value, left: frame.sibling, right: this.focus };
    return new Zipper(node, this.path.slice(0, -1));
  }

  setValue(value) {
    return new Zipper({ ...this.focus, value }, this.path);
  }

  setLeft(left) {
    return new Zipper({ ...this.focus, left }, this.path);
  }

  setRight(right) {
    return new Zipper({ ...this.focus, right }, this.path);
  }
}
```