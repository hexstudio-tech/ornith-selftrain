Let me analyze the failing tests.

The issue is with `toTree()`. Looking at the diff:

Expected:
```
Object {
  "left": Object {
    "left": null,
    "right": Object {
      "left": null,
      "right": null,
      "value": 3,
    },
    "value": 2,
  },
  "right": Object {
    "left": null,
    "right": null,
    "value": 4,
  },
  "value": 1,
}
```

Received:
```
Object {
  "left": Object {
    "left": Object {
      "left": null,
      "right": null,
      "value": 3,
    },
    "value": 2,
  },
  "right": Object {
    "left": null,
    "right": null,
    "value": 4,
  },
  "value": 1,
}
```

So the difference is that in the expected, the node with value 2 has `left: null` and `right: {value: 3}`. But in the received, the node with value 2 has `left: {value: 3}` and `right: undefined` (missing).

Wait, let me re-read. The received has:
```
"left": Object {
  "left": Object {
    "left": null,
    "right": null,
    "value": 3,
  },
  "value": 2,
},
```

So the node with value 2 has `left: {value: 3}` and no `right` property (undefined).

Expected has:
```
"left": Object {
  "left": null,
  "right": Object {
    "left": null,
    "right": null,
    "value": 3,
  },
  "value": 2,
},
```

So node with value 2 has `left: null` and `right: {value: 3}`.

The test does: `zipper.left().right().toTree()`.

So starting from root (value 1), go left to node with value 2, then go right to node with value 3.

The original tree t1 is:
```
{
  value: 1,
  left: { value: 2, left: null, right: null },
  right: { value: 4, left: null, right: null }
}
```

Wait, let me figure out the tree. Actually the test:
```
expect(zipper.left().right().toTree()).toEqual(t1);
```

So t1 is the original tree. Let me figure out what t1 is.

The focus starts at root. Then `.left()` goes to node with value 2. Then `.right()` goes to node with value 3.

But wait, in the original tree, node with value 2 has `left: null, right: null`? No, because then `.right()` would return null.

Hmm, let me reconsider. The test `dead end` suggests that going left/right on a null returns null.

Let me think about the tree structure. The tree t1 must be:
```
{
  value: 1,
  left: { 
    value: 2, 
    left: null, 
    right: { value: 3, left: null, right: null } 
  },
  right: { value: 4, left: null, right: null }
}
```

So node 2 has a right child (value 3). Then from root, left to node 2, then right to node 3.

Now `toTree()` from focus at node 3 should reconstruct t1.

Let me trace through my code.

`fromTree(t1)`: focus = t1, path = [].

`.left()`: focus.left exists (node 2). frame = { side: 'right', value: 1, sibling: node 4 }. path = [frame]. focus = node 2.

`.right()`: focus.right exists (node 3). frame = { side: 'left', value: 2, sibling: null }. path = [frame2, frame1]. focus = node 3.

Now `toTree()`:
```
node = focus = node 3
i = 1 (path.length - 1 = 1)
frame = path[1] = frame1 = { side: 'right', value: 1, sibling: node 4 }
frame.side === 'right', so node = { value: 1, left: frame.sibling = node 4, right: node }
```

Wait, that's wrong! When frame.side === 'right', it means we descended to the right child. So the current node (node) is the right child, and frame.sibling is the left child.

So node should be: { value: frame.value, left: frame.sibling, right: node }.

That gives { value: 1, left: node 4, right: node 3 }.

But that's wrong! Node 1's left should be node 2, not node 4.

Hmm wait, let me re-read my frame construction.

In `.left()`:
```
const frame = { side: 'right', value: this.focus.value, sibling: this.focus.right };
```

So when we go left, we store a frame with side 'right' and sibling = the right subtree. This frame means: "to reconstruct the parent, the current node is the left child, and the sibling (right subtree) goes on the right."

In `.right()`:
```
const frame = { side: 'left', value: this.focus.value, sibling: this.focus.left };
```

So when we go right, we store a frame with side 'left' and sibling = the left subtree. This frame means: "to reconstruct the parent, the current node is the right child, and the sibling (left subtree) goes on the left."

Now in `toTree()`, I iterate from the top of the path (most recent) down to the root.

path = [frame2, frame1] where frame2 is the most recent (from .right()) and frame1 is from .left().

Wait, no. Let me re-check. In `.left()`, I do `[frame, ...this.path]`. So frame1 is prepended. path becomes [frame1].

In `.right()`, I do `[frame, ...this.path]`. So frame2 is prepended. path becomes [frame2, frame1].

So path[0] = frame2 (most recent), path[1] = frame1.

In `toTree()`, I iterate from i = path.length - 1 = 1 down to 0.

i = 1: frame = path[1] = frame1 = { side: 'right', value: 1, sibling: node 4 }.
frame.side === 'right', so node = { value: 1, left: frame.sibling = node 4, right: node }.

This is WRONG. frame1 has side 'right' which means the current node was the left child... no wait.

Let me reconsider the semantics of `side`.

In `.left()`, I create frame with side 'right'. The meaning: this frame was created when we moved LEFT. The current node (that we're now focused on) is the LEFT child of the parent. So to reconstruct, the parent has this node on the LEFT, and frame.sibling on the RIGHT.

So in `toTree()`, when frame.side === 'right' (created by moving left), the current node should be the LEFT child:
node = { value: frame.value, left: node, right: frame.sibling }.

But I wrote:
```
if (frame.side === 'left') {
  node = { value: frame.value, left: frame.sibling, right: node };
} else {
  node = { value: frame.value, left: node, right: frame.sibling };
}
```

So for frame.side === 'right' (else branch): node = { value: frame.value, left: node, right: frame.sibling }. 

Wait, that's what I want! Let me re-check.

frame.side === 'right' means we moved left, current node is left child. So node = { value, left: node, right: sibling }. Yes that's the else branch. Good.

Hmm, so let me re-trace.

i = 1: frame = frame1 = { side: 'right', value: 1, sibling: node 4 }.
frame.side === 'right' → else branch: node = { value: 1, left: node (node 3), right: frame.sibling (node 4) }.

That's WRONG. Node 1's left should be node 2, but I'm putting node 3 there.

The problem is that I'm skipping node 2 entirely!

The issue is the order of iteration and what each frame contains.

Let me reconsider. The path from root to focus is:
- Root: node 1
- Move left: node 2
- Move right: node 3 (focus)

The frames:
- frame1 (from moving left): captures node 1's context. side 'right', value 1, sibling node 4.
- frame2 (from moving right): captures node 2's context. side 'left', value 2, sibling null.

To reconstruct from focus (node 3):
1. First reconstruct node 2: node 2 is the parent in frame2. frame2.side === 'left' means we moved right, so current node (node 3) is the right child. node2 = { value: 2, left: node (node 3), right: frame2.sibling (null) }.
   So node2 = { value: 2, left: node 3, right: null }.
   
   Wait, that's wrong too. Node 2's left should be null and right should be node 3. Let me check: frame2.side === 'left' → if branch: node = { value: 2, left: frame2.sibling (null), right: node (node 3) }.
   So node = { value: 2, left: null, right: node 3 }. Correct!

2. Then reconstruct node 1: frame1.side === 'right' → else branch: node = { value: 1, left: node (node2), right: frame1.sibling (node 4) }.
   So node = { value: 1, left: node2, right: node 4 }. Correct!

So the correct order is: process frame2 first (i=0), then frame1 (i=1).

But my loop goes from i = path.length - 1 = 1 down to 0. So it processes frame1 first (i=1), then frame2 (i=0). That's the WRONG order!

I need to process from i = 0 up to path.length - 1.

Let me fix the loop:
```
for (let i = 0; i < this.path.length; i++) {
  const frame = this.path[i];
  if (frame.side === 'left') {
    node = { value: frame.value, left: frame.sibling, right: node };
  } else {
    node = { value: frame.value, left: node, right: frame.sibling };
  }
}
```

Let me re-trace with this fix:
- i = 0: frame = frame2 = { side: 'left', value: 2, sibling: null }.
  frame.side === 'left' → if branch: node = { value: 2, left: null, right: node (node 3) }.
  node = { value: 2, left: null, right: node 3 }.
- i = 1: frame = frame1 = { side: 'right', value: 1, sibling: node 4 }.
  frame.side === 'right' → else branch: node = { value: 1, left: node (node2), right: node 4 }.
  node = { value: 1, left: node2, right: node 4 }.

Final node = { value: 1, left: { value: 2, left: null, right: { value: 3, left: null, right: null } }, right: { value: 4, left: null, right: null } }.

That matches t1! 

So the fix is to change the loop direction from descending to ascending.

Let me update the code.

Actually, let me double check the `up()` method too, since it uses path[0] and slice(1).

`up()`: 
```
const frame = this.path[0];
```
path[0] is the most recent frame (closest to focus). That's correct for up().

For the test `left, right and up`:
Start at root (node 1). left() → node 2, path = [frame1]. right() → node 3, path = [frame2, frame1]. up() → uses frame2, reconstructs node 2, path = [frame1]. Correct.

Let me verify up() reconstruction:
frame2 = { side: 'left', value: 2, sibling: null }.
frame.side === 'left' → node = { value: 2, left: frame.sibling (null), right: this.focus (node 3) }.
node = { value: 2, left: null, right: node 3 }. Correct.

Good, up() is fine.

So the only fix needed is the toTree() loop direction.

Let me write the final code.