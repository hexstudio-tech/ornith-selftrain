Looking at the test failures. The issue is with `toTree()`. The problem is with how I reconstruct the tree from the path.

Looking at the expected vs received:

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
    "right": null,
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

So the difference is that in the received, the left node has the value 3 node as its LEFT child, but it should be the RIGHT child.

The tree is:
```
        1
       / \
      2   4
     / \
    3   ...
```

Wait, let me re-read. The test does `zipper.left().right().toTree()`.

Starting from root with value 1.
- left() goes to node with value 2 (left child of 1)
- right() goes to... the right child of node 2.

So the focus is the right child of node 2.

Path:
- First cursor: side='left', value=1, sibling = right child of 1 (which is node 4)
- Second cursor: side='right', value=2, sibling = left child of 2 (which is node 3)

Now toTree:
node = focus = node 3 (value 3)

i = 1 (path[1] = second cursor)
cursor.side = 'right'
node = { value: 2, left: cursor.sibling (node 3), right: cursor.sibling... wait

Let me re-check my code:

```javascript
toTree() {
    let node = this.focus;
    for (let i = this.path.length - 1; i >= 0; i--) {
      const cursor = this.path[i];
      if (cursor.side === 'left') {
        node = { value: cursor.value, left: node, right: cursor.sibling };
      } else {
        node = { value: cursor.value, left: cursor.sibling, right: node };
      }
    }
    return node;
  }
```

For 'right' side: node = { value: cursor.value, left: cursor.sibling, right: node }

cursor.value = 2, cursor.sibling = node 3 (left child of 2), node = node 3

node = { value: 2, left: node 3, right: node 3 }

Wait that's wrong! I'm using node 3 as both left and right.

The bug: when building the node, I reference `node` for the child side, but `cursor.sibling` for the other. But at the point of building, `node` is the child (focus or previously built), and `cursor.sibling` is the other child.

For side 'right': the current node's right child is `node` (the focus), and left child is `cursor.sibling`.
node = { value: cursor.value, left: cursor.sibling, right: node }

cursor.sibling = node 3, node (before assignment) = node 3

So left: node 3, right: node 3. That's the bug!

Wait, no. Let me re-check.

Actually wait. Let me re-trace.

focus = node 3 (the right child of node 2)
path = [cursor1, cursor2]
cursor1 = { side: 'left', value: 1, sibling: node 4 }
cursor2 = { side: 'right', value: 2, sibling: node 3 }

Wait, but cursor2.sibling should be the left child of node 2, which is node 3. But node 3 IS the focus. So cursor2.sibling = node 3.

Hmm, so the issue is that when I build:

For side 'right': node = { value: cursor.value, left: cursor.sibling, right: node }

But cursor.sibling is node 3, and node (current focus) is also node 3. They're the same object!

Wait, that can't be right. Let me check the left() and right() methods again.

```javascript
left() {
    if (!this.focus.left) return null;
    const cursor = { side: 'left', value: this.focus.value, sibling: this.focus.right };
    return new Zipper(this.focus.left, [cursor, ...this.path]);
  }
```

So when I call left() on node 1:
focus = node 1 (value 1, left = node 2, right = node 4)
cursor = { side: 'left', value: 1, sibling: node 4 }
new Zipper(node 2, [cursor])

Then right() on node 2:
focus = node 2 (value 2, left = node 3, right = node 5)

Wait, what's the actual tree? Let me look at the test.

From the expected output:
```
        1
       / \
      2   4
     / \
    3   5
```

So node 2 has left = node 3, right = node 5.

right() on node 2:
cursor = { side: 'right', value: 2, sibling: node 3 }
new Zipper(node 5, [cursor1, cursor2])

focus = node 5
path = [cursor1, cursor2]

toTree:
node = node 5
i=1: cursor2 = { side: 'right', value: 2, sibling: node 3 }
node = { value: 2, left: node 3, right: node 5 }
i=0: cursor1 = { side: 'left', value: 1, sibling: node 4 }
node = { value: 1, left: node 5, right: node 4 }

Wait, that gives:
```
        1
       / \
      5   4
```

That's wrong! The problem is in the left() building:

For side 'left': node = { value: cursor.value, left: node, right: cursor.sibling }

cursor.value = 1, node (current) = node 5, cursor.sibling = node 4

node = { value: 1, left: node 5, right: node 4 }

But it should be:
node = { value: 1, left: node 2, right: node 4 }

where node 2 = { value: 2, left: node 3, right: node 5 }

So the bug is clear. When building for 'left' side, the left child should be `node` (the focus/current), and right child should be `cursor.sibling`.

For side 'left': node = { value: cursor.value, left: node, right: cursor.sibling }

cursor.value = 1, node = node 5, cursor.sibling = node 4

node = { value: 1, left: node 5, right: node 4 }

But it should be:
node = { value: 1, left: node 2, right: node 4 }

where node 2 = { value: 2, left: node 3, right: node 5 }

So the bug is clear. When building for 'left' side, the left child should be `node` (the focus/current), and right child should be `cursor.sibling`.

For side 'right': node = { value: cursor.value, left: cursor.sibling, right: node }

Let me verify:
i=1: cursor2 = { side: 'right', value: 2, sibling: node 3 }
node = { value: 2, left: node 3, right: node 5 } ✓ (node 2)

i=0: cursor1 = { side: 'left', value: 1, sibling: node 4 }
node = { value: 1, left: node 2, right: node 4 } ✓

Now the tree is correct:
```
        1
       / \
      2   4
     / \
    3   5
```

So the fix is to swap the left/right in the toTree method.

Let me rewrite:

```javascript
toTree() {
    let node = this.focus;
    for (let i = this.path.length - 1; i >= 0; i--) {
      const cursor = this.path[i];
      if (cursor.side === 'left') {
        node = { value: cursor.value, left: node, right: cursor.sibling };
      } else {
        node = { value: cursor.value, left: cursor.sibling, right: node };
      }
    }
    return node;
  }
```

Wait, that's what I had. Let me re-check the logic.

For side 'left': the focus is the LEFT child of the parent.
node = { value: parent.value, left: focus, right: sibling }

For side 'right': the focus is the RIGHT child of the parent.
node = { value: parent.value, left: sibling, right: focus }

My code:
```javascript
if (cursor.side === 'left') {
  node = { value: cursor.value, left: node, right: cursor.sibling };
} else {
  node = { value: cursor.value, left: cursor.sibling, right: node };
}
```

For 'left': left: node (focus), right: sibling. ✓
For 'right': left: sibling, right: node (focus). ✓

This looks correct. Let me trace through again carefully.

focus = node 5 (value 5)
path = [cursor1, cursor2]
cursor1 = { side: 'left', value: 1, sibling: node 4 }
cursor2 = { side: 'right', value: 2, sibling: node 3 }

node = node 5

i=1:
cursor2.side = 'right'
node = { value: 2, left: cursor2.sibling (node 3), right: node (node 5) }
node = node 2

i=0:
cursor1.side = 'left'
node = { value: 1, left: node (node 2), right: cursor1.sibling (node 4) }
node = node 1

Result:
```
        1
       / \
      2   4
     / \
    3   5
```

This matches the expected output. 

So the fix is just correcting the toTree method. Let me write the complete file.

Actually, let me double check the whole implementation once more.

The tree structure for the test:
```
        1
       / \
      2   4
     / \
    3   5
```

fromTree creates Zipper with focus = root.

left():
- focus = node 1
- focus.left exists (node 2)
- cursor = { side: 'left', value: 1, sibling: node 4 }
- return Zipper(node 2, [cursor])

right() on node 2:
- focus = node 2
- focus.right exists (node 5)
- cursor = { side: 'right', value: 2, sibling: node 3 }
- return Zipper(node 5, [cursor1, cursor2])

toTree():
- node = node 5
- i=1: cursor2 = { side: 'right', value: 2, sibling: node 3 }
  - node = { value: 2, left: node 3, right: node 5 }
- i=0: cursor1 = { side: 'left', value: 1, sibling: node 4 }
  - node = { value: 1, left: node 2, right: node 4 }

Result:
```
        1
       / \
      2   4
     / \
    3   5
```

Matches expected. 

Now let me also verify setValue on deep focus works.

zipper.left().right().setValue(5).toTree()

setValue creates new Zipper with focus.value = 5, same path.

toTree():
- node = { value: 5, left: null, right: null }
- i=1: cursor2 = { side: 'right', value: 2, sibling: node 3 }
  - node = { value: 2, left: node 3, right: node 5 (value 5) }
- i=0: cursor1 = { side: 'left', value: 1, sibling: node 4 }
  - node = { value: 1, left: node 2, right: node 4 }

Expected t6:
```
        1
       / \
      2   4
     / \
    3   5
```

Matches.

Great, the fix is just correcting toTree. Let me write the complete file.