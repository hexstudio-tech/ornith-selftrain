//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(tree, context) {
    this.tree = tree;
    this.context = context;
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    let current = this.tree;
    let context = this.context;
    while (context.length > 0) {
      const frame = context[context.length - 1];
      if (frame.side === 'left') {
        current = { value: frame.value, left: current, right: frame.sibling };
      } else {
        current = { value: frame.value, left: frame.sibling, right: current };
      }
      context = context.slice(0, context.length - 1);
    }
    return current;
  }

  value() {
    return this.tree.value;
  }

  left() {
    if (!this.tree.left) return null;
    const frame = { value: this.tree.value, side: 'left', sibling: this.tree.right };
    return new Zipper(this.tree.left, [...this.context, frame]);
  }

  right() {
    if (!this.tree.right) return null;
    const frame = { value: this.tree.value, side: 'right', sibling: this.tree.left };
    return new Zipper(this.tree.right, [...this.context, frame]);
  }

  up() {
    if (this.context.length === 0) return null;
    const frame = this.context[this.context.length - 1];
    let parent;
    if (frame.side === 'left') {
      parent = { value: frame.value, left: this.tree, right: frame.sibling };
    } else {
      parent = { value: frame.value, left: frame.sibling, right: this.tree };
    }
    return new Zipper(parent, this.context.slice(0, this.context.length - 1));
  }

  setValue(newValue) {
    const newTree = { value: newValue, left: this.tree.left, right: this.tree.right };
    return new Zipper(newTree, this.context);
  }

  setLeft(newLeft) {
    const newTree = { value: this.tree.value, left: newLeft, right: this.tree.right };
    return new Zipper(newTree, this.context);
  }

  setRight(newRight) {
    const newTree = { value: this.tree.value, left: this.tree.left, right: newRight };
    return new Zipper(newTree, this.context);
  }
}
