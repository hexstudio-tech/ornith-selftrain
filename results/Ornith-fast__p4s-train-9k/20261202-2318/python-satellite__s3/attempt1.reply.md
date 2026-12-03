Looking at this problem, I need to:

1. Validate the inputs (length match, element match, uniqueness) with appropriate error messages
2. Reconstruct the tree recursively using the property that the first pre-order element is the root, and that element splits the in-order traversal into left/right subtrees

Let me trace through the algorithm:
- **Root** = `preorder[0]`
- Find root in `inorder` → everything left is the left subtree, everything right is the right subtree
- Recurse using the corresponding slices of pre-order and in-order

The tree is represented as nested dictionaries with keys `"v"` (value), `"l"` (left subtree), and `"r"` (right subtree), where leaves have `None` children.

satellite.py
```python
def tree_from_traversals(preorder, inorder):
    if len(preorder) != len(inorder):
        raise ValueError("traversals must have the same length")

    if set(preorder) != set(inorder):
        raise ValueError("traversals must have the same elements")

    if len(preorder) != len(set(preorder)):
        raise ValueError("traversals must contain unique items")

    if not preorder:
        return None

    root = preorder[0]
    root_index = inorder.index(root)

    left_inorder = inorder[:root_index]
    right_inorder = inorder[root_index + 1:]

    left_preorder = preorder[1:1 + len(left_inorder)]
    right_preorder = preorder[1 + len(left_inorder):]

    return {
        "v": root,
        "l": tree_from_traversals(left_preorder, left_inorder),
        "r": tree_from_traversals(right_preorder, right_inorder),
    }
```