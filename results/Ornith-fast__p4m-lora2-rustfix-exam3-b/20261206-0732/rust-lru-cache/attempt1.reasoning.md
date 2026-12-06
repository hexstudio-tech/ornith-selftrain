Let me implement an LRU cache. The key requirements:

- Constant time on average for every operation except `iter` and `clear`.
- `iter` yields from most to least recently used.

The classic implementation uses a doubly-linked list combined with a hash map. The hash map maps keys to nodes in the linked list. The front of the linked list is the most recently used, the back is the least recently used.

Let me think about the design.

We need:
- `HashMap<K, Node>` or `HashMap<K, NodeIndex>` where nodes are in a linked list.
- A doubly-linked list.

Since Rust doesn't allow easy pointers in a struct, we can use a `Vec` of nodes with indices, and store `Option<NodeIndex>` for prev/next. Or we can use a `LinkedList` but that doesn't allow O(1) removal by key easily.

Actually, a common approach is to use a `VecDeque` of keys combined with a `HashMap` for O(1) lookup, but removal from the middle of a `VecDeque` is O(n). So that won't give constant time for `remove`.

Let me use the linked list with nodes stored in a `Vec` (or `Vec` of `Option<Node>`). Actually, let me use a doubly-linked list where each node has prev/next indices, stored in a `Vec`.

Let me design:

```rust
use std::collections::HashMap;
use std::hash::Hash;

struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<usize>,
    next: Option<usize>,
}

pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, usize>, // key -> node index
    nodes: Vec<Node<K, V>>,
    head: Option<usize>, // most recently used
    tail: Option<usize>, // least recently used
    len: usize,
}
```

Wait, but there's a problem with using indices in a `Vec` when we need to remove nodes. If we remove a node from the middle of the `Vec`, indices shift. To avoid this, we can use a free list: when we remove a node, we mark it as free (set to `None`) and reuse the slot. Or we can just use a linked list with `Box`.

Actually, let me think. The cleanest approach that gives O(1) is to use `Box<Node>` with raw pointers, but that's unsafe. Alternatively, use a `Vec` with a free list.

Let me use the free list approach. When we remove a node, we set `nodes[idx] = None` and push `idx` to a free list. When we need a new slot, we pop from the free list or push a new node.

Hmm, but `Vec<Option<Node>>` requires moving nodes around. Let me use `Vec<Option<Node<K,V>>>`.

Actually, let me reconsider. Let me use a simpler approach with `std::collections::LinkedList`? No, because we need O(1) removal by key.

Let me go with the index-based approach with free list.

Actually, an even simpler approach: use `VecDeque<usize>` for the order (keys) and `HashMap<K, ()>` for existence... no, removal from middle of VecDeque is O(n).

Let me just do the linked list with indices and free list.

Let me write helper methods:

```rust
impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        LruCache {
            capacity,
            map: HashMap::new(),
            nodes: Vec::new(),
            head: None,
            tail: None,
            len: 0,
        }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn clear(&mut self) {
        self.map.clear();
        self.nodes.clear();
        self.head = None;
        self.tail = None;
        self.len = 0;
    }
    ...
}
```

Now for the linked list operations. Let me define internal helpers that take `&mut self`.

Since we're using indices and `Option<Node>`, we need to be careful about borrowing. Let me use a method that swaps out the node.

Actually, let me use a different approach to avoid borrow issues. I'll store nodes in `Vec<Node<K,V>>` and use a free list of indices. When removing, I'll swap_remove? No, swap_remove changes indices.

Let me use `Vec<Option<Node<K,V>>>`:

```rust
fn link_front(&mut self, idx: usize) {
    // set as head
    match self.head {
        Some(old_head) => {
            self.nodes[old_head].prev = Some(idx);
            self.nodes[idx].next = Some(old_head);
        }
        None => {
            self.tail = Some(idx);
        }
    }
    self.head = Some(idx);
}

fn unlink(&mut self, idx: usize) {
    let (prev, next) = {
        let node = &mut self.nodes[idx];
        (node.prev, node.next)
    };
    match prev {
        Some(p) => self.nodes[p].next = next,
        None => self.head = next,
    }
    match next {
        Some(n) => self.nodes[n].prev = prev,
        None => self.tail = prev,
    }
}
```

Hmm, but there's a borrow issue. Let me think about how to do this cleanly.

Actually, let me reconsider using raw pointers with `Box`. That's the classic approach and avoids index management. But it's unsafe.

Let me think about the free-list approach more carefully.

Actually, I think the cleanest is to use a `Vec` of nodes and manage prev/next with indices, using a free list. Let me handle the borrow issues by extracting data.

Let me write `put`:

```rust
pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    if self.capacity == 0 {
        return Some((key, value));
    }
    if let Some(&idx) = self.map.get(&key) {
        // update value and move to front
        let new_value = std::mem::replace(&mut self.nodes[idx].value, value);
        self.unlink(idx);
        self.link_front(idx);
        return Some((key, new_value));
    }
    // new entry
    let idx = self.alloc_node(key, value);
    self.map.insert(key, idx);
    self.link_front(idx);
    self.len += 1;
    if self.len > self.capacity {
        // remove tail
        let tail_idx = self.tail.unwrap();
        let (key, value) = self.pop_node(tail_idx);
        self.map.remove(&key);
        self.len -= 1;
        return Some((key, value));
    }
    None
}
```

Wait, the spec says: "otherwise the entry is added as the most recently used. If the cache was full, the least recently used entry is removed first and returned."

So if capacity is 5 and we have 5 entries, adding a 6th should remove the LRU and return it. Let me check my logic: after adding, `self.len` becomes 6, which is > capacity 5, so we remove tail. Good.

But wait, there's a subtlety. What if capacity is 5 and we have 4 entries, add a 5th. len becomes 5, not > 5, so no removal. Good.

Let me define `alloc_node` and `pop_node`:

```rust
fn alloc_node(&mut self, key: K, value: V) -> usize {
    if let Some(idx) = self.free.pop() {
        self.nodes[idx] = Some(Node { key, value, prev: None, next: None });
        idx
    } else {
        self.nodes.push(Some(Node { key, value, prev: None, next: None }));
        self.nodes.len() - 1
    }
}

fn pop_node(&mut self, idx: usize) -> (K, V) {
    let node = self.nodes[idx].take().unwrap();
    self.free.push(idx);
    (node.key, node.value)
}
```

Now `get`:

```rust
pub fn get(&mut self, key: &K) -> Option<&V> {
    if let Some(&idx) = self.map.get(key) {
        self.unlink(idx);
        self.link_front(idx);
        Some(&self.nodes[idx].as_ref().unwrap().value)
    } else {
        None
    }
}
```

Wait, there's a borrow issue here. `self.map.get(key)` borrows self immutably, then we call `self.unlink` and `self.link_front` which borrow mutably, then we return a reference to `self.nodes[idx].value`. The reference is returned after all the mutable borrows end, so it should be OK. But the compiler needs to see that the immutable borrow of `self.map` has ended. Since we only use `idx` from it, and `idx` is a copy (usize), the borrow ends. Good.

But wait, there's a subtle issue. `self.nodes[idx].as_ref().unwrap().value` — this returns `Option<&V>`. Let me make sure the types work.

Actually `self.nodes[idx]` is `Option<Node>`, `.as_ref()` gives `Option<&Node>`, `.unwrap()` gives `&Node`, `.value` is `V`, `&self.nodes[idx]...value` is `&V`. Good.

`get_mut`:

```rust
pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
    if let Some(&idx) = self.map.get(key) {
        self.unlink(idx);
        self.link_front(idx);
        Some(&mut self.nodes[idx].as_mut().unwrap().value)
    } else {
        None
    }
}
```

`peek`:

```rust
pub fn peek(&self, key: &K) -> Option<&V> {
    self.map.get(key).and_then(|&idx| self.nodes[idx].as_ref().and_then(|n| Some(&n.value)))
}
```

Hmm, let me write it more cleanly:

```rust
pub fn peek(&self, key: &K) -> Option<&V> {
    match self.map.get(key) {
        Some(&idx) => self.nodes[idx].as_ref().map(|n| &n.value),
        None => None,
    }
}
```

`contains_key`:

```rust
pub fn contains_key(&self, key: &K) -> bool {
    self.map.contains_key(key)
}
```

`remove`:

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    if let Some(&idx) = self.map.remove(key) {
        self.unlink(idx);
        self.len -= 1;
        let node = self.nodes[idx].take().unwrap();
        self.free.push(idx);
        Some(node.value)
    } else {
        None
    }
}
```

`iter`:

```rust
pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
    let mut current = self.head;
    std::iter::Iterator::from_fn(move || {
        match current {
            Some(idx) => {
                let node = &self.nodes[idx];
                current = node.prev;
                Some((&node.key, &node.value))
            }
            None => None,
        }
    })
}
```

Wait, but `from_fn` closure captures `self` and `current`. The closure needs to be `FnMut`. Since it borrows `self` immutably and mutates `current` (which is captured by mutable reference), this should work. Let me double check the types.

`self.nodes[idx]` is `Option<Node>`, `&self.nodes[idx]` is `Option<&Node>`. We need `Some(idx)` to index. `self.nodes[idx]` where idx is usize gives `Option<Node>`, then `&` gives `&Option<Node>`. Hmm, I wrote `let node = &self.nodes[idx];` which is `&Option<Node>`. Then `node.key` won't work directly. Let me fix:

```rust
pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
    let mut current = self.head;
    std::iter::from_fn(move || {
        match current {
            Some(idx) => {
                let node = &self.nodes[idx].as_ref().unwrap();
                current = node.prev;
                Some((&node.key, &node.value))
            }
            None => None,
        }
    })
}
```

Hmm, `self.nodes[idx].as_ref().unwrap()` gives `&Node`. Then `node.prev` is `Option<usize>` which is Copy, so `current = node.prev` works. And `(&node.key, &node.value)` gives `(&K, &V)`. Good.

But wait, there's a borrow issue. The closure borrows `self` immutably. But `current` is captured by the closure mutably. Since `self` is borrowed immutably and `current` is a separate local variable, this should be fine. The closure is `FnMut` because it mutates `current`.

Actually, let me reconsider. `std::iter::from_fn` returns an iterator. The closure captures `self` (by reference, immutably) and `current` (by mutable reference). This is fine.

Let me reconsider the whole thing. Actually, I realize there might be an issue with the `from_fn` closure capturing `self` — the lifetime. The returned iterator borrows `self` with lifetime `'_`, which matches the `+ '_'` in the return type. Good.

Now let me reconsider the linked list operations and borrow issues.

`unlink`:
```rust
fn unlink(&mut self, idx: usize) {
    let (prev, next) = {
        let node = &mut self.nodes[idx];
        match node.as_mut() {
            Some(n) => (n.prev, n.next),
            None => (None, None),
        }
    };
    match prev {
        Some(p) => {
            if let Some(n) = self.nodes[p].as_mut() {
                n.next = next;
            }
        }
        None => self.head = next,
    }
    match next {
        Some(n) => {
            if let Some(p) = self.nodes[n].as_mut() {
                p.prev = prev;
            }
        }
        None => self.tail = prev,
    }
}
```

Hmm, this is getting complicated. Let me simplify by assuming nodes are always `Some` when we unlink (which they are, since we only unlink existing entries).

Actually, let me reconsider. When we unlink, the node at `idx` is guaranteed to be `Some` because it's in the map. So:

```rust
fn unlink(&mut self, idx: usize) {
    let (prev, next) = {
        let node = &mut self.nodes[idx].as_mut().unwrap();
        (node.prev, node.next)
    };
    match prev {
        Some(p) => self.nodes[p].as_mut().unwrap().next = next,
        None => self.head = next,
    }
    match next {
        Some(n) => self.nodes[n].as_mut().unwrap().prev = prev,
        None => self.tail = prev,
    }
}
```

Wait, there's a borrow issue. `let (prev, next) = { let node = &mut self.nodes[idx]...; (node.prev, node.next) }` — this creates a temporary mutable borrow that ends at the closing brace. Then we use `self.nodes[p]` etc. Since the mutable borrow ended, this is fine. Good.

`link_front`:
```rust
fn link_front(&mut self, idx: usize) {
    match self.head {
        Some(old_head) => {
            self.nodes[old_head].as_mut().unwrap().prev = Some(idx);
            self.nodes[idx].as_mut().unwrap().next = Some(old_head);
        }
        None => {
            self.tail = Some(idx);
        }
    }
    self.nodes[idx].as_mut().unwrap().prev = None;
    self.head = Some(idx);
}
```

Wait, order matters. Let me think. When linking idx to front:
- idx.next should point to old_head
- old_head.prev should point to idx
- idx.prev should be None
- head = idx

Let me rewrite:
```rust
fn link_front(&mut self, idx: usize) {
    self.nodes[idx].as_mut().unwrap().prev = None;
    match self.head {
        Some(old_head) => {
            self.nodes[idx].as_mut().unwrap().next = Some(old_head);
            self.nodes[old_head].as_mut().unwrap().prev = Some(idx);
        }
        None => {
            self.nodes[idx].as_mut().unwrap().next = None;
            self.tail = Some(idx);
        }
    }
    self.head = Some(idx);
}
```

This looks correct.

Now, there's a subtle issue with `get` and `get_mut` and `put` when the node is already at the front. Let me check. If idx is already head, then `unlink(idx)` removes it (head becomes next, next.prev becomes None), then `link_front(idx)` re-adds it at front. Let me trace:

Say list is A -> B -> C (A is head, C is tail). unlink(A): prev=None so head = next = B. next = B, so B.prev = prev = None. Now list is B -> C. link_front(A): A.prev = None. head = B (Some), so A.next = B, B.prev = A. head = A. Now list is A -> B -> C. Good, unchanged.

Now let me double-check the borrow checker with `get`. 

```rust
pub fn get(&mut self, key: &K) -> Option<&V> {
    if let Some(&idx) = self.map.get(key) {
        self.unlink(idx);
        self.link_front(idx);
        Some(&self.nodes[idx].as_ref().unwrap().value)
    } else {
        None
    }
}
```

`self.map.get(key)` returns `Option<&usize>` borrowing self immutably. We pattern match `Some(&idx)` to get `idx: usize` (copied). The borrow of self.map ends here. Then `self.unlink(idx)` and `self.link_front(idx)` borrow self mutably (and these borrows end). Then `self.nodes[idx].as_ref().unwrap().value` borrows self immutably and returns a reference with lifetime tied to `&self`. This should be fine.

Actually wait, there's a subtlety. The function signature is `&mut self`, and we return `Option<&V>`. The returned reference has the lifetime of `&mut self`'s borrow. That's fine — the caller gets a reference that's valid as long as they don't mutate. Since we've finished mutating, it's OK.

Let me now think about potential issues with the free list and `nodes` Vec growing. When we `pop_node`, we set `nodes[idx] = None` and push idx to free. When we `alloc_node`, we reuse. This keeps the Vec from growing unboundedly. Good.

But there's a subtle issue: after `clear`, we should reset the free list too. Let me handle that:

```rust
pub fn clear(&mut self) {
    self.map.clear();
    self.nodes.clear();
    self.free.clear();
    self.head = None;
    self.tail = None;
    self.len = 0;
}
```

Good.

Now let me reconsider the `put` logic once more. The spec:

"if the key is already there, its value is replaced, the entry becomes the most recently used, and the result is `None`"

Wait, re-read: "if the key is already there, its value is replaced, the entry becomes the most recently used, and the result is `None`".

Hmm, wait. Let me re-read carefully:

"`.put(key, value) -> Option<(K, V)>`:
  - if the key is already there, its value is replaced, the entry becomes the most recently used, and the result is `None`;
  - otherwise the entry is added as the most recently used. If the cache was full, the least recently used entry is removed first and returned. With capacity 0 nothing is stored and the result is `Some((key, value))`;"

Wait, this is unusual. Normally `put` returns the old value if the key existed. But here it says if the key is already there, the result is `None`. Let me re-read.

"if the key is already there, its value is replaced, the entry becomes the most recently used, and the result is `None`"

Hmm, so when the key already exists, `put` returns `None`? That's different from the standard `HashMap::insert` which returns the old value.

Wait, but that seems odd. Let me re-read very carefully.

Actually, I think this might be a specific design choice for this task. Let me follow it exactly:
- If key exists: replace value, move to front, return `None`.
- If key doesn't exist: add to front. If full, remove LRU and return it. If capacity 0, return `Some((key, value))`.

Hmm wait, but that's weird because then `put` never returns the old value. Let me re-read once more.

"`.put(key, value) -> Option<(K, V)>`:
  - if the key is already there, its value is replaced, the entry becomes the most recently used, and the result is `None`;
  - otherwise the entry is added as the most recently used. If the cache was full, the least recently used entry is removed first and returned. With capacity 0 nothing is stored and the result is `Some((key, value))`;"

OK so this is clear. When key exists, return `None`. When key doesn't exist and cache is full, return the removed LRU entry. When capacity is 0, return `Some((key, value))`.

Hmm, but wait. Let me reconsider. Actually this is a bit unusual but let me just follow the spec exactly.

Actually, wait. Let me reconsider. Maybe I'm misreading. Let me re-read one more time super carefully.

"if the key is already there, its value is replaced, the entry becomes the most recently used, and the result is `None`"

Yes, so when the key is already there, result is `None`. OK.

Hmm, but that's strange. Let me reconsider whether this is a typo and it should return the old value. But I'll follow the spec as written. Actually, let me reconsider — the signature is `Option<(K, V)>`. If the key exists and we return `None`, then the `Option` only ever contains a removed entry. That makes sense with "the least recently used entry is removed first and returned".

OK let me follow the spec exactly.

So my `put`:
```rust
pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    if self.capacity == 0 {
        return Some((key, value));
    }
    if let Some(&idx) = self.map.get(&key) {
        // update value, move to front
        self.nodes[idx].as_mut().unwrap().value = value;
        self.unlink(idx);
        self.link_front(idx);
        None
    } else {
        let idx = self.alloc_node(key, value);
        self.map.insert(key, idx);
        self.link_front(idx);
        self.len += 1;
        if self.len > self.capacity {
            let tail_idx = self.tail.unwrap();
            let (k, v) = self.pop_node(tail_idx);
            self.map.remove(&k);
            self.len -= 1;
            Some((k, v))
        } else {
            None
        }
    }
}
```

Wait, there's a borrow issue. `self.nodes[idx].as_mut().unwrap().value = value;` borrows self mutably and ends. Then `self.unlink(idx)` and `self.link_front(idx)`. Then `None`. Fine.

Actually, I realize I should double check: when key exists, we do `self.nodes[idx].as_mut().unwrap().value = value;`. This replaces the value. Good. Then unlink and link_front. Return None. Good.

Hmm, but actually, let me reconsider. There might be an issue: what if capacity is 0? Then `put` returns `Some((key, value))` without storing. Good.

Let me also reconsider: what if capacity is 0 but key... no, capacity 0 means nothing stored. The spec says "With capacity 0 nothing is stored and the result is `Some((key, value))`". So regardless of whether key exists (it can't exist since nothing is stored), we return `Some((key, value))`. My code handles this by checking capacity == 0 first. Good.

Now, let me reconsider the `iter` method and the borrow checker. Let me use a cleaner approach.

Actually, I realize there might be an issue with `std::iter::from_fn` and capturing. Let me write it as a struct iterator to be safe, or just use from_fn. Let me use from_fn.

```rust
pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
    let mut current = self.head;
    std::iter::from_fn(move || {
        let next = current;
        match next {
            Some(idx) => {
                let node = &self.nodes[idx].as_ref().unwrap();
                current = node.prev;
                Some((&node.key, &node.value))
            }
            None => None,
        }
    })
}
```

Hmm, `current = node.prev` — node.prev is `Option<usize>` which is Copy. current is `Option<usize>`. Good.

Wait, but there's a borrow issue. The closure captures `current` by mutable reference (since we assign to it) and `self` by immutable reference. When we do `let next = current;`, we copy the Option<usize>. Then `&self.nodes[idx]` borrows self. Then `current = node.prev` assigns. This should be fine.

Actually, let me reconsider. The closure is `move`, so it captures `current` by value (moves it in) and `self` by reference (since self is not Copy, it captures &self). Wait, `move` closure captures by reference for non-Copy types unless... Actually, `move` closures capture by reference if the type is not `Copy` and the closure is `Fn` (not `FnMut`/`FnOnce`)? No. Let me think.

A `move` closure captures variables by move (takes ownership) for the types that it uses. But for `self`, which is `&self` (a reference), moving it just copies the reference. So the closure owns a copy of the reference `&self`. And `current` is `Option<usize>` which is Copy, so moving it copies it. But then we assign `current = node.prev`, which requires the closure to be `FnMut` (mutable access to current). `from_fn` requires `FnMut`, so that's fine.

Actually, since `current` is `Copy`, the `move` closure copies it in, and then the closure holds its own mutable copy. That works for `FnMut`.

Let me double-check: `std::iter::from_fn` takes a closure of type `F: FnMut() -> Option<T>`. Our closure is `FnMut`. Good.

Let me reconsider whether there are issues with the reference lifetime. The closure borrows `self` (the `&self` reference passed to `iter`). The returned iterator captures this reference. The `+ '_'` in the return type ties the iterator's lifetime to `&self`. Good.

Now, let me also think about whether `iter` should yield from head (most recently used) to tail (least recently used). Yes: "yields `(&K, &V)` from the most to the least recently used". head is most recently used. So we traverse from head following `prev` pointers. Good.

Let me now also reconsider the `get` return. Actually, I want to double-check the borrow issue in `get` more carefully because it's the trickiest.

```rust
pub fn get(&mut self, key: &K) -> Option<&V> {
    if let Some(&idx) = self.map.get(key) {
        self.unlink(idx);
        self.link_front(idx);
        Some(&self.nodes[idx].as_ref().unwrap().value)
    } else {
        None
    }
}
```

Step by step:
1. `self.map.get(key)` — immutable borrow of self, returns `Option<&usize>`.
2. Pattern `Some(&idx)` — extracts `idx: usize`. The temporary `Option<&usize>` is dropped, ending the immutable borrow of self.map.
3. `self.unlink(idx)` — mutable borrow of self, ends after the call.
4. `self.link_front(idx)` — mutable borrow of self, ends after the call.
5. `self.nodes[idx].as_ref().unwrap().value` — immutable borrow of self, returns `&V` with lifetime of `&self`.

The returned `&V` has the lifetime of the `&mut self` parameter. Since we're returning it from the function, the caller gets a reference valid as long as the `&mut self` borrow is active. This is the standard pattern and works.

But wait, there's a subtlety. The `&mut self` — when we return `&V` (immutable reference) from a `&mut self` method, the reference's lifetime is tied to the mutable borrow. The compiler allows this because an immutable reference can be derived from a mutable one. Good.

Let me also verify `get_mut`:
```rust
pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
    if let Some(&idx) = self.map.get(key) {
        self.unlink(idx);
        self.link_front(idx);
        Some(&mut self.nodes[idx].as_mut().unwrap().value)
    } else {
        None
    }
}
```

This returns `&mut V`. The mutable borrow of self extends for the lifetime of the returned reference. But we call `self.unlink` and `self.link_front` before returning, so those mutable borrows end. Then we return a new mutable reference. This should work.

Hmm, actually there's a subtle issue. `self.map.get(key)` returns `Option<&usize>` borrowing self immutably. We extract idx. Then unlink/link_front borrow mutably. Then we return `&mut self.nodes[...]`. The issue is whether the immutable borrow from `self.map.get(key)` has ended. Since we only used `idx` (a copy), the borrow ends. Good.

Now let me reconsider `peek`:
```rust
pub fn peek(&self, key: &K) -> Option<&V> {
    match self.map.get(key) {
        Some(&idx) => self.nodes[idx].as_ref().map(|n| &n.value),
        None => None,
    }
}
```

`self.map.get(key)` borrows self immutably, returns `Option<&usize>`. Pattern `Some(&idx)` extracts idx. Then `self.nodes[idx].as_ref().map(|n| &n.value)` — immutable borrow of self, returns `Option<&V>`. The immutable borrow from map.get ends after pattern match. Good.

Wait, `self.nodes[idx].as_ref()` gives `Option<&Node>`, `.map(|n| &n.value)` gives `Option<&V>`. Good.

Now let me reconsider the `Node` struct and whether we need `Clone`. The spec says keys are `K: Eq + Hash + Clone`. Values can be any type. We don't need to clone values. We move them in. Good.

Let me also reconsider: do we need `K: Clone`? In our implementation, we don't clone keys. But the bound is on the impl block, so it's fine to have it even if unused. Actually, the given signature has `impl<K: Eq + Hash + Clone, V>`. Let me keep it.

Now let me reconsider potential issues with the free list and node reuse. When we `pop_node`, we take the node out (set to None) and push idx to free. When we `alloc_node`, we reuse the free idx. This is correct.

But there's a subtle issue: in `put`, when we add a new entry and need to evict, we call `pop_node(tail_idx)`. This sets `nodes[tail_idx] = None` and pushes tail_idx to free. Then in the same `put`, we don't allocate again (the new entry was already allocated before the eviction check). Wait, let me re-check the order.

In `put` for a new key:
1. `let idx = self.alloc_node(key, value);` — allocates a slot.
2. `self.map.insert(key, idx);`
3. `self.link_front(idx);`
4. `self.len += 1;`
5. if `self.len > self.capacity`: evict tail.

So we allocate first, then possibly evict. The evicted node's slot goes to free. Good.

Now, let me reconsider the case where capacity is 1. We put A. len=1, not > 1. Then put B. len=2 > 1, evict tail (A). Return Some((A, ...)). Now cache has B. Good.

Let me also handle the edge case: capacity 0. `put` returns `Some((key, value))` immediately. Good.

Now, let me reconsider `remove`:
```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    if let Some(&idx) = self.map.remove(key) {
        self.unlink(idx);
        self.len -= 1;
        let node = self.nodes[idx].take().unwrap();
        self.free.push(idx);
        Some(node.value)
    } else {
        None
    }
}
```

`self.map.remove(key)` borrows self mutably, returns `Option<usize>`. Pattern `Some(&idx)` extracts idx. The borrow ends. Then unlink, decrement len, take node, push to free. Return Some(value). Good.

Wait, `self.map.remove(key)` returns `Option<usize>` (the value stored, which is usize). `Some(&idx)` — idx is usize. Good.

Now let me reconsider the whole implementation for correctness and borrow issues. Let me write it all out.

Actually, I realize there might be an issue with `unlink` when the node being unlinked is the only node. Let me trace: list is just A (head = tail = A). unlink(A): prev=None, next=None. prev is None so head = next = None. next is None so tail = prev = None. Good, list is empty.

And `link_front` when list is empty: head=None, so tail = Some(idx), idx.next = None. head = Some(idx). Good.

Let me also reconsider: in `get`, after unlink and link_front, the node is at front. Good.

Now, one concern: the `nodes` Vec uses `Option<Node>`. When we do `self.nodes[idx].as_mut().unwrap()`, we unwrap. This is safe because idx always points to a valid Some node (we only index into nodes for entries in the map, which are Some). Good.

Let me also reconsider the `iter` method once more. Actually, I want to make sure the closure captures correctly. Let me write it as:

```rust
pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
    let mut current = self.head;
    std::iter::from_fn(move || match current {
        Some(idx) => {
            let node = &self.nodes[idx].as_ref().unwrap();
            current = node.prev;
            Some((&node.key, &node.value))
        }
        None => None,
    })
}
```

Hmm, `current = node.prev` — but `current` is captured by the closure. Since it's `move`, the closure owns `current`. And `node` borrows `self`. The closure is `FnMut` (mutates current). Good.

Wait, but there's a subtlety: `node` borrows `self`, and `current = node.prev` copies from node into current. Then we return `(&node.key, &node.value)` which borrows node (and thus self). The returned tuple has references into self. The lifetime is tied to `&self`. Good.

Actually, I realize there might be a borrow checker issue: `let node = &self.nodes[idx].as_ref().unwrap();` creates a reference `node` that borrows `self`. Then `current = node.prev` reads from node. Then `Some((&node.key, &node.value))` returns references borrowed from self via node. The reference `node` is alive until the end of the match arm. This is fine.

Let me reconsider whether `std::iter::from_fn` is the right function. Yes, `std::iter::from_fn(|closure| ...)`. It's been stable since Rust 1.35. Good.

Now, let me reconsider the overall structure and make sure everything compiles.

Actually, let me reconsider using indices vs. a cleaner approach. I think indices with free list is fine. Let me also consider: do we even need the free list? Without it, when we pop a node, we could `swap_remove` from the Vec, but that changes indices of other nodes, which would invalidate the prev/next pointers. So we can't swap_remove. We need to either use a free list or use a linked list with boxes.

Alternatively, we could use `VecDeque` but removal from middle is O(n). So free list it is.

Actually, wait. Let me reconsider. There's another approach: store the nodes in a `Vec` but never remove from the middle — instead, when we evict, we just mark it as free and reuse. That's the free list approach. Good.

Let me finalize the code.

Actually, let me reconsider whether I even need `len` as a separate field. I could use `self.map.len()`. But `len` is O(1) and simpler. Let me keep it. Actually, using `self.map.len()` is also O(1). But let me keep `len` for clarity. Hmm, actually, let me just use `self.map.len()` to avoid keeping two sources of truth. Wait, but `self.len` is fine too. Let me keep a separate `len` field to be safe and clear. Actually, let me use `self.map.len()` to avoid redundancy... no, let me keep `len`. It's clearer and avoids any confusion. Both work.

Hmm, actually, let me reconsider. If I keep `len` separate, I need to make sure it's always consistent. Let me just use `self.map.len()` for `len()` and `is_empty()`. That's simpler and less error-prone.

Wait, but `is_empty` — `self.map.is_empty()` or `self.len == 0`. Let me use `self.map.is_empty()`. Actually, let me keep a `len` field and use it, since it's explicit. Hmm, let me just use `self.map.len()` to avoid redundancy. Let me reconsider...

Actually, I'll keep a `len` field. It's fine, I just need to be careful to update it. Let me trace all the places:
- `new`: len = 0.


Time is up. Stop thinking and write the final answer now.