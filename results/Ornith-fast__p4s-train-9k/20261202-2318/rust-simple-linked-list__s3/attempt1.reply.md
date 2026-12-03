# Implementation

I'll implement a singly linked list using a `Node` struct that holds data and an optional pointer to the next node. The `SimpleLinkedList` tracks the head pointer and length for O(1) operations.

src/lib.rs
```rust
pub struct Node<T> {
    data: T,
    next: Option<Box<Node<T>>>,
}

pub struct SimpleLinkedList<T> {
    head: Option<Box<Node<T>>>,
    len: usize,
}

impl<T> SimpleLinkedList<T> {
    pub fn new() -> Self {
        SimpleLinkedList { head: None, len: 0 }
    }

    // You may be wondering why it's necessary to have is_empty()
    // when it can easily be determined from len().
    // It's good custom to have both because len() can be expensive for some types,
    // whereas is_empty() is almost always cheap.
    // (Also ask yourself whether len() is expensive for SimpleLinkedList)
    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn push(&mut self, element: T) {
        let new_node = Box::new(Node {
            data: element,
            next: self.head.take(),
        });
        self.head = Some(new_node);
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|mut node| {
            self.head = node.next.take();
            self.len -= 1;
            node.data
        })
    }

    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.data)
    }

    #[must_use]
    pub fn rev(mut self) -> SimpleLinkedList<T> {
        let mut new_list = SimpleLinkedList::new();
        while let Some(mut node) = self.head.take() {
            let next = std::mem::take(&mut node.next);
            new_list.push(node.data);
            self.head = next;
        }
        new_list
    }
}

impl<T> Default for SimpleLinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> FromIterator<T> for SimpleLinkedList<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut list = SimpleLinkedList::new();
        for element in iter {
            list.push(element);
        }
        list
    }
}

// In general, it would be preferable to implement IntoIterator for SimpleLinkedList<T>
// instead of implementing an explicit conversion to a vector. This is because, together,
// FromIterator and IntoIterator enable conversion between arbitrary collections.
//
// The reason this exercise's API includes an explicit conversion to Vec<T> instead
// of IntoIterator is that implementing that interface is fairly complicated, and
// demands more of the student than we expect at this point in the track.
//
// Please note that the "front" of the linked list should correspond to the "back"
// of the vector as far as the tests are concerned.

impl<T> From<SimpleLinkedList<T>> for Vec<T> {
    fn from(mut linked_list: SimpleLinkedList<T>) -> Vec<T> {
        let mut vec = Vec::new();
        while let Some(element) = linked_list.pop() {
            vec.push(element);
        }
        // Popping from the head yields elements front-to-back;
        // reverse so the front of the list ends up at the back of the vector.
        vec.reverse();
        vec
    }
}
```

## Explanation

- **`Node<T>`**: Each node stores a value (`data`) and an `Option<Box<Node<T>>>` pointing to the next node. `Option` lets us represent the end of the list with `None`.

- **`SimpleLinkedList<T>`**: Holds `head` (the first node) and `len` (tracked incrementally so `len()` is O(1)).

- **`push`**: Creates a new node whose `next` is the current head, then updates the head — O(1) stack-style insertion.

- **`pop`**: Takes the head node, reassigns the head to its `next`, decrements length, and returns the data — O(1).

- **`peek`**: Returns a reference to the head's data without removing it.

- **`rev`**: Consumes `self` and rebuilds the list by repeatedly moving nodes off the source head and pushing them onto a fresh list, effectively reversing the order.

- **`FromIterator`**: Pushes each element from the iterator in order.

- **`From<SimpleLinkedList> for Vec`**: Pops elements (front-to-back) into a `Vec`, then reverses so the list's front maps to the vector's back, as the tests expect.