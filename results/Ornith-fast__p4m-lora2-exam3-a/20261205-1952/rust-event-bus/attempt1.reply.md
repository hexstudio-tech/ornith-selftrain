Looking at this task, I need to implement an event bus with:
- Handlers stored as `Box<dyn FnMut(&E) -> Flow>` (with `'static` bound)
- Unique, non-reused IDs (monotonic counter)
- Priority-based ordering (highest first, then subscription order for ties)
- Flow handling (Continue/Stop/Unsubscribe)
- `subscribe_once` behavior

Let me write the implementation:

src/lib.rs
```rust
use std::collections::HashMap;

pub enum Flow {
    Continue,
    Stop,
    Unsubscribe,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(u64);

struct Entry<E> {
    priority: i32,
    once: bool,
    handler: Box<dyn FnMut(&E) -> Flow>,
}

pub struct Bus<E> {
    handlers: HashMap<Id, Entry<E>>,
    next_id: u64,
}

impl<E> Bus<E> {
    pub fn new() -> Self {
        Bus {
            handlers: HashMap::new(),
            next_id: 1,
        }
    }

    pub fn subscribe(&mut self, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.subscribe_with(0, handler)
    }

    pub fn subscribe_with(&mut self, priority: i32, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        let id = Id(self.next_id);
        self.next_id += 1;
        self.handlers.insert(
            id,
            Entry {
                priority,
                once: false,
                handler: Box::new(handler),
            },
        );
        id
    }

    pub fn subscribe_once(&mut self, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        let id = Id(self.next_id);
        self.next_id += 1;
        self.handlers.insert(
            id,
            Entry {
                priority: 0,
                once: true,
                handler: Box::new(handler),
            },
        );
        id
    }

    pub fn len(&self) -> usize {
        self.handlers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.handlers.is_empty()
    }

    pub fn unsubscribe(&mut self, id: Id) -> bool {
        self.handlers.remove(&id).is_some()
    }

    pub fn publish(&mut self, event: &E) -> usize {
        let mut ids: Vec<Id> = self.handlers.keys().copied().collect();
        ids.sort_by(|&a, &b| {
            let pa = self.handlers[&a].priority;
            let pb = self.handlers[&b].priority;
            pb.cmp(&pa).then_with(|| a.cmp(&b))
        });

        let mut called = 0;
        let mut to_remove: Vec<Id> = Vec::new();
        for id in ids {
            let is_once = self.handlers[&id].once;
            let flow = self.handlers.get_mut(&id).unwrap().handler(event);
            called += 1;
            if is_once {
                to_remove.push(id);
            }
            match flow {
                Flow::Continue => {}
                Flow::Stop => break,
                Flow::Unsubscribe => to_remove.push(id),
            }
        }
        for id in to_remove {
            self.handlers.remove(&id);
        }
        called
    }
}
```

Key design decisions:

- **Storage**: `HashMap<Id, Entry<E>>` gives O(1) `unsubscribe` and insertion. Each `Entry` holds the `priority`, an `once` flag, and the boxed closure.
- **IDs**: A monotonic `next_id` counter (starting at 1) guarantees uniqueness and non-reuse even after unsubscription.
- **Ordering**: On `publish`, I sort IDs by priority descending, breaking ties by ID ascending (which equals subscription order since IDs increase monotonically).
- **Flow handling**: `Flow::Stop` breaks the loop (subsequent handlers skipped); `Flow::Unsubscribe` and `once` handlers are queued for removal. Removal happens after iteration to avoid borrow conflicts.
- **`subscribe_once`**: Checked *before* the `match` so a once-handler is always removed after being called, regardless of whether it returned `Stop` (its return value still governs whether later handlers run).
- **Borrows**: `&mut self` is required because handlers are `FnMut`. Borrows are sequenced so no aliasing conflicts arise.