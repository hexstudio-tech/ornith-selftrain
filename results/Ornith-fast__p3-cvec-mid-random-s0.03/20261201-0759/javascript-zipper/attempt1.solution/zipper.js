//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(node, frames = []) {
    this.node = node;
    this.frames = frames;
  }

  static fromTree(tree) {
    return new Zipper(tree);
  }

  toTree() {
    let node = this.node;
    for (const frame of this.frames) {
      if (frame.side === 'left') {
        node = { value: frame.value, left: node, right: frame.sibling };
      } else {
        node = { value: frame.value, left: frame.sibling, right: node };
      }
    }
    return node;
  }

  value() {
    return this.node.value;
  }

  left() {
    if (!this.node.left) return null;
    const frame = { side: 'left', value: this.node.value, sibling: this.node.right };
    return new Zipper(this.node.left, [frame, ...this.frames]);
  }

  right() {
    if (!this.node.right) return null;
    const frame = { side: 'right', value: this.node.value, sibling: this.node.left };
    return new Zipper(this.node.right, [frame, ...this.frames]);
  }

  up() {
    if (this.frames.length === 0) return null;
    const [frame, ...rest] = this.frames;
    if (frame.side === 'left') {
      return new Zipper({ value: frame.value, left: this.node, right: frame.sibling }, rest);
    }
    return new Zipper({ value: frame.value, left: frame.sibling, right: this.node }, rest);
  }

  setValue(newValue) {
    return new Zipper({ ...this.node, value: newValue }, this.frames);
  }

  setLeft(newLeft) {
    return new Zipper({ ...this.node, left: newLeft }, this.frames);
  }

  setRight(newRight) {
    return new Zipper({ ...this.node, right: newRight }, this.frames);
  }
}
