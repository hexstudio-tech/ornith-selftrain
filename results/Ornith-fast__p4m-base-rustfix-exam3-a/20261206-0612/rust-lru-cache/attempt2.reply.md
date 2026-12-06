Looking at the errors, I need to fix several issues:
1. `std::iter::Iterate` doesn't exist — use my own `Iterate` struct.
2. `Drop` impl can't have the bounds `K: Eq + Hash + Clone` — separate the node-draining logic into a bound-free helper.
3. `node.as_ptr()` on an owned `Box` needs `Box::as_ptr(&node)`, plus I must `forget` the box to avoid double-free after manual `dealloc`.
4. Raw pointer dereferences need `unsafe` blocks.

src/lib.rs
```rust
use std::alloc::{dealloc, Layout};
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

fn drain_nodes<K, V>(map: &mut HashMap<K, *mut Node<K, V>>) {
    let ptrs: Vec<*mut Node<K, V>> = map.values().copied().collect();
    for ptr in ptrs {
        unsafe {
            remove_node(ptr);
            drop(Box::from_raw(ptr));
        }
    }
    map.clear();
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
        drain_nodes(&mut self.map);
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
            unsafe {
                let lru = (*self.tail).prev.unwrap();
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
            }
            self.map.remove(key);
            self.len -= 1;

            let node = Box::from_raw(node_ptr);
            let value = unsafe { std::ptr::read(&node.value) };
            unsafe { std::ptr::drop_in_place(&mut (*node).key) };
            let ptr = Box::as_ptr(&node);
            std::mem::forget(node);
            unsafe { dealloc(ptr as *mut u8, Layout::new::<Node<K, V>>()) };
            return Some(value);
        }
        None
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        let current = unsafe { (*self.head).next };
        Iterate {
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
        unsafe { Some((&(*node).key, &(*node).value)) }
    }
}

impl<K, V> Drop for LruCache<K, V> {
    fn drop(&mut self) {
        drain_nodes(&mut self.map);
        self.len = 0;
        unsafe {
            drop(Box::from_raw(self.head as *mut MaybeUninit<Node<K, V>>));
            drop(Box::from_raw(self.tail as *mut MaybeUninit<Node<K, V>>));
        }
    }
}
```