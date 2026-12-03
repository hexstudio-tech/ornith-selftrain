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
