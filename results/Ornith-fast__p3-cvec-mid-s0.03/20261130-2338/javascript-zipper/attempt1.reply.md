zipper.js
```js
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

function makeNode(value, left, right) {
  return { value, left, right };
}

export class Zipper {
  // focus is the current node, path is the list of ancestor contexts.
  // Each context: { dir: 'left'|'right', value: <parent value>, sibling: <other child> }
  constructor(focus, path) {
    this.focus = focus;
    this.path = path;
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    let node = this.focus;
    for (let i = this.path.length - 1; i >= 0; i--) {
      const ctx = this.path[i];
      if (ctx.dir === 'left') {
        node = makeNode(ctx.value, node, ctx.sibling);
      } else {
        node = makeNode(ctx.value, ctx.sibling, node);
      }
    }
    return node;
  }

  value() {
    return this.focus.value;
  }

  left() {
    if (this.focus.left) {
      const path = [
        ...this.path,
        { dir: 'left', value: this.focus.value, sibling: this.focus.right },
      ];
      return new Zipper(this.focus.left, path);
    }
    return null;
  }

  right() {
    if (this.focus.right) {
      const path = [
        ...this.path,
        { dir: 'right', value: this.focus.value, sibling: this.focus.left },
      ];
      return new Zipper(this.focus.right, path);
    }
    return null;
  }

  up() {
    if (this.path.length === 0) return null;
    const ctx = this.path[this.path.length - 1];
    const newPath = this.path.slice(0, -1);
    let node;
    if (ctx.dir === 'left') {
      node = makeNode(ctx.value, this.focus, ctx.sibling);
    } else {
      node = makeNode(ctx.value, ctx.sibling, this.focus);
    }
    return new Zipper(node, newPath);
  }

  setValue(value) {
    const newFocus = makeNode(value, this.focus.left, this.focus.right);
    return new Zipper(newFocus, this.path);
  }

  setLeft(left) {
    const newFocus = makeNode(this.focus.value, left, this.focus.right);
    return new Zipper(newFocus, this.path);
  }

  setRight(right) {
    const newFocus = makeNode(this.focus.value, this.focus.left, right);
    return new Zipper(newFocus, this.path);
  }
}
```