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
