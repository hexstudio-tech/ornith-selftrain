Let me implement an LRU cache. The key requirement is that every operation except `iter` and `clear` must take constant time on average.

To achieve O(1) operations, I need:
1. A hash map from key to node for O(1) lookups.
2. A doubly linked list to maintain the order of recently used entries.

Let me design this:

- A doubly linked list of nodes, where each node contains the key, value, and prev/next pointers.
- A hash map `HashMap<K, NodeIndex>` or `HashMap<K, Box<Node>>` mapping keys to nodes.

Actually, let me use a `Vec<Box<Node>>` as a memory pool, or use `std::collections::HashMap` with boxed nodes.

Let me think about the design carefully.

Approach: Use a doubly linked list with a `Vec` of nodes as a memory pool, plus a `HashMap<K, usize>` mapping keys to node indices. This avoids pointer chasing issues with Rust's borrow checker.

Let me define:

```rust
use std::hash::Hash;
use std::collections::HashMap;

struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<usize>,
    next: Option<usize>,
}
```

I'll use a doubly linked list with a head sentinel and a tail sentinel. Actually, let me use index-based approach.

Let me use a `Vec<Box<Node<K, V>>>` as the pool. Each node has `prev: Option<usize>` and `next: Option<usize>` which are indices into the vec.

I'll maintain a free list of indices for reuse.

Let me use sentinel nodes for head and tail to simplify the linked list operations. Actually, with index-based approach, sentinels are a bit tricky. Let me think.

Alternative: Use `std::rc::Rc` or raw pointers. But raw pointers with unsafe is more error-prone.

Let me go with the index-based approach using a Vec pool.

Design:
- `nodes: Vec<Node<K, V>>` - the pool of nodes.
- `key_to_index: HashMap<K, usize>` - maps key to index in nodes.
- `head: Option<usize>`, `tail: Option<usize>` - pointers to the most recently used and least recently used nodes.
- `capacity: usize`.
- `free: Vec<usize>` - indices of freed nodes that can be reused.

Operations on the linked list:
- `push_front(index)`: add node to the front (most recently used).
- `pop_back()`: remove node from the back (least recently used).
- `remove(index)`: remove a node from the middle.
- `move_to_front(index)`: move a node to the front.

Let me write helper functions.

Actually, let me use sentinels to make it cleaner. I'll reserve index 0 as head sentinel and index 1 as tail sentinel. Then:
- `head.next` is the most recently used.
- `tail.prev` is the least recently used.

Hmm, but sentinels take up space in the pool. Let me just handle None cases.

Let me write it carefully.

```rust
use std::hash::Hash;
use std::collections::HashMap;

struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<usize>,
    next: Option<usize>,
}

pub struct LruCache<K, V> {
    nodes: Vec<Node<K, V>>,
    key_to_index: HashMap<K, usize>,
    head: Option<usize>, // most recently used
    tail: Option<usize>, // least recently used
    capacity: usize,
    free: Vec<usize>,
}
```

Let me implement helper methods for the linked list.

```rust
impl<K, V> LruCache<K, V> {
    fn unlink(&mut self, index: usize) {
        let (prev, next) = {
            let node = &mut self.nodes[index];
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

    fn link_front(&mut self, index: usize) {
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
}
```

Wait, I need to be careful with borrow checker. Let me think.

In `link_front`, I get a mutable reference to `self.nodes[index]`, set its fields, then access `self.nodes[h]`. This is fine because the first borrow ends after I set the fields (I don't use `node` after). Actually, `node.next = self.head` reads `self.head` which is fine. Then `self.nodes[h].prev = Some(index)` - here `node` is no longer used, so the borrow ends. Good.

Actually wait, there's a subtlety. `node.next = self.head` - `self.head` is a field of `self`, and `node` is `&mut self.nodes[index]`. This is a simultaneous borrow of `self.nodes[index]` and `self.head`. Rust allows this because they're different fields (disjoint borrows). Good.

Let me reconsider. Actually `node.next = self.head` - reading `self.head` while holding `&mut self.nodes[index]`. Since `head` and `nodes` are different fields, this is a disjoint borrow, which Rust's borrow checker allows. Good.

Now `link_front`:
```rust
fn link_front(&mut self, index: usize) {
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

Hmm, `node.next = self.head` borrows `self` immutably for `self.head` and `node` mutably. After this line, `node` is still alive (it's used later? No, after this line we don't use `node` again). Actually we do use `node` - no we don't. Let me check: after `node.next = self.head`, we use `self.nodes[h]`, `self.head`, `self.tail`. `node` is not used again. So the mutable borrow of `self.nodes[index]` ends after `node.next = self.head`. Good.

Wait, but actually the borrow of `node` extends to the end of the scope in older Rust, but with NLL (non-lexical lifetimes), the borrow ends when `node` is last used. Since `node` is last used in `node.next = self.head`, the borrow ends there. Good.

Now let me think about the allocation of new nodes.

```rust
fn alloc_node(&mut self, key: K, value: V) -> usize {
    let index = if let Some(free_index) = self.free.pop() {
        let node = &mut self.nodes[free_index];
        node.key = key;
        node.value = value;
        free_index
    } else {
        self.nodes.push(Node { key, value, prev: None, next: None });
        self.nodes.len() - 1
    };
    index
}
```

And freeing:
```rust
fn free_node(&mut self, index: usize) {
    self.free.push(index);
}
```

Now the main operations.

`new`:
```rust
pub fn new(capacity: usize) -> Self {
    LruCache {
        nodes: Vec::new(),
        key_to_index: HashMap::new(),
        head: None,
        tail: None,
        capacity,
        free: Vec::new(),
    }
}
```

`capacity`:
```rust
pub fn capacity(&self) -> usize {
    self.capacity
}
```

`len`:
```rust
pub fn len(&self) -> usize {
    self.key_to_index.len()
}
```

`is_empty`:
```rust
pub fn is_empty(&self) -> bool {
    self.key_to_index.is_empty()
}
```

`clear`:
```rust
pub fn clear(&mut self) {
    self.nodes.clear();
    self.key_to_index.clear();
    self.head = None;
    self.tail = None;
    self.free.clear();
}
```

`put`:
```rust
pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    if self.capacity == 0 {
        return Some((key, value));
    }
    if let Some(&index) = self.key_to_index.get(&key) {
        // replace value, move to front
        let old_value = std::mem::replace(&mut self.nodes[index].value, value);
        self.unlink(index);
        self.link_front(index);
        return None;
    }
    // new entry
    if self.len() >= self.capacity {
        // remove least recently used (tail)
        let lru_index = self.tail.expect("cache full but empty");
        let lru_key = std::mem::take... 
    }
    ...
}
```

Hmm, let me think about removing the tail. I need to get the key out of the node. Let me use `std::mem::replace` with a default, or take the node out.

Actually, let me think. To remove the tail node and return its key:

```rust
let lru_index = self.tail.unwrap();
let lru_key = std::mem::replace(&mut self.nodes[lru_index].key, /* need a K */);
```

But I need a default `K`. I can't easily get one. Let me use a different approach.

Option: Use `std::mem::replace` with a placeholder. But `K` doesn't have a default.

Alternative: pop the node out of the vec temporarily. But that's O(n) because of vec removal.

Hmm. Let me think. Actually, I can swap the tail node with the last node in the vec, extract it, then push it back to the free list. But that changes the index of the last node, which I'd need to update in `key_to_index`.

Let me do that:

```rust
// remove least recently used (tail)
let lru_index = self.tail.unwrap();
let last_index = self.nodes.len() - 1;
if lru_index != last_index {
    // swap tail node with last node
    std::mem::swap(&mut self.nodes[lru_index], &mut self.nodes[last_index]);
    // update key_to_index for the swapped node
    let swapped_key = &self.nodes[lru_index].key; // the node now at lru_index (was last)
    self.key_to_index.insert(swapped_key.clone(), lru_index);
}
// now lru_index holds the old tail node
let node = self.nodes.remove(lru_index); // O(1) since it's the last
self.free.push(lru_index);
self.key_to_index.remove(&node.key);
self.tail = node.prev;
if let Some(t) = self.tail {
    self.nodes[t].next = None;
}
```

Wait, `self.nodes.remove(lru_index)` when `lru_index == last_index` removes the last element, which is O(1). Good. And after removal, `self.nodes.len() == last_index`, so `lru_index == self.nodes.len()`. Good.

But wait, there's a borrow issue. Let me restructure.

Actually, let me reconsider. After `std::mem::swap`, the node at `lru_index` is the old last node. I update `key_to_index` to point to `lru_index`. Then I remove `self.nodes[lru_index]` (the old tail). Then push `lru_index` to free. Then update `self.tail`.

Let me write it more carefully:

```rust
if self.len() >= self.capacity {
    let lru_index = self.tail.unwrap();
    let last_index = self.nodes.len() - 1;
    if lru_index != last_index {
        std::mem::swap(&mut self.nodes[lru_index], &mut self.nodes[last_index]);
        // The node now at lru_index was previously at last_index; update its index.
        let key = &self.nodes[lru_index].key;
        self.key_to_index.insert(key.clone(), lru_index);
    }
    // Now the old tail node is at lru_index (which is the last element).
    let removed = self.nodes.remove(lru_index);
    self.free.push(lru_index);
    self.key_to_index.remove(&removed.key);
    self.tail = removed.prev;
    if let Some(t) = self.tail {
        self.nodes[t].next = None;
    }
    // return the removed key and value
    // but we need to return it along with the new entry
}
```

Hmm, this is getting complicated because I need to return the removed entry. Let me restructure `put`.

Actually, let me reconsider the whole `put`:

```rust
pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    if self.capacity == 0 {
        return Some((key, value));
    }
    if let Some(&index) = self.key_to_index.get(&key) {
        // replace value, move to front
        let old_value = std::mem::replace(&mut self.nodes[index].value, value);
        self.unlink(index);
        self.link_front(index);
        return None;
    }
    // new entry
    let removed = if self.len() >= self.capacity {
        Some(self.evict())
    } else {
        None
    };
    let index = self.alloc_node(key, value);
    self.link_front(index);
    self.key_to_index.insert(key, value /* no wait */);
    ...
}
```

Hmm, `alloc_node` takes key and value, so I can't insert key again. Let me restructure.

Let me make `alloc_node` just allocate and return the index, then set key/value.

Actually, let me reconsider. Let me have `alloc_node` take key and value and set them, returning index. Then I insert into `key_to_index` separately.

```rust
pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    if self.capacity == 0 {
        return Some((key, value));
    }
    if let Some(&index) = self.key_to_index.get(&key) {
        std::mem::replace(&mut self.nodes[index].value, value);
        self.unlink(index);
        self.link_front(index);
        return None;
    }
    let removed = if self.len() >= self.capacity {
        Some(self.evict())
    } else {
        None
    };
    let index = self.alloc_node(key, value);
    self.link_front(index);
    self.key_to_index.insert(/* need key */);
    removed
}
```

The problem is `alloc_node` consumes `key`, so I can't use it for `key_to_index.insert`. Let me have `alloc_node` not take the key, or return the key.

Let me restructure `alloc_node` to just return an index with placeholder, then set fields:

Actually, simpler: let me inline the allocation.

```rust
pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    if self.capacity == 0 {
        return Some((key, value));
    }
    if let Some(&index) = self.key_to_index.get(&key) {
        std::mem::replace(&mut self.nodes[index].value, value);
        self.unlink(index);
        self.link_front(index);
        return None;
    }
    let removed = if self.len() >= self.capacity {
        Some(self.evict())
    } else {
        None
    };
    // allocate new node
    let index = if let Some(free_index) = self.free.pop() {
        self.nodes[free_index].key = key.clone();
        self.nodes[free_index].value = value;
        free_index
    } else {
        self.nodes.push(Node { key: key.clone(), value, prev: None, next: None });
        self.nodes.len() - 1
    };
    self.link_front(index);
    self.key_to_index.insert(key, index);
    removed
}
```

Wait, `std::mem::replace(&mut self.nodes[index].value, value)` returns the old value but I discard it. That's fine since we return None. But actually I should just set it. Let me use `self.nodes[index].value = value;`. But then I lose the old value which I don't need. OK.

Actually wait, `std::mem::replace` requires the new value to be owned and returns the old. Since I don't need the old, I can just do `self.nodes[index].value = value;`. That's cleaner.

Now `evict`:
```rust
fn evict(&mut self) -> (K, V) {
    let lru_index = self.tail.expect("evict called on empty cache");
    let last_index = self.nodes.len() - 1;
    if lru_index != last_index {
        std::mem::swap(&mut self.nodes[lru_index], &mut self.nodes[last_index]);
        let key = &self.nodes[lru_index].key;
        self.key_to_index.insert(key.clone(), lru_index);
    }
    let removed = self.nodes.remove(lru_index);
    self.free.push(lru_index);
    self.key_to_index.remove(&removed.key);
    self.tail = removed.prev;
    if let Some(t) = self.tail {
        self.nodes[t].next = None;
    }
    (removed.key, removed.value)
}
```

Wait, there's a borrow issue. `self.key_to_index.remove(&removed.key)` borrows `removed` immutably and `self.key_to_index` mutably. That's fine, different things. Then `self.tail = removed.prev;` moves out of `removed`. Then `removed.key` was already used in remove. Hmm, order: `self.key_to_index.remove(&removed.key)` uses `removed.key`, then `self.tail = removed.prev` uses `removed.prev`, then `(removed.key, removed.value)`. But `removed.key` is used twice - once by reference in remove, once by move. That's fine since the reference borrow ends before the move.

Actually, `self.key_to_index.remove(&removed.key)` - this borrows `removed.key` immutably. Then later `removed.key` is moved. The immutable borrow ends after the `remove` call returns. So it's fine.

But wait, there's a subtle issue: `self.nodes.remove(lru_index)` returns the node, but I also access `self.nodes[t]` afterward. Let me check: `let removed = self.nodes.remove(lru_index);` - this ends the borrow of `self.nodes`. Then `self.free.push(lru_index);` - borrows `self.free`. Then `self.key_to_index.remove(&removed.key)` - borrows `self.key_to_index` and `removed`. Then `self.tail = removed.prev;` - sets `self.tail`, moves `removed.prev`. Then `if let Some(t) = self.tail { self.nodes[t].next = None; }` - borrows `self.nodes[t]`. All sequential, fine.

Hmm wait, but there's an issue with `evict` being called and then `put` continuing. After `evict` returns, `self` is in a consistent state (one fewer entry). Then `alloc_node` adds a new node. Good.

Now `get`:
```rust
pub fn get(&mut self, key: &K) -> Option<&V> {
    let index = *self.key_to_index.get(key)?;
    self.unlink(index);
    self.link_front(index);
    Some(&self.nodes[index].value)
}
```

Wait, there's a borrow issue. `self.unlink(index)` and `self.link_front(index)` borrow `self` mutably. Then `Some(&self.nodes[index].value)` borrows `self.nodes[index].value` immutably and returns it. The mutable borrows end before this. So it's fine.

But wait, `self.unlink(index)` - inside unlink, I do `let (prev, next) = { let node = &mut self.nodes[index]; (node.prev, node.next) };`. This creates a temporary mutable borrow that ends. Then I access `self.nodes[p]` and `self.nodes[n]`. Fine.

`get_mut`:
```rust
pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
    let index = *self.key_to_index.get(key)?;
    self.unlink(index);
    self.link_front(index);
    Some(&mut self.nodes[index].value)
}
```

Same pattern. The mutable borrows from unlink/link_front end before the final `Some(&mut ...)`. Good.

`peek`:
```rust
pub fn peek(&self, key: &K) -> Option<&V> {
    let index = *self.key_to_index.get(key)?;
    Some(&self.nodes[index].value)
}
```

`contains_key`:
```rust
pub fn contains_key(&self, key: &K) -> bool {
    self.key_to_index.contains_key(key)
}
```

`remove`:
```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    let index = *self.key_to_index.remove(key)?;
    self.unlink(index);
    let removed = ...;
    // need to return the value
}
```

Hmm, for remove I need to return the value. Let me think. After unlinking, I need to extract the value from the node. Let me use the swap-with-last approach again.

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    let index = *self.key_to_index.remove(key)?;
    self.unlink(index);
    let last_index = self.nodes.len() - 1;
    if index != last_index {
        std::mem::swap(&mut self.nodes[index], &mut self.nodes[last_index]);
        let key = &self.nodes[index].key;
        self.key_to_index.insert(key.clone(), index);
    }
    let removed = self.nodes.remove(index);
    self.free.push(index);
    if let Some(t) = self.tail {
        // tail might have been affected
    }
    // update tail if needed
    ...
    Some(removed.value)
}
```

Wait, after `unlink(index)`, the node at `index` is now detached from the list (prev.next and next.prev updated). But it's still in the vec. Then I swap it with the last node. The last node's position in the list is unchanged (it's still linked the same way). I update its index in key_to_index. Then I remove the node at `index` (which now holds the old removed node). 

But I need to update the tail pointer if the removed node was the tail. After `unlink(index)`, if `index` was the tail, then `self.tail` should have been updated to `index.prev`. Let me check unlink:

```rust
fn unlink(&mut self, index: usize) {
    let (prev, next) = {
        let node = &mut self.nodes[index];
        (node.prev, node.next)
    };
    match prev {
        Some(p) => self.nodes[p].next = Some(next?), ...
    }
}
```

Wait let me rewrite unlink properly:

```rust
fn unlink(&mut self, index: usize) {
    let (prev, next) = {
        let node = &mut self.nodes[index];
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

So if `index` is the tail (next == None), then `self.tail = prev`. Good. So after unlink, tail is correctly updated.

But then in `remove`, after unlink, I swap `self.nodes[index]` with `self.nodes[last_index]`. If `index` was the tail, then after unlink `self.tail = index.prev`. The node at `last_index` (which is not the tail unless index == last_index) gets moved to `index`. Its `next` is None (it was the tail before). After swap, the node at `index` has next = None. But `self.tail` now points to `index.prev`, whose `next` was set to `next` (None) in unlink... wait let me re-examine.

Hmm, this is getting complicated. Let me reconsider.

Actually, after `unlink(index)`, the node at `index` is detached. Its `prev` and `next` still point to the old neighbors, but the neighbors no longer point back to it. So the node at `index` is isolated.

Now I want to remove it from the vec. If it's the last element, just remove it. Otherwise, swap with last element and remove.

When I swap `self.nodes[index]` with `self.nodes[last_index]`:
- The node that was at `last_index` is now at `index`. I need to update `key_to_index` for this node.
- The node that was at `index` (isolated) is now at `last_index`.

The node at `last_index` (before swap) - is it connected to the list? Yes, unless it's the only node. Its `prev` and `next` are intact. After the swap, it moves to `index`, but its `prev` and `next` pointers still point to the same indices. So the list structure is preserved (the node's neighbors still point to `index` now, since the node is at `index`). Wait, but the node's `prev` and `next` still hold the old indices, which is correct because its neighbors are still at the same indices. And its neighbors' `next`/`prev` point to `index` (where the node now is). So it's consistent. 

But wait, there's a subtlety. Before the swap, the node at `last_index` has some `prev` and `next`. Its neighbors point to `last_index`. After the swap, the node is at `index`, but its `prev` and `next` still say the old indices (correct, neighbors unchanged). But the neighbors' pointers still say `last_index`! Because I only updated `key_to_index`, not the neighbors' pointers.

Oh no, that's a bug. Let me reconsider.

Hmm, when I swap two nodes in the vec, the neighbors of the `last_index` node still have their `next`/`prev` pointing to `last_index`. After the swap, that node is at `index`, but the neighbors point to `last_index`. So the list is broken.

Wait, but the node at `index` (the one being removed) is isolated after unlink. Its neighbors have been updated to point to each other. So the neighbors of `index` don't point to `index` anymore.

Let me reconsider. The issue is only with the node at `last_index`. Its neighbors point to `last_index`. After swapping, that node is at `index`, but its neighbors still point to `last_index`. So I need to update the neighbors of the `last_index` node to point to `index`.

Hmm, this is the classic problem with index-based linked lists and swapping.

Let me reconsider. Actually, the standard approach: when removing a node by swapping with the last, I need to update the neighbor's pointer.

Let me think again. The node at `last_index` has `prev = P` and `next = N`. After unlink(index), the list doesn't include `index`'s old neighbors in a way that... wait, `last_index` is a separate node (assuming index != last_index). Its neighbors P and N still point to `last_index` (via P.next = last_index, N.prev = last_index).

After I swap nodes[index] and nodes[last_index]:
- nodes[index] now contains the old last_index node (with prev=P, next=N).
- nodes[last_index] now contains the old index node (isolated).

Now, P.next still points to last_index, but the node P points to is now the isolated node (wrong). And N.prev still points to last_index (wrong).

So I need to update P.next = index and N.prev = index.

But wait, I have access to P and N via nodes[index].prev and nodes[index].next (after swap, nodes[index] is the old last_index node, so its prev and next are P and N).

So:
```rust
if index != last_index {
    std::mem::swap(&mut self.nodes[index], &mut self.nodes[last_index]);
    // nodes[index] is now the old last_index node
    let p = self.nodes[index].prev;
    let n = self.nodes[index].next;
    if let Some(pp) = p {
        self.nodes[pp].next = Some(index);
    }
    if let Some(nn) = n {
        self.nodes[nn].prev = Some(index);
    }
    let key = &self.nodes[index].key;
    self.key_to_index.insert(key.clone(), index);
}
```

Hmm wait, but this is exactly what `link` would do. Actually, this is getting complicated. Let me reconsider whether I even need the swap.

Alternative approach: Instead of swapping, I can just remove the node at `index` directly, but that's O(n) for a vec. Unless... hmm.

Actually, the swap approach is the standard O(1) approach. Let me just be careful.

Wait, actually, let me reconsider. There might be a simpler way. Let me reconsider the whole design.

Actually, maybe I'm overcomplicating. Let me reconsider using raw pointers or Rc.

Hmm, let me reconsider. The swap approach requires updating neighbors. Let me just do it carefully.

Actually, wait. Let me reconsider `evict`. In `evict`, I remove the tail. The tail's `next` is None. So when I swap tail with last, the tail's next is None, so I only need to update the tail's `prev` (P.next = index). Let me redo evict:

```rust
fn evict(&mut self) -> (K, V) {
    let lru_index = self.tail.expect("evict called on empty cache");
    let last_index = self.nodes.len() - 1;
    if lru_index != last_index {
        std::mem::swap(&mut self.nodes[lru_index], &mut self.nodes[last_index]);
        // nodes[lru_index] is now the old last node
        let p = self.nodes[lru_index].prev;
        if let Some(pp) = p {
            self.nodes[pp].next = Some(lru_index);
        }
        let key = &self.nodes[lru_index].key;
        self.key_to_index.insert(key.clone(), lru_index);
    }
    let removed = self.nodes.remove(lru_index);
    self.free.push(lru_index);
    self.key_to_index.remove(&removed.key);
    self.tail = removed.prev;
    if let Some(t) = self.tail {
        self.nodes[t].next = None;
    }
    (removed.key, removed.value)
}
```

Hmm wait, after swap, `removed.prev` is the prev of the old last node (which is now at lru_index). And `self.tail = removed.prev`. But wait, the old tail (lru_index) had next = None, so it was the tail. After swapping, the old last node is at lru_index. Its prev is P. So the new tail should be P (since the old tail was the last element, removing it makes P the new tail). And `removed.prev` = P. So `self.tail = P`. Then `self.nodes[P].next = None`. Correct.

But wait, I already updated `self.nodes[pp].next = Some(lru_index)` where pp = P. Then I overwrite it with None. That's redundant but not wrong. Actually, let me remove that redundant update. Hmm, but actually the redundant update sets P.next = lru_index, then I set P.next = None. So the net effect is P.next = None. Let me just not do the redundant update.

Actually, let me reconsider. In evict, the node being removed is the tail (lru_index), which has next = None. So it's the last in the list. When I swap it with the actual last node in the vec (last_index), the old last node moves to lru_index. Its prev is P. Now P.next should point to lru_index (since the old last node is now at lru_index and P is its predecessor). Then I remove lru_index from the vec, and P becomes the new tail, so P.next = None.

So the sequence:
1. Swap nodes[lru_index] and nodes[last_index].
2. Update P.next = lru_index (so the list stays consistent with the moved node).
3. Update key_to_index for the moved node.
4. Remove nodes[lru_index] (the old tail).
5. self.tail = P (removed.prev).
6. P.next = None.

Steps 2 and 6 cancel out. So I can skip step 2. Let me simplify:

```rust
fn evict(&mut self) -> (K, V) {
    let lru_index = self.tail.expect("evict called on empty cache");
    let last_index = self.nodes.len() - 1;
    if lru_index != last_index {
        std::mem::swap(&mut self.nodes[lru_index], &mut self.nodes[last_index]);
        let key = &self.nodes[lru_index].key;
        self.key_to_index.insert(key.clone(), lru_index);
    }
    let removed = self.nodes.remove(lru_index);
    self.free.push(lru_index);
    self.key_to_index.remove(&removed.key);
    self.tail = removed.prev;
    if let Some(t) = self.tail {
        self.nodes[t].next = None;
    }
    (removed.key, removed.value)
}
```

Wait, but there's still the issue: after swap, nodes[lru_index] is the old last node with prev = P. When I do `self.tail = removed.prev`, removed is the old tail (at lru_index after... no wait).

Hold on. Let me re-examine. `std::mem::swap(&mut self.nodes[lru_index], &mut self.nodes[last_index])`. Before swap: nodes[lru_index] = old tail (T), nodes[last_index] = old last (L). After swap: nodes[lru_index] = L, nodes[last_index] = T.

Then `let removed = self.nodes.remove(lru_index);` removes nodes[lru_index] = L. So `removed` = L (the old last node), not T!

That's wrong. I want to remove T (the old tail), not L.

Hmm. Let me reconsider. After the swap, T is at last_index. So I should remove last_index, not lru_index.

Wait, I'm confusing myself. Let me restart.

Goal: remove the tail node T (at lru_index) from both the list and the vec.

T is at lru_index. If lru_index == last_index, T is the last element of the vec, so I can just remove it (O(1)).

If lru_index != last_index, T is not the last element. To remove it in O(1), I swap T with the last element L (at last_index), then remove the last element (which is now T).

So:
1. Swap nodes[lru_index] and nodes[last_index]. Now T is at last_index, L is at lru_index.
2. Update L's neighbors to point to lru_index (since L moved from last_index to lru_index).
3. Update key_to_index[L.key] = lru_index.
4. Remove nodes[last_index] (which is T). O(1).
5. Push last_index to free.
6. Update tail: T was the tail, so after removal, the new tail is T's prev = P. But wait, is T still the tail pointer? self.tail = lru_index (pointing to L now). I need to set self.tail = P.

Hmm, let me redo.

Actually, T was the tail, so self.tail = lru_index before removal. After removing T, the new tail is P (T's prev). So self.tail = P.

But L is now at lru_index. L's prev is P (unchanged). So P.next should point to lru_index. And self.tail = P, so P.next should be None (since P is now the tail).

Wait, that's a conflict. Let me think.

Before removal:
- List: ... -> P -> T (tail). L is the last element in the vec but in the list, L is somewhere in the middle (or could be anywhere).

Wait, no. L is the last element in the vec, but in the linked list, L could be anywhere. The tail of the list is T. So L is not necessarily adjacent to T.

Hmm, so L's neighbors are some P' and N'. After moving L to lru_index, P'.next and N'.prev should point to lru_index.

And T (at last_index after swap) is the tail. T's prev is P. After removing T, P becomes the new tail, so P.next = None.

Let me redo:

```rust
fn evict(&mut self) -> (K, V) {
    let lru_index = self.tail.expect("evict called on empty cache"); // T's index
    let last_index = self.nodes.len() - 1; // L's index
    if lru_index != last_index {
        std::mem::swap(&mut self.nodes[lru_index], &mut self.nodes[last_index]);
        // Now T is at last_index, L is at lru_index.
        // Update L's neighbors to point to lru_index.
        let p = self.nodes[lru_index].prev; // L's prev
        let n = self.nodes[lru_index].next; // L's next
        if let Some(pp) = p {
            self.nodes[pp].next = Some(lru_index);
        }
        if let Some(nn) = n {
            self.nodes[nn].prev = Some(lru_index);
        }
        let key = &self.nodes[lru_index].key;
        self.key_to_index.insert(key.clone(), lru_index);
    }
    // Now T is at last_index (or lru_index if they were equal).
    let remove_index = if lru_index == last_index { lru_index } else { last_index };
    let removed = self.nodes.remove(remove_index); // T
    self.free.push(remove_index);
    self.key_to_index.remove(&removed.key);
    // Update tail: T was the tail.
    self.tail = removed.prev; // P
    if let Some(t) = self.tail {
        self.nodes[t].next = None;
    }
    (removed.key, removed.value)
}
```

Hmm wait, but if lru_index == last_index, then removed.prev is T's prev = P, and self.tail = P, P.next = None. Correct.

If lru_index != last_index,

Time is up. Stop thinking and write the final answer now.