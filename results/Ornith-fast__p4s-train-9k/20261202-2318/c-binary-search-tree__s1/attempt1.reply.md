Looking at this task, I need to implement a binary search tree with three functions: `build_tree`, `free_tree`, and `sorted_data`.

Let me analyze the requirements:
- `build_tree` inserts each element into the BST (left = less than or equal, right = greater)
- `free_tree` recursively frees all nodes
- `sorted_data` performs an in-order traversal to return sorted data

Here's my implementation:

binary_search_tree.c
```c
#include "binary_search_tree.h"
#include <stdlib.h>

static node_t *create_node(int data)
{
   node_t *node = malloc(sizeof(node_t));
   if (node == NULL) {
      return NULL;
   }
   node->data = data;
   node->left = NULL;
   node->right = NULL;
   return node;
}

static void insert_node(node_t **tree, int data)
{
   if (*tree == NULL) {
      *tree = create_node(data);
      return;
   }

   if (data <= (*tree)->data) {
      insert_node(&(*tree)->left, data);
   }
   else {
      insert_node(&(*tree)->right, data);
   }
}

node_t *build_tree(int *tree_data, size_t tree_data_len)
{
   node_t *root = NULL;

   for (size_t i = 0; i < tree_data_len; i++) {
      insert_node(&root, tree_data[i]);
   }

   return root;
}

void free_tree(node_t *tree)
{
   if (tree == NULL) {
      return;
   }

   free_tree(tree->left);
   free_tree(tree->right);
   free(tree);
}

static size_t count_nodes(node_t *tree)
{
   if (tree == NULL) {
      return 0;
   }

   return 1 + count_nodes(tree->left) + count_nodes(tree->right);
}

static void inorder(node_t *tree, int *data, size_t *index)
{
   if (tree == NULL) {
      return;
   }

   inorder(tree->left, data, index);
   data[(*index)++] = tree->data;
   inorder(tree->right, data, index);
}

int *sorted_data(node_t *tree)
{
   size_t count = count_nodes(tree);
   int *data = malloc(count * sizeof(int));
   size_t index = 0;

   if (data == NULL) {
      return NULL;
   }

   inorder(tree, data, &index);

   return data;
}
```

binary_search_tree.h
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

**Explanation of my implementation:**

1. **`build_tree`**: Iterates through the input array and inserts each value one at a time using `insert_node`. It starts with a `NULL` root.

2. **`insert_node`**: Recursively finds the correct insertion point. Values `<=` the current node go left, values greater go right (matching the spec). It uses a pointer-to-pointer (`node_t **`) so it can attach the new node at the correct spot.

3. **`free_tree`**: Post-order traversal that frees both subtrees before freeing the current node, preventing dangling pointers.

4. **`sorted_data`**: First counts the total nodes (via `count_nodes`) to allocate the exact-sized array, then performs an in-order traversal (`inorder`) which visits left subtree, node, then right subtree — producing a sorted sequence for a BST.