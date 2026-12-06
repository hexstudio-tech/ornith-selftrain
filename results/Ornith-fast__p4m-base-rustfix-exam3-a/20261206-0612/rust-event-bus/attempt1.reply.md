Looking at this task, I need to implement an event bus with priority-ordered handlers, subscription IDs that are never reused, and special flow control during publishing.

Key design decisions:
- Store handlers in a `Vec<Entry<E>>` where each entry has an `id`, `priority`, `once` flag, and a boxed `FnMut` closure.
- Use a `next_id` counter that only increments (never reused).
- During `publish`, compute a priority-sorted order (stable sort preserves subscription order for ties), call handlers, collect removals in a `HashSet<Id>`, then apply removals after the loop (avoiding borrow conflicts while calling `FnMut`).

```rust
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Stop,
    Unsubscribe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Id(u64);

struct Entry<E> {
    id: Id,
    priority: i32,
    once: bool,
    handler: Box<dyn FnMut(&E) -> Flow>,
}

pub struct Bus<E> {
    entries: Vec<Entry<E>>,
    next_id: u64,
    _marker: std::marker::PhantomData<E>,
}

impl<E> Bus<E> {
    pub fn new() -> Self {
        Bus {
            entries: Vec::new(),
            next_id: 0,
            _marker: std::marker::PhantomData,
        }
    }

    pub fn subscribe(&mut self, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.subscribe_with(0, handler)
    }

    pub fn subscribe_with(
        &mut self,
        priority: i32,
        handler: impl FnMut(&E) -> Flow + 'static,
    ) -> Id {
        let id = Id(self.next_id);
        self.next_id += 1;
        self.entries.push(Entry {
            id,
            priority,
            once: false,
            handler: Box::new(handler),
        });
        id
    }

    pub fn subscribe_once(&mut self, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        let id = Id(self.next_id);
        self.next_id += 1;
        self.entries.push(Entry {
            id,
            priority: 0,
            once: true,
            handler: Box::new(handler),
        });
        id
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn unsubscribe(&mut self, id: Id) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| e.id != id);
        self.entries.len() != before
    }

    pub fn publish(&mut self, event: &E) -> usize {
        // Order indices by priority descending; stable sort keeps subscription
        // order for equal priorities (entries are stored in subscription order).
        let mut order: Vec<usize> = (0..self.entries.len()).collect();
        order.sort_by(|&a, &b| {
            self.entries[b]
                .priority
                .cmp(&self.entries[a].priority)
        });

        let mut called = 0;
        let mut to_remove: HashSet<Id> = HashSet::new();

        for idx in order {
            let once = self.entries[idx].once;
            let id = self.entries[idx].id;
            let flow = self.entries[idx].handler(event);
            called += 1;

            if once {
                to_remove.insert(id);
            }

            match flow {
                Flow::Continue => {}
                Flow::Stop => break,
                Flow::Unsubscribe => {
                    to_remove.insert(id);
                }
            }
        }

        if !to_remove.is_empty() {
            self.entries.retain(|e| !to_remove.contains(&e.id));
        }

        called
    }
}
```