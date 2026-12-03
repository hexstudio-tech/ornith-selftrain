Looking at this task, I need to:

1. Validate the inputs with appropriate `ValueError` messages
2. Recursively rebuild the tree using the property that the first element of pre-order is the root, and that root splits the in-order traversal into left and right subtrees

The tree is represented as nested tuples: `()` for an empty tree and `(value, left, right)` for a node.

Let me trace through the example:
- `preorder = [a, i, x, f, r]`, `inorder = [i, a, f, x, r]`
- Root is `a` (first in pre-order), found at index 1 in in-order
- Left subtree: in-order `[i]`, pre-order `[i]` → `(i, (), ())`
- Right subtree: in-order `[f, x, r]`, pre-order `[x, f, r]` → recursively `(x, (f, (), ()), (r, (), ()))`

```python
def tree_from_traversals(preorder, inorder):
    if len(preorder) != len(inorder):
        raise ValueError("traversals must have the same length")

    if sorted(preorder) != sorted(inorder):
        raise ValueError("traversals must have the same elements")

    if len(set(preorder)) != len(preorder):
        raise ValueError("traversals must contain unique items")

    if not preorder:
        return ()

    root = preorder[0]
    root_index = inorder.index(root)

    left_inorder = inorder[:root_index]
    right_inorder = inorder[root_index + 1:]

    left_preorder = preorder[1:1 + len(left_inorder)]
    right_preorder = preorder[1 + len(left_inorder):]

    left_subtree = tree_from_traversals(left_preorder, left_inorder)
    right_subtree = tree_from_traversals(right_preorder, right_inorder)

    return (root, left_subtree, right_subtree)
```

**Explanation of the approach:**

- **Length check** first — if the traversals differ in length they can't represent the same tree.
- **Same elements check** — sorting both lists and comparing confirms every element appears with the same multiplicity in both traversals.
- **Uniqueness check** — using `set` length comparison detects repeated items.
- **Base case** — an empty traversal represents an empty tree, returned as `()`.
- **Recursive case** — the first pre-order element is the root. Locating it in the in-order traversal splits that list into the left subtree's elements and the right subtree's elements. Using the size of the left in-order slice, the same split is applied to the pre-order traversal, and the process recurses on both subtrees.