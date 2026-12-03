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

typedef struct {
   int *data;
   size_t count;
   size_t capacity;
} result_t;

static void result_push(result_t *result, int value)
{
   if (result->count == result->capacity) {
      size_t new_capacity = (result->capacity == 0) ? 8 : result->capacity * 2;
      int *expanded = realloc(result->data, new_capacity * sizeof(int));
      if (expanded == NULL) {
         return;
      }
      result->data = expanded;
      result->capacity = new_capacity;
   }
   result->data[result->count++] = value;
}

static void inorder(node_t *tree, result_t *result)
{
   if (tree == NULL) {
      return;
   }

   inorder(tree->left, result);
   result_push(result, tree->data);
   inorder(tree->right, result);
}

int *sorted_data(node_t *tree)
{
   result_t result = {NULL, 0, 0};
   inorder(tree, &result);
   return result.data;
}
