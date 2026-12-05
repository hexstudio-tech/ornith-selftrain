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
