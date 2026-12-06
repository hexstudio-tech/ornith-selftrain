Let me implement an LRU cache. The key challenge is:
1. Constant time operations on average.
2. `iter()` must yield from most recently used to least recently used.

A common approach is to use a `HashMap<K, Node>` combined with a doubly linked list. But there's a complication with Rust's borrow checker when using a doubly linked list with raw pointers or `Rc`/`RefCell`.

Alternatively, I can use a `VecDeque` or `Vec` combined with a `HashMap`. But that would make operations O(n) in the worst case for moving elements.

Wait, let me think about the constraints. Every operation except `iter` and `clear` must take constant time on average. The tests use a cache with 50,000 entries.

Option 1: HashMap + doubly linked list (intrusive). This gives O(1) operations. But implementing an intrusive doubly linked list in Rust is tricky due to borrow checking. We can use raw pointers and unsafe code.

Option 2: HashMap + VecDeque. To move an element to the front, we'd need to remove it from the middle (O(n)) and push to front. That's O(n), not constant.

Option 3: Use a generation counter approach. Hmm.

Let me think about Option 1 more carefully. The intrusive linked list approach:

- Each node has `key`, `value`, `prev`, `next` as `Option<NonNull<Node>>`.
- A `HashMap<K, Node>` or `HashMap<K, Box<Node>>`.

Actually, let me use a `HashMap<K, Box<Node>>` where `Node` contains the key, value, and pointers to prev/next nodes.

Wait, but there's a subtlety. If I store `Box<Node>` in the HashMap, then the node's `prev` and `next` are `Option<NonNull<Node>>`. To manipulate the linked list, I need to get raw pointers.

Let me design:

```rust
use std::collections::HashMap;
use std::hash::Hash;
use std::ptr::NonNull;

struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<NonNull<Node<K, V>>>,
    next: Option<NonNull<Node<K, V>>>,
}

pub struct LruCache<K, V> {
    map: HashMap<K, Box<Node<K, V>>>,
    head: Option<NonNull<Node<K, V>>>,  // most recently used
    tail: Option<NonNull<Node<K, V>>>,  // least recently used
    capacity: usize,
    _marker: PhantomData<(K, V)>,
}
```

Wait, actually I need to be careful. The `Box<Node>` is stored in the HashMap. When I need to move a node to the front, I need to update its pointers and the surrounding nodes' pointers.

Let me think about the linked list operations. I'll maintain `head` (MRU) and `tail` (LRU).

Actually, let me reconsider. The issue with `Box<Node>` in a HashMap is that the Box is allocated on the heap, and its address is stable (the HashMap stores the Box, and the Box points to the Node). So `NonNull<Node>` pointing to the Box's contents is stable as long as the entry stays in the HashMap. Good.

But when I remove an entry from the HashMap, the Box is dropped, freeing the Node. So I need to make sure I don't leave dangling pointers.

Let me write helper functions. Since these operate on raw pointers, I'll use unsafe code.

Actually, this is a well-known pattern. Let me write it carefully.

Let me define the node structure and use a doubly linked list.

```rust
use std::collections::HashMap;
use std::hash::Hash;
use std::ptr::NonNull;
use std::marker::PhantomData;

struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<NonNull<Node<K, V>>>,
    next: Option<NonNull<Node<K, V>>>,
}
```

Hmm, actually, let me think about whether to use `Box<Node>` in the map or `Arc`/`Rc`. `Box<Node>` in the map is simplest. The pointer to the node is `map.get(key).map(|b| NonNull::from(b.as_ref()))`.

Let me write the intrusive list operations as free functions or methods that take `&mut self` and raw pointers.

Actually, let me use a cleaner approach. I'll write methods that manipulate the list given `NonNull<Node>` pointers.

Let me define:
- `remove_node(&mut self, node: NonNull<Node>)`: remove a node from the list (and it's already removed from the map).
- `push_front(&mut self, node: NonNull<Node>)`: add a node to the front (MRU).
- `pop_back(&mut self) -> NonNull<Node>`: remove and return the tail (LRU).

Wait, but for `push_front`, the node is already in the map. Let me think.

Let me restructure. I'll have helper methods:

```rust
unsafe fn detach(&mut self, node: NonNull<Node<K, V>>) {
    let node = node.as_mut();
    if let Some(prev) = node.prev {
        prev.as_mut().next = node.next;
    } else {
        self.head = node.next;
    }
    if let Some(next) = node.next {
        next.as_mut().prev = node.prev;
    } else {
        self.tail = node.prev;
    }
    node.prev = None;
    node.next = None;
}
```

Hmm wait, but I need to be careful with the borrow. `node` is `&mut Node`, and I'm accessing `node.prev` and `node.next` while also mutating through `prev.as_mut()`. Let me collect the values first.

```rust
unsafe fn detach(&mut self, node: NonNull<Node<K, V>>) {
    let (prev, next) = {
        let n = node.as_mut();
        (n.prev, n.next)
    };
    if let Some(prev) = prev {
        prev.as_mut().next = next;
    } else {
        self.head = next;
    }
    if let Some(next) = next {
        next.as_mut().prev = prev;
    } else {
        self.tail = prev;
    }
}
```

This is cleaner.

```rust
unsafe fn push_front(&mut self, node: NonNull<Node<K, V>>) {
    let node = node.as_mut();
    node.prev = None;
    node.next = self.head;
    if let Some(head) = self.head {
        head.as_mut().prev = Some(node);
    } else {
        self.tail = Some(node);
    }
    self.head = Some(node);
}
```

```rust
unsafe fn pop_back(&mut self) -> NonNull<Node<K, V>> {
    let tail = self.tail.expect("pop from empty list");
    self.detach(tail);
    tail
}
```

Now the main operations:

`new`:
```rust
pub fn new(capacity: usize) -> Self {
    LruCache {
        map: HashMap::new(),
        head: None,
        tail: None,
        capacity,
        _marker: PhantomData,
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
    self.map.len()
}
```

`is_empty`:
```rust
pub fn is_empty(&self) -> bool {
    self.map.is_empty()
}
```

`clear`:
```rust
pub fn clear(&mut self) {
    self.map.clear();
    self.head = None;
    self.tail = None;
}
```

`put`:
```rust
pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    if self.capacity == 0 {
        return Some((key, value));
    }
    if let Some(box_node) = self.map.get_mut(&key) {
        let node = NonNull::from(box_node.as_ref());
        // detach and re-insert at front
        unsafe {
            self.detach(node);
            self.push_front(node);
        }
        let box_node = self.map.get_mut(&key).unwrap();
        let node = box_node.as_mut();
        let old = std::mem::replace(&mut node.value, value);
        return None;
    }
    // new entry
    let mut box_node = Box::new(Node {
        key,
        value,
        prev: None,
        next: None,
    });
    let node = NonNull::from(box_node.as_ref());
    unsafe {
        self.push_front(node);
    }
    let inserted = self.map.insert(key, box_node);
    // Note: box_node moved into insert, so we can't use it after.
    // But we already have `node` pointer.
    if self.map.len() > self.capacity {
        // evict LRU
        let tail = self.pop_back();
        // remove from map
        let tail_ref = tail.as_ref();
        let key = &tail_ref.key;
        let removed = self.map.remove(key);
        // removed drops the box, freeing the node
        // But we need to make sure the node's pointers don't dangle.
        // detach already set prev/next to None? No, detach sets them.
        // Actually detach sets prev/next to None on the popped node.
    }
    None
}
```

Wait, there's a subtle issue. After `self.map.insert(key, box_node)`, the `node` pointer still points to the same location (the Box moved into the map, but the Box's contents are at the same address). Actually, `Box::new` allocates, then `insert` moves the Box into the HashMap. Moving a Box doesn't move the underlying allocation. So `node` still points to valid data. Good.

But wait, there's a borrow issue. `let node = NonNull::from(box_node.as_ref());` borrows `box_node` immutably. Then `self.push_front(node)` — `node` is a copy (NonNull is Copy), so no conflict. Then `self.map.insert(key, box_node)` moves `box_node`. That's fine since the immutable borrow ended.

Hmm, but actually `NonNull::from(box_node.as_ref())` creates a reference that lives... let me think. `NonNull::from(&T)` just copies the pointer. The reference doesn't need to live beyond. So `node` is independent. Good.

Actually wait, there's a subtlety with `push_front` taking `node: NonNull` and then `self.head = Some(node)`. That's fine.

Let me reconsider the eviction. After inserting, if `self.map.len() > self.capacity`, I pop the back. But `pop_back` calls `detach`, which modifies the list pointers. Then I remove from the map. When the Box is dropped, the Node is dropped, which drops key and value. That's fine.

But there's a concern: after `pop_back`, the `tail` pointer is returned, and I use `tail.as_ref()` to get the key. Then `self.map.remove(key)`. The `key` is a reference into the node. After `remove`, the node is dropped. Good.

Wait, but `detach` sets `tail.prev` and `tail.next` to None. So when the node is dropped, no dangling pointers. Good.

Actually, let me reconsider. In `pop_back`, I call `self.detach(tail)`. This sets `tail.prev = None` and `tail.next = None` (via the detach function). Then I return `tail`. Then in `put`, I do `let tail_ref = tail.as_ref(); let key = &tail_ref.key;`. Then `self.map.remove(key)`. This removes the Box from the map, dropping the Node. Good.

But there's a borrow issue: `key` borrows from `tail` which borrows from... nothing (it's a raw pointer). And `self.map.remove(key)` borrows `self.map` mutably. `key` is `&K` pointing to data in the dropped... no wait, the node isn't dropped yet. `self.map.remove(key)` — the `key` reference points to the node's key which is still alive (in the map until remove completes). After remove, the node is dropped. But we don't use `key` after. Good.

Hmm, actually there's a subtle issue. `tail.as_ref()` gives `&Node`, and `&tail_ref.key` gives `&K`. Then `self.map.remove(key)`. The `key` is a `&K` that points into the node. But `self.map` is being mutably borrowed. Is there a conflict? The `key` reference points to data inside `self.map` (the node is stored in the map). So we have an immutable borrow of `self.map` (via `key`) and a mutable borrow (via `remove`). 

This is a classic problem. Let me think. `key` is `&K` pointing to the node's key, which is inside `self.map`. When we call `self.map.remove(key)`, Rust needs to borrow `self.map` mutably while `key` holds an immutable borrow into it. This would be a borrow conflict... but actually, `key` is a raw reference (via raw pointer deref), so the borrow checker doesn't track it as borrowing `self.map`. Let me think.

`tail` is `NonNull<Node>`. `tail.as_ref()` returns `&Node<K,V>` — this is a reference created from a raw pointer, so it's an "untracked" borrow. The borrow checker doesn't know it points into `self.map`. So `self.map.remove(key)` where `key: &K` — the borrow checker sees `key` as an independent reference, not borrowing `self`. So no conflict. Good, this is the whole point of using raw pointers.

OK so the unsafe code works because raw pointers bypass the borrow checker.

Let me now think about `get`:
```rust
pub fn get(&mut self, key: &K) -> Option<&V> {
    if self.capacity == 0 {
        return None;
    }
    // Need to move to front and return reference.
    let node = {
        let box_node = self.map.get_mut(key)?;
        NonNull::from(box_node.as_ref())
    };
    unsafe {
        self.detach(node);
        self.push_front(node);
    }
    // Now get the value reference.
    let box_node = self.map.get_mut(key).unwrap();
    Some(&box_node.value)
}
```

Wait, there's a borrow issue. After `detach` and `push_front`, I do `self.map.get_mut(key)`. But `node` is still a raw pointer to the node. The `get_mut` returns a `&mut Box<Node>`. Then `&box_node.value` returns `&V`. This should be fine because `node` (raw pointer) doesn't conflict with the borrow checker.

But wait, there's a subtlety. `self.detach(node)` and `self.push_front(node)` take `&mut self`. Then `self.map.get_mut(key)` takes `&mut self`. These are sequential, so no conflict.

Hmm, but actually there's a problem. In `get`, I return `Option<&V>` with lifetime tied to `&self` (well, `&mut self`). The reference must point to valid data. Since the node stays in the map, it's valid. Good.

But wait, there's a subtle issue with returning a reference after moving the node. When I `detach` and `push_front`, the node's location in memory doesn't change (it's a Box in the HashMap; moving it in the linked list just changes prev/next pointers). So the reference returned is still valid. Good.

Let me reconsider. Actually, `get_mut` returns `Option<&mut V>`. Similar approach:
```rust
pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
    if self.capacity == 0 {
        return None;
    }
    let node = {
        let box_node = self.map.get_mut(key)?;
        NonNull::from(box_node.as_ref())
    };
    unsafe {
        self.detach(node);
        self.push_front(node);
    }
    let box_node = self.map.get_mut(key).unwrap();
    Some(&mut box_node.value)
}
```

`peek`:
```rust
pub fn peek(&self, key: &K) -> Option<&V> {
    if self.capacity == 0 {
        return None;
    }
    self.map.get(key).map(|b| &b.value)
}
```

`contains_key`:
```rust
pub fn contains_key(&self, key: &K) -> bool {
    if self.capacity == 0 {
        return false;
    }
    self.map.contains_key(key)
}
```

Wait, for capacity 0, `contains_key` should return false. `self.map` would be empty anyway, so `self.map.contains_key(key)` returns false. So I don't need the special case. But it doesn't hurt. Actually, let me keep it simple and just use `self.map.contains_key(key)`.

Hmm, but for `peek` and `get`, capacity 0 means nothing is stored, so `self.map` is empty, and `self.map.get(key)` returns None. So I don't strictly need the capacity check either. But let me keep it for clarity/safety. Actually, let me remove unnecessary checks to keep code clean. Actually, let me keep them minimal.

Wait, for `get`, if capacity is 0, the map is empty, so `self.map.get_mut(key)?` returns None. So the early return is redundant. But it's harmless. Let me remove it to keep clean. Actually, let me keep the code clean and remove redundant checks.

Hmm, but there's a subtle issue. Let me reconsider `get` without the capacity check:
```rust
pub fn get(&mut self, key: &K) -> Option<&V> {
    let node = {
        let box_node = self.map.get_mut(key)?;
        NonNull::from(box_node.as_ref())
    };
    unsafe {
        self.detach(node);
        self.push_front(node);
    }
    let box_node = self.map.get_mut(key).unwrap();
    Some(&box_node.value)
}
```

This works even for capacity 0 (map empty, returns None). Good.

`remove`:
```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    let box_node = self.map.remove(key)?;
    let node = NonNull::from(box_node.as_ref());
    unsafe {
        self.detach(node);
    }
    // box_node dropped here, freeing the node
    Some(*box_node)  // wait, box_node is moved into remove? No.
}
```

Hmm, let me reconsider. `self.map.remove(key)` returns `Option<Box<Node>>`. So `box_node` is `Box<Node>`. I need to extract the value. But I also need to detach from the list first.

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    let box_node = self.map.remove(key)?;
    let node = NonNull::from(box_node.as_ref());
    unsafe {
        self.detach(node);
    }
    // Now extract value
    let mut box_node = box_node; // already have it
    let node = box_node.as_mut();
    Some(std::mem::take(&mut node.value))  // requires V: Default
}
```

Hmm, `std::mem::take` requires `V: Default`. The task says values can be any type. So I can't use `mem::take`. I need to use `std::mem::replace` with a fallback, but that requires a value to replace with. 

Alternative: use `Box::into_inner` to get ownership of the Node, then move out key and value. But moving out of a struct field requires either destructuring or `mem::replace`/`mem::take`.

Actually, I can destructure the Box:
```rust
let Box { key: _, value, .. } = *box_node;  // no, can't partially move out of Box easily
```

Hmm. Let me think. `box_node` is `Box<Node>`. I want to extract `value: V` and drop the rest. 

Option: Use `std::ptr::read` to read the value out, then forget the node. But that's unsafe and tricky.

Actually, the cleanest way: since I have the Box, I can do:
```rust
let mut node = *box_node; // move the Node out of the Box
let Node { key: _, value, .. } = node; // destructure, value moved out
```

Wait, `let mut node = *box_node;` moves the Node out of the Box. Then `let Node { key: _, value, .. } = node;` destructures and moves `value` out, dropping `key` and the pointers. This works! And it's safe.

Let me verify: `*box_node` where `box_node: Box<Node>` — dereferencing and moving gives `Node`. Yes, `let node = *box_node;` moves the Node out of the Box (Box's Drop is then a no-op since contents moved out... actually, moving out of a Box via `*box` is allowed and the Box is then empty; when dropped, it doesn't drop the moved-out contents). 

Then `let Node { key: _, value, .. } = node;` — this destructures `node`, moving `value` out and dropping `key` and the two `Option<NonNull>` fields. 

So:
```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    let box_node = self.map.remove(key)?;
    let node = NonNull::from(box_node.as_ref());
    unsafe {
        self.detach(node);
    }
    let Node { key: _, value, .. } = *box_node;
    Some(value)
}
```

Wait, but `NonNull::from(box_node.as_ref())` borrows `box_node` immutably, then later `*box_node` moves it. The borrow ended after `detach`. Good.

Hmm, but there's an ordering issue. I create `node` from `box_node.as_ref()`, then call `self.detach(node)`. Then I move `box_node`. The `detach` uses `node` (raw pointer) to modify the list. After detach, `box_node` is moved. Good.

Actually, wait. Let me reconsider whether I even need `detach` to run before moving. The detach modifies the prev/next of neighboring nodes and head/tail. If I move `box_node` (drop it) before detach, the node's memory is freed, and detach would write to freed memory. So I must detach first. Yes, detach first, then move. Good.

Now `iter`:
```rust
pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
    LruIter {
        current: self.head,
        _marker: PhantomData,
    }
}
```

Where `LruIter` is a struct that walks the linked list from head to tail.

```rust
struct LruIter<'a, K, V> {
    current: Option<NonNull<Node<K, V>>>,
    _marker: PhantomData<&'a ()>,
}

impl<'a, K, V> Iterator for LruIter<'a, K, V> {
    type Item = (&'a K, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        let node = self.current?;
        let node = node.as_ref();
        self.current = node.prev; // wait, direction
        ...
    }
}
```

Wait, head is MRU. I want to yield from head (MRU) to tail (LRU). So I start at `head`, and follow `next` pointers (since next points toward the tail/LRU). Let me check my `push_front`: it sets `node.next = self.head` and `self.head.prev = Some(node)`. So `next` points from MRU toward LRU. And `prev` points from LRU toward MRU. So starting at head and following `next` gives MRU → LRU. 

```rust
fn next(&mut self) -> Option<Self::Item> {
    let node = self.current?;
    let node = node.as_ref();
    let next = node.next;
    self.current = next;
    Some((&node.key, &node.value))
}
```

Wait, I need to be careful with lifetimes. `node` is `&Node` with lifetime `'a` (tied to `&self`). `node.key` and `node.value` have lifetime `'a`. So `Some((&node.key, &node.value))` returns `(&'a K, &'a V)`. Good.

But `self.current = next` where `next: Option<NonNull<Node>>`. That's fine.

Let me double check the lifetime. The iterator holds `current: Option<NonNull<Node<K,V>>>` and `_marker: PhantomData<&'a ()>`. The returned references have lifetime `'a`. Since the nodes live as long as the cache (which outlives the iterator because of `&'a self`), this is valid.

Hmm, actually I need `_marker` to carry the lifetime `'a` so the borrow checker knows the references are valid for `'a`. Let me use `PhantomData<&'a Node<K, V>>` or `PhantomData<&'a ()>`. Actually, since `current` already holds `NonNull<Node>` which is `'a`-related... hmm, `NonNull` is not lifetime-parameterized. So I need the PhantomData to enforce `'a`. Let me use `PhantomData<&'a ()>`.

Actually, let me reconsider. The `next` method returns `(&'a K, &'a V)`. The compiler needs to verify that the references are valid for `'a`. The `current` field is `Option<NonNull<Node<K,V>>>`. When I do `node.as_ref()`, I get `&Node` — but what lifetime? `NonNull::as_ref` returns `&T` with an unbounded lifetime (it's unsafe and the compiler trusts you). So the lifetime isn't automatically tied to `'a`. I need the PhantomData to constrain it.

Let me use `PhantomData<&'a Node<K, V>>`. This tells the compiler that the iterator conceptually holds a reference to a Node for lifetime `'a`, so the returned references can be `'a`.

Hmm, actually, let me think again. The standard pattern is:

```rust
struct LruIter<'a, K, V> {
    current: Option<NonNull<Node<K, V>>>,
    _marker: PhantomData<&'a Node<K, V>>,
}
```

And the `next` returns `(&'a K, &'a V)`. The PhantomData<&'a Node> ensures the lifetime is enforced.

Actually, I realize there might be an issue. Let me just make the iterator hold the lifetime and return references with that lifetime. Let me write it and test.

Let me reconsider the whole design and write clean code.

Actually, I realize there might be a subtle issue with `push_front` and `detach` when the list has one element or is empty. Let me trace through.

`detach` on a single node (head == tail == node):
- `prev = None`, `next = None`.
- `if let Some(prev) = prev` → None, so `self.head = next = None`.
- `if let Some(next) = next` → None, so `self.tail = prev = None`.
- Result: head = None, tail = None. Correct.

`push_front` on empty list:
- `node.prev = None`, `node.next = self.head = None`.
- `if let Some(head) = self.head` → None, so `self.tail = Some(node)`.
- `self.head = Some(node)`.
- Result: head = node, tail = node. Correct.

`push_front` on non-empty list:
- `node.prev = None`, `node.next = self.head`.
- `if let Some(head) = self.head` → Some, so `head.prev = Some(node)`.
- `self.head = Some(node)`.
- Result: node is new head, points to old head. Old head's prev is node. Correct.

`pop_back`:
- `tail = self.tail`.
- `detach(tail)`.
- return tail.
Correct.

Now let me trace `put` with a new entry and eviction.

Capacity 2. Put A.
- map empty, no existing.
- Create Box for A. node = &A.
- push_front(A): head = A, tail = A.
- map.insert(A, box). map.len() = 1.
- 1 > 2? No.
- return None.

Put B.
- Similar. head = B, B.next = A, A.prev = B. tail = A.
- map.len() = 2. 2 > 2? No.

Put C.
- New. Create Box for C. push_front(C): head = C, C.next = B, B.prev = C. tail = A.
- map.len() = 3. 3 > 2? Yes.
- pop_back(): tail = A. detach(A): A.prev = None, A.next = None. B.prev = None (was A). head = C, tail = B.
- return A's key/value.
- map now has B, C. Correct.

Now get B (should move to front).
- map.get_mut(B) → box. node = &B.
- detach(B): B.prev = None, B.next = C. Wait, B.prev was C (from push_front of C), B.next was A but A was removed... 

Hold on. Let me re-trace. After putting C and evicting A:
- List: C → B (C.next = B, B.prev = C). tail = B.
- Wait, when we pushed C, C.next = B (old head), B.prev = C. So list is C → B. tail = B (unchanged, was A... no wait).

Let me re-trace carefully.

After put A: head = A, tail = A. A.prev = None, A.next = None.
After put B: 
- push_front(B): B.prev = None, B.next = A (old head). A.prev = Some(B). head = B.
- List: B → A. B.prev = None, B.next = A. A.prev = B, A.next = None. tail = A.
After put C:
- push_front(C): C.prev = None, C.next = B (old head). B.prev = Some(C). head = C.
- List: C → B → A. C.prev = None, C.next = B. B.prev = C, B.next = A. A.prev = B, A.next = None. tail = A.
- map.len() = 3 > 2. pop_back(): tail = A. detach(A): A.prev = B, A.next = None. 
  - `if let Some(prev) = A.prev` → Some(B). B.next = A.next = None.
  - `if let Some(next) = A.next` → None. tail = A.prev = B.
  - A.prev = None, A.next = None.
  - Result: head = C, tail = B. List: C → B. B.next = None.
  - Return A. Remove A from map.
- map has B, C.

Now get B:
- map.get_mut(B) → box_B. node = &B.
- detach(B): B.prev = C, B.next = None.
  - `if let Some(prev) = B.prev` → Some(C). C.next = B.next = None.
  - `if let Some(next) = B.next` → None. tail = B.prev = C.
  - B.prev = None, B.next = None.
  - Result: head = C, tail = C. List: C only.
- push_front(B): B.prev = None, B.next = C (old head). C.prev = Some(B). head = B.
  - List: B → C. B.prev = None, B.next = C. C.prev = B, C.next = None. tail = C.
- Return &B.value.
- Correct: B is now MRU, C is LRU.

Great, the logic works.

Now, one concern: in `get`, after `detach` and `push_front`, I call `self.map.get_mut(key).unwrap()`. But `node` (raw pointer) is still valid. And `get_mut` returns `&mut Box<Node>`. Then `Some(&box_node.value)`. The lifetime is tied to `&mut self`. Good.

But wait, there's a subtle borrow issue. `node` is used in `detach` and `push_front` (both take `&mut self`). Then `self.map.get_mut(key)`. These are all sequential mutable borrows of `self`, so no conflict. Good.

Now, let me reconsider the `put` function's borrow issues more carefully.

```rust
pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
    if self.capacity == 0 {
        return Some((key, value));
    }
    if let Some(box_node) = self.map.get_mut(&key) {
        let node = NonNull::from(box_node.as_ref());
        unsafe {
            self.detach(node);
            self.push_front(node);
        }
        let box_node = self.map.get_mut(&key).unwrap();
        let node = box_node.as_mut();
        let old = std::mem::replace(&mut node.value, value);
        return None;
    }
    // new entry
    let mut box_node = Box::new(Node {
        key,
        value,
        prev: None,
        next: None,
    });
    let node = NonNull::from(box_node.as_ref());
    unsafe {
        self.push_front(node);
    }
    self.map.insert(key, box_node);
    if self.map.len() > self.capacity {
        let tail = self.pop_back();
        let key = tail.as_ref().key;  // move key out? No, borrow.
        // Hmm, I need the key to remove from map.
        ...
    }
    None
}
```

Wait, there's an issue. After `self.map.insert(key, box_node)`, `box_node` is moved into the map. Then I call `self.pop_back()` which returns `tail: NonNull<Node>`. Then I need to remove the tail from the map. I get the key via `tail.as_ref().key`. But `key` is `K`, and I can't move it out of `tail.as_ref()` (that's a reference). I need `&K`.

```rust
let tail = self.pop_back();
let tail_ref = tail.as_ref();
let key = &tail_ref.key;
self.map.remove(key);
```

`self.map.remove(key)` — `key: &K` points into the tail node (which is still in the map until remove). After remove, the node is dropped. But `key` is a raw-derived reference, so no borrow conflict. Good.

But wait, there's a subtle issue. `self.pop_back()` returns `tail`, and `tail.as_ref()` borrows the node. Then `self.map.remove(key)` borrows `self.map` mutably. Since `key` is derived from a raw pointer (not tracked by borrow checker as borrowing self.map), there's no conflict. Good.

Actually, hold on. Let me reconsider. `pop_back` calls `detach` which modifies the list. After `pop_back`, the tail node is detached from the list (prev/next = None). Then I remove it from the map. Good.

Let me also double-check: after `self.map.insert(key, box_node)`, the `node` pointer (from `NonNull::from(box_node.as_ref())`) still points to the correct location. Because `insert` moves `box_node` (the Box) into the map. Moving a Box doesn't reallocate; the Node stays at the same address. So `node` is still valid. Good.

But actually, wait. There's a subtle issue. `let node = NonNull::from(box_node.as_ref());` — this borrows `box_node` immutably to get a reference, then creates a NonNull. The borrow ends immediately (NonNull is Copy). Then `self.push_front(node)` uses `node` (a copy). Then `self.map.insert(key, box_node)` moves `box_node`. Since the immutable borrow ended, this is fine. Good.

Now, let me reconsider the case where `put` replaces an existing entry. After `detach` and `push_front`, I do `self.map.get_mut(&key).unwrap()` and then `std::mem::replace(&mut node.value, value)`. This replaces the value in place. The node stays in the map at the same location. Good. Return None.

Wait, but there's a borrow issue. `let node = NonNull::from(box_node.as_ref());` where `box_node` is the `&mut Box<Node>` from `get_mut`. Then `self.detach(node)` and `self.push_front(node)`. Then `self.map.get_mut(&key).unwrap()` returns a new `&mut Box<Node>`. Then `box_node.as_mut()` — wait, I reused the name `box_node`. Let me rename.

```rust
if let Some(box_node) = self.map.get_mut(&key) {
    let node = NonNull::from(box_node.as_ref());
    unsafe {
        self.detach(node);
        self.push_front(node);
    }
    let box_node = self.map.get_mut(&key).unwrap();
    let node = box_node.as_mut();
    let old = std::mem::replace(&mut node.value, value);
    return None;
}
```

Here, the first `box_node` is dropped at the end of the `if let` block scope... actually, the first `box_node` borrow ends after `NonNull::from`. Then after detach/push_front, I create a new `box_node` via `get_mut`. This is fine.

Hmm wait, actually there's a subtle issue. The first `box_node` is `&mut Box<Node>` borrowed from `self.map`. It lives until the end of the `if let` block. But I reassign `box_node` inside, which shadows. The shadowing ends the first borrow and starts a new one. But between them, I call `self.detach` and `self.push_front` which take `&mut self`. Is the first `box_node` borrow still active during those calls? 

`let node = NonNull::from(box_node.as_ref());` — this creates `node` from the borrow. The borrow of `box_node` (the `&mut Box`) — does it extend? `box_node.as_ref()` returns `&Node` borrowing from `box_node`. `NonNull::from(&Node)` copies the pointer. So the `&Node` borrow ends after `NonNull::from`. But the `box_node` variable itself is still in scope (it's `&mut Box<Node>`). Does holding `box_node: &mut Box<Node>` conflict with `self.detach(node)` which takes `&mut self`?

Yes! `box_node` is a mutable borrow of `self.map` (via `self.map.get_mut`). While `box_node` is in scope, `self` is mutably borrowed. So `self.detach(node)` would conflict.

Hmm, but the code compiles because... let me think. Actually, `box_node` is used only in `NonNull::from(box

Time is up. Stop thinking and write the final answer now.