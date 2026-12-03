Here's the complete implementation of the doubly linked list for the train route exercise:

linked_list.c
```c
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
```

linked_list.h
```c
#ifndef LINKED_LIST_H
#define LINKED_LIST_H

#include <stddef.h>

typedef int ll_data_t;
struct list;

// constructs a new (empty) list
struct list *list_create(void);

// counts the items on a list
size_t list_count(const struct list *list);

// inserts item at back of a list
void list_push(struct list *list, ll_data_t item_data);

// removes item from back of a list
ll_data_t list_pop(struct list *list);

// inserts item at front of a list
void list_unshift(struct list *list, ll_data_t item_data);

// removes item from front of a list
ll_data_t list_shift(struct list *list);

// deletes a node that holds the matching data
void list_delete(struct list *list, ll_data_t data);

// destroys an entire list
// list will be a dangling pointer after calling this method on it
void list_destroy(struct list *list);

#endif
```

Key implementation details:
- **`list_create`** initializes an empty list with both `first` and `last` set to `NULL`.
- **`list_push`/`list_pop`** manage the tail (`last`) of the list, updating both forward and backward pointers.
- **`list_unshift`/`list_shift`** manage the head (`first`) of the list.
- **`list_delete`** traverses to find the matching node, then relinks its neighbors (handling edge cases where the node is the first or last).
- **`list_count`** walks the list counting nodes via `next` pointers.
- **`list_destroy`** frees every node in a single pass, then frees the list struct itself.