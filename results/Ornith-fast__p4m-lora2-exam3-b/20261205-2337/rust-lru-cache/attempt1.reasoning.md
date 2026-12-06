Let me implement an LRU cache. I need to design a data structure that supports:
- Constant time operations
- Tracking most recently used vs least recently used

The classic approach is to combine a hash map (for O(1) lookup) with a doubly linked list (for O(1) reordering).

Let me think about the design:

1. A doubly linked list of nodes, where the front is the most recently used and the back is the least recently used.
2. A hash map from key to node (or to a key/index) for O(1) lookup.

Since we're using Rust with ownership, I'll use `std::collections::HashMap` and a custom doubly linked list using `Rc<RefCell<Node>>` or use indices into a `Vec` for node storage (arena approach) to avoid reference counting complexity.

Let me use the arena approach with indices. This is cleaner and avoids `Rc`/`RefCell` overhead.

Design:
- `nodes: Vec<Option<Node<K, V>>>` — arena of nodes, indexed by `usize`. Each entry is `None` when free.
- `head: Option<usize>` — index of the most recently used node (sentinel approach).
- `tail: Option<usize>` — index of the least recently used node.
- `map: HashMap<K, usize>` — key to node index.
- `capacity: usize`

Actually, let me use a sentinel node approach for the linked list to simplify insertion/removal. But with the arena approach, sentinels are a bit awkward. Let me just use explicit head/tail pointers.

Let me define:

```rust
struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<usize>,
    next: Option<usize>,
}
```

Operations:
- `push_front(idx)`: insert at head (most recently used).
- `pop_back()`: remove from tail (least recently used), return the index.

Let me write helper methods.

Actually, let me think about the linked list ordering. I'll say:
- Head = most recently used (MRU)
- Tail = least recently used (LRU)

When we access or insert a node, we move it to the front (MRU).
When the cache is full and we need to evict, we remove from the tail (LRU).

Let me implement:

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
    map: HashMap<K, usize>,
    nodes: Vec<Option<Node<K, V>>>,
    head: Option<usize>, // MRU
    tail: Option<usize>, // LRU
}
```

Helper methods on the cache:

```rust
impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    fn remove_node(&mut self, idx: usize) {
        // Remove node from linked list
        let node = self.nodes[idx].take().unwrap();
        let prev = node.prev;
        let next = node.next;
        
        match (prev, next) {
            (Some(p), Some(n)) => {
                self.nodes[p].as_mut().unwrap().next = Some(n);
                self.nodes[n].as_mut().unwrap().prev = Some(p);
            }
            (Some(p), None) => {
                // node is tail
                self.nodes[p].as_mut().unwrap().next = None;
                self.tail = Some(p);
            }
            (None, Some(n)) => {
                // node is head
                self.nodes[n].as_mut().unwrap().prev = None;
                self.head = Some(n);
            }
            (None, None) => {
                // only node
                self.head = None;
                self.tail = None;
            }
        }
    }
    
    fn push_front(&mut self, idx: usize) {
        // Insert at head
        let node = self.nodes[idx].as_mut().unwrap();
        node.prev = None;
        node.next = self.head;
        if let Some(h) = self.head {
            self.nodes[h].as_mut().unwrap().prev = Some(idx);
        } else {
            self.tail = Some(idx);
        }
        self.head = Some(idx);
    }
    
    fn pop_back(&mut self) -> Option<usize> {
        let t = self.tail?;
        self.remove_node(t);
        Some(t)
    }
    
    fn move_to_front(&mut self, idx: usize) {
        if self.head == Some(idx) {
            return;
        }
        self.remove_node(idx);
        self.push_front(idx);
    }
}
```

Now the public methods:

```rust
pub fn new(capacity: usize) -> Self {
    LruCache {
        capacity,
        map: HashMap::new(),
        nodes: Vec::new(),
        head: None,
        tail: None,
    }
}

pub fn capacity(&self) -> usize {
    self.capacity
}

pub fn len(&self) -> usize {
    self.map.len()
}

pub fn is_empty(&self) -> bool {
    self.map.is_empty()
}

pub fn clear(&mut self) {
    self.map.clear();
    self.nodes.clear();
    self.head = None;
    self.tail = None;
}

pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    if self.capacity == 0 {
        return Some((key, value));
    }
    
    if let Some(&idx) = self.map.get(&key) {
        // Update existing
        let old_value = std::mem::replace(&mut self.nodes[idx].as_mut().unwrap().value, value);
        self.move_to_front(idx);
        return None;
    }
    
    // New entry
    if self.map.len() >= self.capacity {
        // Evict LRU
        let lru = self.pop_back().unwrap();
        let evicted_node = self.nodes[lru].take().unwrap();
        self.map.remove(&evicted_node.key);
        // The slot lru is now free
    }
    
    // Allocate a new node
    let idx = self.nodes.len();
    self.nodes.push(Some(Node {
        key,
        value,
        prev: None,
        next: None,
    }));
    self.push_front(idx);
    self.map.insert(key, idx);
    
    None
}
```

Wait, there's an issue with the eviction. When I evict, I take the node out of the arena, freeing the slot. Then I push a new node at the end of the vec, which reuses that slot. That works because the freed slot is the last one... actually no. When I pop_back, the tail index is freed. Then I push a new node which goes to the end of the vec. But the freed slot might not be the last one.

Hmm, let me think. Actually when I evict the tail, that slot becomes `None`. Then I push a new node to the end of the vec. The new node gets index `self.nodes.len()` which is one past the end. So the freed slot is not reused; there's a gap.

To avoid gaps, I should reuse the freed slot. Let me collect the freed index and reuse it.

Actually, let me reconsider. Let me handle the reuse:

```rust
pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    if self.capacity == 0 {
        return Some((key, value));
    }
    
    if let Some(&idx) = self.map.get(&key) {
        let old_value = std::mem::replace(&mut self.nodes[idx].as_mut().unwrap().value, value);
        self.move_to_front(idx);
        return None;
    }
    
    // New entry
    let idx = if self.map.len() >= self.capacity {
        // Evict LRU
        let lru = self.pop_back().unwrap();
        let evicted_node = self.nodes[lru].take().unwrap();
        self.map.remove(&evicted_node.key);
        lru // reuse this slot
    } else {
        self.nodes.len()
    };
    
    self.nodes[idx] = Some(Node {
        key,
        value,
        prev: None,
        next: None,
    });
    self.push_front(idx);
    self.map.insert(key, idx);
    
    None
}
```

This reuses the freed slot. Good.

Now `get`:

```rust
pub fn get(&mut self, key: &K) -> Option<&V> {
    let idx = *self.map.get(key)?;
    self.move_to_front(idx);
    Some(&self.nodes[idx].as_ref().unwrap().value)
}
```

Wait, there's a borrow issue. `self.map.get(key)` borrows self immutably, then `self.move_to_front(idx)` borrows self mutably, then `self.nodes[idx]` borrows immutably. The first borrow ends after we get `idx`, so it should be fine. Let me write it carefully:

```rust
pub fn get(&mut self, key: &K) -> Option<&V> {
    let idx = *self.map.get(key)?;
    self.move_to_front(idx);
    Some(&self.nodes[idx].as_ref().unwrap().value)
}
```

The `?` on `self.map.get(key)` — `get` returns `Option<&usize>`, and `?` would try to convert... Actually `let idx = *self.map.get(key)?;` — the `?` operator on `Option` unwraps it, returning `None` from the function if it's `None`. Then `*` dereferences the `&usize` to get `usize`. This works.

But wait, there's a subtle borrow checker issue. `self.map.get(key)` returns `Option<&usize>` borrowing from `self.map`. Then `*...?` copies the `usize` out (it's `Copy`). So the borrow ends. Then `self.move_to_front(idx)` is a mutable borrow. Then `self.nodes[idx]` is an immutable borrow. This should all work because the first immutable borrow has ended.

Actually, let me double check the NLL (non-lexical lifetimes) rules. The reference returned by `self.map.get(key)` is used in `*...?` to produce a `usize` value. After that, the reference is no longer used, so the borrow ends. Good.

`get_mut`:

```rust
pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
    let idx = *self.map.get(key)?;
    self.move_to_front(idx);
    Some(&mut self.nodes[idx].as_mut().unwrap().value)
}
```

Hmm, `move_to_front` borrows `self` mutably and returns. Then we borrow `self.nodes[idx]` mutably. That should be fine.

But wait, there's a potential issue: `move_to_front` might reallocate? No, it doesn't reallocate the vec. It just modifies existing entries. So the reference to `self.nodes[idx]` obtained after `move_to_front` is valid.

Actually, let me reconsider. In `get_mut`, we do `self.move_to_front(idx)` which takes `&mut self`. After it returns, we take `&mut self.nodes[idx]`. Since `move_to_front`'s borrow has ended, this is fine.

`peek`:

```rust
pub fn peek(&self, key: &K) -> Option<&V> {
    let idx = *self.map.get(key)?;
    Some(&self.nodes[idx].as_ref().unwrap().value)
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
    let idx = *self.map.get(key)?;
    let node = self.nodes[idx].take().unwrap();
    self.remove_node(idx);
    self.map.remove(key);
    Some(node.value)
}
```

`iter`:

```rust
pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
    let mut current = self.head;
    std::iter::from_fn(move || {
        let idx = current?;
        let node = &self.nodes[idx].as_ref().unwrap();
        current = node.next;
        Some((&node.key, &node.value))
    })
}
```

Wait, `std::iter::from_fn` requires a closure. Let me use that. The closure captures `self` and `current`. Since `iter(&self)`, `self` is borrowed immutably, and the closure captures `&self`. `current` is `Option<usize>` which is `Copy`, so the closure can capture it by value... actually `from_fn` takes the closure by value. Let me think about the capture.

Actually, `std::iter::from_fn(move || {...})` — the `move` closure captures `self` by reference (since we're in a method with `&self`) and `current` by value (Copy). Hmm, but `move` closure captures `self` by reference because `self` is `&self` (a reference), and moving a reference just copies the reference. So the closure holds `&self` and `current`.

Let me write it more carefully:

```rust
pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
    let mut next = self.head;
    std::iter::from_fn(move || {
        let idx = next?;
        let node = &self.nodes[idx].as_ref().unwrap();
        next = node.next;
        Some((&node.key, &node.value))
    })
}
```

This should work. The lifetime `+ '_` ties the iterator's lifetime to `&self`.

Let me double-check the `from_fn` closure. It captures `next` by value (Copy) and `self` by reference. The returned iterator borrows `self` for `'_`. Good.

Now let me reconsider potential issues with `remove_node` and `push_front` when the nodes vec is being modified.

In `remove_node`, I do `let node = self.nodes[idx].take().unwrap();`. This takes ownership of the node, leaving `None` in the slot. Then I modify `prev` and `next` neighbors. Since I've taken the node out, I'm not holding any reference to it while modifying neighbors. Good.

In `push_front`, I do `let node = self.nodes[idx].as_mut().unwrap();`. This borrows `self.nodes[idx]` mutably. Then I set `node.next = self.head`. Wait, this is a problem! I'm borrowing `self.nodes[idx]` mutably via `node`, and then trying to access `self.head` and `self.nodes[h]`. That's a double mutable borrow.

Let me fix `push_front`:

```rust
fn push_front(&mut self, idx: usize) {
    let prev_head = self.head;
    let node = self.nodes[idx].as_mut().unwrap();
    node.prev = None;
    node.next = prev_head;
    if let Some(h) = prev_head {
        self.nodes[h].as_mut().unwrap().prev = Some(idx);
    } else {
        self.tail = Some(idx);
    }
    self.head = Some(idx);
}
```

Here I first copy `self.head` into `prev_head` (Copy), then borrow `self.nodes[idx]` mutably, then access `self.nodes[h]` mutably. But wait, `node` borrows `self.nodes[idx]` mutably, and then `self.nodes[h].as_mut()` borrows `self.nodes[h]` mutably. These are different indices, so is that allowed?

The issue is that both borrows are through `self`. Rust's borrow checker with disjoint field borrows... but `self.nodes` is a single field. Borrowing `self.nodes[idx]` and `self.nodes[h]` — the borrow checker doesn't know these are disjoint unless it does borrow checking on the Vec's internal structure. Actually, Rust's borrow checker does NOT allow two mutable borrows through the same `&mut self` even if they're to different indices of a Vec, because it sees `&mut self.nodes` twice.

Wait, actually it does allow index-based disjoint borrows in some cases due to "disjoint closure captures" but for regular indexing it's more limited. Let me think.

Actually, `self.nodes[idx].as_mut()` creates a `&mut` to the element at index `idx`. And `self.nodes[h].as_mut()` creates a `&mut` to the element at index `h`. These are both derived from `&mut self.nodes`. The borrow checker treats `self.nodes[idx]` as a place expression that borrows part of `self.nodes`. 

Hmm, actually Rust's borrow checker does support "disjoint field borrows" but for array/Vec indexing, it historically did NOT support disjoint index borrows (this was a limitation). Let me recall... 

Actually, I recall that Rust does NOT allow two simultaneous mutable borrows through indexing the same Vec. For example:

```rust
let mut v = vec![1, 2, 3];
let a = &mut v[0];
let b = &mut v[1]; // error: cannot borrow v[1] as mutable more than once
```

This gives an error. So I need to be careful.

Let me restructure to avoid simultaneous mutable borrows. In `push_front`:

```rust
fn push_front(&mut self, idx: usize) {
    let prev_head = self.head;
    // Set node's prev/next
    let node = self.nodes[idx].as_mut().unwrap();
    node.prev = None;
    node.next = prev_head;
    drop(node); // ensure borrow ends
    if let Some(h) = prev_head {
        self.nodes[h].as_mut().unwrap().prev = Some(idx);
    } else {
        self.tail = Some(idx);
    }
    self.head = Some(idx);
}
```

Hmm, but `node` is a `&mut` and it's a local variable, so its borrow lasts until the last use. The last use is `node.next = prev_head;`. After that, `node` is not used again, so the borrow should end (NLL). Then `self.nodes[h].as_mut()` is a fresh borrow. This should work with NLL.

Actually wait, with NLL, the borrow of `self.nodes[idx]` via `node` ends after the last use of `node`, which is `node.next = prev_head`. So the subsequent `self.nodes[h].as_mut()` is fine. Let me make sure there's no trailing use of `node`.

Actually, let me just restructure to be safe:

```rust
fn push_front(&mut self, idx: usize) {
    let prev_head = self.head;
    self.nodes[idx].as_mut().unwrap().prev = None;
    self.nodes[idx].as_mut().unwrap().next = prev_head;
    if let Some(h) = prev_head {
        self.nodes[h].as_mut().unwrap().prev = Some(idx);
    } else {
        self.tail = Some(idx);
    }
    self.head = Some(idx);
}
```

Here each `self.nodes[idx].as_mut()` is a separate statement, so the borrow ends at the end of each statement. This is safe.

Similarly for `remove_node`:

```rust
fn remove_node(&mut self, idx: usize) {
    let node = self.nodes[idx].take().unwrap();
    let prev = node.prev;
    let next = node.next;
    match (prev, next) {
        (Some(p), Some(n)) => {
            self.nodes[p].as_mut().unwrap().next = Some(n);
            self.nodes[n].as_mut().unwrap().prev = Some(p);
        }
        (Some(p), None) => {
            self.nodes[p].as_mut().unwrap().next = None;
            self.tail = Some(p);
        }
        (None, Some(n)) => {
            self.nodes[n].as_mut().unwrap().prev = None;
            self.head = Some(n);
        }
        (None, None) => {
            self.head = None;
            self.tail = None;
        }
    }
}
```

Here `node` is taken out (owned), so `self.nodes[idx]` is `None` but we don't borrow it again. The matches borrow different indices in separate statements. Safe.

Let me reconsider `move_to_front`:

```rust
fn move_to_front(&mut self, idx: usize) {
    if self.head == Some(idx) {
        return;
    }
    self.remove_node(idx);
    self.push_front(idx);
}
```

`remove_node` and `push_front` are sequential, so no overlapping borrows. Good.

Now let me reconsider `get_mut`. There's a subtle issue:

```rust
pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
    let idx = *self.map.get(key)?;
    self.move_to_front(idx);
    Some(&mut self.nodes[idx].as_mut().unwrap().value)
}
```

`move_to_front` takes `&mut self` and returns. Then `&mut self.nodes[idx]` borrows mutably. Since `move_to_front`'s borrow ended, this is fine. Good.

But wait, there's a concern: after `move_to_front`, is `idx` still a valid index? Yes, `move_to_front` doesn't add or remove nodes, just reorders. So `idx` is still valid.

Now, one concern with `get` returning `Option<&V>`:

```rust
pub fn get(&mut self, key: &K) -> Option<&V> {
    let idx = *self.map.get(key)?;
    self.move_to_front(idx);
    Some(&self.nodes[idx].as_ref().unwrap().value)
}
```

`self.map.get(key)` returns `Option<&usize>`. `*...?` gives `usize`. Then `move_to_front`. Then `&self.nodes[idx].as_ref().unwrap().value`. The returned reference borrows `self` immutably. Since the function takes `&mut self`, returning an immutable borrow is fine (it's a reborrow). The lifetime is tied to the `&mut self` input. Good.

Let me now think about whether there are any issues with the arena approach and `put` reusing slots.

In `put`, when evicting:
```rust
let lru = self.pop_back().unwrap();
let evicted_node = self.nodes[lru].take().unwrap();
self.map.remove(&evicted_node.key);
```

`pop_back` calls `remove_node(lru)` which unlinks the node from the list but leaves it in the arena (as `Some`). Then `self.nodes[lru].take()` removes it. Then we remove from map. The slot `lru` is now `None`.

Then:
```rust
let idx = if self.map.len() >= self.capacity {
    let lru = self.pop_back().unwrap();
    let evicted_node = self.nodes[lru].take().unwrap();
    self.map.remove(&evicted_node.key);
    lru
} else {
    self.nodes.len()
};

self.nodes[idx] = Some(Node { ... });
self.push_front(idx);
self.map.insert(key, idx);
```

Wait, there's a borrow issue in the eviction block. `self.nodes[lru].take()` borrows `self.nodes[lru]` mutably (well, `take` takes `&mut`). Then `self.map.remove(&evicted_node.key)` — `evicted_node` is owned now, so no borrow of self. Then `self.map.remove`. OK.

Actually, `self.nodes[lru].take().unwrap()` — `take` signature is `fn take(&mut self, index: I) -> Option<T>`. So it borrows `self.nodes[lru]` mutably. The result `evicted_node` is owned. The borrow ends after the statement. Then `self.map.remove(&evicted_node.key)` borrows `self.map` mutably and `evicted_node` immutably. Fine.

Then after the if/else, `self.nodes[idx] = Some(...)` assigns. Then `self.push_front(idx)`. Then `self.map.insert(key, idx)`.

Hmm wait, in the eviction branch, I compute `lru` and reuse it as `idx`. But `push_front(idx)` will set up the node. Let me make sure the node was properly taken out before reassigning. Yes, `self.nodes[lru].take()` removed it, so `self.nodes[lru]` is `None`, and then `self.nodes[idx] = Some(...)` sets it. Good.

Let me trace through a potential issue: in `push_front`, I access `self.nodes[idx]` and `self.nodes[h]`. Since `idx == lru` and we just took it out, `self.nodes[idx]` is `None`, and `as_mut().unwrap()` would panic! Wait no. Let me re-check the order.

In `put`:
```rust
self.nodes[idx] = Some(Node { ... });  // set the node first
self.push_front(idx);  // then push front
```

So `self.nodes[idx]` is set to `Some(...)` before `push_front`. Good, no panic.

Let me now also double check: in `push_front`, `self.nodes[idx].as_mut().unwrap().prev = None;` — this borrows `self.nodes[idx]` mutably, sets prev, borrow ends. Then `self.nodes[idx].as_mut().unwrap().next = prev_head;` — fresh borrow. Then `self.nodes[h].as_mut()`. All separate statements. Good.

Now, let me reconsider the `iter` method and `from_fn`.

```rust
pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
    let mut next = self.head;
    std::iter::from_fn(move || {
        let idx = next?;
        let node = &self.nodes[idx].as_ref().unwrap();
        next = node.next;
        Some((&node.key, &node.value))
    })
}
```

The closure captures `next` by value (Copy) and `self` by reference. `from_fn` returns a `FromFn` iterator. Each call invokes the closure. The closure returns `Option<(&K, &V)>`. When `next` is `None`, returns `None`, ending iteration.

The lifetime: the iterator borrows `self` for `'_`. Good.

Let me verify the closure captures. `move ||` moves `next` and `self` into the closure. `next` is `Option<usize>`, Copy, so it's copied. `self` is `&LruCache<K, V>`, a reference, so moving it copies the reference. The closure holds `&LruCache` and `usize`. When we call `self.nodes[idx]`, we're indexing into the borrowed vec. Good.

Wait, but there's a subtlety: the closure is `move`, so it takes ownership of `next` and `self`. But `self` is already a reference (`&self`), so the closure captures a copy of that reference. The returned iterator then owns this reference, borrowing `self` for `'_`. Good.

Now let me reconsider whether `from_fn` closure can access `self.nodes[idx]` and return references with the right lifetime. The closure returns `Some((&node.key, &node.value))` where `node` is `&Node` borrowed from `self.nodes`. The lifetime of these references is tied to `self`'s borrow. Good.

Let me also double-check: does `std::iter::from_fn` exist? Yes, `std::iter::from_fn` has been stable since Rust 1.35. Good.

Now let me reconsider the whole thing for correctness.

Let me trace through an example:
- `cache = LruCache::new(2)`
- `cache.put(1, "a")` → map={1:0}, nodes[0]={key:1, val:a, prev:None, next:None}, head=Some(0), tail=Some(0). Returns None.
- `cache.put(2, "b")` → map={1:0, 2:1}, nodes[1]={key:2, val:b, prev:0, next:None}, head=Some(1), tail=Some(0). Returns None.
- `cache.get(1)` → idx=0, move_to_front(0). head is Some(1), not 0, so remove_node(0) then push_front(0).
  - remove_node(0): node={key:1,val:a,prev:None,next:None}. prev=None, next=None. So (None,None) case: head=None, tail=None.
  - push_front(0): prev_head=None. nodes[0].prev=None, nodes[0].next=None. prev_head is None, so tail=Some(0). head=Some(0).
  - Now head=Some(0), tail=Some(0). So order is 1 (MRU), 2 (LRU).
- `cache.put(3, "c")` → map.len()=2 >= capacity=2. Evict.
  - lru = pop_back() = remove_node(tail=0)... wait, tail is Some(0) now. So lru=0. Hmm, but we just moved 1 to front. Let me recheck.

Wait, after `get(1)`, the order is: head=0 (key 1, MRU), tail=0 (key 1, LRU) because there's only one node in the list? No wait. Let me re-trace.

After `put(1)` and `put(2)`:
- nodes[0] = {key:1, prev:None, next:None} initially, then push_front(0): prev_head=None, so tail=Some(0), head=Some(0). nodes[0]={key:1, prev:None, next:None}.
- push_front(1): prev_head=head=Some(0). nodes[1].prev=None, nodes[1].next=Some(0). Then h=Some(0), nodes[0].prev=Some(1). head=Some(1).
- So: head=Some(1) [key 2, MRU], nodes[1]={key:2, prev:None, next:0}, nodes[0]={key:1, prev:1, next:None}, tail=Some(0) [key 1, LRU].
- List: 2 → 1 (head to tail).

Now `get(1)`:
- idx=0. move_to_front(0). head=Some(1) != Some(0), so proceed.
- remove_node(0): node=nodes[0].take()={key:1, prev:1, next:None}. prev=Some(1), next=None. Case (Some(1), None): nodes[1].next=None, tail=Some(1).
- Now: head=Some(1), tail=Some(1). nodes[1]={key:2, prev:None, next:None}.
- push_front(0): prev_head=head=Some(1). nodes[0].prev=None, nodes[0].next=Some(1). h=Some(1), nodes[1].prev=Some(0). head=Some(0).
- Now: head=Some(0) [key 1, MRU], nodes[0]={key:1, prev:None, next:1}, nodes[1]={key:2, prev:0, next:None}, tail=Some(1) [key 2, LRU].
- List: 1 → 2 (head to tail).

Now `put(3, "c")`:
- key 3 not in map. map.len()=2 >= capacity=2. Evict.
- lru = pop_back() = remove_node(tail=1). node=nodes[1].take()={key:2, prev:0, next:None}. prev=Some(0), next=None. Case (Some(0), None): nodes[0].next=None, tail=Some(0).
- lru=1. evicted_node={key:2,...}. map.remove(&2). map={1:0}.
- idx=1. nodes[1]=Some({key:3, val:c, prev:None, next:None}). push_front(1): prev_head=head=Some(0). nodes[1].prev=None, nodes[1].next=Some(0). h=Some(0), nodes[0].prev=Some(1). head=Some(1).
- Now: head=Some(1) [key 3, MRU], nodes[1]={key:3, prev:None, next:0}, nodes[0]={key:1, prev:1, next:None}, tail=Some(0) [key 1, LRU].
- List: 3 → 1.
- map={1:0, 3:1}. Returns None.

Now `get(2)` → None (not in map). Correct, 2 was evicted.

Looks correct!

Let me also verify `iter`:
- Start: next=head=Some(1).
- Call 1: idx=1. node=nodes[1]={key:3, val:c}. next=node.next=0. Return (3, c).
- Call 2: idx=0. node=nodes[0]={key:1, val:a}. next=node.next=None. Return (1, a).
- Call 3: next=None. Return None. End.
- Iteration: (3, c), (1, a). MRU to LRU. Correct!

Great.

Now let me reconsider the `put` with capacity 0:
- `put(key, value)` with capacity 0 → returns `Some((key, value))`, stores nothing. My code: `if self.capacity == 0 { return Some((key, value)); }`. Correct.

And `len`, `is_empty` with capacity 0 → always 0/true. Correct.

Let me reconsider `remove`:
```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    let idx = *self.map.get(key)?;
    let node = self.nodes[idx].take().unwrap();
    self.remove_node(idx);
    self.map.remove(key);
    Some(node.value)
}
```

`self.map.get(key)` returns `Option<&usize>`. `*...?` gives `usize`. Then `self.nodes[idx].take()` removes the node. Then `remove_node(idx)` unlinks it. Then `self.map.remove(key)` removes from map. Returns `node.value`. Correct.

Wait, order: I take the node out first, then remove_node. remove_node uses the node's prev/next, but I already took the node out into `node` variable. So remove_node reads `node.prev` and `node.next`... no wait, remove_node reads from `self.nodes[idx]` which is now `None` after take! Let me fix.

Hmm, `remove_node` does `let node = self.nodes[idx].take().unwrap();`. But I already took it out in `remove`. So `self.nodes[idx]` is `None`, and `remove_node` would panic on `.unwrap()`.

Let me reorder: call `remove_node` first, then take.

Actually, let me restructure `remove`:
```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    let idx = *self.map.get(key)?;
    self.remove_node(idx);
    let node = self.nodes[idx].take().unwrap();
    self.map.remove(key);
    Some(node.value)
}
```

`remove_node(idx)` unlinks and leaves the node in the arena (as Some). Then `self.nodes[idx].take()` removes it. Then remove from map. Good.

But wait, `remove_node` takes the node out too (`self.nodes[idx].take().unwrap()`), reads prev/next, then... does it put it back? No. Let me re-read remove_node:

```rust
fn remove_node(&mut self, idx: usize) {
    let node = self.nodes[idx].take().unwrap();
    let prev = node.prev;
    let next = node.next;
    match (prev, next) {
        ...
    }
}
```

`node` is a local variable that goes out of scope at the end of the function. So after `remove_node`, `self.nodes[idx]` is `None` (the node was taken and dropped). So in `remove`, I should NOT take again. Let me fix:

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    let idx = *self.map.get(key)?;
    let node = self.remove_node(idx);
    self.map.remove(key);
    Some(node.value)
}
```

And make `remove_node` return the taken node:
```rust
fn remove_node(&mut self, idx: usize) -> Node<K, V> {
    let node = self.nodes[idx].take().unwrap();
    let prev = node.prev;
    let next = node.next;
    match (prev, next) {
        (Some(p), Some(n)) => {
            self.nodes[p].as_mut().unwrap().next = Some(n);
            self.nodes[n].as_mut().unwrap().prev = Some(p);
        }
        (Some(p), None) => {
            self.nodes[p].as_mut().unwrap().next = None;
            self.tail = Some(p);
        }
        (None, Some(n)) => {
            self.nodes[n].as_mut().unwrap().prev = None;
            self.head = Some(n);
        }
        (None, None) => {
            self.head = None;
            self.tail = None;
        }
    }
    node
}
```

Then `pop_back`:
```rust
fn pop_back(&mut self) -> Option<usize> {
    let t = self.tail?;
    let node = self.remove_node(t);
    self.map.remove(&node.key);
    Some(t)
}
```

Wait, in `put`, I call `pop_back` and then take the node. Let me reconsider. Actually, let me make `pop_back` handle the removal from map and return the index, and let the caller take the node if needed. Or I can have `pop_back` return the node.

Hmm, let me reconsider the design. Let me make `remove_node` return the node, and have `pop_back` remove from map and return the node.

Actually, let me reconsider. In `put`, when evicting:
```rust
let lru = self.pop_back().unwrap();
let evicted_node = self.nodes[lru].take().unwrap();
self.map.remove(&evicted_node.key);
```

If `pop_back` already removes from map and takes the node, then:
```rust
fn pop_back(&mut self) -> Option<Node<K, V>> {
    let t = self.tail?;
    let node = self.remove_node(t);
    self.map.remove(&node.key);
    Some(node)
}
```

Then in `put`:
```rust
let idx = if self.map.len() >= self.capacity {
    let node = self.pop_back().unwrap();
    self.map.remove(&node.key); // already done in pop_back, but harmless
    node.key // reuse index
};
```

Hmm, this is getting confusing. Let me simplify.

Let me have `

Time is up. Stop thinking and write the final answer now.