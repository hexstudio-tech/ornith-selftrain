Let me implement the Zipper for a binary tree.

A binary tree node has a value, a left subtree, and a right subtree.

The zipper contains:
- The focus node (current node)
- A path (list of "frames") that describes how to get from the root to the current focus

Let me think about the structure.

Each frame in the path records:
- The value of the parent
- Whether we went left or right
- The sibling subtree (the other child)

Let me design:

```js
export class Zipper {
  constructor(tree, path) {
    this._tree = tree;
    this._path = path;
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    // Walk up until path is empty
    let current = this._tree;
    let path = [...this._path];
    while (path.length > 0) {
      const frame = path.pop();
      if (frame.dir === 'left') {
        current = { value: frame.value, left: current, right: frame.sibling };
      } else {
        current = { value: frame.value, left: frame.sibling, right: current };
      }
    }
    return current;
  }

  value() {
    return this._tree.value;
  }

  left() {
    if (!this._tree.left) return null;
    const frame = { dir: 'left', value: this._tree.value, sibling: this._tree.right };
    return new Zipper(this._tree.left, [...this._path, frame]);
  }

  right() {
    if (!this._tree.right) return null;
    const frame = { dir: 'right', value: this._tree.value, sibling: this._tree.left };
    return new Zipper(this._tree.right, [...this._path, frame]);
  }

  up() {
    if (this._path.length === 0) return null;
    const frame = this._path[this._path.length - 1];
    let parent;
    if (frame.dir === 'left') {
      parent = { value: frame.value, left: this._tree, right: frame.sibling };
    } else {
      parent = { value: frame.value, left: frame.sibling, right: this._tree };
    }
    return new Zipper(parent, this._path.slice(0, -1));
  }

  setValue(newValue) {
    return new Zipper({ ...this._tree, value: newValue }, this._path);
  }

  setLeft(newLeft) {
    return new Zipper({ ...this._tree, left: newLeft }, this._path);
  }

  setRight(newRight) {
    return new Zipper({ ...this._tree, right: newRight }, this._path);
  }
}
```

This looks correct. Let me double check the semantics.

The tree node structure is `{ value, left, right }`.

`fromTree` creates a zipper with the tree as focus and empty path.

`toTree` reconstructs the full tree by walking up.

`value` returns the focus node's value.

`left` returns a new zipper focusing on the left child, or null if there's no left child.

`right` returns a new zipper focusing on the right child, or null if there's no right child.

`up` returns a new zipper focusing on the parent, or null if at root.

`setValue` sets the value of the focus node.

`setLeft` sets the left child of the focus node.

`setRight` sets the right child of the focus node.

This is the standard exercism Zipper exercise for binary trees. Let me verify the test expectations.

The typical test:
```js
const data = {
  value: 1,
  left: { value: 2, left: null, right: null },
  right: { value: 3, left: null, right: null },
};
```

Actually the tree nodes have `left` and `right` that can be null or a node.

Let me make sure my implementation handles this correctly.

I think this is good. Let me finalize.

One consideration: should `left()`, `right()`, `up()` return null or throw when there's nothing? The exercism tests typically check for null. Let me return null.

Let me write the final implementation.