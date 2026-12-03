use std::ptr;

// this module adds some functionality based on the required implementations
// here like: `LinkedList::pop_back` or `Clone for LinkedList<T>`
// You are free to use anything in it, but it's mainly for the test framework.
mod pre_implemented;

/// The internal node of the doubly linked list.
///
/// Each node owns its `data` and holds raw pointers to its neighbours.
/// The pointers are `Option<NonNull<...>>` so that an empty neighbour is
/// represented by `None` and never a dangling pointer.
struct Node<T> {
    data: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
}

pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    curr: Option<NonNull<Node<T>>>,
}

pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    len: usize,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: None,
            len: 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// Return a cursor positioned on the front element
    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            curr: self.head,
        }
    }

    /// Return a cursor positioned on the back element
    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        Cursor {
            list: self,
            curr: self.tail,
        }
    }

    /// Return an iterator that moves from front to back
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head,
            len: self.len,
        }
    }
}

// The cursor is expected to act as if it is at the position of an element
// and it also has to work with and be able to insert into an empty list.
impl<T> Cursor<'_, T> {
    /// Take a mutable reference to the current element
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.curr.map(|curr| unsafe {
            // SAFETY: `curr` was obtained from the list itself (its head/tail,
            // or a `next`/`prev`/`insert` on the same list). It therefore always
            // points to a live, correctly-aligned node owned by the list.
            &mut (*curr.as_ptr()).data
        })
    }

    /// Move one position forward (towards the back) and
    /// return a reference to the new position
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        // Just read the forward link; we do not `take()` it because that would
        // destroy the list structure. Moving is a non-destructive operation.
        self.curr = self.curr.and_then(|curr| unsafe { (*curr.as_ptr()).next });
        self.peek_mut()
    }

    /// Move one position backward (towards the front) and
    /// return a reference to the new position
    pub fn prev(&mut self) -> Option<&mut T> {
        self.curr = self.curr.and_then(|curr| unsafe { (*curr.as_ptr()).prev });
        self.peek_mut()
    }

    /// Remove and return the element at the current position and move the cursor
    /// to the neighboring element that's closest to the back. This can be
    /// either the next or previous position.
    pub fn take(&mut self) -> Option<T> {
        let node = self.curr.take()?;
        unsafe {
            // SAFETY: `node` is a live node belonging to the list.
            let node_ptr = node.as_ptr();
            let prev = (*node_ptr).prev;
            let next = (*node_ptr).next;

            // Relink the neighbours so the node becomes unreachable.
            if let Some(prev) = prev {
                // SAFETY: `prev` is a live node in the same list.
                (*prev.as_ptr()).next = next;
            } else {
                // We were the head, so the node after us becomes the new head.
                self.list.head = next;
            }

            if let Some(next) = next {
                // SAFETY: `next` is a live node in the same list.
                (*next.as_ptr()).prev = prev;
            } else {
                // We were the tail, so the node before us becomes the new tail.
                self.list.tail = prev;
            }

            // Extract the data, then drop the node's remaining fields, and finally
            // deallocate the memory. We cannot simply `Box::from_raw` and move
            // `data` out of it because `Box<Node<T>>` implements `Drop`, which
            // forbids partial moves. Instead we read the data out, manually drop
            // the (non-owning) neighbour pointers, and free the box.
            let data = ptr::read(&(*node_ptr).data);

            // The neighbour pointers don't own anything, but we drop them for
            // generality before freeing the memory.
            let node = Box::from_raw(node_ptr);
            // Prevent `node` from dropping `data` (already moved) — swap it out.
            // We use ManuallyDrop to avoid dropping `data` again.
            let mut node = std::mem::ManuallyDrop::new(node);
            let _ = std::mem::replace(&mut (*node).prev, None);
            let _ = std::mem::replace(&mut (*node).next, None);
            drop(std::mem::replace(&mut (*node).data, /* need a placeholder */ ...));

            self.list.len -= 1;
            self.curr = next.or(prev);

            Some(data)
        }
    }
    ...
