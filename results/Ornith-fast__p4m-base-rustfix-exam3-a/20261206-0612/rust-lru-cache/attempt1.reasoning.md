Let me implement an LRU cache. The key challenge is that every operation except `iter` and `clear` must take constant time on average.

To achieve this, I'll use a combination of:
1. A `HashMap<K, Node>` mapping keys to nodes
2. A doubly-linked list to maintain the order of recently used entries

The doubly-linked list will track the order from most recently used to least recently used.

Let me design the data structure:

```rust
use std::hash::Hash;
use std::collections::HashMap;

struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<*mut Node<K, V>>,
    next: Option<*mut Node<K, V>>,
}

pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, *mut Node<K, V>>,
    head: *mut Node<K, V>,  // dummy head
    tail: *mut Node<K, V>,  // dummy tail
    len: usize,
}
```

Wait, using raw pointers with linked lists is tricky because of borrow checking. Let me think about the design carefully.

Actually, let me use a doubly-linked list with dummy head and tail nodes. The head.next is the most recently used, and tail.prev is the least recently used.

Let me implement this carefully.

```rust
use std::hash::Hash;
use std::collections::HashMap;

struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<&mut Node<K, V>>,
    next: Option<&mut Node<K, V>>,
}
```

Hmm, but using references in a linked list is problematic because we can't have multiple mutable references. We need raw pointers.

Let me use raw pointers. The tricky part is the borrow checker. Let me think about how to structure this.

Actually, let me reconsider. The standard approach for LRU cache in Rust uses raw pointers for the linked list nodes. Let me write it carefully.

```rust
use std::hash::Hash;
use std::collections::HashMap;

struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<*mut Node<K, V>>,
    next: Option<*mut Node<K, V>>,
}

impl<K, V> Node<K, V> {
    fn new(key: K, value: V) -> *mut Self {
        Box::into_raw(Box::new(Node {
            key,
            value,
            prev: None,
            next: None,
        }))
    }
}

pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, *mut Node<K, V>>,
    head: *mut Node<K, V>,
    tail: *mut Node<K, V>,
    len: usize,
}
```

Let me implement helper functions for inserting a node right after head (most recently used) and removing a node.

```rust
unsafe fn push_front<K, V>(head: *mut Node<K, V>, node: *mut Node<K, V>) {
    let next = (*head).next.unwrap();
    (*node).prev = Some(head);
    (*node).next = Some(next);
    (*head).next = Some(node);
    (*next).prev = Some(node);
}

unsafe fn remove_node<K, V>(node: *mut Node<K, V>, head: *mut Node<K, V>, tail: *mut Node<K, V>) {
    let prev = (*node).prev.unwrap();
    let next = (*node).next.unwrap();
    (*prev).next = Some(next);
    (*next).prev = Some(prev);
    (*node).prev = None;
    (*node).next = None;
}
```

Now the methods:

```rust
impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        let head = Node::new(unsafe { std::mem::uninitialized() }, unsafe { std::mem::uninitialized() });
        // Actually, we need dummy nodes. Let me use a different approach.
    }
}
```

Hmm, dummy nodes are tricky. Let me think.

Actually, I'll create dummy head and tail nodes. They don't need valid key/value data. Let me use a sentinel approach.

Actually, let me reconsider. Using `Box::into_raw` with dummy nodes means I need to allocate them. Let me create dummy nodes that hold some placeholder data.

Let me use a cleaner approach. I'll create the head and tail dummy nodes with dummy key/value.

Actually, for dummy nodes, I can just allocate a Node with dummy values. Let me do:

```rust
pub fn new(capacity: usize) -> Self {
    let head = Box::into_raw(Box::new(Node {
        key: unsafe { std::mem::uninitialized() },
        value: unsafe { std::mem::uninitialized() },
        prev: None,
        next: None,
    }));
    ...
}
```

Using `std::mem::uninitialized()` is unsafe and deprecated. Let me think of a better way.

Alternative: I can wrap the dummy nodes in `MaybeUninit` or just use a dummy value. Actually, since key and value are generic, I can't easily create a dummy value without a default.

Hmm, let me use a different approach for the linked list. Instead of dummy nodes, I can use `Option` for head and tail pointers, but that makes the operations more complex.

Actually, the cleanest is to use dummy nodes. For the dummy nodes, I can use `std::mem::MaybeUninit`. Let me think...

Actually, a common trick: allocate the node, but for dummy nodes we don't care about the key/value. But we still need valid memory. Let me use `MaybeUninit`:

```rust
use std::mem::MaybeUninit;

let head = Box::into_raw(Box::new(MaybeUninit::<Node<K, V>>::uninit()));
```

But then accessing `(*head).next` requires casting. This is getting complicated.

Let me reconsider. Maybe I don't need dummy nodes. Let me use a linked list with head and tail as Option pointers.

Actually, let me reconsider the whole design. Let me use a simpler approach where I track the head (most recently used) and tail (least recently used) as raw pointers, and handle the empty case.

Hmm, but operations get complicated with the Option.

Let me go with dummy nodes but use a clever trick. Since I need to allocate dummy nodes, and I can't create arbitrary K and V, let me use `MaybeUninit` for the dummy allocation.

Actually, here's a clean approach. Let me define the dummy nodes to hold `MaybeUninit`:

Wait, let me just use a different structure. Let me make the head and tail be pointers to dummy nodes that I allocate with `Box::new` using `MaybeUninit::uninit().assume_init()`.

Let me write:

```rust
use std::mem::MaybeUninit;

pub fn new(capacity: usize) -> Self {
    let head = Box::into_raw(Box::new(MaybeUninit::<Node<K, V>>::uninit()));
    let tail = Box::into_raw(Box::new(MaybeUninit::<Node<K, V>>::uninit()));
    // ...
}
```

Then access as `unsafe { &mut *(head as *mut Node<K, V>) }`.

This works but is a bit awkward. Let me think if there's a cleaner way.

Alternative approach: Use indices into a Vec of nodes instead of pointers. This avoids the pointer aliasing issues and makes it safer. But then `get` returning `&V` requires care.

Actually, let me think about the `get` and `get_mut` methods that return references. The challenge with a linked list using pointers is that to return `&V`, I need to hold a reference to the node while also moving it in the list (to mark it as most recently used). 

The standard trick: 
1. Get the pointer to the node from the map.
2. Clone the key (so we can look it up again).
3. Remove the node from the list.
4. Push it to the front.
5. Return a reference to the value.

But there's a borrow issue: we hold a `&mut` to the node while removing and reinserting. Let me think.

Actually, the trick is to use `std::ptr::read` to move the node out, or to use unsafe to get a reference.

Let me look at how typical implementations do this.

A common approach:

```rust
pub fn get(&mut self, key: &K) -> Option<&V> {
    // Clone the key to avoid borrow issues
    let key_clone = key.clone();
    // Get the node pointer
    let node_ptr = self.map.get(&key_clone)?; // returns &*mut Node
    let node_ptr = *node_ptr;
    
    // Remove from current position
    unsafe {
        remove_node(node_ptr, self.head, self.tail);
        // Push to front
        push_front(self.head, node_ptr);
    }
    
    // Now return a reference to the value.
    // But we need to make sure the node isn't dropped.
    // We can use ptr::addr_of! or just cast.
    unsafe { Some(&(*node_ptr).value) }
}
```

The issue is that after removing and reinserting the node, the node is still valid (it's still in the list, just in a different position). So returning `&(*node_ptr).value` should be fine as long as the node isn't dropped.

But wait, there's a subtle issue: the `remove_node` and `push_front` functions take `&mut` references or use `*` dereferences. Let me make sure the node isn't borrowed mutably elsewhere.

Actually, the problem is the borrow checker. When I have `node_ptr: *mut Node`, and I do `remove_node(node_ptr, ...)`, inside `remove_node` I do `(*node).prev` etc. This creates temporary `&mut` references that are dropped at the end of the function. So after `remove_node` returns, I can access `(*node_ptr).value` again.

But there's a subtlety: the returned reference `&(*node_ptr).value` must not alias with any other borrow. Since `remove_node` and `push_front` complete before I return the reference, this should be fine.

Actually wait, there's a real issue. The reference returned by `get` has lifetime tied to `&mut self`. The node is stored in the linked list, and the linked list is owned by `self`. So the reference is valid as long as `self` is alive and the node isn't moved or dropped. Since nodes are heap-allocated and don't move (their address is stable via the pointer), this is fine.

But hold on—the reference returned must be `&'a V` where `'a` is the lifetime of `&mut self`. But if I return `&(*node_ptr).value`, the compiler sees this as a reference derived from `self` (since `node_ptr` came from `self.map`). Actually, `node_ptr` is a raw pointer, so the compiler doesn't automatically tie its lifetime to `self`. Let me think.

Hmm, `node_ptr` is `*mut Node<K, V>` obtained from `self.map`. Raw pointers don't carry lifetime information. So `&(*node_ptr).value` would have some lifetime, but the compiler needs to know it's valid. Actually, raw pointers are considered to have 'static-like validity in terms of the type system, but we're responsible for ensuring the data is actually valid.

Let me think about whether this compiles. The signature is `pub fn get(&mut self, key: &K) -> Option<&V>`. The returned `&V` has the same lifetime as `&mut self`. When I do `&(*node_ptr).value`, since `node_ptr` is a raw pointer, the compiler will infer the lifetime. Raw pointer dereferences produce references with the "shortest" possible lifetime, but it needs to match the return type. Since there's no other constraint, it should unify with the `&mut self` lifetime. Actually, I think this works because raw pointer deref gives a reference whose lifetime can be anything.

Wait, actually there might be an issue. Let me reconsider. When you dereference a `*mut T`, you get `T` (an rvalue), and taking `&` of it gives `&T` with a fresh lifetime. The compiler will try to unify this with the return type's lifetime. Since the return type is `Option<&'a V>` where `'a` is `&mut self`'s lifetime, and there's no other constraint on the fresh lifetime, it should be fine.

Actually, I recall that this pattern works in practice. Let me just write it and be careful.

Let me reconsider the dummy node approach. I'll use `MaybeUninit` for dummy nodes.

Actually, let me reconsider. There's a cleaner way to handle dummy nodes. Let me define the Node to hold the data, and for dummy nodes, I'll just allocate them with uninitialized memory using `MaybeUninit`.

Let me write the full implementation:

```rust
use std::collections::HashMap;
use std::hash::Hash;
use std::mem::MaybeUninit;

struct Node<K, V> {
    key: K,
    value: V,
    prev: Option<*mut Node<K, V>>,
    next: Option<*mut Node<K, V>>,
}

// Helper functions for the linked list
unsafe fn push_front<K, V>(head: *mut Node<K, V>, node: *mut Node<K, V>) {
    let next = (*head).next.unwrap();
    (*node).prev = Some(head);
    (*node).next = Some(next);
    (*head).next = Some(node);
    (*next).prev = Some(node);
}

unsafe fn remove_node<K, V>(node: *mut Node<K, V>) {
    let prev = (*node).prev.unwrap();
    let next = (*node).next.unwrap();
    (*prev).next = Some(next);
    (*next).prev = Some(prev);
    (*node).prev = None;
    (*node).next = None;
}

pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, *mut Node<K, V>>,
    head: *mut Node<K, V>,
    tail: *mut Node<K, V>,
    len: usize,
}

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        // Create dummy head and tail nodes
        let head = Box::into_raw(Box::new(MaybeUninit::<Node<K, V>>::uninit()));
        let tail = Box::into_raw(Box::new(MaybeUninit::<Node<K, V>>::uninit()));
        let head = head as *mut Node<K, V>;
        let tail = tail as *mut Node<K, V>;
        
        unsafe {
            (*head).next = Some(tail);
            (*head).prev = None;
            (*tail).prev = Some(head);
            (*tail).next = None;
        }
        
        LruCache {
            capacity,
            map: HashMap::new(),
            head,
            tail,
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
        // Remove all real nodes
        let mut node_ptrs: Vec<*mut Node<K, V>> = self.map.values().cloned().collect();
        for ptr in node_ptrs {
            unsafe {
                remove_node(ptr);
                drop(Box::from_raw(ptr));
            }
        }
        self.map.clear();
        self.len = 0;
    }
    
    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        // If capacity is 0, return the entry
        if self.capacity == 0 {
            return Some((key, value));
        }
        
        // If key exists, replace value and move to front
        if let Some(&node_ptr) = self.map.get(&key) {
            unsafe {
                remove_node(node_ptr);
                push_front(self.head, node_ptr);
                (*node_ptr).value = value;
            }
            return None;
        }
        
        // New entry
        // If full, remove LRU
        if self.len >= self.capacity {
            let lru = (*self.tail).prev.unwrap();
            unsafe {
                remove_node(lru);
                let key = (*lru).key.clone();
                drop(Box::from_raw(lru));
                self.map.remove(&key);
            }
            self.len -= 1;
        }
        
        // Insert new node at front
        let node_ptr = Node::new(key, value);
        unsafe {
            push_front(self.head, node_ptr);
        }
        self.map.insert(key, node_ptr);
        self.len += 1;
        
        None
    }
    ...
}
```

Wait, there's an issue with `Node::new`. Let me define it.

Actually, I realize there might be a borrow issue in `put` when I do `self.map.get(&key)` and then later `self.map.insert(key, node_ptr)`. The `get` returns a reference to the value in the map, which is `&*mut Node`. I extract the raw pointer `node_ptr` and then the borrow ends. Then I can insert. Let me make sure I don't hold the borrow.

Let me restructure:

```rust
if let Some(&node_ptr) = self.map.get(&key) {
    // node_ptr is a copy of the raw pointer, borrow ends here
    ...
}
```

Since `node_ptr` is `*mut Node` (Copy), `*node_ptr` copies it out and the borrow of `self.map` ends. Good.

Now for `Node::new`:

```rust
impl<K, V> Node<K, V> {
    fn new(key: K, value: V) -> *mut Self {
        Box::into_raw(Box::new(Node {
            key,
            value,
            prev: None,
            next: None,
        }))
    }
}
```

OK let me continue with the other methods.

```rust
pub fn get(&mut self, key: &K) -> Option<&V> {
    let key_clone = key.clone();
    let node_ptr = *self.map.get(&key_clone)?;
    unsafe {
        remove_node(node_ptr);
        push_front(self.head, node_ptr);
    }
    unsafe { Some(&(*node_ptr).value) }
}
```

Wait, there's a problem. After `remove_node` and `push_front`, I access `(*node_ptr).value`. But `remove_node` and `push_front` take `node_ptr` by value (it's a raw pointer, Copy). So after those calls, I can access `(*node_ptr).value`. Good.

But there's a subtle issue: the reference `&(*node_ptr).value` — its lifetime. Since `node_ptr` is a raw pointer, the reference lifetime is inferred. It needs to match `&mut self`'s lifetime. I believe this works.

Hmm, wait. Actually, there's a potential issue. When I do `self.map.get(&key_clone)`, this creates a borrow of `self.map` (and thus `self`). The `?` returns early if None. If Some, I get `&*mut Node` and copy it to `node_ptr`. The borrow ends after the copy. Then I call `remove_node` and `push_front` which use `self.head`. But wait, `self.head` is accessed while... no, `self.map` borrow ended. But `self.head` is a different field. Since I'm not holding a borrow of `self` anymore (the `get` borrow ended), I can access `self.head`. Good.

Actually, wait. `self.map.get(&key_clone)` borrows `self.map` immutably. This borrow lasts until `node_ptr` is extracted. Since `node_ptr` is a copy (raw pointer), the immutable borrow of `self.map` ends. Then I can mutably access `self.head` via `push_front(self.head, ...)`. 

Hmm, but actually there's a subtlety with reborrowing. Let me just make sure the code compiles. I'll extract the pointer immediately.

Let me reconsider: `let node_ptr = *self.map.get(&key_clone)?;` — here `self.map.get(&key_clone)` returns `Option<&*mut Node>`, and `*` dereferences to get `*mut Node` (Copy), assigning to `node_ptr`. The temporary `Option<&*mut Node>` is dropped at the end of this statement. So the borrow ends. Good.

Now `get_mut`:

```rust
pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
    let key_clone = key.clone();
    let node_ptr = *self.map.get(&key_clone)?;
    unsafe {
        remove_node(node_ptr);
        push_front(self.head, node_ptr);
    }
    unsafe { Some(&mut (*node_ptr).value) }
}
```

Same pattern.

`peek`:

```rust
pub fn peek(&self, key: &K) -> Option<&V> {
    self.map.get(key).map(|&node_ptr| unsafe { &(*node_ptr).value })
}
```

Here `self.map.get(key)` borrows `self` immutably. `.map(...)` — inside the closure, I access `(*node_ptr).value`. The reference's lifetime is tied to the immutable borrow of `self`. Good. This should work.

`contains_key`:

```rust
pub fn contains_key(&self, key: &K) -> bool {
    self.map.contains_key(key)
}
```

`remove`:

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    if let Some(&node_ptr) = self.map.get(key) {
        unsafe {
            remove_node(node_ptr);
            let node = Box::from_raw(node_ptr);
            self.len -= 1;
            Some(node.value)
        }
    } else {
        None
    }
}
```

Wait, `Box::from_raw(node_ptr)` converts the raw pointer back to a `Box`, which will drop the Node when the Box goes out of scope. I extract `node.value` before the Box is dropped (actually the value is moved out). Let me be careful: `let node = Box::from_raw(node_ptr);` creates a Box owning the Node. Then `Some(node.value)` moves `node.value` out of the box. But wait, moving a field out of a Box... `node.value` where `node` is `Box<Node>`. I need to dereference: `(*node).value` or `node.value` (Box derefs). Moving `node.value` out of `*node` — this is a partial move. After that, `node` (the Box) still owns the Node but the value field is moved out. When the Box is dropped, it will drop the Node with a moved-out value... that's a problem because the value was moved.

Hmm, actually, if I move `node.value` out, then `node` has a "partially moved" value. When the Box drops, it tries to drop the Node, but `value` was moved out, so it won't drop `value` (it was already moved). Actually, Rust's drop semantics: if you move a field out of a struct, the struct is left in a "partially moved" state, and when it's dropped, the moved-out field is not dropped again. So `Some(node.value)` moves the value out, and the Box drop won't double-drop. Wait, but can you even move a field out of a Box like that? Let me think.

`node.value` — `node` is `Box<Node<K,V>>`. `node.value` auto-derefs to `(*node).value`. Moving a field out of a place behind a deref... I think this requires the Box to be moved or use `ptr::read`. Actually, partial moves out of deref places are allowed in some cases but can be tricky.

Let me use a safer approach: use `std::ptr::read` to extract the value, then drop the Box.

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    if let Some(&node_ptr) = self.map.get(key) {
        unsafe {
            remove_node(node_ptr);
            let node = Box::from_raw(node_ptr);
            let value = std::ptr::read(&node.value);
            // node is now partially moved; we need to prevent its drop from dropping value
            std::mem::forget(node);
            self.len -= 1;
            Some(value)
        }
    } else {
        None
    }
}
```

Hmm, `std::mem::forget(node)` prevents the Box from dropping the Node, so we don't double-free the key/value. And we've read the value out. But the key is still in the Node, and we forgot the Box, so the key won't be dropped either. That's a memory leak of the key. Let me handle the key drop too.

Actually, let me reconsider. Let me drop the key and value manually:

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    if let Some(&node_ptr) = self.map.get(key) {
        unsafe {
            remove_node(node_ptr);
            let node = Box::from_raw(node_ptr);
            let key = std::ptr::read(&node.key);
            let value = std::ptr::read(&node.value);
            std::mem::forget(node); // prevent double drop
            self.len -= 1;
            Some(value)
        }
    } else {
        None
    }
}
```

Here I read both key and value out using `ptr::read`, then `forget` the Box so it doesn't drop the (now-read) fields. This properly frees the Node's memory (via forget? no—forget prevents dropping the Node's contents, but does it free the allocation?).

Wait, `std::mem::forget` on a `Box` — does it free the allocation? No! `forget` prevents the destructor from running, which for a Box means it won't free the allocation. That's a memory leak!

So I should NOT forget the Box. Let me reconsider.

The issue: I want to free the Node's memory but not double-drop the key/value.

Option: read the value out, then let the Box drop (which drops the Node, but the value was moved out so it won't be dropped again). Let me check if moving a field out of a Box is allowed.

Actually, the cleanest way:

```rust
let node = Box::from_raw(node_ptr);
let key = std::ptr::read(&node.key);
let value = std::ptr::read(&node.value);
// Now free just the node memory without dropping key/value
std::ptr::drop_in_place(&mut *node);
```

`drop_in_place(&mut *node)` drops the Node in place (which would try to drop key and value again — bad).

Hmm. Let me think differently.

The simplest correct approach: extract the value, and let the Box own-dropping handle the rest.

Actually, let me reconsider the partial move. In Rust, you CAN move a field out of a Box if the Box is not used afterward in a way that requires the field. Let me test mentally:

```rust
let node = Box::from_raw(node_ptr); // Box<Node<K, V>>
let value = node.value; // move value out of *node
// node is now partially moved, `value` field is gone
// When node drops, it drops key but not value (value was moved)
```

Is this valid? Partial moves through deref... I believe `node.value` where `node: Box<Node>` does a partial move of the `value` field. After this, `node` is in a partially moved state. When it goes out of scope, its destructor runs, dropping `key` (still present) but not `value` (moved out). This should be fine and free the allocation properly.

But wait, there's a catch: to move a field out of `*node`, Rust needs the place to be "movable". For a Box, `(*node).value` is a place behind a deref. Moving out of it... I think this is allowed as long as you don't use `node` afterward in a way that needs the whole thing. Since the Box's Drop will still run and it's fine.

Hmm, actually, I recall that moving out of a `Box<T>` field is allowed because Box implements Deref and partial moves through Deref are allowed for the final field access. Let me just be safe and use `ptr::read` + manual drop.

Let me do this:

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    if let Some(&node_ptr) = self.map.get(key) {
        unsafe {
            remove_node(node_ptr);
            let node = Box::from_raw(node_ptr);
            let value = std::ptr::read(&node.value);
            // Prevent the Box's Drop from dropping value (already read).
            // We still want to free the allocation and drop the key.
            // Use drop_in_place on the key, then drop the Box (which drops remaining).
            // Actually, simplest: drop key explicitly, then forget won't free...
        }
    }
}
```

This is getting complicated. Let me use the cleanest approach:

Read value out with ptr::read, then drop the key manually, then free the node memory with a raw deallocation.

Actually, the simplest robust approach:

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    if let Some(&node_ptr) = self.map.get(key) {
        unsafe {
            remove_node(node_ptr);
            let node = Box::from_raw(node_ptr);
            let value = std::ptr::read(&node.value);
            std::mem::forget(node); // DON'T do this, leaks memory
        }
    }
}
```

No. Let me think again.

OK here's the clean approach. The Node contains key and value. I want to extract value. I'll do:

```rust
let node = Box::from_raw(node_ptr);
// Move value out safely
let value = std::ptr::read(&node.value);
// Now drop the key (the other field)
std::ptr::drop_in_place(&mut node.key);
// Now the Node's fields are moved/dropped. Free the allocation.
drop(node); // Box::drop will try to drop the Node again... 
```

No, `drop(node)` calls Box's Drop which drops the whole Node, including the already-dropped key and value. That's a double-drop.

Ugh. The issue is that Box<Node>'s Drop runs Node's Drop, which drops all fields.

The cleanest solution: Don't use Box<Node>. Instead, allocate the Node and manage it manually. Or, use a trick where I move the value out via ptr::read and then manually drop only the key, then free the memory.

Let me do:

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    if let Some(&node_ptr) = self.map.get(key) {
        unsafe {
            remove_node(node_ptr);
            let node = Box::from_raw(node_ptr);
            let value = std::ptr::read(&node.value);
            // Drop the key manually
            std::ptr::drop_in_place(&mut node.key);
            // Now free the allocation without calling Node's Drop
            // We need to free the memory. Box::from_raw gave us ownership.
            // We can't use drop(node) because it'd drop the Node.
            // Instead, convert back to raw and deallocate:
            let raw = Box::into_raw(node);
            std::alloc::dealloc(raw as *mut u8, ...);
            self.len -= 1;
            Some(value)
        }
    } else {
        None
    }
}
```

This is getting too complex. Let me step back.

Actually, the partial move approach should work. Let me verify: In Rust, moving a field out of a struct behind a `Box` deref. 

Consider:
```rust
struct Foo { a: i32, b: String }
let b = Box::new(Foo { a: 1, b: "hi".into() });
let s = b.b; // move b.out
// b is now partially moved
```

Does this compile? I believe it does. Partial moves through Deref are allowed. After the move, `b` is in a partially moved state, and when it drops, it drops `a` (i32, Copy so no-op) but not `b` (String, moved out). Actually wait, for the Drop to run correctly, the compiler tracks which fields have been moved out. When `Box<Foo>` drops, it calls `Foo`'s drop, which drops `a` and `b`. But `b` was moved out, so it's not dropped. This is handled by the compiler's partial move tracking.

Hmm, but actually there's a subtlety. When you move a field out of `*b` where `b: Box<Foo>`, the place is `(*b).b`. Moving out of a place behind a deref... The issue is that `Box<Foo>` doesn't have a direct "field b" that you can move out; you have to go through the deref. I think Rust allows this via "partial move through deref". Let me recall... 

Actually, I recall that partial moves through Deref ARE allowed in Rust. For example:

```rust
let v = vec![1, 2, 3]; // Vec<i32>
let first = v[0]; // copy, not move
```

For move:
```rust
struct S { x: String }
let b = Box::new(S { x: "a".into() });
let s = b.x; // Is this allowed?
```

I'm fairly sure this is allowed. Let me just go with it but be prepared to use ptr::read if needed.

Actually, to be safe and avoid any doubt, let me use the ptr::read + forget approach but handle memory correctly.

Wait, actually the cleanest: I'll just extract the value with ptr::read, and then NOT use Box's drop. Instead, I'll manually drop the key and free the memory.

Hmm, let me reconsider. Actually, the simplest and safest:

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    if let Some(&node_ptr) = self.map.get(key) {
        unsafe {
            remove_node(node_ptr);
            let node = Box::from_raw(node_ptr);
            let value = std::ptr::read(&node.value);
            std::mem::forget(node);  // This leaks the node memory!
        }
    }
}
```

No, forget leaks.

OK let me just think about what's cleanest. The Node is heap allocated. I want to:
1. Free the Node's memory.
2. Not double-drop key/value.
3. Return the value.

Approach A: Partial move of value out, let Box drop (drops remaining fields + frees memory).
Approach B: ptr::read value, drop_in_place key, then free memory via raw deallocation.

Let me go with Approach A but verify it compiles. Actually, I'm now fairly confident partial moves through Box deref work. Let me use it. But to extract just the value (not the key), I do:

```rust
let node = Box::from_raw(node_ptr);
let value = node.value; // partial move
// node still owns the Node; when dropped, drops key (value already moved)
self.len -= 1;
Some(value)
```

Wait, but `node.value` — `node` is `Box<Node<K,V>>`. `node.value` auto-derefs to `(*node).value`. Moving `value` out. Then `node` is partially moved. When `node` goes out of scope (end of unsafe block), `Box::drop` runs, which drops the `Node`, which drops `key` (still there) and skips `value` (moved out). And Box frees the memory. 

But there's a concern: does the compiler allow moving a field out through the Box deref when the Box has a Drop impl? Box<Node> — Box<T> implements Drop (it drops T). When you partial-move a field out of `*box`, the compiler needs to track this. I believe it works.

Hmm, actually, I want to be careful. Let me reconsider. There's a known issue: you cannot move out of a place if doing so would leave the owner in an invalid state for its Drop. But for partial moves, Rust handles it via "drop check" on the moved-out fields.

Let me just test it conceptually. I'll write it and if there's an issue, I'll adjust. Actually, since I can't compile here, let me be conservative and use a method I'm 100% sure works.

Approach B (fully manual) is 100% safe:

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    if let Some(&node_ptr) = self.map.get(key) {
        unsafe {
            remove_node(node_ptr);
            let node = Box::from_raw(node_ptr);
            let value = std::ptr::read(&node.value);
            // We need to free the node but not drop value (already read).
            // Drop the key, then deallocate.
            // Actually, let's just read key too and deallocate manually.
            let key = std::ptr::read(&node.key);
            std::ptr::drop_in_place(&mut *node);  // NO - drops key and value again
        }
    }
}
```

Ugh, drop_in_place drops everything.

Let me think about the deallocation approach:

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    if let Some(&node_ptr) = self.map.get(key) {
        unsafe {
            remove_node(node_ptr);
            let node = Box::from_raw(node_ptr);
            let value = std::ptr::read(&node.value);
            // Free the memory without dropping.
            // Convert to raw and dealloc.
            let layout = std::alloc::Layout::new::<Node<K, V>>();
            std::alloc::dealloc(node.as_ptr() as *mut u8, layout);
            self.len -= 1;
            Some(value)
        }
    }
}
```

Wait, `node.as_ptr()` returns `*mut Node<K,V>`, and `dealloc` frees the memory without calling Drop. But I've read `value` out via ptr::read, so `value` won't be dropped (it's not in the memory anymore conceptually, but dealloc doesn't drop anyway). But the `key` in the Node's memory won't be dropped either! That's a leak of the key.

Hmm. So I need to drop the key manually before dealloc:

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    if let Some(&node_ptr) = self.map.get(key) {
        unsafe {
            remove_node(node_ptr);
            let node = Box::from_raw(node_ptr);
            let value = std::ptr::read

Time is up. Stop thinking and write the final answer now.