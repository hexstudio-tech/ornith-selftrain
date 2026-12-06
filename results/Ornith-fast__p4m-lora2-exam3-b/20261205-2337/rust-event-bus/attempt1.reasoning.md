Let me analyze this task carefully.

I need to implement an event bus in Rust. Let me understand the requirements:

1. `Bus<E>` passes events of type `E` to handlers.
2. A handler is a closure `FnMut(&E) -> Flow` that may keep its own state; it lives as long as the bus (`'static`).

Methods:
- `.subscribe(handler) -> Id` adds a handler with priority 0; `.subscribe_with(priority, handler) -> Id` with an `i32` priority. Ids are never reused, also after `unsubscribe`;
- `.unsubscribe(id) -> bool` (true if it was there); `.len()` and `.is_empty()` count the handlers;
- `.publish(&event) -> usize` calls the handlers from the highest priority to the lowest; with the same priority, the one subscribed first goes first. It returns how many handlers were called. What a handler returns decides what happens next:
  - `Flow::Continue`: go on;
  - `Flow::Stop`: the handlers after it are not called for this event;
  - `Flow::Unsubscribe`: the handler is removed, and the next handlers are called;
- `.subscribe_once(handler)` adds a handler, with priority 0, that is removed after it has been called once (its own return value still decides whether the next handlers are called).

`Id` is `Copy` and can be compared with `==`.

Let me think about the design.

The handler is `FnMut(&E) -> Flow`. It needs to be `'static` and stored in the bus. So I'll use `Box<dyn FnMut(&E) -> Flow + 'static>`.

For `Id`, it's `Copy` and compared with `==`. I'll use a `u64` counter that increments.

Let me think about the storage. I need to store handlers with their priority and subscription order. When publishing, I need to call them in order of highest priority first, and for same priority, subscription order first.

One approach: store handlers in a `Vec` with their priority and a sequence number. When publishing, sort by priority (descending) and sequence number (ascending), then call.

But wait, there's a subtlety. When a handler returns `Flow::Unsubscribe`, it's removed. When a handler is removed during iteration, I need to be careful.

Also, `subscribe_once` removes the handler after it's called once.

Let me think about how to handle the removal during publish. Since I'm iterating over a sorted list, I can collect the handlers to call, then process them, removing those that need removal.

Actually, let me think about the ordering more carefully. The handlers need to be called from highest priority to lowest, and for same priority, subscription order first. So I need a stable sort by priority descending.

Let me design:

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
    order: u64, // subscription order for stable ordering
    handler: Box<dyn FnMut(&E) -> Flow + 'static>,
    once: bool,
}

pub struct Bus<E> {
    handlers: Vec<Handler<E>>,
    next_id: u64,
    _marker: std::marker::PhantomData<E>,
}
```

Wait, but there's a lifetime issue. The handler is `Box<dyn FnMut(&E) -> Flow + 'static>`. The `&E` reference is passed at publish time, so it doesn't need to be tied to the bus's lifetime. Good.

Actually, since `E` is a type parameter of the struct, and the handler is `Box<dyn FnMut(&E) -> Flow + 'static>`, the `'static` refers to the handler not borrowing from anything. The `&E` is a parameter to the closure call. This should work.

Let me think about `subscribe`:

```rust
pub fn subscribe(&mut self, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
    self.subscribe_with(0, handler)
}

pub fn subscribe_with(&mut self, priority: i32, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
    let id = Id(self.next_id);
    self.next_id += 1;
    let order = self.next_id; // or use a separate counter
    self.handlers.push(Handler {
        id,
        priority,
        order,
        handler: Box::new(handler),
        once: false,
    });
    id
}
```

Hmm, I need a separate order counter or I can just use the id as the order since ids are assigned in increasing order and never reused. Actually, the id is monotonically increasing, so I can use the id value as the order for stable sorting. That's convenient.

Wait, but ids are u64 and priorities are i32. For sorting, I want highest priority first, then lowest id first (since lower id = subscribed earlier). So I sort by `(-priority, id)`.

Let me use the id as the order. Since ids are assigned in increasing order, a lower id means subscribed earlier. 

Now for `publish`:

```rust
pub fn publish(&mut self, event: &E) -> usize {
    // Collect handlers sorted by priority desc, then id asc
    let mut indices: Vec<usize> = (0..self.handlers.len()).collect();
    indices.sort_by(|&a, &b| {
        let ha = &self.handlers[a];
        let hb = &self.handlers[b];
        hb.priority.cmp(&ha.priority).then(ha.id.0.cmp(&hb.id.0))
    });
    
    let mut called = 0;
    let mut to_remove: Vec<usize> = Vec::new();
    for idx in indices {
        // Check if handler was already removed
        if self.handlers[idx].id.0 == 0 && /* sentinel */ {
            continue;
        }
        let result = self.handlers[idx].handler(event);
        called += 1;
        match result {
            Flow::Continue => {}
            Flow::Stop => break,
            Flow::Unsubscribe => to_remove.push(idx),
        }
    }
    // Remove handlers
    for idx in to_remove {
        self.handlers[idx] = /* removed marker */;
    }
    called
}
```

Hmm, the removal during iteration is tricky because I'm using indices into `self.handlers`. Let me think.

Actually, a cleaner approach: collect the handlers to call (by index), then iterate. When a handler needs removal, mark it. But since I'm iterating by index and the Vec doesn't change size during iteration (I just mark), the indices remain valid.

But there's a subtlety: if a handler is removed, does it affect the "next handlers"? No, because I've already computed the order. The removal just means it won't be called again in the future.

Wait, but there's another subtlety. When I mark a handler for removal by setting it to a sentinel, I need to make sure I don't call it. Let me use an option or a flag.

Actually, let me reconsider. Let me collect the sorted indices first. Then iterate through them. For each index, check if it's still valid (not removed). Call the handler. Based on the result, either break (Stop) or mark for removal (Unsubscribe) or continue.

But wait, once I mark for removal, I should not call it again. But since each index appears once in the sorted list, I won't call it again. However, I need to make sure the removal doesn't break iteration. Since I'm just marking (not removing from Vec), iteration is fine.

Let me use a `Vec<Option<Handler<E>>>` so I can set removed handlers to `None`.

Actually, let me reconsider the whole approach. Let me think about whether marking as None during iteration causes issues.

```rust
pub fn publish(&mut self, event: &E) -> usize {
    let mut indices: Vec<usize> = (0..self.handlers.len()).collect();
    indices.sort_by(|&a, &b| {
        let ha = &self.handlers[a];
        let hb = &self.handlers[b];
        hb.priority.cmp(&ha.priority).then(ha.id.0.cmp(&hb.id.0))
    });
    
    let mut called = 0;
    for idx in indices {
        let handler = &mut self.handlers[idx];
        let result = (handler.handler)(event);
        called += 1;
        match result {
            Flow::Continue => {}
            Flow::Stop => break,
            Flow::Unsubscribe => {
                self.handlers[idx] = None;
            }
        }
    }
    // Clean up None entries
    self.handlers.retain(|h| h.is_some());
    called
}
```

Wait, but there's a borrow issue. `handler` borrows `self.handlers` mutably, and then I do `self.handlers[idx] = None` which is another mutable borrow. Let me restructure.

```rust
pub fn publish(&mut self, event: &E) -> usize {
    let mut indices: Vec<usize> = (0..self.handlers.len()).collect();
    indices.sort_by(|&a, &b| {
        let ha = &self.handlers[a];
        let hb = &self.handlers[b];
        hb.priority.cmp(&ha.priority).then(ha.id.0.cmp(&hb.id.0))
    });
    
    let mut called = 0;
    for idx in indices {
        let handler = &mut self.handlers[idx];
        let result = (handler.handler)(event);
        called += 1;
        match result {
            Flow::Continue => {}
            Flow::Stop => break,
            Flow::Unsubscribe => {
                drop(handler);
                self.handlers[idx] = None;
            }
        }
    }
    self.handlers.retain(|h| h.is_some());
    called
}
```

Hmm, the `drop(handler)` might not be necessary if I restructure. Let me think about the borrow checker.

`let handler = &mut self.handlers[idx];` borrows `self.handlers` mutably.
`(handler.handler)(event)` calls the closure, which borrows `handler.handler`.
Then `self.handlers[idx] = None;` tries to borrow `self.handlers` mutably again while `handler` is still alive.

I need to end the borrow of `handler` before the assignment. Let me use a block:

```rust
for idx in indices {
    let result = {
        let handler = &mut self.handlers[idx];
        (handler.handler)(event)
    };
    called += 1;
    match result {
        Flow::Continue => {}
        Flow::Stop => break,
        Flow::Unsubscribe => {
            self.handlers[idx] = None;
        }
    }
}
```

This should work because the borrow of `handler` ends at the end of the inner block.

Now, there's a question about whether `retain` is the right approach. After publish, I remove all `None` entries. But `retain` changes the indices... but I've already finished iterating, so it's fine.

Wait, but there's a subtle issue with `subscribe_once`. The `subscribe_once` handler is removed after it's called once. So during publish, when the handler is called, I need to mark it for removal regardless of the Flow return value.

Let me handle that. I'll add an `once` flag to the Handler. When calling a once handler, after it's called, mark it for removal.

```rust
for idx in indices {
    let handler = &mut self.handlers[idx];
    let once = handler.once;
    let result = (handler.handler)(event);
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
```

Hmm wait, but the borrow issue again. Let me restructure:

```rust
for idx in indices {
    let (once, result) = {
        let handler = &mut self.handlers[idx];
        (handler.handler)(event)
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
```

Wait, I need to capture `once` before the borrow ends. Let me capture both `once` and `result` in the block.

Actually, `once` is a `bool` which is `Copy`, so I can read it. And `result` is the return value. Let me capture both.

```rust
for idx in indices {
    let (once, result) = {
        let handler = &mut self.handlers[idx];
        (handler.handler)(event)
    };
    ...
}
```

This works because `once` is copied out and `result` is returned.

Now let me reconsider. There's a subtlety with the ordering and removal. When a handler returns `Flow::Unsubscribe`, it's removed and the next handlers are called. The "next handlers" are determined by the sorted order. Since I've already sorted, the iteration continues to the next index. Good.

But wait, there's a question: does removing a handler affect the count of "called"? No, because I only count handlers that are actually called. A handler that returns Unsubscribe is called (counted), then removed.

Let me also think about the `len` and `is_empty`. They count the handlers. After publish removes some, the count should reflect that. Since I use `retain` to remove None entries, `len` should return `self.handlers.len()` which only counts Some entries. Good.

Actually wait, let me reconsider whether to use `retain` or to keep None entries. If I keep None entries, then `len` would need to count only Some. Let me just use `retain` to clean up, so `len` is just `self.handlers.len()`.

Hmm, but actually there might be a performance concern with `retain` creating a new vec each time. But for correctness, it's fine. Let me keep it simple.

Actually, let me reconsider. Maybe I shouldn't use None entries at all. Let me think of an alternative.

Alternative: collect the indices to remove, then after iteration, remove them. But removing from a Vec by index is O(n) each. With `retain`, it's O(n) once. Let me use `retain`.

Actually, let me reconsider the whole design. Maybe I should store handlers in a way that makes removal easy. But the current approach is fine.

Let me reconsider the ordering. I sort indices by priority desc, then id asc. This gives the correct order. But sorting on every publish is O(n log n). For simplicity, that's fine.

Actually, I could maintain a sorted structure, but let me keep it simple with sorting on publish.

Wait, there's a subtle issue. The `id` is used for tie-breaking. Since ids are assigned in increasing order and never reused, a lower id means subscribed earlier. So for same priority, lower id goes first. That's correct.

Let me now write the full implementation.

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

    pub fn subscribe(&mut self, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.subscribe_with(0, handler)
    }

    pub fn subscribe_with(&mut self, priority: i32, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        let id = Id(self.next_id);
        self.next_id += 1;
        self.handlers.push(Some(Handler {
            id,
            priority,
            handler: Box::new(handler),
            once: false,
        }));
        id
    }

    pub fn subscribe_once(&mut self, handler: impl FnMut(&E) -> Flow + 'static) -> Id {
        self.subscribe_with(0, handler)
    }
    
    // Hmm, subscribe_once needs to mark the handler as once. Let me add a parameter.
}
```

Wait, `subscribe_once` needs to set `once: true`. Let me refactor `subscribe_with` to take an `once` parameter, or add a separate method.

Let me refactor:

```rust
fn add_handler(&mut self, priority: i32, handler: impl FnMut(&E) -> Flow + 'static, once: bool) -> Id {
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
```

Now `len` and `is_empty`:

```rust
pub fn len(&self) -> usize {
    self.handlers.iter().filter(|h| h.is_some()).count()
}

pub fn is_empty(&self) -> bool {
    self.len() == 0
}
```

Or since I use `retain` to clean up, `len` could just be `self.handlers.len()`. But if I don't clean up immediately, there might be None entries. Let me use the filter approach to be safe, or clean up. Actually, let me clean up in publish and unsubscribe, so `len` is just `self.handlers.len()`. Hmm, but `unsubscribe` removes one handler. Let me think.

Actually, let me just use the filter approach for `len` to be safe. It's O(n) but correct.

Wait, actually, let me reconsider. If I use `retain` in publish to clean up, then after publish there are no None entries. But `unsubscribe` might leave None entries. Let me handle unsubscribe carefully.

For `unsubscribe`:

```rust
pub fn unsubscribe(&mut self, id: Id) -> bool {
    if let Some(pos) = self.handlers.iter().position(|h| h.as_ref().map(|x| x.id == id).unwrap_or(false)) {
        self.handlers[pos] = None;
        true
    } else {
        false
    }
}
```

This leaves a None entry. So `len` should count only Some entries. Let me use the filter approach.

Actually, to keep it clean, let me just use the filter approach for `len`:

```rust
pub fn len(&self) -> usize {
    self.handlers.iter().filter(|h| h.is_some()).count()
}
```

This is correct regardless of None entries.

Now `publish`:

```rust
pub fn publish(&mut self, event: &E) -> usize {
    let mut indices: Vec<usize> = (0..self.handlers.len()).collect();
    indices.sort_by(|&a, &b| {
        let ha = self.handlers[a].as_ref().unwrap();
        let hb = self.handlers[b].as_ref().unwrap();
        hb.priority.cmp(&ha.priority).then(ha.id.0.cmp(&hb.id.0))
    });
    
    let mut called = 0;
    for idx in indices {
        let (once, result) = {
            let handler = &mut self.handlers[idx];
            let once = handler.as_ref().unwrap().once;
            (handler.as_mut().unwrap().handler)(event)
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
```

Wait, there's a borrow issue. `handler` borrows `self.handlers` mutably. Then `self.handlers[idx] = None;` borrows it again. Let me check.

In the inner block:
```rust
let handler = &mut self.handlers[idx];
let once = handler.as_ref().unwrap().once;
(handler.as_mut().unwrap().handler)(event)
```

`handler` is a `&mut Option<Handler<E>>`. `handler.as_ref()` gives `Option<&Handler<E>>`, `.unwrap()` gives `&Handler<E>`, `.once` is copied. `handler.as_mut()` gives `Option<&mut Handler<E>>`, `.unwrap()` gives `&mut Handler<E>`, `.handler` is `&mut Box<dyn FnMut...>`. Calling it.

The block ends, so `handler` borrow ends. Then `self.handlers[idx] = None;` is fine.

Actually wait, I need to double check the borrow. `let handler = &mut self.handlers[idx];` — this is a mutable borrow of `self.handlers[idx]`, which is a place within `self.handlers`. The borrow lives for the block. After the block, it's dropped. So the assignment after the block is fine.

Let me reconsider. Actually, `&mut self.handlers[idx]` borrows the whole `self.handlers` (well, the element). The borrow checker should be fine as long as the borrow ends before the next use.

Let me simplify by extracting the handler call:

```rust
for idx in indices {
    let handler = &mut self.handlers[idx];
    let once = handler.as_ref().unwrap().once;
    let result = handler.as_mut().unwrap().handler(event);
    drop(handler); // ensure borrow ends
    called += 1;
    match result {
        ...
    }
}
```

Hmm, `drop(handler)` might not be needed with NLL (non-lexical lifetimes). Let me test mentally. With NLL, the borrow of `handler` ends after the last use, which is `handler.as_mut().unwrap().handler(event)`. So after that line, the borrow ends. Then `self.handlers[idx] = None;` is fine.

Actually, let me just use the block approach to be safe:

```rust
for idx in indices {
    let (once, result) = {
        let handler = &mut self.handlers[idx];
        (handler.as_mut().unwrap().handler)(event)
    };
    called += 1;
    match result {
        Flow::Continue => {
            if once {
                self.handlers[idx] = None;
            }
        }
        ...
    }
}
```

Wait, I need `once` too. Let me capture it:

```rust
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
```

This should work. The inner block borrows `self.handlers` mutably, and the borrow ends at the block's end. Then the assignment is fine.

Now, there's a subtle issue with the sort. I use `self.handlers[a].as_ref().unwrap()`. Since all entries are Some (I filter None in len, but during publish there might be None entries from previous unsubscribes). Wait, could there be None entries? Yes, if a previous unsubscribe left a None. So `self.handlers[a]` could be None, and `.unwrap()` would panic.

Let me handle that. I should skip None entries in the sort, or filter them out first. Let me filter out None entries first:

```rust
pub fn publish(&mut self, event: &E) -> usize {
    // Collect valid indices
    let mut indices: Vec<usize> = (0..self.handlers.len()).filter(|&i| self.handlers[i].is_some()).collect();
    indices.sort_by(|&a, &b| {
        let ha = self.handlers[a].as_ref().unwrap();
        let hb = self.handlers[b].as_ref().unwrap();
        hb.priority.cmp(&ha.priority).then(ha.id.0.cmp(&hb.id.0))
    });
    ...
}
```

Since I filter to only Some entries, the unwrap is safe.

Actually, to avoid the unwrap, let me restructure. But unwrap is fine since I've filtered.

Hmm, let me reconsider. Actually, maybe I should just clean up None entries periodically. But the filter approach in publish handles it.

Wait, actually there's still a subtle issue. After publish, there might be None entries (from Unsubscribe and subscribe_once). These None entries remain in the Vec. Next publish filters them out. That's fine.

But `len` counts only Some entries (with the filter). Good.

Let me also reconsider: should I clean up None entries after publish to keep the Vec compact? It's not necessary for correctness. Let me leave it.

Actually, let me reconsider the design once more. Using `Vec<Option<Handler<E>>>` is a bit awkward. An alternative is to keep a separate "removed" set or to use `retain`. But the Option approach is fine.

Hmm, wait. Let me reconsider whether I even need the Option. What if I remove handlers immediately? The problem is that removing during iteration invalidates indices. 

Alternative approach: Instead of sorting indices and iterating, I could:
1. Create a sorted list of (index, handler) references.
2. Iterate through them, collecting results.
3. After iteration, remove the ones that need removal.

But removing by index from a Vec is O(n). With multiple removals, it's O(n^2). Using Option + retain is O(n).

Actually, let me just use the Option approach. It's clean enough.

Let me reconsider the sort stability. `sort_by` is stable, but I'm providing a total order (priority desc, then id asc), so stability doesn't matter. Good.

Wait, ids are unique, so `ha.id.0.cmp(&hb.id.0)` never returns Equal for different handlers. So it's a total order. Good.

Let me now also think about the `Id` type. It should be `Copy` and comparable with `==`. I derive `Clone, Copy, PartialEq, Eq`. Good.

Let me also add `Default` for `Bus` maybe? The task doesn't require it, but it's nice. Let me not add it unless needed. Actually, let me add `#[derive(Default)]` — wait, `Box<dyn FnMut>` doesn't derive Default, but the Vec and u64 do. Actually, `Bus` has `handlers: Vec<...>` and `next_id: u64`, both of which are Default. So I can derive Default. But the task doesn't require it. Let me add it for convenience. Actually, let me not over-engineer. Let me just implement what's asked.

Hmm, but wait. Let me reconsider the lifetime of the handler. The handler is `Box<dyn FnMut(&E) -> Flow + 'static>`. The `'static` means the handler doesn't borrow any non-'static data. But the closure might capture references to local variables. If someone tries to subscribe a closure that borrows a local, it won't compile. That's the intended behavior per the task ("it lives as long as the bus (`'static`)").

Now, the `&E` in the closure signature is a parameter, not a bound lifetime. So `Box<dyn FnMut(&E) -> Flow + 'static>` is correct. The `E` is the type parameter of the bus.

Let me double check: `impl FnMut(&E) -> Flow + 'static`. This is a trait object that can be called with a `&E` reference and returns a `Flow`. The `'static` bound means the box doesn't borrow anything. Good.

Let me write the final implementation.

Actually, wait. Let me reconsider the `subscribe` signature. The task says `.subscribe(handler)`. The handler is `FnMut(&E) -> Flow`. So `subscribe(&mut self, handler: impl FnMut(&E) -> Flow + 'static) -> Id`. Good.

Let me also reconsider: should the methods take `&mut self`? Yes, because they modify the handlers. `subscribe`, `unsubscribe`, `publish` all take `&mut self`. `len`, `is_empty` take `&self`. Good.

Let me finalize.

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

    fn add_handler(&mut self, priority: i32, handler: impl FnMut(&E) -> Flow + 'static, once: bool) -> Id {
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
        match self.handlers.iter().position(|h| h.as_ref().map(|x| x.id == id).unwrap_or(false)) {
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
            hb.priority.cmp(&ha.priority).then(ha.id.0.cmp(&hb.id.0))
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

Wait, I need to double-check the borrow in the inner block. Let me trace through:

```rust
let (once, result) = {
    let handler = &mut self.handlers[idx];
    let once = handler.as_ref().unwrap().once;
    let result = (handler.as_mut().unwrap().handler)(event);
    (once, result)
};
```

`handler` is `&mut Option<Handler<E>>`.
`handler.as_ref()` returns `Option<&Handler<E>>`. `.unwrap()` returns `&Handler<E>`. `.once` is `bool` (Copy). So `once` is a `bool`.
`handler.as_mut()` returns `Option<&mut Handler<E>>`. `.unwrap()` returns `&mut Handler<E>`. `.handler` is `&mut Box<dyn FnMut(&E) -> Flow + 'static>`. Calling `(handler.as_mut().unwrap().handler)(event)` calls the closure. Returns `Flow`.

The block returns `(once, result)` which is `(bool, Flow)`. The borrow of `handler` ends at the block's end.

Then `self.handlers[idx] = None;` — this is a mutable borrow of `self.handlers`, but the previous borrow has ended. Good.

This should compile.

Hmm, wait. There's a subtle issue. `handler.as_ref().unwrap().once` — this borrows `handler` immutably. Then `handler.as_mut().unwrap().handler` borrows `handler` mutably. These are sequential, so no conflict. Good.

Let me reconsider the sort closure. `indices.sort_by(|&a, &b| {...})`. Inside, `self.handlers[a].as_ref().unwrap()`. This borrows `self.handlers` immutably. The closure captures `self` by reference. Since `sort_by` takes `&mut self` (the closure), and I'm borrowing `self.handlers` immutably inside... wait, `sort_by` takes `&mut self` on the slice, not on `self`. Let me re-check.

`indices.sort_by(...)` — `indices` is a `Vec<usize>`, and `sort_by` takes `&mut self` on the Vec. The closure captures `self` (the Bus) by reference. So the closure borrows `self.handlers` immutably. Meanwhile, `indices` is a separate Vec. So there's no conflict. Good.

Actually wait, the closure captures `self` which is `&mut Bus<E>` (since `publish` takes `&mut self`). And inside the closure, I access `self.handlers[a]` immutably. That's fine because the closure only needs an immutable borrow of `self.handlers` for sorting. But `self` is `&mut Bus<E>`, and I'm doing an immutable access. That's allowed (reborrow as immutable). Good.

Hmm, actually, let me reconsider. `sort_by`'s comparator is `FnMut(&T, &T) -> Ordering`. It captures `self` by shared reference. Since we only read `self.handlers`, it's a shared borrow. But `self` is `&mut Bus<E>`. Reborrowing `&mut` as `&` for the duration of the closure is fine. Good.

Let me also double check: after sorting, I iterate and mutate `self.handlers`. That's fine.

Now, let me reconsider a potential issue with `subscribe_once` and the return value. The task says: "`.subscribe_once(handler)` adds a handler, with priority 0, that is removed after it has been called once (its own return value still decides whether the next handlers are called)."

So the once handler is removed after being called, regardless of its return value. My implementation handles this: in all three match arms (Continue, Stop, Unsubscribe), if `once`, I set `self.handlers[idx] = None`. Good.

Wait, but there's a subtle case. What if the once handler returns `Flow::Stop`? Then it's removed, and the iteration breaks. The next handlers are not called. That's correct per the spec.

What if the once handler returns `Flow::Unsubscribe`? Then it's removed (which is the same as the Unsubscribe behavior), and iteration continues. Correct.

OK, I think the implementation is correct. Let me also reconsider the `len` after unsubscribe. `unsubscribe` sets an entry to None. `len` filters None. So `len` correctly counts. Good.

Let me reconsider whether there are any edge cases with the ordering. The task says "calls the handlers from the highest priority to the lowest; with the same priority, the one subscribed first goes first." My sort: `hb.priority.cmp(&ha.priority)` gives highest priority first (descending). Then `.then(ha.id.0.cmp(&hb.id.0))` gives lowest id first (ascending), which is subscribed first. Good.

Let me reconsider the return value of `publish`: "It returns how many handlers were called." My `called` counter increments for each handler actually called. Good.

Now, let me reconsider: when a handler returns `Flow::Stop`, the handlers after it are not called. So I break. The `called` count includes the handler that returned Stop but not the ones after. Good.

Let me reconsider: when a handler returns `Flow::Unsubscribe`, it's removed and the next handlers are called. So I continue (don't break). The `called` count includes the handler that returned Unsubscribe. Good.

I think the implementation is correct. Let me also add some tests to verify, but the task doesn't require tests. Let me just provide the implementation.

Actually, let me reconsider whether I should handle the case where `E` has a lifetime. The handler is `Box<dyn FnMut(&E) -> Flow + 'static>`. The `&E` is a parameter. This is fine.

Wait, one concern: the trait object `Box<dyn FnMut(&E) -> Flow + 'static>`. Does this need a lifetime for the `&E`? In Rust, `FnMut(&E) -> Flow` is sugar for `FnMut(&'a E) -> Flow` for some lifetime `'a`. When used in a trait object without specifying, it becomes `dyn FnMut(&E) -> Flow` which means "for all lifetimes" or "some lifetime"? 

Actually, `dyn FnMut(&E) -> Flow` uses higher-ranked trait bounds (HRTB) implicitly.

Time is up. Stop thinking and write the final answer now.