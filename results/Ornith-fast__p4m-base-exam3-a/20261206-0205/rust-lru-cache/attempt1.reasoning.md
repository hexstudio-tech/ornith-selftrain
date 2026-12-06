Let me implement an LRU cache. The key challenge is that all operations except `iter` and `clear` must take constant time on average.

The classic approach is to combine a doubly-linked list with a hash map:
- A `HashMap<K, Node>` (or `HashMap<K, NodeIndex>`) for O(1) lookups.
- A doubly-linked list to maintain the order of usage.

Let me think about how to implement this in Rust.

I'll use a doubly-linked list. In Rust, I can implement this using `std::collections::LinkedList`, but that's not ideal for O(1) removal from the middle. Actually, `LinkedList` does support removal of a specific node in O(1) if you have the node handle. But getting the node handle from a key requires... hmm.

Actually, the cleanest approach is to use a custom doubly-linked list with a `Vec` of nodes and indices, or to use `std::collections::HashMap` with a linked list.

Let me think about the constraints:
- `get` and `get_mut` return references (`&V` and `&mut V`), and make the entry most recently used.
- This is the tricky part. If I make the entry most recently used, I need to move the node in the linked list. But I'm holding a mutable reference to the value while also mutating the list structure. This causes borrow checker issues.

Let me think carefully about the classic implementation.

Approach: Use a `HashMap<K, NodeIndex>` and a `Vec<Node>` where `Node` contains the key, value, prev, next indices. This avoids pointer aliasing issues.

Actually, let me think about the reference-returning methods more carefully.

For `get(&mut self, key) -> Option<&V>`:
1. Look up the key in the map to get the node index.
2. We need to move the node to the front (most recently used).
3. Return a reference to the value.

The problem: to move the node in the linked list, we need `&mut self`. But we also need to return `&V`. These borrows conflict.

The standard trick: 
- First, look up the key, get the index.
- Perform the list manipulation (move to front) — but this requires exclusive access.
- Then, return a reference to the value.

But we can't return a reference to a value inside `self` after we've done operations that would invalidate it... Actually we can, as long as we do the list manipulation first, then return the reference.

Wait, but the list manipulation changes the `prev`/`next` pointers, not the value. So after moving the node to the front, we can return a reference to the value.

Let me structure it:

```rust
pub fn get(&mut self, key: &K) -> Option<&V> {
    // Look up the index
    let index = self.map.get(key)?;
    let index = *index;
    // Move node to front
    self.move_to_front(index);
    // Return reference to value
    Some(&self.nodes[index].value)
}
```

But wait, `move_to_front` takes `&mut self`, and then we do `&self.nodes[index]`. The issue is that `move_to_front` returns after doing its work, so the mutable borrow ends. Then we can take an immutable borrow. This should work!

Actually, there's a subtlety. `self.map.get(key)` returns `Option<&NodeIndex>` which borrows `self`. We need to copy the index out: `let index = *index;`. Since `NodeIndex` is a `Copy` type (like `usize`), this works.

Then `self.move_to_front(index)` takes `&mut self`. After it returns, the mutable borrow is released. Then `&self.nodes[index].value` takes an immutable borrow. This works.

For `get_mut`, similar approach but we return `&mut V`. The issue is that `move_to_front` needs `&mut self`, and we return `&mut V`. Let me think.

```rust
pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
    let index = *self.map.get(key)?;
    self.move_to_front(index);
    Some(&mut self.nodes[index].value)
}
```

Hmm, but there's a borrow issue. `self.map.get(key)` borrows `self` immutably, returns `Option<&usize>`, we copy it out. Then `self.move_to_front(index)` borrows `self` mutably. Then `&mut self.nodes[index].value` borrows `self` mutably. 

Wait, the issue is that after `move_to_front` returns, we do `&mut self.nodes[index].value`. But `move_to_front` has already released its borrow. So this should be fine.

But actually, there's a subtle problem with the borrow checker and method calls that return references. Let me think again.

`self.map.get(key)` — this is a method call that returns `Option<&usize>`. The returned reference borrows `self`. We immediately dereference and copy: `let index = *self.map.get(key)?;`. At this point, does the temporary reference live? 

In Rust, `let index = *self.map.get(key)?;` — the temporary created by `self.map.get(key)` is dropped at the end of the statement. So after this statement, there's no borrow of `self`. Good.

Then `self.move_to_front(index)` — mutable borrow, released after statement.

Then `Some(&mut self.nodes[index].value)` — mutable borrow of `self`, returned. This is fine because it's the last use.

OK so this pattern works. Let me design the data structure.

Let me use indices into a `Vec<Node>`:

```rust
struct Node {
    key: K,
    value: V,
    prev: Option<usize>,
    next: Option<usize>,
}
```

And I'll maintain a head and tail sentinel, or use `Option<usize>` for head/tail.

Actually, let me use a linked list with head and tail as `Option<usize>` (indices) or use sentinel nodes.

Let me use sentinels for cleaner code. Actually, with indices, sentinel nodes are a bit awkward. Let me use `head: Option<usize>` and `tail: Option<usize>`.

Let me define:
- `head`: index of the most recently used node (or `None` if empty)
- `tail`: index of the least recently used node (or `None` if empty)
- `map: HashMap<K, usize>`: key -> node index
- `nodes: Vec<Node>`: all nodes

Operations:

`push_front(index)`: add node at head (most recently used).
`pop_back()`: remove node at tail (least recently used), return its index.
`remove_node(index)`: remove a node from the middle.
`move_to_front(index)`: move node to front.

Let me write helper methods.

```rust
fn remove_node(&mut self, index: usize) {
    let (prev, next) = {
        let node = &mut self.nodes[index];
        let prev = node.prev;
        let next = node.next;
        node.prev = None;
        node.next = None;
        (prev, next)
    };
    match (prev, next) {
        (None, None) => {
            // single node
            debug_assert_eq!(self.head, Some(index));
            debug_assert_eq!(self.tail, Some(index));
            self.head = None;
            self.tail = None;
        }
        (Some(p), None) => {
            // tail
            debug_assert_eq!(self.tail, Some(index));
            self.tail = Some(p);
            self.nodes[p].next = None;
        }
        (None, Some(n)) => {
            // head
            debug_assert_eq!(self.head, Some(index));
            self.head = Some(n);
            self.nodes[n].prev = None;
        }
        (Some(p), Some(n)) => {
            self.nodes[p].next = Some(n);
            self.nodes[n].prev = Some(p);
        }
    }
}
```

```rust
fn push_front(&mut self, index: usize) {
    let node = &mut self.nodes[index];
    node.prev = None;
    node.next = self.head;
    if let Some(h) = self.head {
        self.nodes[h].prev = Some(index);
    }
    self.head = Some(index);
    if self.tail is None {
        self.tail = Some(index);
    }
}
```

Wait, if the list was empty, `self.head` is `None` and `self.tail` is `None`. After push_front, `head = Some(index)`, and we need `tail = Some(index)` too. Let me handle that.

```rust
fn push_front(&mut self, index: usize) {
    let node = &mut self.nodes[index];
    node.prev = None;
    node.next = self.head;
    if let Some(h) = self.head {
        self.nodes[h].prev = Some(index);
    }
    self.head = Some(index);
    if self.tail.is_none() {
        self.tail = Some(index);
    }
}
```

Hmm, but there's a borrow issue here. `node.next = self.head` — `node` is a mutable borrow of `self.nodes[index]`, and `self.head` is an immutable borrow of `self`. In Rust 2021, this might be OK because they're different fields... Actually, `node` borrows `self.nodes` mutably, and `self.head` borrows `self.head` immutably. These are disjoint fields, so NLL should allow it. But wait, `node` is `&mut self.nodes[index]`, which borrows the whole `self.nodes` vector mutably. And `self.head` borrows `self.head`. These are disjoint, so it should be fine with disjoint borrows.

Actually, let me be careful. `self.nodes[index]` where `self.nodes` is a `Vec`. Borrowing `self.nodes[index]` mutably borrows the entire `Vec` mutably (since indexing `&mut Vec` gives `&mut T` which requires `&mut Vec`). And `self.head` borrows `self.head` immutably. Since these are different fields of `self`, the borrow checker allows it (this is the disjoint field borrow feature).

But wait, there's `self.nodes[h].prev = Some(index)` inside the `if let Some(h)`. Here `h` is `usize` (copied from `self.head`), so `self.nodes[h]` is a mutable borrow. But we're inside the `if let Some(h) = self.head` block. Hmm, `self.head` in the `if let` is borrowed immutably to check equality with `Some`. Then `h` is a `usize` copy. Then `self.nodes[h].prev = Some(index)` mutably borrows `self.nodes`. But we still have `node = &mut self.nodes[index]` alive from earlier!

So we have `node` (mutable borrow of `self.nodes`) and `self.nodes[h]` (another mutable borrow of `self.nodes`). If `h != index`, these are disjoint within the Vec, but the borrow checker might not track element-level disjointness for `&mut Vec`. Actually, `&mut self.nodes[index]` creates a `&mut Node` that borrows the whole `Vec`. Then `&mut self.nodes[h]` creates another `&mut Node`. Two simultaneous mutable borrows of the same `Vec` — this is NOT allowed, even for different elements.

So I need to restructure to avoid this. Let me not hold `node` across the `if let`.

Let me rewrite:

```rust
fn push_front(&mut self, index: usize) {
    let old_head = self.head;
    self.nodes[index].prev = None;
    self.nodes[index].next = old_head;
    if let Some(h) = old_head {
        self.nodes[h].prev = Some(index);
    }
    self.head = Some(index);
    if self.tail.is_none() {
        self.tail = Some(index);
    }
}
```

Here I copy `old_head = self.head` first, then do the mutations. This avoids holding a borrow.

Actually, let me reconsider. `self.nodes[index].prev = None;` — this is a mutable borrow of `self.nodes[index]`, released after the statement. Then `self.nodes[index].next = old_head;` — released. Then `if let Some(h) = old_head` — `old_head` is a local `usize` (well, `Option<usize>`), no borrow of self. `self.nodes[h].prev = Some(index);` — mutable borrow, released. `self.head = Some(index);` — immutable borrow of `self.head`, released. `if self.tail.is_none()` — immutable borrow, released. `self.tail = Some(index);` — mutable borrow, released.

Great, this works because each statement's borrow is released before the next.

Let me define the node structure and the helpers. Actually, let me reconsider whether to use `Option<usize>` or sentinel nodes. Sentinel nodes (dummy head and tail) often make the code cleaner. Let me use sentinels.

With sentinels:
- `nodes[0]` is the dummy head (sentinel).
- `nodes[1]` is the dummy tail (sentinel).
- `head_sentinel.next` points to the first real node (most recently used).
- `tail_sentinel.prev` points to the last real node (least recently used).

Hmm, but then I need to be careful that sentinels are never removed from the Vec (their indices stay valid). And I need to add them in `new`.

Actually, using sentinel nodes in a Vec-based linked list means the sentinels occupy fixed indices. When I remove a real node, I could leave a gap in the Vec (the index becomes unused) or reuse it. To keep it simple, I'll just leave gaps (never reuse indices). The Vec grows as needed but that's fine for 50,000 entries.

Wait, but actually there's a subtlety. If I never reuse indices, the Vec keeps growing. For a cache with capacity 50,000, we might insert and remove many times, causing the Vec to grow large. But the problem says "tests use a cache with 50,000 entries", so maybe they don't do millions of operations. Let me not worry too much, but I could reuse freed indices to keep the Vec bounded. Let me keep it simple first and consider reuse.

Actually, let me reconsider. Let me not use sentinels and instead use `head: Option<usize>` and `tail: Option<usize>`. This is cleaner in terms of not having dummy nodes. But the removal logic has more cases. Let me go with sentinels actually, as it simplifies the linked list operations (no edge cases for empty list).

Hmm, let me think about which is cleaner. Let me go with the sentinel approach but be careful.

Actually, you know what, let me reconsider the whole design. Let me use `std::collections::LinkedList`? No, because I need to get from a key to a node pointer, and `LinkedList`'s `Iter` doesn't give easy node access. The index-based approach is better.

Let me go with a custom doubly-linked list using a Vec of nodes and indices, with sentinel nodes.

Let me define:

```rust
use std::collections::HashMap;
use std::hash::Hash;

struct Node<K, V> {
    key: K,
    value: V,
    prev: usize,  // index of prev node
    next: usize,  // index of next node
}
```

Hmm, using `usize` for prev/next with sentinels. Let me set up:
- Index 0 = HEAD sentinel.
- Index 1 = TAIL sentinel.
- Real nodes start at index 2.

HEAD.next = index of first real node, or 1 (TAIL) if empty.
TAIL.prev = index of last real node, or 0 (HEAD) if empty.

Let me write helper methods:

```rust
impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    fn remove_node(&mut self, index: usize) {
        let prev = self.nodes[index].prev;
        let next = self.nodes[index].next;
        self.nodes[prev].next = next;
        self.nodes[next].prev = prev;
    }
    
    fn push_front(&mut self, index: usize) {
        let next = self.nodes[HEAD].next;
        self.nodes[index].prev = HEAD;
        self.nodes[index].next = next;
        self.nodes[next].prev = index;
        self.nodes[HEAD].next = index;
    }
}
```

With sentinels, `remove_node` and `push_front` don't need edge-case handling because sentinels always exist. 

Wait, but I need to make sure that when removing, `prev` and `next` are valid indices (they point to sentinels or real nodes). Since sentinels always exist, this is fine.

Let me define constants:
```rust
const HEAD: usize = 0;
const TAIL: usize = 1;
```

In `new`:
```rust
pub fn new(capacity: usize) -> Self {
    let mut nodes = Vec::new();
    nodes.push(Node { key: K::default()... });
    ...
}
```

Hmm, I need to push two sentinel nodes. But `Node` requires `key: K` and `value: V`, which I can't easily construct (no default). Let me use `unsafe` or a different approach.

Option 1: Use `Vec::with_capacity` and push sentinels with placeholder data. But I need placeholder K and V. I can't construct arbitrary K and V.

Option 2: Store sentinels differently. Maybe I don't use a `Node` for sentinels. Let me use two separate structures or store `Option<Node>`.

Alternative: Don't use sentinels. Use `head: Option<usize>` and `tail: Option<usize>`. This avoids needing to construct sentinel `Node`s.

Let me go with that. So:

```rust
pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, usize>,
    nodes: Vec<Node<K, V>>,
    head: Option<usize>,  // most recently used
    tail: Option<usize>,  // least recently used
}

struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<usize>,
    next: Option<usize>,
}
```

Now the operations:

`remove_node(index)`:
```rust
fn remove_node(&mut self, index: usize) {
    let node = &mut self.nodes[index];
    let prev = node.prev;
    let next = node.next;
    node.prev = None;
    node.next = None;
    // Now update neighbors
    match (prev, next) {
        (Some(p), Some(n)) => {
            self.nodes[p].next = Some(n);
            self.nodes[n].prev = Some(p);
        }
        (Some(p), None) => {
            // removing tail
            self.tail = Some(p);
            self.nodes[p].next = None;
        }
        (None, Some(n)) => {
            // removing head
            self.head = Some(n);
            self.nodes[n].prev = None;
        }
        (None, None) => {
            // removing the only node
            self.head = None;
            self.tail = None;
        }
    }
}
```

Wait, there's a borrow issue again. `let node = &mut self.nodes[index];` borrows `self.nodes` mutably. Then `self.nodes[p].next = Some(n);` borrows `self.nodes` mutably again. Two mutable borrows of `self.nodes`. Not allowed.

I need to drop `node` before mutating neighbors. Let me extract prev and next first, then drop node:

```rust
fn remove_node(&mut self, index: usize) {
    let (prev, next) = {
        let node = &mut self.nodes[index];
        node.prev = None;
        node.next = None;
        (node.prev, node.next)  // but this needs node alive...
    };
    ...
}
```

Hmm, extracting from node at end of block. Let me do:

```rust
fn remove_node(&mut self, index: usize) {
    let (prev, next) = {
        let node = &mut self.nodes[index];
        (node.prev, node.next)
    };  // node dropped here
    // Now mutate neighbors
    match (prev, next) {
        (Some(p), Some(n)) => {
            self.nodes[p].next = Some(n);
            self.nodes[n].prev = Some(p);
        }
        ...
    }
}
```

Wait, `(node.prev, node.next)` — these are `Option<usize>` which are `Copy`, so they're copied out. Good. And `node` is dropped at the end of the block. Then we can mutate `self.nodes[p]` etc. 

Actually, I realize I don't even need to set `node.prev = None` since I'm removing it from the list anyway. But it doesn't hurt. Let me just extract prev and next:

```rust
fn remove_node(&mut self, index: usize) {
    let (prev, next) = {
        let node = &mut self.nodes[index];
        (node.prev, node.next)
    };
    match (prev, next) {
        (Some(p), Some(n)) => {
            self.nodes[p].next = Some(n);
            self.nodes[n].prev = Some(p);
        }
        (Some(p), None) => {
            self.tail = Some(p);
            self.nodes[p].next = None;
        }
        (None, Some(n)) => {
            self.head = Some(n);
            self.nodes[n].prev = None;
        }
        (None, None) => {
            self.head = None;
            self.tail = None;
        }
    }
}
```

`push_front(index)` (add at head, most recently used):
```rust
fn push_front(&mut self, index: usize) {
    let old_head = self.head;
    self.nodes[index].prev = None;
    self.nodes[index].next = old_head;
    if let Some(h) = old_head {
        self.nodes[h].prev = Some(index);
    }
    self.head = Some(index);
    if self.tail.is_none() {
        self.tail = Some(index);
    }
}
```

`pop_back()` (remove from tail, least recently used), returns the index and removes from map too:
```rust
fn pop_back(&mut self) -> Option<usize> {
    let tail = self.tail?;
    self.remove_node(tail);
    Some(tail)
}
```

Wait, but `remove_node` sets the node's prev/next to None but doesn't remove it from `self.nodes`. So the node stays in the Vec (as a gap). That's fine for correctness but the Vec grows. Let me handle reuse later if needed.

Actually, for the map, I need to remove the key when I pop. Let me do that in the caller.

`move_to_front(index)`:
```rust
fn move_to_front(&mut self, index: usize) {
    // If already at front, do nothing
    if self.head == Some(index) {
        return;
    }
    self.remove_node(index);
    self.push_front(index);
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
```

For `clear`, the task says it's exempt from O(1). So clearing is fine.

```rust
pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    if self.capacity == 0 {
        return Some((key, value));
    }
    if let Some(&index) = self.map.get(&key) {
        // Update value and move to front
        self.move_to_front(index);
        // Replace value
        let old = std::mem::replace(&mut self.nodes[index].value, value);
        return None;
    }
    // New key
    if self.map.len() >= self.capacity {
        // Evict least recently used
        let evicted = self.pop_back().unwrap();
        let node = self.nodes.remove(evicted); // remove from Vec to reuse? 
        // Actually remove_node doesn't remove from Vec. Let me use nodes.remove.
        // But nodes.remove shifts all subsequent elements, O(n). Hmm.
        ...
    }
    // Add new node
    let index = self.nodes.len();
    self.nodes.push(Node { key: key.clone()... });
    ...
}
```

Hmm, wait. There are issues here.

1. When evicting, `pop_back` returns the index but leaves a gap in the Vec. If I want to reuse that slot, I'd use `self.nodes.remove(evicted)`, but that's O(n) due to shifting. That would violate O(1) average.

2. When adding a new node, I push to the Vec, getting a new index. But if there are gaps, I'd want to reuse a freed slot.

Let me think about how to keep O(1) while reusing slots.

Option A: Don't reuse slots. Just push new nodes and leave gaps. The Vec grows unboundedly. For a cache with capacity C, over many operations, the Vec could grow much larger than C. But each operation is still O(1) (amortized, since Vec push is amortized O(1)). The memory grows, but time is O(1) per op. The task says "constant time on average", so this is acceptable time-wise. But memory could be an issue for long-running tests.

Hmm, but actually, the test says "50,000 entries". If the test does a fixed number of operations, the Vec won't grow too much. But if it does millions of put operations, the Vec could grow to millions. Let me think about whether to reuse.

Option B: Reuse freed slots using a free list (stack of freed indices). When I remove a node, push its index to a free list. When I add a new node, pop from the free list if available, else push a new node. This keeps the Vec bounded by the number of nodes ever alive simultaneously, which is bounded by capacity (roughly). Wait, not exactly — it's bounded by the max number of simultaneously-live nodes, which is at most capacity. Actually with reuse, the Vec size stays around capacity. Let me use this approach.

But wait, there's a subtlety with reuse and references. If I reuse a slot, any existing references to that slot's value become invalid. But since we always remove from the map and list before reusing, and references are only held transiently (within a single method call), this should be fine.

Actually, let me reconsider. The issue with reuse is that `std::mem::replace` or swapping values could cause problems if references are held. But in our design, references are only returned from within a method and dropped before the next method call. So reuse is safe.

Let me implement the free list approach:

```rust
pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, usize>,
    nodes: Vec<Node<K, V>>,
    free: Vec<usize>,  // free list of reusable indices
    head: Option<usize>,
    tail: Option<usize>,
}
```

Hmm, but if I reuse indices, I need to make sure the node data is properly reset. When I pop a node from the free list, I need to initialize its key/value/prev/next.

Let me think about `put` with reuse:

```rust
pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    if self.capacity == 0 {
        return Some((key, value));
    }
    if let Some(&index) = self.map.get(&key) {
        // Update value and move to front
        self.move_to_front(index);
        let old = std::mem::replace(&mut self.nodes[index].value, value);
        return None;
    }
    // New key
    if self.map.len() >= self.capacity {
        // Evict least recently used
        let evicted = self.pop_back().unwrap();
        self.map.remove(&self.nodes[evicted].key);
        self.free.push(evicted);
    }
    // Add new node
    let index = match self.free.pop() {
        Some(idx) => {
            let node = &mut self.nodes[idx];
            node.key = key;  // hmm, can't move key while...
            ...
        }
        None => {
            let index = self.nodes.len();
            self.nodes.push(Node { ... });
            index
        }
    };
    ...
}
```

This is getting complicated. Let me think about how to set the key and value in a reused slot.

For a reused slot, I have `&mut self.nodes[idx]`. I want to replace its key and value. Since I'm going to remove it from the list anyway (it's in the free list, not in the list), its prev/next are irrelevant. Let me set:

```rust
let idx = self.free.pop().unwrap();
let node = &mut self.nodes[idx];
node.key = key;
node.value = value;
node.prev = None;
node.next = None;
```

But wait, `key` and `value` are owned by the method. `node.key = key` moves `key` into the node. That's fine.

Hmm, but there's a subtlety: I need to clone the key for the map. The map stores `K`, and I need `K: Clone`. So `self.map.insert(key.clone(), index)`. And the node stores the original `key`. Let me do:

```rust
self.map.insert(key.clone(), index);
node.key = key;
```

OK let me now also reconsider: do I even need `K: Clone`? The map needs a copy of the key to look up. The node needs the key too (for eviction, I need the key to remove from the map). So yes, I need to store the key in both the map and the node. Using `K: Clone`, I store `key.clone()` in the map and `key` in the node. Alternatively, I could store the key only in the node and use a custom hash map lookup, but that's more complex. The bound `K: Eq + Hash + Clone` is given, so cloning is expected.

Actually, wait. Let me reconsider. For lookup by key, I need to find the node. The map is `HashMap<K, usize>`. To look up, I need a `K` (or a way to hash a `&K`). `HashMap::get` takes `&Q where K: Borrow<Q>`. So I can pass `key` (a `&K`) and it works with `K: Eq + Hash`. I don't need to clone for lookup. I only need to clone when inserting (to store a copy in the map). So `K: Clone` is needed for insertion. Good.

Let me now write the full `put`:

```rust
pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    if self.capacity == 0 {
        return Some((key, value));
    }
    if let Some(&index) = self.map.get(&key) {
        self.move_to_front(index);
        let old = std::mem::replace(&mut self.nodes[index].value, value);
        return None;
    }
    // New key
    if self.map.len() >= self.capacity {
        let evicted = self.pop_back().unwrap();
        let evicted_key = std::mem::replace(&mut self.nodes[evicted].key, K::clone... );
        // Hmm, I need to get the key out to remove from map.
        ...
    }
    ...
}
```

Wait, removing the key from the map requires the key. `self.map.remove(&self.nodes[evicted].key)` — this takes a reference to the key, which works with `HashMap::remove` (takes `&Q`). So:

```rust
let evicted = self.pop_back().unwrap();
self.map.remove(&self.nodes[evicted].key);
self.free.push(evicted);
```

`HashMap::remove` takes `&Q where K: Borrow<Q>, Q: Hash + Eq`. So `self.map.remove(&self.nodes[evicted].key)` where `&self.nodes[evicted].key` is `&K`, so `Q = K`. That works.

But wait, `pop_back` calls `remove_node`, which sets the node's prev/next to None. Then I access `self.nodes[evicted].key` to remove from map. Then push `evicted` to free list. Then later reuse it.

Hmm, but there's a borrow issue: `pop_back()` borrows `self` mutably and returns `usize`. After it returns, the borrow is released. Then `self.map.remove(&self.nodes[evicted].key)` — `&self.nodes[evicted].key` borrows `self.nodes` immutably, and `self.map.remove` borrows `self.map` mutably. Disjoint fields, so OK. Then `self.free.push(evicted)` borrows `self.free` mutably. OK.

Now adding the new node:

```rust
let index = match self.free.pop() {
    Some(idx) => {
        let node = &mut self.nodes[idx];
        node.key = key;
        node.value = value;
        node.prev = None;
        node.next = None;
        idx
    }
    None => {
        let index = self.nodes.len();
        self.nodes.push(Node {
            key,
            value,
            prev: None,
            next: None,
        });
        index
    }
};
self.push_front(index);
self.map.insert(key, index);
```

Wait, in the `Some(idx)` branch, I move `key` and `value` into the node. In the `None` branch, I also move `key` and `value` into the new Node. But `key` and `value` are used in both branches — that's fine because only one branch executes.

Then after determining `index`, I call `self.push_front(index)` and `self.map.insert(key, index)`. But `key` was moved in the `Some` branch! So I can't use it in `self.map.insert(key, index)`.

Let me restructure. I need a copy of the key for the map. Let me clone the key first:

```rust
pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    if self.capacity == 0 {
        return Some((key, value));
    }
    if let Some(&index) = self.map.get(&key) {
        self.move_to_front(index);
        let old = std::mem::replace(&mut self.nodes[index].value, value);
        return None;
    }
    // New key
    if self.map.len() >= self.capacity {
        let evicted = self.pop_back().unwrap();
        self.map.remove(&self.nodes[evicted].key);
        self.free.push(evicted);
    }
    let index = match self.free.pop() {
        Some(idx) => {
            let node = &mut self.nodes[idx];
            node.key = key.clone();
            node.value = value.clone();
            node.prev = None;
            node.next = None;
            idx
        }
        None => {
            let index = self.nodes.len();
            self.nodes.push(Node {
                key,
                value,
                prev: None,
                next: None,
            });
            index
        }
    };
    self.push_front(index);
    self.map.insert(key, index);
    None
}
```

Here I clone the key and value when reusing. Since reuse only happens after capacity operations, and cloning is O(1) (well, cloning K could be O(size of K), but that's inherent to the type). Actually, cloning is fine. But wait, cloning value on every reuse — is that wasteful? For the common case (cache at capacity, inserting new keys), we reuse freed slots and clone. Hmm.

Actually, let me reconsider. When we insert a brand-new key and the cache is full, we evict one and add one. The freed slot is reused. We clone key and value into it. That's one clone per put. That's acceptable.

But actually, do I even need to clone? Let me think. In the reuse branch, I set `node.key = key.clone()`. Why clone? Because I later do `self.map.insert(key, index)`, which needs to move `key`. So I need a copy for the node and the original for the map. Alternatively, I could move `key` into the node and clone for the map:

```rust
Some(idx) => {
    let node = &mut self.nodes[idx];
    node.key = key;  // move
    node.value = value;  // move
    node.prev = None;
    node.next = None;
    idx
}
```
But then `key` and `value` are moved, and I can't use them in `self.map.insert(key, index)`. So I'd need to clone before. Hmm.

Let me just clone for the map:
```rust
self.map.insert(key.clone(), index);
```
and move key/value into the node in the reuse branch. But in the `None` branch, key/value are moved into the Node. So I can't clone after. Let me structure it so I clone before the match:

Actually, the cleanest: clone the key once at the start for the map, and move the original into the node.

Wait, but for the existing-key case, I don't need to clone (I just replace the value). Let me handle that separately.

For the new-key case:
```rust
let key_for_map = key.clone();
let index = match self.free.pop() {
    Some(idx) => {
        let node = &mut self.nodes[idx];
        node.key = key;  // move original
        node.value = value;  // move original
        node.prev = None;
        node.next = None;
        idx
    }
    None => {
        let index = self.nodes.len();
        self.nodes.push(Node { key, value, prev: None, next: None });
        index
    }
};
self.push_front(index);
self.map.insert(key_for_map, index);
```

Hmm wait, in the `Some(idx)` branch, I move `key` into `node.key`. But `node` is `&mut self.nodes[idx]`. And `key` is the parameter. Moving `key` into `node.key` is fine. Then `key` is no longer available, but I use `key_for_map` for the map. Good.

But there's a borrow issue: `let node = &mut self.nodes[idx];` bor

Time is up. Stop thinking and write the final answer now.