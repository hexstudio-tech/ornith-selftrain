# Task

# Event bus

Implement `Bus<E>`, which passes events of type `E` to handlers. A handler is a closure `FnMut(&E) -> Flow` that may
keep its own state; it lives as long as the bus (`'static`).

- `.subscribe(handler) -> Id` adds a handler with priority 0; `.subscribe_with(priority, handler) -> Id` with an `i32`
  priority. Ids are never reused, also after `unsubscribe`;
- `.unsubscribe(id) -> bool` (true if it was there); `.len()` and `.is_empty()` count the handlers;
- `.publish(&event) -> usize` calls the handlers from the highest priority to the lowest; with the same priority, the one
  subscribed first goes first. It returns how many handlers were called. What a handler returns decides what happens next:
  - `Flow::Continue`: go on;
  - `Flow::Stop`: the handlers after it are not called for this event;
  - `Flow::Unsubscribe`: the handler is removed, and the next handlers are called;
- `.subscribe_once(handler)` adds a handler, with priority 0, that is removed after it has been called once (its own
  return value still decides whether the next handlers are called).

`Id` is `Copy` and can be compared with `==`.


# Editable files

src/lib.rs
```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Stop,
    Unsubscribe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Id(u64);

pub struct Bus<E> {
    _todo: std::marker::PhantomData<E>,
}

impl<E> Bus<E> {
    pub fn new() -> Self {
        todo!()
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    pub fn unsubscribe(&mut self, id: Id) -> bool {
        todo!()
    }

    pub fn publish(&mut self, event: &E) -> usize {
        todo!()
    }
}
```


# Read-only files (for reference, do not edit)

Cargo.toml
```
[package]
name = "event-bus"
version = "0.1.0"
edition = "2021"
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.