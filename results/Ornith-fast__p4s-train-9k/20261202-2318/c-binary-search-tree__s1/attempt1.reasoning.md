Let me analyze this task. I need to implement a binary search tree in C with the following functions:
- `build_tree` - build a tree from an array of data
- `free_tree` - free the tree memory
- `sorted_data` - return sorted data from the tree

Let me implement these functions.

The header is already given, so I just need to implement the C file.

Let me think about the design:

1. `build_tree(int *tree_data, size_t tree_data_len)` - creates a BST by inserting each element one by one.
2. `free_tree(node_t *tree)` - recursively frees all nodes.
3. `sorted_data(node_t *tree)` - performs an in-order traversal and returns an array of the sorted data.

For `sorted_data`, we need to know the number of nodes to allocate the array. Let me count nodes during traversal.

Let me write the code.

```c
#include "binary_search_tree.h"
#include <stdlib.h>

static node_t *create_node(int data) {
    node_t *node = malloc(sizeof(node_t));
    node->data = data;
    node->left = NULL;
    node->right = NULL;
    return node;
}

static void insert_node(node_t **tree, int data) {
    if (*tree == NULL) {
        *tree = create_node(data);
        return;
    }
    if (data <= (*tree)->data) {
        insert_node(&(*tree)->left, data);
    } else {
        insert_node(&(*tree)->right, data);
    }
}

node_t *build_tree(int *tree_data, size_t tree_data_len) {
    node_t *root = NULL;
    for (size_t i = 0; i < tree_data_len; i++) {
        insert_node(&root, tree_data[i]);
    }
    return root;
}

void free_tree(node_t *tree) {
    if (tree == NULL) {
        return;
    }
    free_tree(tree->left);
    free_tree(tree->right);
    free(tree);
}

// Helper to count nodes
static size_t count_nodes(node_t *tree) {
    if (tree == NULL) {
        return 0;
    }
    return 1 + count_nodes(tree->left) + count_nodes(tree->right);
}

// Helper for in-order traversal
static void inorder(node_t *tree, int *data, size_t *index) {
    if (tree == NULL) {
        return;
    }
    inorder(tree->left, data, index);
    data[(*index)++] = tree->data;
    inorder(tree->right, data, index);
}

int *sorted_data(node_t *tree) {
    size_t count = count_nodes(tree);
    int *data = malloc(count * sizeof(int));
    size_t index = 0;
    inorder(tree, data, &index);
    return data;
}
```

This looks good. Let me double-check the requirements:
- All data in the left subtree is less than or equal to the current node's data - so I use `<=` for left insertion. Good.
- All data in the right subtree is greater than the current node's data. Good.

Let me finalize the code.