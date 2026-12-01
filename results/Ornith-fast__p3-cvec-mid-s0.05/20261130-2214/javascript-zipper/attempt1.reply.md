zipper.js
```js
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

// A binary tree node is an object of the shape:
//   { value, left, right }
// where left and right are either null or another node.

// The zipper keeps:
//   - _node: the focused node
//   - _path: an array of context objects describing the route back to the root
//     Each context: { dir: 'left' | 'right', parent: node, sibling: node }

export class Zipper {
  constructor(node, path) {
    this._node = node;
    this._path = path;
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    let node = this._node;
    // Walk back up the path, rebuilding each parent.
    for (let i = this._path.length - 1; i >= 0; i--) {
      const ctx = this._path[i];
      const parent = { ...ctx.parent };
      parent[ctx.dir] = node;
      node = parent;
    }
    return node;
  }

  value() {
    return this._node.value;
  }

  left() {
    if (!this._node.left) return null;
    const ctx = { dir: 'left', parent: this._node, sibling: this._node.right };
    return new Zipper(this._node.left, [...this._path, ctx]);
  }

  right() {
    if (!this._node.right) return null;
    const ctx = { dir: 'right', parent: this._node, sibling: this._node.left };
    return new Zipper(this._node.right, [...this._path, ctx]);
  }

  up() {
    if (this._path.length === 0) return null;
    const ctx = this._path[this._path.length - 1];
    const parent = { ...ctx.parent };
    parent[ctx.dir] = this._node;
    return new Zipper(parent, this._path.slice(0, -1));
  }

  setValue(value) {
    const node = { ...this._node, value };
    return new Zipper(node, this._path);
  }

  setLeft(left) {
    const node = { ...this._node, left };
    return new Zipper(node, this._path);
  }

  setRight(right) {
    const node = { ...this._node, right };
    return new Zipper(node, this._path);
  }
}
```