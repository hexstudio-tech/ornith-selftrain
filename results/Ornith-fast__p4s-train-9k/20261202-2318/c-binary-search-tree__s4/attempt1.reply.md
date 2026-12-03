Looking at this task, I need to implement three functions:
- `build_tree`: insert elements into a BST (left ≤ node < right)
- `free_tree`: recursively free all nodes
- `sorted_data`: in-order traversal to get sorted data

Here's my implementation:

binary_search_tree.c
```c
#include "binary_search_tree.h"
#include <stdlib.h>

static node_t *new_node(int data)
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
      *tree = new_node(data);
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
   if (tree_data == NULL || tree_data_len == 0) {
      return NULL;
   }

   node_t *tree = NULL;
   for (size_t i = 0; i < tree_data_len; i++) {
      insert_node(&tree, tree_data[i]);
   }

   return tree;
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

static size_t tree_size(node_t *tree)
{
   if (tree == NULL) {
      return 0;
   }
   return tree_size(tree->left) + tree_size(tree->right) + 1;
}

static void inorder(node_t *tree, int *data)
{
   if (tree == NULL) {
      return;
   }

   inorder(tree->left, data);
   *data++ = tree->data;
   inorder(tree->right, data);
}

int *sorted_data(node_t *tree)
{
   size_t size = tree_size(tree);
   int *data = malloc(size * sizeof(int));
   if (data == NULL) {
      return NULL;
   }

   inorder(tree, data);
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

**Explanation of the approach:**

- **`build_tree`**: Starts with a `NULL` tree and inserts each element one at a time using `insert_node`.
- **`insert_node`**: Recursively walks the tree — if the position is empty, it creates a new node; otherwise it goes **left** when `data <= current` and **right** when `data > current`, matching the spec (left subtree ≤ current, right subtree > current).
- **`free_tree`**: Post-order recursion frees left subtree, right subtree, then the node itself, preventing dangling pointers.
- **`sorted_data`**: Computes the total node count, allocates an array, then fills it via **in-order traversal** (left → root → right), which yields the data in sorted order for a BST.