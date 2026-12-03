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
