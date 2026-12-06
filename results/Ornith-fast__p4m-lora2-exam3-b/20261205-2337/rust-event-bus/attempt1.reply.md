Looking at this task, I need to implement an event bus with:
- Handlers stored as `Box<dyn FnMut(&E) -> Flow + 'static>`
- Unique, non-reused `Id`s via a counter
- Priority-based ordering (highest first, then subscription order)
- Handling of `Flow::Continue/Stop/Unsubscribe` and `subscribe_once`

My design uses `Vec<Option<Handler<E>>>` so handlers can be marked for removal during publish without invalidating indices, and uses the monotonic `id` as a tiebreaker for subscription order.

src/lib.rs
```rust
pub enum Flow {
    Continue,
    Stop,
    Unsubscribe,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Id(u64);

struct Handler<E> {
    id: Id,
    priority: i32,
    handler: Box<dyn FnMut(&E) -> Flow + 'static>,
    once: bool,
}

pub struct Bus<E> {
    handlers: Vec<Option<Handler<E>>>,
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
        handler: impl FnMut(&E) -> Flow + 'static,
        once: bool,
    ) -> Id {
        let id = Id(self.next_id);
        self.next_id += 1;
        self.handlers.push(Some(Handler {
            id,
            priority,
            handler: Box::new(handler),
            once,
        }));
        id
    }

    pub fn subscribe(&mut self, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.add_handler(0, handler, false)
    }

    pub fn subscribe_with(&mut self, priority: i32, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.add_handler(priority, handler, false)
    }

    pub fn subscribe_once(&mut self, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.add_handler(0, handler, true)
    }

    pub fn len(&self) -> usize {
        self.handlers.iter().filter(|h| h.is_some()).count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn unsubscribe(&mut self, id: Id) -> bool {
        match self
            .handlers
            .iter()
            .position(|h| h.as_ref().map(|x| x.id == id).unwrap_or(false))
        {
            Some(pos) => {
                self.handlers[pos] = None;
                true
            }
            None => false,
        }
    }

    pub fn publish(&mut self, event: &E) -> usize {
        let mut indices: Vec<usize> = (0..self.handlers.len())
            .filter(|&i| self.handlers[i].is_some())
            .collect();
        indices.sort_by(|&a, &b| {
            let ha = self.handlers[a].as_ref().unwrap();
            let hb = self.handlers[b].as_ref().unwrap();
            hb.priority
                .cmp(&ha.priority)
                .then_with(|| ha.id.0.cmp(&hb.id.0))
        });

        let mut called = 0;
        for idx in indices {
            let (once, result) = {
                let handler = &mut self.handlers[idx];
                let once = handler.as_ref().unwrap().once;
                let result = (handler.as_mut().unwrap().handler)(event);
                (once, result)
            };
            called += 1;
            match result {
                Flow::Continue => {
                    if once {
                        self.handlers[idx] = None;
                    }
                }
                Flow::Stop => {
                    if once {
                        self.handlers[idx] = None;
                    }
                    break;
                }
                Flow::Unsubscribe => {
                    self.handlers[idx] = None;
                }
            }
        }
        called
    }
}
```