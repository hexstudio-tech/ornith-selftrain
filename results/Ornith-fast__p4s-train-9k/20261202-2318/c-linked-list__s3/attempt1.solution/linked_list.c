#include "linked_list.h"
#include <stdlib.h>

struct list_node {
   struct list_node *prev, *next;
   ll_data_t data;
};

struct list {
   struct list_node *first, *last;
};

struct list *list_create(void) {
    struct list *list = malloc(sizeof(struct list));
    list->first = NULL;
    list->last = NULL;
    return list;
}

size_t list_count(const struct list *list) {
    size_t count = 0;
    struct list_node *current = list->first;
    while (current != NULL) {
        count++;
        current = current->next;
    }
    return count;
}

void list_push(struct list *list, ll_data_t item_data) {
    struct list_node *node = malloc(sizeof(struct list_node));
    node->data = item_data;
    node->next = NULL;
    node->prev = list->last;

    if (list->last == NULL) {
        list->first = node;
        list->last = node;
    } else {
        list->last->next = node;
        list->last = node;
    }
}

ll_data_t list_pop(struct list *list) {
    struct list_node *node = list->last;
    ll_data_t data = node->data;

    list->last = node->prev;
    if (list->last != NULL) {
        list->last->next = NULL;
    } else {
        list->first = NULL;
    }

    free(node);
    return data;
}

void list_unshift(struct list *list, ll_data_t item_data) {
    struct list_node *node = malloc(sizeof(struct list_node));
    node->data = item_data;
    node->prev = NULL;
    node->next = list->first;

    if (list->first == NULL) {
        list->first = node;
        list->last = node;
    } else {
        list->first->prev = node;
        list->first = node;
    }
}

ll_data_t list_shift(struct list *list) {
    struct list_node *node = list->first;
    ll_data_t data = node->data;

    list->first = node->next;
    if (list->first != NULL) {
        list->first->prev = NULL;
    } else {
        list->last = NULL;
    }

    free(node);
    return data;
}

void list_delete(struct list *list, ll_data_t data) {
    struct list_node *current = list->first;
    while (current != NULL) {
        if (current->data == data) {
            if (current->prev != NULL) {
                current->prev->next = current->next;
            } else {
                list->first = current->next;
            }

            if (current->next != NULL) {
                current->next->prev = current->prev;
            } else {
                list->last = current->prev;
            }

            free(current);
            break;
        }
        current = current->next;
    }
}

void list_destroy(struct list *list) {
    struct list_node *current = list->first;
    while (current != NULL) {
        struct list_node *next = current->next;
        free(current);
        current = next;
    }
    free(list);
}
