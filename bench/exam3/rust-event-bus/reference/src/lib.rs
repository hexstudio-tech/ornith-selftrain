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
    f: Box<dyn FnMut(&E) -> Flow>,
}

pub struct Bus<E> {
    handlers: Vec<Handler<E>>, // highest priority first, then by id
    next: u64,
}

impl<E> Default for Bus<E> {
    fn default() -> Self {
        Bus { handlers: Vec::new(), next: 0 }
    }
}

impl<E> Bus<E> {
    pub fn new() -> Self {
        Self::default()
    }

    fn add(&mut self, priority: i32, once: bool, f: Box<dyn FnMut(&E) -> Flow>) -> Id {
        let id = Id(self.next);
        self.next += 1;
        let at = self.handlers.iter().position(|h| h.priority < priority).unwrap_or(self.handlers.len());
        self.handlers.insert(at, Handler { id, priority, once, f });
        id
    }

    pub fn subscribe(&mut self, f: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.add(0, false, Box::new(f))
    }

    pub fn subscribe_with(&mut self, priority: i32, f: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.add(priority, false, Box::new(f))
    }

    pub fn subscribe_once(&mut self, f: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.add(0, true, Box::new(f))
    }

    pub fn unsubscribe(&mut self, id: Id) -> bool {
        let before = self.handlers.len();
        self.handlers.retain(|h| h.id != id);
        before != self.handlers.len()
    }

    pub fn len(&self) -> usize {
        self.handlers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.handlers.is_empty()
    }

    pub fn publish(&mut self, event: &E) -> usize {
        let (mut i, mut called) = (0, 0);
        while i < self.handlers.len() {
            let h = &mut self.handlers[i];
            let flow = (h.f)(event);
            called += 1;
            if flow == Flow::Unsubscribe || h.once {
                self.handlers.remove(i);
            } else {
                i += 1;
            }
            if flow == Flow::Stop {
                break;
            }
        }
        called
    }
}
