Looking at this task, I need to implement an event bus with:
- Handlers stored as `Box<dyn FnMut(&E) -> Flow>` with priority, id, and a "once" flag
- Monotonically increasing ids (never reused)
- Publish that sorts by priority desc, then subscription order (id asc)
- Handling of `Flow::Stop` (break), `Flow::Unsubscribe` (remove + continue), and once-handlers (remove after call)

Let me write the implementation:

src/lib.rs
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Stop,
    Unsubscribe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Id(u64);

struct Handler<E> {
    id: Id,
    priority: i32,
    is_once: bool,
    func: Box<dyn FnMut(&E) -> Flow + 'static>,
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

    fn add_handler(
        &mut self,
        priority: i32,
        is_once: bool,
        handler: impl FnMut(&E) -> Flow + 'static,
    ) -> Id {
        let id = Id(self.next_id);
        self.next_id += 1;
        self.handlers.push(Handler {
            id,
            priority,
            is_once,
            func: Box::new(handler),
        });
        id
    }

    pub fn subscribe(&mut self, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.add_handler(0, false, handler)
    }

    pub fn subscribe_with(&mut self, priority: i32, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.add_handler(priority, false, handler)
    }

    pub fn subscribe_once(&mut self, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.add_handler(0, true, handler)
    }

    pub fn len(&self) -> usize {
        self.handlers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.handlers.is_empty()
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
        let n = self.handlers.len();
        let mut indices: Vec<usize> = (0..n).collect();
        indices.sort_by(|&a, &b| {
            self.handlers[b]
                .priority
                .cmp(&self.handlers[a].priority)
                .then_with(|| self.handlers[b].id.0.cmp(&self.handlers[a].id.0))
        });

        let mut called = 0;
        let mut removed = vec![false; n];

        for &idx in &indices {
            let flow = (self.handlers[idx].func)(event);
            called += 1;

            if flow == Flow::Stop {
                break;
            }
            if flow == Flow::Unsubscribe || self.handlers[idx].is_once {
                removed[idx] = true;
            }
        }

        // Remove from highest index to lowest so lower indices stay valid.
        for idx in (0..n).rev() {
            if removed[idx] {
                self.handlers.remove(idx);
            }
        }

        called
    }
}

impl<E> Default for Bus<E> {
    fn default() -> Self {
        Self::new()
    }
}
```

Key design decisions:
- **Id uniqueness**: `next_id` only ever increments, so ids are never reused even after `unsubscribe`.
- **Ordering**: During `publish`, I sort handler indices by priority descending, breaking ties by id ascending (which equals subscription order since ids are monotonic).
- **Flow handling**: `Stop` breaks the loop immediately; `Unsubscribe` and once-handlers get flagged for removal but the loop continues; the return value still controls flow.
- **Safe removal**: I use a `removed` boolean mask and delete from highest index to lowest, avoiding index-shifting bugs.
- **Counting**: `called` increments for every handler whose closure actually runs, matching the spec.