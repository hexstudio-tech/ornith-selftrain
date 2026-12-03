Looking at this task, I need to:

1. Rebuild a binary tree from pre-order and in-order traversals using a recursive approach
2. Validate the inputs and raise `ValueError` with the specified messages

The tree is represented as nested dictionaries:
- Empty tree: `{}`
- Non-empty tree: `{"v": value, "l": left_subtree, "r": right_subtree}`

**Logic:** The first element of pre-order is always the root. I find that root in the in-order traversal to split into left/right subtrees, then recursively rebuild.

Let me verify with the example:
- `preorder = [a, i, x, f, r]`, `inorder = [i, a, f, x, r]`
- root = `a`, found at index 1 in inorder → left_inorder=`[i]`, right_inorder=`[f, x, r]`
- left_preorder=`[i]`, right_preorder=`[x, f, r]`
- Recursion builds the correct structure ✓

```python
def tree_from_traversals(preorder, inorder):
    if len(preorder) != len(inorder):
        raise ValueError("traversals must have the same length")

    if sorted(preorder) != sorted(inorder):
        raise ValueError("traversals must have the same elements")

    if len(set(preorder)) != len(preorder):
        raise ValueError("traversals must contain unique items")

    if not preorder:
        return {}

    root = preorder[0]
    index = inorder.index(root)

    left_inorder = inorder[:index]
    right_inorder = inorder[index + 1:]

    left_preorder = preorder[1:1 + len(left_inorder)]
    right_preorder = preorder[1 + len(left_inorder):]

    return {
        "v": root,
        "l": tree_from_traversals(left_preorder, left_inorder),
        "r": tree_from_traversals(right_preorder, right_inorder),
    }
```