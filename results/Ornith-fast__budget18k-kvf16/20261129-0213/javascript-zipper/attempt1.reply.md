Looking at this task, I need to implement a Zipper for a binary tree. Let me analyze the requirements:

- A zipper holds a "focus" node plus a stack of "frames" recording the path back to the root
- Each frame stores the parent's value, which side we came from (left/right), and the sibling subtree
- Operations return new zippers (purely functional)

Let me trace through the navigation logic carefully to get the frame directions and reconstruction order correct.

zipper.js
```js
class Node {
  constructor(value, left = null, right = null) {
    this.value = value;
    this.left = left;
    this.right = right;
  }
}

export class Zipper {
  constructor(focus, frames = []) {
    this.focus = focus;
    this.frames = frames;
  }

  static fromTree(tree) {
    return new Zipper(tree);
  }

  toTree() {
    // frames[0] is the innermost (closest to focus), frames[last] is the root frame.
    // Rebuild outward from the focus back to the root.
    let tree = this.focus;
    for (let i = 0; i < this.frames.length; i++) {
      const frame = this.frames[i];
      if (frame.direction === 'left') {
        tree = new Node(frame.value, tree, frame.sibling);
      } else {
        tree = new Node(frame.value, frame.sibling, tree);
      }
    }
    return tree;
  }

  value() {
    return this.focus.value;
  }

  left() {
    if (!this.focus.left) return null;
    const frame = { value: this.focus.value, direction: 'left', sibling: this.focus.right };
    return new Zipper(this.focus.left, [frame, ...this.frames]);
  }

  right() {
    if (!this.focus.right) return null;
    const frame = { value: this.focus.value, direction: 'right', sibling: this.focus.left };
    return new Zipper(this.focus.right, [frame, ...this.frames]);
  }

  up() {
    if (this.frames.length === 0) return null;
    const [frame, ...rest] = this.frames;
    let parent;
    if (frame.direction === 'left') {
      parent = new Node(frame.value, this.focus, frame.sibling);
    } else {
      parent = new Node(frame.value, frame.sibling, this.focus);
    }
    return new Zipper(parent, rest);
  }

  setValue(newValue) {
    return new Zipper(new Node(newValue, this.focus.left, this.focus.right), this.frames);
  }

  setLeft(newLeft) {
    return new Zipper(new Node(this.focus.value, newLeft, this.focus.right), this.frames);
  }

  setRight(newRight) {
    return new Zipper(new Node(this.focus.value, this.focus.left, newRight), this.frames);
  }
}
```