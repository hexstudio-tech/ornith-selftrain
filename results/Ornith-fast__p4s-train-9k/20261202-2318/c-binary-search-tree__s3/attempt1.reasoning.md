Let me analyze this task. I need to implement a binary search tree in C that supports:
1. Building a tree from an array of data
2. Freeing the tree
3. Getting sorted data from the tree

Let me look at the header file to understand the structure:

```c
#ifndef BINARY_SEARCH_TREE_H
#define BINARY_SEARCH_TREE_H
#include <stddef.h>

typedef struct node node_t;

struct node {
   node_t *right;
   node_t *left;
   int data;
};

node_t *build_tree(int *tree_data, size_t tree_data_len);
void free_tree(node_t *tree);
int *sorted_data(node_t *tree);

#endif
```

So I need to implement:
- `build_tree`: Takes an array of ints and length, builds a BST by inserting each element in order
- `free_tree`: Frees all nodes in the tree
- `sorted_data`: Returns an array with the data in sorted order (in-order traversal)

Let me write the implementation.

```c
#include "binary_search_tree.h"
#include <stdlib.h>

// Helper to create a new node
static node_t *new_node(int data) {
    node_t *node = malloc(sizeof(node_t));
    if (node == NULL) {
        return NULL;
    }
    node->data = data;
    node->left = NULL;
    node->right = NULL;
    return node;
}

// Helper to insert a value into the BST
static void insert(node_t **tree, int data) {
    if (*tree == NULL) {
        *tree = new_node(data);
        return;
    }
    
    node_t *current = *tree;
    while (1) {
        if (data <= current->data) {
            // go left
            if (current->left == NULL) {
                current->left = new_node(data);
                return;
            }
            current = current->left;
        } else {
            // go right
            if (current->right == NULL) {
                current->right = new_node(data);
                return;
            }
            current = current->right;
        }
    }
}

node_t *build_tree(int *tree_data, size_t tree_data_len) {
    if (tree_data == NULL || tree_data_len == 0) {
        return NULL;
    }
    
    node_t *tree = NULL;
    for (size_t i = 0; i < tree_data_len; i++) {
        insert(&tree, tree_data[i]);
    }
    return tree;
}

void free_tree(node_t *tree) {
    if (tree == NULL) {
        return;
    }
    free_tree(tree->left);
    free_tree(tree->right);
    free(tree);
}

// Helper to count the number of nodes
static size_t count_nodes(node_t *tree) {
    if (tree == NULL) {
        return 0;
    }
    return 1 + count_nodes(tree->left) + count_nodes(tree->right);
}

// Helper to do in-order traversal and fill the array
static void inorder(node_t *tree, int *data, size_t *index) {
    if (tree == NULL) {
        return;
    }
    inorder(tree->left, data, index);
    data[(*index)++] = tree->data;
    inorder(tree->right, data, index);
}

int *sorted_data(node_t *tree) {
    if (tree == NULL) {
        return NULL;
    }
    
    size_t count = count_nodes(tree);
    int *data = malloc(count * sizeof(int));
    if (data == NULL) {
        return NULL;
    }
    
    size_t index = 0;
    inorder(tree, data, &index);
    return data;
}
```

This looks good. Let me double-check the logic.

For `build_tree`: We insert each element in order. The `insert` function places smaller-or-equal values to the left and larger values to the right, which matches the spec: "All data in the left subtree is less than or equal to the current node's data, and all data in the right subtree is greater than the current node's data."

For `free_tree`: Recursive free, post-order traversal.

For `sorted_data`: In-order traversal gives sorted order for a BST.

This is correct. Let me finalize.