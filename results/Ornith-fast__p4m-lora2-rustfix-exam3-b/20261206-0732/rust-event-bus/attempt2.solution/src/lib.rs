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
            // Highest priority first...
            self.handlers[b]
                .priority
                .cmp(&self.handlers[a].priority)
                // ...then, for equal priority, the one subscribed first (lower id) first.
                .then_with(|| self.handlers[a].id.0.cmp(&self.handlers[b].id.0))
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
