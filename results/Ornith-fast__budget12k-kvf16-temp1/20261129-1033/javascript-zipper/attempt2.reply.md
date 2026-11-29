Looking at the failing tests, I can see the bug is in `toTree()`. My `parents` stack has the most recent step (closest to the focus) at index `0` and the root-most step at the last index. To reconstruct the tree correctly, I need to fold *from* the focus outward — i.e., iterate from index `0` toward the last index. My original code iterated backwards, which rebuilt the tree upside-down.

Let me verify by tracing `zipper.left().right().toTree()`:
- parents = `[{value:2, side:'right', sibling:null}, {value:1, side:'left', sibling:{4}}]`
- Starting from focus (value 3), processing index 0 first: `{value:2, left:null, right:{3}}`, then index 1: `{value:1, left:{2..}, right:{4}}` ✓

The fix is to change the loop direction.

zipper.js
```js
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(focus, parents = []) {
    this.focus = focus;
    this.parents = parents;
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    // Fold the path back up, rebuilding each parent along the way.
    // parents[0] is the step closest to the focus, so we reconstruct
    // starting there and working back toward the root.
    let tree = this.focus;
    for (let i = 0; i < this.parents.length; i++) {
      const { value, side, sibling } = this.parents[i];
      if (side === 'left') {
        tree = { value, left: tree, right: sibling };
      } else {
        tree = { value, left: sibling, right: tree };
      }
    }
    return tree;
  }

  value() {
    return this.focus.value;
  }

  left() {
    if (!this.focus.left) return null;
    const newParent = {
      value: this.focus.value,
      side: 'left',
      sibling: this.focus.right,
    };
    return new Zipper(this.focus.left, [newParent, ...this.parents]);
  }

  right() {
    if (!this.focus.right) return null;
    const newParent = {
      value: this.focus.value,
      side: 'right',
      sibling: this.focus.left,
    };
    return new Zipper(this.focus.right, [newParent, ...this.parents]);
  }

  up() {
    if (this.parents.length === 0) return null;
    const [parent, ...rest] = this.parents;
    if (parent.side === 'left') {
      return new Zipper(
        { value: parent.value, left: this.focus, right: parent.sibling },
        rest
      );
    }
    return new Zipper(
      { value: parent.value, left: parent.sibling, right: this.focus },
      rest
    );
  }

  setValue(value) {
    return new Zipper({ ...this.focus, value }, this.parents);
  }

  setLeft(left) {
    return new Zipper({ ...this.focus, left }, this.parents);
  }

  setRight(right) {
    return new Zipper({ ...this.focus, right }, this.parents);
  }
}
```