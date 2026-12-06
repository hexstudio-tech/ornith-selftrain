Looking at this task, I need to implement an event bus with:
- Handlers stored with priority, subscription order (via `Id`), and a "once" flag
- Sorted publication (priority desc, then subscription order asc)
- Handling `Flow::Stop` (break), `Flow::Unsubscribe` (mark removal), and `Flow::Continue`
- `subscribe_once` handled via a flag that marks the handler for removal after its single call

Key design decisions:
- Use `Id` value as subscription order (never reused, monotonically increasing) → doubles as tiebreaker
- Collect removals during publish, then `retain` after the loop to avoid index invalidation
- `subscribe_once` uses an `once` flag checked after each call

```rust
pub enum Flow {
    Continue,
    Stop,
    Unsubscribe,
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Id(u64);

struct Handler<E> {
    id: Id,
    priority: i32,
    once: bool,
    handler: Box<dyn FnMut(&E) -> Flow>,
}

pub struct Bus<E> {
    handlers: Vec<Handler<E>>,
    next_id: u64,
}

impl<E> Bus<E> {
    pub fn new() -> Self {
        Bus {
            handlers: Vec::new(),
            next_id: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.handlers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.handlers.is_empty()
    }

    pub fn subscribe(&mut self, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.subscribe_with(0, handler)
    }

    pub fn subscribe_with(&mut self, priority: i32, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        let id = Id(self.next_id);
        self.next_id += 1;
        self.handlers.push(Handler {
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
        self.handlers.push(Handler {
            id,
            priority: 0,
            once: true,
            handler: Box::new(handler),
        });
        id
    }

    pub fn unsubscribe(&mut self, id: Id) -> bool {
        if let Some(pos) = self.handlers.iter().position(|h| h.id == id) {
            self.handlers.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn publish(&mut self, event: &E) -> usize {
        let mut order: Vec<usize> = (0..self.handlers.len()).collect();
        order.sort_by(|&a, &b| {
            self.handlers[b]
                .priority
                .cmp(&self.handlers[a].priority)
                .then_with(|| self.handlers[a].id.0.cmp(&self.handlers[b].id.0))
        });

        let mut called = 0usize;
        let mut to_remove: Vec<Id> = Vec::new();

        for idx in order {
            let should_remove = self.handlers[idx].once;
            let flow = self.handlers[idx].handler(event);
            called += 1;
            match flow {
                Flow::Continue => {}
                Flow::Stop => break,
                Flow::Unsubscribe => to_remove.push(self.handlers[idx].id),
            }
            if should_remove {
                to_remove.push(self.handlers[idx].id);
            }
        }

        if !to_remove.is_empty() {
            self.handlers.retain(|h| !to_remove.contains(&h.id));
        }

        called
    }
}
```

**Explanation of the implementation:**

- **Storage**: Each `Handler` stores its `id` (which also serves as the subscription-order tiebreaker since IDs are assigned monotonically and never reused), its `priority`, an `once` flag, and the boxed `FnMut` closure.
- **Ordering in `publish`**: I build an index list sorted by descending priority, then ascending `id` (subscription order) for ties.
- **Flow handling**: `Continue` moves on, `Stop` breaks out of the loop, `Unsubscribe` marks the id for removal. `subscribe_once` handlers are marked for removal via the `once` flag regardless of their return value, while still returning their own `Flow` to control subsequent handlers.
- **Safe removal**: Removals are collected during iteration and applied with `retain` afterward, avoiding index invalidation from `remove`/`swap_remove` mid-loop.
- **`unsubscribe`** returns `true` only if the id was present, and ids are never reused because `next_id` only ever increments.