Let me analyze the errors:

1. `error[E0133]: call to unsafe function `NonNull::<T>::as_ref` is unsafe` at line 81 - I have `let key = tail.as_ref().key.clone();` inside the `unsafe` block? Wait, let me check. Actually the issue is that this line is inside the `unsafe` block... let me re-read.

Actually looking at line 81:
```rust
        if self.map.len() > self.capacity {
            let tail = self.pop_back();
            let key = tail.as_ref().key.clone();  // line 81
            self.map.remove(&key);
        }
```

Wait, this is inside the `unsafe` block? Let me look at the structure. The `unsafe` block starts at:
```rust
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
```

So the `unsafe` block only wraps `self.push_front(node)`. The `pop_back` call and `tail.as_ref()` are outside the unsafe block. I need to wrap them in unsafe.

2. `warning: variable does not need to be mutable` at line 67 - `let mut box_node` should be `let box_node`.

3. `error[E0382]: use of moved value: `key`` at line 77 - I moved `key` into the Node struct, then try to use it again in `self.map.insert(key, box_node)`. I need to clone it.

4. `error[E0596]: cannot borrow `node` as mutable` at line 155 - `detach` needs `mut node`.

5. `error[E0596]: cannot borrow `prev` as mutable` at line 159 - need `mut prev`.

6. `error[E0596]: cannot borrow `next` as mutable` at line 164 - need `mut next`.

7. `error[E0596]: cannot borrow `node` as mutable` at line 171 - `push_front` needs `mut node`.

8. `error[E0596]: cannot borrow `head` as mutable` at line 175 - need `mut head`.

9. `error[E0133]: call to unsafe function` at line 199 - the `iter` `next` method needs unsafe block.

Also warning: `unused variable: old` at line 63 - I should remove that line or prefix with underscore.

Let me fix all these issues.

For the `put` method, let me rewrite it more carefully. The issue with the move of `key`:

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
            let key = tail.as_ref().key.clone();
            self.map.remove(&key);
        }

        None
    }
```

Let me fix:
- Remove `mut` from `box_node`
- The `key` move issue: I move `key` into the Node, then use it in `insert`. I need to clone it. But actually, I can restructure. Let me clone the key before moving it into the box.

Actually, a cleaner approach: I'll clone the key for the insert. But wait, the key is moved into the Box. So I need to clone it before. Let me do:

```rust
        let key_clone = key.clone();
        let box_node = Box::new(Node {
            key,
            value,
            prev: None,
            next: None,
        });
        let node = NonNull::from(box_node.as_ref());
        unsafe {
            self.push_front(node);
        }
        self.map.insert(key_clone, box_node);
```

Hmm, but that clones the key twice effectively (once for the clone, and the original is moved). Actually only one clone. That's fine for correctness. But there's a subtle issue: I insert into the map after pushing to the front. If the map.insert triggers... no, HashMap doesn't call our code. It's fine.

Wait, but there's a subtle ordering issue. When I do `self.map.insert(key_clone, box_node)`, the map now contains the entry. Then I check capacity. That's fine.

Actually, let me reconsider. There might be a cleaner way. Let me just clone the key:

```rust
        let box_node = Box::new(Node {
            key: key.clone(),
            value,
            prev: None,
            next: None,
        });
        let node = NonNull::from(box_node.as_ref());
        unsafe {
            self.push_front(node);
        }
        self.map.insert(key, box_node);
```

Here I clone key into the box, and move the original key into the map. That's one clone. This is cleaner.

Then for the eviction:
```rust
        if self.map.len() > self.capacity {
            let tail = self.pop_back();
            let key = tail.as_ref().key.clone();
            self.map.remove(&key);
        }
```

This needs to be in an unsafe block. Let me wrap it:
```rust
        if self.map.len() > self.capacity {
            unsafe {
                let tail = self.pop_back();
                let key = tail.as_ref().key.clone();
                self.map.remove(&key);
            }
        }
```

Now for the `detach` and `push_front` methods, I need to make the parameters mutable.

Let me rewrite:

```rust
    unsafe fn detach(&mut self, mut node: NonNull<Node<K, V>>) {
        let (prev, next) = {
            let n = node.as_mut();
            (n.prev, n.next)
        };
        if let Some(mut prev) = prev {
            prev.as_mut().next = next;
        } else {
            self.head = next;
        }
        if let Some(mut next) = next {
            next.as_mut().prev = prev;
        } else {
            self.tail = prev;
        }
    }

    unsafe fn push_front(&mut self, mut node: NonNull<Node<K, V>>) {
        let n = node.as_mut();
        n.prev = None;
        n.next = self.head;
        if let Some(mut head) = self.head {
            head.as_mut().prev = Some(node);
        } else {
            self.tail = Some(node);
        }
        self.head = Some(node);
    }
```

For the iter:
```rust
impl<'a, K, V> Iterator for LruIter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.current?;
        unsafe {
            let r = node.as_ref();
            self.current = r.next;
            Some((&r.key, &r.value))
        }
    }
}
```

Let me also remove the unused `old` variable. Actually in the `get`/`get_mut` path for `put`, I have:
```rust
            let box_node = self.map.get_mut(&key).unwrap();
            let node = box_node.as_mut();
            let old = std::mem::replace(&mut node.value, value);
            return None;
```

The `old` is unused. I should just remove that line since we don't need the old value for the `put` (it returns None). Let me remove it.

Actually wait, let me reconsider the whole `put` logic. When the key already exists, I replace its value and return None. The old value is discarded (not returned). That matches the spec: "if the key is already there, its value is replaced, the entry becomes the most recently used, and the result is `None`". So yes, discard old value.

Let me now write the complete corrected file.

Let me double check the `get` method. After detach and push_front, I do:
```rust
        let box_node = self.map.get_mut(key).unwrap();
        Some(&box_node.value)
```

This is fine because the node is still in the map. Good.

But wait, there's a subtle issue with `get`. I first get a `NonNull` from `self.map.get_mut(key)`, then detach and push_front (which mutates the list but not the map). Then I get_mut again from the map. This is fine.

Actually, let me reconsider. There's a potential issue: `self.map.get_mut(key)?` returns `Option<&mut Box<Node>>`. I convert to NonNull. Then I call `self.detach(node)` and `self.push_front(node)` which take `&mut self`. But I still hold the `&mut Box<Node>` from `get_mut`? No wait, I extract the NonNull first and drop the reference.

Let me look:
```rust
    pub fn get(&mut self, key: &K) -> Option<&V> {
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
        Some(&box_node.value)
    }
```

The `node` NonNull is created inside the block, and the `box_node` reference is dropped at the end of the block. Then detach/push_front use `&mut self`. Then I get_mut again. This is fine.

Hmm, but actually there's a concern: after `detach` and `push_front`, the node's position in the list changes, but the `Box<Node>` in the map still points to the same memory. So `self.map.get_mut(key).unwrap()` gives us the same box, and `&box_node.value` is a valid reference. Good.

Now, one concern about the borrow checker with `get_mut` returning `&mut V`. The returned reference has lifetime tied to `&mut self`. That's fine.

Let me also double-check `remove`:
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

Here I remove the box from the map, get a NonNull, detach it (which needs &mut self), then destructure the box to extract value. The `box_node` is still owned by us at this point. After detach, I drop box_node by destructuring. Good.

Wait, there's a subtle issue. `NonNull::from(box_node.as_ref())` - `box_node.as_ref()` borrows box_node. Then I use `box_node` again in the destructuring. Since the NonNull is created and the borrow ends, this is fine. Actually `NonNull::from` takes ownership of the NonNull (by value), and the reference is temporary. So after that line, box_node is still fully owned. Good.

Let me finalize.

Actually, let me reconsider whether I even need the `detach` in `remove`. When I remove from the map, the node is no longer referenced by the map. But it's still linked in the list (head/tail pointers might point to it). So I need to detach it to keep the list consistent. Yes, detach is needed.

Let me write the final version.

One more thing: the `push_front` when the list is empty. Let me trace: head = None, tail = None. push_front(node): n.prev = None, n.next = None (self.head). head is None, so tail = Some(node). head = Some(node). Good.

When list has one element A (head = tail = A). push_front(B): B.prev = None, B.next = A. head = Some(A), so A.prev = Some(B). tail = Some(B)? No wait: `if let Some(mut head) = self.head` - head is Some(A), so A.prev = Some(B). We don't set tail here. Then self.head = Some(B). tail remains Some(A). So now head = B, tail = A, B.prev = None, B.next = A, A.prev = B, A.next = None. Correct order: B -> A. Good.

Now let me also verify the eviction logic once more. After insert, if len > capacity, pop_back (removes tail), get its key, remove from map. Good.

Let me write it out.

Actually, I realize there might be an issue with how I handle the capacity check. Let me re-examine. The spec says "With capacity 0 nothing is stored and the result is `Some((key, value))`". I handle capacity 0 at the top of put. Good.

Let me finalize the code.

Let me reconsider the `put` for the existing key case once more. I want to make sure the value replacement works. 

```rust
        if let Some(box_node) = self.map.get_mut(&key) {
            let node = NonNull::from(box_node.as_ref());
            unsafe {
                self.detach(node);
                self.push_front(node);
            }
            let box_node = self.map.get_mut(&key).unwrap();
            let node = box_node.as_mut();
            std::mem::replace(&mut node.value, value);
            return None;
        }
```

I removed the `let old = ...` binding. Good. The `std::mem::replace` replaces node.value with the new value and returns the old (discarded). Good.

Now let me write the complete file.