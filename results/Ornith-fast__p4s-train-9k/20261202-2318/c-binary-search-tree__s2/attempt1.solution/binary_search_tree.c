#include "binary_search_tree.h"
#include <stdlib.h>

node_t *build_tree(int *tree_data, size_t tree_data_len) {
    if (tree_data == NULL || tree_data_len == 0) {
        return NULL;
    }

    node_t *root = malloc(sizeof(node_t));
    root->data = tree_data[0];
    root->left = NULL;
    root->right = NULL;

    for (size_t i = 1; i < tree_data_len; i++) {
        node_t *new_node = malloc(sizeof(node_t));
        new_node->data = tree_data[i];
        new_node->left = NULL;
        new_node->right = NULL;

        node_t *current = root;
        while (1) {
            if (new_node->data <= current->data) {
                if (current->left == NULL) {
                    current->left = new_node;
                    break;
                }
                current = current->left;
            } else {
                if (current->right == NULL) {
                    current->right = new_node;
                    break;
                }
                current = current->right;
            }
        }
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

static size_t count_nodes(node_t *tree) {
    if (tree == NULL) {
        return 0;
    }
    return 1 + count_nodes(tree->left) + count_nodes(tree->right);
}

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
