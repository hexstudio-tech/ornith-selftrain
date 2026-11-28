//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(node, path = []) {
    this._node = node;
    this._path = path;
  }

  static fromTree(tree) {
    return new Zipper(tree);
  }

  toTree() {
    let node = this._node;
    const path = [...this._path];
    while (path.length > 0) {
      const frame = path.pop();
      if (frame.side === 'left') {
        node = { value: frame.value, left: node, right: frame.subtree };
      } else {
        node = { value: frame.value, left: frame.subtree, right: node };
      }
    }
    return node;
  }

  value() {
    return this._node.value;
  }

  left() {
    if (!this._node.left) return null;
    const frame = { side: 'left', value: this._node.value, subtree: this._node.right };
    return new Zipper(this._node.left, [...this._path, frame]);
  }

  right() {
    if (!this._node.right) return null;
    const frame = { side: 'right', value: this._node.value, subtree: this._node.left };
    return new Zipper(this._node.right, [...this._path, frame]);
  }

  up() {
    if (this._path.length === 0) return null;
    const path = [...this._path];
    const frame = path.pop();
    let node;
    if (frame.side === 'left') {
      node = { value: frame.value, left: this._node, right: frame.subtree };
    } else {
      node = { value: frame.value, left: frame.subtree, right: this._node };
    }
    return new Zipper(node, path);
  }

  setValue(value) {
    const node = { value, left: this._node.left, right: this._node.right };
    return new Zipper(node, [...this._path]);
  }

  setLeft(node) {
    const newNode = { value: this._node.value, left: node, right: this._node.right };
    return new Zipper(newNode, [...this._path]);
  }

  setRight(node) {
    const newNode = { value: this._node.value, left: this._node.left, right: node };
    return new Zipper(newNode, [...this._path]);
  }
}
