Looking at this problem, I need to implement a zipper for a binary tree. The zipper maintains a "focus" node plus a "path" back to the root, where each path frame records the side we came from, the parent's value, and the sibling subtree.

Let me check the test expectations — the exercism test imports both `Zipper` and `TreeNode` from `./zipper`, with `TreeNode(value, left, right)`.

```js
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class TreeNode {
  constructor(value, left, right) {
    this.value = value;
    this.left = left;
    this.right = right;
  }
}

export class Zipper {
  constructor(focus, path = []) {
    this.focus = focus;
    this.path = path;
  }

  static fromTree(tree) {
    return new Zipper(tree);
  }

  toTree() {
    let node = this.focus;
    for (const frame of this.path) {
      if (frame.side === 'left') {
        node = new TreeNode(frame.value, node, frame.sibling);
      } else {
        node = new TreeNode(frame.value, frame.sibling, node);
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
    const [frame, ...rest] = this.path;
    let newFocus;
    if (frame.side === 'left') {
      newFocus = new TreeNode(frame.value, this.focus, frame.sibling);
    } else {
      newFocus = new TreeNode(frame.value, frame.sibling, this.focus);
    }
    return new Zipper(newFocus, rest);
  }

  setValue(value) {
    const newFocus = new TreeNode(value, this.focus.left, this.focus.right);
    return new Zipper(newFocus, this.path);
  }

  setLeft(left) {
    const newFocus = new TreeNode(this.focus.value, left, this.focus.right);
    return new Zipper(newFocus, this.path);
  }

  setRight(right) {
    const newFocus = new TreeNode(this.focus.value, this.focus.left, right);
    return new Zipper(newFocus, this.path);
  }
}
```

**How it works:**

- **Representation**: A `Zipper` holds the current `focus` node and a `path` (array of frames). Each frame captures `{ side, value, sibling }` — the direction we descended from the parent, the parent's value, and the sibling subtree we skipped.
- **`fromTree`**: Wraps a tree with an empty path (focus on root).
- **`left`/`right`**: Descend, pushing a frame that records the current value and the opposite child as the sibling. Returns `null` if there's no such child.
- **`up`**: Pops the top frame and rebuilds the parent node with the current node placed on the recorded side and the sibling restored.
- **`setValue`/`setLeft`/`setRight`**: Return a *new* zipper with a modified focus node (purely functional) while keeping the same path.
- **`toTree`**: Walks the path back up, reconstructing each parent node with the current subtree placed on the correct side, yielding the full tree.

This guarantees that `Zipper.toTree(Zipper.fromTree(t))` reproduces `t`, and any `set*`/navigation operation followed by `toTree` reflects the mutation while leaving the original tree untouched.