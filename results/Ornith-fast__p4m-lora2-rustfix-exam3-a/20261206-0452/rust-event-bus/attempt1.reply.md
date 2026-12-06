Looking at this task, I need to implement an event bus with priority-ordered handlers, unique non-reused IDs, and support for `Flow::Continue/Stop/Unsubscribe` semantics plus one-shot handlers.

Key design decisions:
- Store handlers in a `Vec` kept sorted by `(priority desc, subscription order asc)`. Since IDs are monotonically increasing, subscription order == ID order, so I insert before the first lower-priority handler.
- Collect indices to remove during `publish` (to avoid iterator invalidation), then remove them after.
- Handle the `once` + `Unsubscribe` overlap carefully to avoid double-removal.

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
    once: bool,
    handler: Box<dyn FnMut(&E) -> Flow>,
}

pub struct Bus<E> {
    handlers: Vec<Handler<E>>,
    next_id: u64,
    _marker: std::marker::PhantomData<E>,
}

impl<E> Bus<E> {
    pub fn new() -> Self {
        Bus {
            handlers: Vec::new(),
            next_id: 0,
            _marker: std::marker::PhantomData,
        }
    }

    fn insert(&mut self, priority: i32, once: bool, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        let id = Id(self.next_id);
        self.next_id += 1;
        let entry = Handler {
            id,
            priority,
            once,
            handler: Box::new(handler),
        };
        // Keep the vector sorted by priority (descending); for equal priority,
        // earlier-subscribed (smaller id) comes first. Since ids are assigned
        // in increasing order, inserting before the first strictly-lower-priority
        // handler achieves both orderings.
        let pos = self
            .handlers
            .iter()
            .position(|h| h.priority < priority)
            .unwrap_or(self.handlers.len());
        self.handlers.insert(pos, entry);
        id
    }

    pub fn subscribe(&mut self, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.insert(0, false, handler)
    }

    pub fn subscribe_with(&mut self, priority: i32, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.insert(priority, false, handler)
    }

    pub fn subscribe_once(&mut self, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.insert(0, true, handler)
    }

    pub fn len(&self) -> usize {
        self.handlers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.handlers.is_empty()
    }

    pub fn unsubscribe(&mut self, id: Id) -> bool {
        match self.handlers.iter().position(|h| h.id == id) {
            Some(pos) => {
                self.handlers.remove(pos);
                true
            }
            None => false,
        }
    }

    pub fn publish(&mut self, event: &E) -> usize {
        let mut called = 0;
        let mut to_remove: Vec<usize> = Vec::new();

        for (i, h) in self.handlers.iter_mut().enumerate() {
            let flow = (h.handler)(event);
            called += 1;

            match flow {
                Flow::Continue => {
                    if h.once {
                        to_remove.push(i);
                    }
                }
                Flow::Stop => {
                    if h.once {
                        to_remove.push(i);
                    }
                    break;
                }
                Flow::Unsubscribe => {
                    // Pushed exactly once here (covers both plain Unsubscribe
                    // and the once+Unsubscribe case).
                    to_remove.push(i);
                }
            }
        }

        // Remove from the highest index down so earlier indices stay valid.
        to_remove.sort_by(|a, b| b.cmp(a));
        for i in to_remove {
            self.handlers.remove(i);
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