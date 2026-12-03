The task is to implement a function `tree_from_traversals(preorder, inorder)` that rebuilds a binary tree from its pre-order and in-order traversals.

Let me think about the algorithm:

1. The first item in the pre-order traversal is always the root.
2. Find that item in the in-order traversal. Everything to the left is the left subtree, everything to the right is the right subtree.
3. Recursively build the left and right subtrees.

The function should return a representation of the tree. Let me think about what format the tree should be in.

Looking at the problem, it seems like it should return a nested dictionary structure. Let me think about the standard representation for this exercise.

The typical representation for this exercise (from the exercism track) is a nested dictionary:
```python
{
    "v": value,
    "l": left_subtree,  # or None
    "r": right_subtree,  # or None
}
```

Let me verify this by thinking about the example:
- preorder = [a, i, x, f, r]
- inorder = [i, a, f, x, r]

The tree:
```text
  a
 / \
i   x
   / \
  f   r
```

So the root is `a`. Its left child is `i`, its right child is `x`. `x` has left child `f` and right child `r`.

The nested dictionary would be:
```python
{
    "v": "a",
    "l": {"v": "i", "l": None, "r": None},
    "r": {
        "v": "x",
        "l": {"v": "f", "l": None, "r": None},
        "r": {"v": "r", "l": None, "r": None}
    }
}
```

This is the standard representation for this exercism problem.

Let me write the code:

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

Wait, let me double check the order of validation. The problem says:
1. ValueError if preorder and inorder are mis-matched length-wise
2. ValueError if element-wise mismatch (different elements)
3. ValueError if elements not unique

Let me reconsider the uniqueness check. If we check `set(preorder) != set(inorder)`, this checks if they have the same elements. But we also need to check uniqueness within each.

Actually, let me think about the order more carefully. The typical test cases:
- Different lengths → "traversals must have the same length"
- Different elements → "traversals must have the same elements"
- Non-unique elements → "traversals must contain unique items"

Let me reorder to be safe:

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

This looks good. Let me trace through the example:
- preorder = [a, i, x, f, r]
- inorder = [i, a, f, x, r]

Lengths match. Sets match. Unique.

root = a, root_index = 1 (inorder[1] = a)
left_inorder = [i]
right_inorder = [f, x, r]
left_preorder = preorder[1:2] = [i]
right_preorder = preorder[2:] = [x, f, r]

Return:
```python
{
    "v": "a",
    "l": tree_from_traversals([i], [i]),
    "r": tree_from_traversals([x, f, r], [f, x, r]),
}
```

For tree_from_traversals([i], [i]):
root = i, root_index = 0
left_inorder = []
right_inorder = []
left_preorder = []
right_preorder = []
Return:
```python
{
    "v": "i",
    "l": None,
    "r": None,
}
```

For tree_from_traversals([x, f, r], [f, x, r]):
root = x, root_index = 1
left_inorder = [f]
right_inorder = [r]
left_preorder = [f]
right_preorder = [r]
Return:
```python
{
    "v": "x",
    "l": tree_from_traversals([f], [f]),
    "r": tree_from_traversals([r], [r]),
}
```

Which gives:
```python
{
    "v": "x",
    "l": {"v": "f", "l": None, "r": None},
    "r": {"v": "r", "l": None, "r": None},
}
```

Great, this matches the expected tree.

The code looks correct. Let me finalize it.

Actually, I want to double check the empty case. If preorder is empty, return None. That's handled by `if not preorder: return None`.

Let me also make sure the recursion terminates. When we have a single element, left and right are empty, so they return None. Good.

I'm confident in this solution.