Looking at this task, I need to implement a Zipper for a binary tree. The key idea is to maintain the current node (focus) along with a "path" that records how to get back to the root. Each path step stores the parent's value, which side we descended from, and the sibling subtree.

Let me trace through the logic:
- `fromTree`: focus on root, empty path
- `left`/`right`: descend, pushing a step with the parent value + sibling
- `up`: pop a step, rebuilding the parent node with the current node in the correct slot
- `setValue`/`setLeft`/`setRight`: create a modified copy of the focus node, keeping the path
- `toTree`: walk up, rebuilding the tree from focus to root

```js
//
// This is only a SKELETON file for the 'Zipper' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Zipper {
  constructor(tree, path) {
    this.tree = tree;
    this.path = path;
  }

  static fromTree(tree) {
    return new Zipper(tree, []);
  }

  toTree() {
    let tree = this.tree;
    const path = [...this.path].reverse();
    for (const step of path) {
      tree = {
        value: step.value,
        left: step.side === 'left' ? tree : step.sibling,
        right: step.side === 'right' ? tree : step.sibling,
      };
    }
    return tree;
  }

  value() {
    return this.tree.value;
  }

  left() {
    if (!this.tree.left) return null;
    const step = {
      value: this.tree.value,
      side: 'left',
      sibling: this.tree.right,
    };
    return new Zipper(this.tree.left, [step, ...this.path]);
  }

  right() {
    if (!this.tree.right) return null;
    const step = {
      value: this.tree.value,
      side: 'right',
      sibling: this.tree.left,
    };
    return new Zipper(this.tree.right, [step, ...this.path]);
  }

  up() {
    if (this.path.length === 0) return null;
    const [step, ...rest] = this.path;
    const tree = {
      value: step.value,
      left: step.side === 'left' ? this.tree : step.sibling,
      right: step.side === 'right' ? this.tree : step.sibling,
    };
    return new Zipper(tree, rest);
  }

  setValue(newValue) {
    return new Zipper({ ...this.tree, value: newValue }, this.path);
  }

  setLeft(newLeft) {
    return new Zipper({ ...this.tree, left: newLeft }, this.path);
  }

  setRight(newRight) {
    return new Zipper({ ...this.tree, right: newRight }, this.path);
  }
}
```

I kept the named `export class Zipper` (matching the skeleton and the `import { Zipper }` convention used by the exercism tests). The implementation is purely functional: every mutating method returns a new `Zipper` without altering the original tree or path, and `left`/`right`/`up` return `null` when there is no such child/parent.