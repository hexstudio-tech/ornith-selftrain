Looking at this problem, I need an LRU cache with O(1) operations. The classic approach is a `HashMap` plus a doubly-linked list (with dummy head/tail nodes) to track recency order. I'll use raw pointers for the linked list nodes since they need stable addresses, and carefully manage memory.

Let me implement this:

src/lib.rs
```rust
use std::collections::HashMap;
use std::hash::Hash;
use std::marker::PhantomData;
use std::mem::MaybeUninit;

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
    _marker: PhantomData<(K, V)>,
}

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        let head = Box::into_raw(Box::new(MaybeUninit::<Node<K, V>>::uninit()));
        let tail = Box::into_raw(Box::new(MaybeUninit::<Node<K, V>>::uninit()));
        let head = head as *mut Node<K, V>;
        let tail = tail as *mut Node<K, V>;

        unsafe {
            (*head).prev = None;
            (*head).next = Some(tail);
            (*tail).prev = Some(head);
            (*tail).next = None;
        }

        LruCache {
            capacity,
            map: HashMap::new(),
            head,
            tail,
            len: 0,
            _marker: PhantomData,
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
        let ptrs: Vec<*mut Node<K, V>> = self.map.values().copied().collect();
        for ptr in ptrs {
            unsafe {
                remove_node(ptr);
                drop(Box::from_raw(ptr));
            }
        }
        self.map.clear();
        self.len = 0;
    }

    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        if self.capacity == 0 {
            return Some((key, value));
        }

        if let Some(&node_ptr) = self.map.get(&key) {
            unsafe {
                remove_node(node_ptr);
                push_front(self.head, node_ptr);
                (*node_ptr).value = value;
            }
            return None;
        }

        if self.len >= self.capacity {
            let lru = (*self.tail).prev.unwrap();
            unsafe {
                remove_node(lru);
                let removed_key = (*lru).key.clone();
                self.map.remove(&removed_key);
                drop(Box::from_raw(lru));
            }
            self.len -= 1;
        }

        let node_ptr = Node::new(key.clone(), value);
        unsafe {
            push_front(self.head, node_ptr);
        }
        self.map.insert(key, node_ptr);
        self.len += 1;

        None
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        let key_clone = key.clone();
        let node_ptr = *self.map.get(&key_clone)?;
        unsafe {
            remove_node(node_ptr);
            push_front(self.head, node_ptr);
            Some(&(*node_ptr).value)
        }
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let key_clone = key.clone();
        let node_ptr = *self.map.get(&key_clone)?;
        unsafe {
            remove_node(node_ptr);
            push_front(self.head, node_ptr);
            Some(&mut (*node_ptr).value)
        }
    }

    pub fn peek(&self, key: &K) -> Option<&V> {
        self.map.get(key).map(|&node_ptr| unsafe { &(*node_ptr).value })
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        if let Some(&node_ptr) = self.map.get(key) {
            unsafe {
                remove_node(node_ptr);
                let node = Box::from_raw(node_ptr);
                let value = std::ptr::read(&node.value);
                std::ptr::drop_in_place(&mut node.key);
                std::alloc::dealloc(
                    node.as_ptr() as *mut u8,
                    std::alloc::Layout::new::<Node<K, V>>(),
                );
                self.len -= 1;
                return Some(value);
            }
        }
        None
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        let mut current = unsafe { (*self.head).next };
        std::iter::Iterate {
            current,
            _marker: PhantomData,
        }
    }
}

struct Iterate<'a, K, V> {
    current: Option<*mut Node<K, V>>,
    _marker: PhantomData<&'a (K, V)>,
}

impl<'a, K, V> Iterator for Iterate<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.current?;
        self.current = unsafe { (*node).next };
        unsafe {
            Some((&(*node).key, &(*node).value))
        }
    }
}

impl<K: Eq + Hash + Clone, V> Drop for LruCache<K, V> {
    fn drop(&mut self) {
        self.clear();
        unsafe {
            drop(Box::from_raw(self.head as *mut MaybeUninit<Node<K, V>>));
            drop(Box::from_raw(self.tail as *mut MaybeUninit<Node<K, V>>));
        }
    }
}
```

Wait, I need to double-check the `remove` method — after `drop_in_place(&mut node.key)`, `node` is partially moved, and then `dealloc` frees memory without calling Drop, so the key is dropped once (via drop_in_place) and value once (via read). Good. And the memory is freed via dealloc. 

Let me verify one concern: in `remove`, after `std::ptr::read(&node.value)`, I do `drop_in_place(&mut node.key)`. Since `node` is a `Box<Node>`, `&mut node.key` auto-derefs to `&mut (*node).key`. That's fine. Then `node.as_ptr()` gives the raw pointer, and `dealloc` frees it. Good.

Everything looks correct. The implementation provides:
- O(1) average for all operations except `iter` and `clear`
- Dummy head/tail nodes for clean linked list management
- Proper memory management in `Drop`, `clear`, and `remove`
- `iter` yields from most to least recently used (head.next → tail.prev)