Let me implement a `TreeMap<K, V>` as a binary search tree. Let me think through the design carefully.

The tree is stored as `Option<Box<Node>>` where `Node` has a key, value, and left/right children.

Let me design the structure:

```rust
struct Node<K, V> {
    key: K,
    value: V,
    left: Option<Box<Node<K, V>>>,
    right: Option<Box<Node<K, V>>>,
}

pub struct TreeMap<K, V> {
    root: Option<Box<Node<K, V>>>,
    len: usize,
}
```

Wait, the original struct has `_todo: PhantomData<(K, V)>`. I need to replace that with actual fields. Let me rewrite the struct.

Let me implement each method.

### new()
```rust
pub fn new() -> Self {
    TreeMap { root: None, len: 0 }
}
```

### len()
```rust
pub fn len(&self) -> usize {
    self.len
}
```

### is_empty()
```rust
pub fn is_empty(&self) -> bool {
    self.len == 0
}
```

### insert()
Returns old value if key was there.

```rust
pub fn insert(&mut self, key: K, value: V) -> Option<V> {
    self.root = Self::insert_node(self.root.take(), key, value);
    // update len
}
```

Hmm, but I need to track whether it was a new key or existing. Let me think.

Actually, let me write a helper that returns `(Option<V>, bool)` where bool indicates whether it was new. Or I can compute len separately.

Let me write:

```rust
fn insert_node(node: Option<Box<Node<K, V>>>, key: K, value: V) -> (Option<Box<Node<K, V>>>, Option<V>) {
    match node {
        None => (Some(Box::new(Node { key, value, left: None, right: None })), None),
        Some(mut n) => {
            match key.cmp(&n.key) {
                Ordering::Less => {
                    let (new_left, old) = Self::insert_node(n.left.take(), key, value);
                    n.left = new_left;
                    (Some(n), old)
                }
                Ordering::Greater => {
                    let (new_right, old) = Self::insert_node(n.right.take(), key, value);
                    n.right = new_right;
                    (Some(n), old)
                }
                Ordering::Equal => {
                    let old = Some(std::mem::replace(&mut n.value, value));
                    (Some(n), old)
                }
            }
        }
    }
}
```

Then in `insert`:
```rust
pub fn insert(&mut self, key: K, value: V) -> Option<V> {
    let (new_root, old) = Self::insert_node(self.root.take(), key, value);
    self.root = new_root;
    if old.is_none() {
        self.len += 1;
    }
    old
}
```

### get()
```rust
pub fn get(&self, key: &K) -> Option<&V> {
    let mut node = &self.root;
    while let Some(n) = node {
        match key.cmp(&n.key) {
            Ordering::Less => node = &n.left,
            Ordering::Greater => node = &n.right,
            Ordering::Equal => return Some(&n.value),
        }
    }
    None
}
```

### get_mut()
This is trickier because we need a mutable reference into the tree. Let me use a recursive approach or an iterative approach with a mutable pointer.

Iterative approach with a mutable reference to `Option<Box<Node>>`:

```rust
pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
    let mut node = &mut self.root;
    while let Some(n) = node {
        match key.cmp(&n.key) {
            Ordering::Less => node = &mut n.left,
            Ordering::Greater => node = &mut n.right,
            Ordering::Equal => return Some(&mut n.value),
        }
    }
    None
}
```

This works because `node` is `&mut Option<Box<Node>>`, and we can descend into `&mut n.left` which is `&mut Option<Box<Node>>`.

### contains_key()
```rust
pub fn contains_key(&self, key: &K) -> bool {
    self.get(key).is_some()
}
```

### remove()
This is the tricky one with two children.

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    let result = Self::remove_node(self.root.take(), key);
    self.root = result.0;
    if result.1 {
        self.len -= 1;
    }
    result.2
}
```

where `remove_node` returns `(Option<Box<Node>>, bool /* removed */, Option<V>)`.

Let me write remove_node:

```rust
fn remove_node(
    node: Option<Box<Node<K, V>>>,
    key: &K,
) -> (Option<Box<Node<K, V>>>, bool, Option<V>) {
    match node {
        None => (None, false, None),
        Some(mut n) => {
            match key.cmp(&n.key) {
                Ordering::Less => {
                    let (new_left, removed, val) = Self::remove_node(n.left.take(), key);
                    n.left = new_left;
                    (Some(n), removed, val)
                }
                Ordering::Greater => {
                    let (new_right, removed, val) = Self::remove_node(n.right.take(), key);
                    n.right = new_right;
                    (Some(n), removed, val)
                }
                Ordering::Equal => {
                    // Found the node to remove
                    match (n.left.take(), n.right.take()) {
                        (None, None) => {
                            // Leaf
                            let val = Some(n.value);
                            (None, true, val)
                        }
                        (left, None) => {
                            // Only left child
                            let val = Some(n.value);
                            (left, true, val)
                        }
                        (None, right) => {
                            // Only right child
                            let val = Some(n.value);
                            (right, true, val)
                        }
                        (Some(left), Some(right)) => {
                            // Two children: find in-order successor (min of right subtree)
                            // Replace this node's key/value with successor, then remove successor
                            // We need to get the successor's key/value
                            // Find min in right subtree
                            let (succ_key, succ_value) = Self::remove_min(right);
                            n.key = succ_key;
                            n.value = succ_value;
                            n.right = Some(right);
                            (Some(n), true, Some(succ_value))
                        }
                    }
                }
            }
        }
    }
}
```

Wait, for the two children case, I need `remove_min` which removes the minimum from a subtree and returns `(K, V)`.

```rust
fn remove_min(node: Box<Node<K, V>>) -> (K, V, Box<Node<K, V>>) {
    // node is guaranteed to have a key
    match node.left {
        None => {
            // This is the min. Return its key/value and its right child as the replacement.
            let mut n = node;
            let key = std::mem::take(&mut n.key);
            let value = std::mem::take(&mut n.value);
            (key, value, n.right.unwrap_or_else(|| Box::new(Node { key: Default::default(), value: Default::default(), left: None, right: None })))
        }
        Some(mut left) => {
            let (key, value, new_left) = Self::remove_min(left);
            n.left = new_left; // wait, need the node
            ...
        }
    }
}
```

Hmm, this is getting complicated with `take`. Let me think more carefully.

Actually, let me use a cleaner approach. Let me write `remove_min` that takes `Option<Box<Node>>` and returns `(Option<Box<Node>>, K, V)`.

```rust
fn remove_min(node: Option<Box<Node<K, V>>>) -> (Option<Box<Node<K, V>>>, K, V) {
    match node {
        None => (None, Default::default(), Default::default()),
        Some(mut n) => {
            match n.left.take() {
                None => {
                    // This is the minimum
                    let key = std::mem::take(&mut n.key);
                    let value = std::mem::take(&mut n.value);
                    (n.right.take(), key, value)
                }
                Some(left) => {
                    let (new_left, key, value) = Self::remove_min(Some(left));
                    n.left = new_left;
                    (Some(n), key, value)
                }
            }
        }
    }
}
```

Wait, but `Default::default()` requires `K: Default` and `V: Default`. That's not guaranteed. But in the two-children case, we always call remove_min on a non-None subtree, so the None case never actually triggers. But the compiler still needs the types to be constructible.

Hmm. Let me avoid `Default`. In the two-children case, I know the right subtree is non-empty (it's `Some(right)`). So I can restructure.

Actually, let me reconsider. In `remove_node`'s two-children case:

```rust
(Some(left), Some(right)) => {
    let (new_right, succ_key, succ_value) = Self::remove_min(Some(right));
    n.key = succ_key;
    n.value = succ_value;
    n.right = new_right;
    (Some(n), true, Some(succ_value))
}
```

Here `Some(right)` is definitely `Some`, so `remove_min` will always find a minimum. But the function signature returns `(Option<Box<Node>>, K, V)` and the None arm needs to return `K` and `V`. 

I could use a panic for the None case since it's unreachable:

```rust
None => panic!("remove_min on empty tree"),
```

But that's a bit ugly. Alternatively, I can use `Option<(K, V)>` return but then I need to handle it.

Actually, since it's guaranteed non-empty, let me just handle it with a match that always succeeds. Let me restructure `remove_min` to only take `Box<Node>` (non-optional):

```rust
fn remove_min(mut node: Box<Node<K, V>>) -> (K, V, Option<Box<Node<K, V>>>) {
    match node.left.take() {
        None => {
            // This is the minimum
            let key = std::mem::take(&mut node.key);
            let value = std::mem::take(&mut node.value);
            (key, value, node.right.take())
        }
        Some(left) => {
            let (key, value, new_left) = Self::remove_min(left);
            node.left = new_left;
            (key, value, Some(node))
        }
    }
}
```

This is cleaner! `remove_min` takes a `Box<Node>` (guaranteed non-empty) and returns `(K, V, Option<Box<Node>>)`.

Then in `remove_node`:
```rust
(Some(left), Some(right)) => {
    let (succ_key, succ_value, new_right) = Self::remove_min(right);
    n.key = succ_key;
    n.value = succ_value;
    n.right = new_right;
    (Some(n), true, Some(succ_value))
}
```

This avoids `Default` entirely. 

Let me double check the whole remove_node logic. Let me rewrite it fully:

```rust
fn remove_node(
    node: Option<Box<Node<K, V>>>,
    key: &K,
) -> (Option<Box<Node<K, V>>>, bool, Option<V>) {
    match node {
        None => (None, false, None),
        Some(mut n) => {
            match key.cmp(&n.key) {
                Ordering::Less => {
                    let (new_left, removed, val) = Self::remove_node(n.left.take(), key);
                    n.left = new_left;
                    (Some(n), removed, val)
                }
                Ordering::Greater => {
                    let (new_right, removed, val) = Self::remove_node(n.right.take(), key);
                    n.right = new_right;
                    (Some(n), removed, val)
                }
                Ordering::Equal => {
                    match (n.left.take(), n.right.take()) {
                        (None, None) => (None, true, Some(std::mem::take(&mut n.value))),
                        (left, None) => (left, true, Some(std::mem::take(&mut n.value))),
                        (None, right) => (right, true, Some(std::mem::take(&mut n.value))),
                        (Some(left), Some(right)) => {
                            let (succ_key, succ_value, new_right) = Self::remove_min(right);
                            n.key = succ_key;
                            n.value = succ_value;
                            n.right = new_right;
                            (Some(n), true, Some(std::mem::take(&mut n.value)))
                        }
                    }
                }
            }
        }
    }
}
```

Wait, in the two-children case, I set `n.value = succ_value` then take it. That's fine, takes `succ_value`. Actually simpler to just return `Some(succ_value)` directly. But since I've already moved things around, let me be careful. Actually `succ_value` is owned, and I assign it to `n.value`. Then `std::mem::take(&mut n.value)` gives me `succ_value` back and sets `n.value` to default... but `V: Default` isn't guaranteed!

Oops. `std::mem::take` requires `Default`. Let me not use `take` on `n.value` in the two-children case. Instead:

```rust
(Some(left), Some(right)) => {
    let (succ_key, succ_value, new_right) = Self::remove_min(right);
    n.key = succ_key;
    n.value = succ_value;
    n.right = new_right;
    (Some(n), true, Some(std::mem::take(&mut n.value)))
}
```

Here `n.value` was set to `succ_value` (owned). Then `std::mem::take(&mut n.value)` needs `n.value: Default`. Since `V` might not implement `Default`, this fails.

Let me restructure to avoid `take`:

```rust
(Some(mut left), Some(mut right)) => {
    // Find min in right subtree
    // ...
}
```

Actually, let me handle the two-children case differently. Instead of replacing the node in place, I can:
1. Extract the successor's key and value from the right subtree.
2. Replace the current node's key/value with successor's.
3. Remove the successor node from the right subtree.

The issue is moving the value out. Let me use `std::mem::replace` or manual pointer manipulation. Actually, the cleanest is to not use `take` on the original value.

Let me restructure:

```rust
(left, right) => {
    // left and right are both Some
    // Get successor (min of right)
    let succ = Self::remove_min(right); // succ: (K, V, Option<Box<Node>>)
    // Now replace current node's contents with succ
    let (succ_key, succ_value, new_right) = succ;
    // We need to move n into a new node with succ's key/value
    let new_node = Node {
        key: succ_key,
        value: succ_value,
        left: left,
        right: new_right,
    };
    (Some(Box::new(new_node)), true, Some(succ_value))
}
```

Wait, but `left` was moved in the tuple destructuring `(left, right)`. Let me be careful with ownership. Let me write:

```rust
{
    let (l, r) = (n.left.take(), n.right.take());
    match (l, r) {
        (None, None) => (None, true, Some(std::mem::replace(&mut n.value, ...))),
        ...
    }
}
```

The problem with `None, None` and `(left, None)` and `(None, right)` cases is also the value extraction without `take`.

Let me think about how to extract the value from `n` without `Default`.

Option 1: Use `std::ptr` to read the value without dropping. This is unsafe but works.

Option 2: Restructure so we build a new node and consume `n`.

Let me try option 2 more carefully. The key insight: in each case, I want to return the old value. Let me restructure so that I consume `n` and build a new node.

Actually, here's a clean approach. Let me handle the value extraction using `std::mem::replace` with a placeholder... no, still needs Default.

Let me use unsafe ptr::read. Actually, that's a common pattern but let me see if there's a safe way.

Alternative: I can restructure the recursion to return the node by value and extract the value cleanly.

Hmm, let me think about this differently. The real problem is: given `Box<Node>`, extract `V` (the value) while keeping the box usable, without `Default`.

The safe way: rebuild the node with a new value. E.g.:

```rust
let old_value = n.value; // this moves n.value out, but then n is partially moved
```

When you do `let old_value = n.value;`, `n` becomes partially moved and you can't use `n.value` again, but you CAN use other fields of `n`. Actually, you can move out of `n` partially. After `let old_value = n.value;`, you can use `n.left`, `n.right`, `n.key`. And you can construct a new node using `n`'s remaining fields.

Wait, but you can't use `n.value` after that. But you don't need to. Let me see:

For the leaf case `(None, None)`:
```rust
let old_value = n.value; // move out
// n.left and n.right are None (taken)
// We want to return None as the new subtree
(Some(n), ...) // no wait, we want None
```

Actually for the leaf case, we return `(None, true, Some(old_value))`. Since n is fully consumed (we moved out its only meaningful field, well we moved out value, and left/right are None), we can just drop n. But to return None, we don't use n at all. That's fine, n gets dropped.

Hmm wait, but there's a subtlety. If I do `let old_value = n.value;`, then n still owns left and right. If I don't use n, it gets dropped at end of scope, which drops left and right (None) and the moved-out value... no wait, the value was moved out, so it won't be dropped by n. Good.

For `(left, None)` case (only left child):
```rust
let old_value = n.value; // move out
// return (n.left, true, Some(old_value))
```
Here n.left is the left child. But I moved out n.value. Can I still access n.left? Yes. So return `(n.left, true, Some(old_value))`. But wait, n.left is `Option<Box<Node>>` and I can move it out. Good.

For `(None, right)` case (only right child):
```rust
let old_value = n.value;
return (n.right, true, Some(old_value));
```

For two children:
```rust
let old_value = n.value; // move out
// But I need to keep n's left and right, and replace key/value
```
Hmm, here I need n.left and n.right AND I need to set n.key and n.value to successor's. But I've moved out n.value. Can I still set n.key? 

Actually, partial moves: after `let old_value = n.value;`, n is in a "partially moved" state. I can still read `n.left`, `n.right`, `n.key`. But I can't write to `n.value` anymore (it's been moved out). 

So for the two-children case, I can't easily reuse n. Let me build a new node:

```rust
{
    let (l, r) = (n.left.take(), n.right.take());
    match (l, r) {
        (None, None) => {
            let old = n.value; // move out
            (None, true, Some(old))
        }
        (l, None) => {
            let old = n.value;
            (l, true, Some(old))
        }
        (None, r) => {
            let old = n.value;
            (r, true, Some(old))
        }
        (Some(mut l), Some(mut r)) => {
            // l and r are the children
            let old = n.value; // move out n.value
            // Now find successor in r
            let (succ_key, succ_value, new_r) = Self::remove_min(r);
            // Build new node
            let new_node = Node {
                key: succ_key,
                value: succ_value,
                left: l,
                right: new_r,
            };
            (Some(Box::new(new_node)), true, Some(old))
        }
    }
}
```

Wait, in the two-children case, after `let old = n.value;`, I have `l` and `r` already taken (moved out of n). Then I call `Self::remove_min(r)`. Then build new node with `left: l, right: new_r`. Good. And return `Some(old)`.

But wait, there's an issue. In the `(l, None)` case, I do `let old = n.value;` then return `(l, ...)`. But `l` here is `n.left` which was taken at the top. And `n.right` is None. But I moved out `n.value`. The box `n` is now partially moved (value moved out, left taken, right is None). When the function returns, n is dropped, but its fields are either moved out or None, so no double-free. Good.

Hmm, actually there's still a subtle issue. Let me reconsider. After `let (l, r) = (n.left.take(), n.right.take());`, I've taken both left and right. Then in each branch I do `let old = n.value;`. This moves n.value out. Now n is fully "consumed" (all fields moved out). When we return and n goes out of scope, Rust won't drop n's fields because they've been moved out. Good.

But actually, wait. Can I move out `n.value` when `n.left` and `n.right` have already been taken? Yes. Partial moves are allowed. Moving out `n.value` when `n.left` is already moved out is fine.

Let me double-check: `n.left.take()` returns the `Option<Box<Node>>` and sets `n.left` to `None`. So `n.left` is now `None` (not moved out, just set to None). So `n.left` is still owned by n, just None. Then `let old = n.value;` moves out n.value. Now n has left=None (owned), right=None (owned), value=moved out. n is still a valid value (all fields present: left=None, right=None, value=... moved). Actually, once you move out a field, the struct is in a "partially moved" state but the struct itself is still "valid" in the sense that all fields exist. Hmm, actually no.

Let me recall Rust's partial move semantics. When you move out of a struct field (like `let x = s.field;`), the struct `s` becomes partially moved. You can no longer use `s.field` but you can use other fields. If ALL fields are moved out, the struct is fully moved and can't be used at all.

In our case: `n.left.take()` sets n.left to None (this is a move of the Option out and back in, so n.left is still valid). Then `n.right.take()` similarly. Then `let old = n.value;` moves n.value out. Now n has left=None (valid), right=None (valid), value=moved out (invalid). So n is partially moved - we can use n.left and n.right but not n.value. Since we don't use n.value after that, it's fine. When n is dropped, it drops left (None) and right (None). No issue.

OK so this approach works without `Default`. 

But actually, I realize there might be an even simpler approach. Let me reconsider using `std::mem::replace` with `Option`... no.

Actually, you know what, let me reconsider. Many implementations just use `take` and require `Default`. But the task says `K: Ord` only, no `Default`. So I need to be careful.

Actually wait, let me reconsider whether I even need `Default` anywhere else. Let me check `get_mut` - no. `iter` - no. `first`/`last` - no. So only `remove` needs care. Good, my approach avoids `Default`.

Hmm, but actually, let me reconsider. Is there a simpler way to write remove that's cleaner? Let me think about the recursive approach where I return the node.

Actually, my current approach is fine. Let me also reconsider: do I even need the `bool removed` in the return? I could compute len differently. But it's cleaner to track it. Let me keep it.

Actually, let me reconsider the whole thing. Maybe I can simplify by having `remove_node` return just `Option<Box<Node>>` and separately determine if removal happened. But it's hard to know without checking. The bool approach is clean.

Alternatively, I could return `Option<V>` (the old value) and use its presence to determine if removed. That's even cleaner!

```rust
fn remove_node(
    node: Option<Box<Node<K, V>>>,
    key: &K,
) -> (Option<Box<Node<K, V>>>, Option<V>) {
    match node {
        None => (None, None),
        Some(mut n) => {
            match key.cmp(&n.key) {
                Ordering::Less => {
                    let (new_left, val) = Self::remove_node(n.left.take(), key);
                    n.left = new_left;
                    (Some(n), val)
                }
                Ordering::Greater => {
                    let (new_right, val) = Self::remove_node(n.right.take(), key);
                    n.right = new_right;
                    (Some(n), val)
                }
                Ordering::Equal => {
                    match (n.left.take(), n.right.take()) {
                        (None, None) => {
                            let old = n.value;
                            (None, Some(old))
                        }
                        (l, None) => {
                            let old = n.value;
                            (l, Some(old))
                        }
                        (None, r) => {
                            let old = n.value;
                            (r, Some(old))
                        }
                        (Some(l), Some(r)) => {
                            let old = n.value;
                            let (succ_key, succ_value, new_r) = Self::remove_min(r);
                            let new_node = Node {
                                key: succ_key,
                                value: succ_value,
                                left: l,
                                right: new_r,
                            };
                            (Some(Box::new(new_node)), Some(old))
                        }
                    }
                }
            }
        }
    }
}
```

Then:
```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    let (new_root, val) = Self::remove_node(self.root.take(), key);
    self.root = new_root;
    if val.is_some() {
        self.len -= 1;
    }
    val
}
```

This is cleaner. Let me use this.

### first() and last()

```rust
pub fn first(&self) -> Option<(&K, &V)> {
    let mut node = &self.root;
    while let Some(n) = node {
        match &n.left {
            Some(_) => node = &n.left,
            None => return Some((&n.key, &n.value)),
        }
    }
    None
}
```

Wait, `node = &n.left` where `node: &mut Option<Box<Node>>`. Let me be careful. `node` is `&mut Option<Box<Node<K,V>>>`. `&n.left` is `&Option<Box<Node<K,V>>>`. Type mismatch! I need `&mut`.

Hmm, for `first`, I'm only reading. Let me use a different pattern. Let me use a helper that finds the min node.

Actually, the issue is that `node = &n.left` requires `node` to be `&mut`. But if I make it `&mut`, then I can't return `&n.key` with the right lifetime easily... Actually I can, because the borrow of `node` ends before the return.

Let me think again. The standard pattern:

```rust
pub fn first(&self) -> Option<(&K, &V)> {
    let mut node: Option<&Node<K, V>> = self.root.as_deref();
    while let Some(n) = node {
        if let Some(left) = &n.left {
            node = Some(left);
        } else {
            return Some((&n.key, &n.value));
        }
    }
    None
}
```

Wait, `self.root.as_deref()` gives `Option<&Node>`. Then `node: Option<&Node<K,V>>`. `&n.left` is `&Option<Box<Node>>`. `Some(left)` where `left: &Box<Node>`. Then `node = Some(left)` needs `node: Option<&Node>`, but `left` is `&Box<Node>`. Mismatch.

Let me use `as_deref` on the left too:
```rust
pub fn first(&self) -> Option<(&K, &V)> {
    let mut node: Option<&Node<K, V>> = self.root.as_deref();
    while let Some(n) = node {
        node = n.left.as_deref();
    }
    node.map(|n| (&n.key, &n.value))
}
```

This is elegant! `n.left.as_deref()` converts `&Option<Box<Node>>` to `Option<&Node>`. When we reach a node with no left child, `n.left.as_deref()` returns None, and the loop ends with `node = None`. The last valid `n` is the minimum. So `node.map(...)` gives us the result.

Let me verify: 
- Start: `node = Some(root_node)`.
- Loop: `node = n.left.as_deref()`. If n has a left child, node becomes Some(left_child). Continue.
- When n has no left child, `n.left.as_deref()` = None, loop ends, node = None. But we lost the last n!

Hmm, that's a bug. When we set `node = None`, we exit the loop but `node` is None, so `node.map(...)` returns None. That's wrong.

Let me fix:
```rust
pub fn first(&self) -> Option<(&K, &V)> {
    let mut node: Option<&Node<K, V>> = self.root.as_deref();
    let mut result = None;
    while let Some(n) = node {
        result = Some((&n.key, &n.value));
        node = n.left.as_deref();
    }
    result
}
```

This tracks the last valid node. When node becomes None, we exit, and `result` holds the last node we saw (which is the min). 

Actually wait, let me re-examine. Initially node = Some(root). Loop: result = Some(root), node = root.left.as_deref(). If root has left, node = Some(left). Loop: result = Some(left), node = left.as_deref()... Eventually node = None (leaf's left). Loop exits. result = Some(leaf). Correct!

If tree is empty: node = None, loop doesn't execute, result = None. Correct.

Good. Similarly for `last`:
```rust
pub fn last(&self) -> Option<(&K, &V)> {
    let mut node: Option<&Node<K, V>> = self.root.as_deref();
    let mut result = None;
    while let Some(n) = node {
        result = Some((&n.key, &n.value));
        node = n.right.as_deref();
    }
    result
}
```

### iter()

Need an in-order traversal yielding `(&K, &V)`.

I need to implement an iterator. Let me create a struct `Iter<'a, K, V>` that holds a stack of nodes.

```rust
pub struct Iter<'a, K, V> {
    stack: Vec<&'a Node<K, V>>,
}

impl<'a, K: Ord, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        let mut node = self.stack.pop();
        while node.is_none() {
            let next = self.stack.last()?.left.as_deref()?;
            self.stack.push(next);
            node = self.stack.pop();
        }
        let node = node.unwrap();
        let result = (&node.key, &node.value);
        self.stack.push(node.right.as_deref()?);
        Some(result)
    }
}
```

Hmm, let me write this more carefully. In-order traversal with a stack:

```rust
fn next(&mut self) -> Option<Self::Item> {
    // Go as far left as possible, pushing nodes
    // Then pop the leftmost, yield it, then go to its right subtree
    ...
}
```

Standard algorithm:
1. Pop a node from stack.
2. If None, return None.
3. Yield (key, value).
4. Push node.right (if Some).
5. Then keep pushing left children.

Let me write:
```rust
fn next(&mut self) -> Option<Self::Item> {
    // Find the next node: pop until we get a non-empty, 
    // but actually we push lefts as we go.
    // Let me use the approach: pop, yield, then push right and descend left.
    
    // First, descend to leftmost
    while let Some(&last) = self.stack.last() {
        // push left children
        ...
    }
}
```

Let me use a cleaner well-known implementation:

```rust
fn next(&mut self) -> Option<Self::Item> {
    // Descend as far left as possible
    loop {
        match self.stack.last().and_then(|n| n.left.as_deref()) {
            Some(left) => self.stack.push(left),
            None => break,
        }
    }
    // Now pop the leftmost node
    let node = self.stack.pop()?;
    // Push its right subtree's leftmost path
    // Actually, we push the right child; the next call will descend left.
    if let Some(right) = node.right.as_deref() {
        self.stack.push(right);
    }
    Some((&node.key, &node.value))
}
```

Wait, let me trace through. The stack initially contains the root (pushed by `iter()`).

Actually, let me reconsider. The standard iterative in-order:

```
stack = []
push root
while stack not empty:
    node = pop
    visit node
    if node.right: push node.right
    // then descend left:
    while node.left: push node.left; node = node.left
```

Hmm, there are variations. Let me use the "descend left in next()" approach:

```rust
fn next(&mut self) -> Option<Self::Item> {
    // Descend to leftmost node currently on stack
    while let Some(top) = self.stack.last() {
        match top.left.as_deref() {
            Some(left) => self.stack.push(left),
            None => break,
        }
    }
    // Pop the leftmost
    let node = self.stack.pop()?;
    // If it has a right child, push it (next call will descend its lefts)
    if let Some(right) = node.right.as_deref() {
        self.stack.push(right);
    }
    Some((&node.key, &node.value))
}
```

Let me trace with a tree:
```
      2
     / \
    1   3
```
Stack initially: [2] (root).

Call 1:
- Descend: top = 2, 2.left = Some(1), push 1. Stack: [2, 1].
- top = 1, 1.left = None, break.
- Pop 1. Stack: [2].
- 1.right = None, don't push.
- Return (1, v1).

Call 2:
- Descend: top = 2, 2.left = Some(1)... wait, 2.left is still Some(1) because I only pushed a reference, didn't modify. Hmm.

Ah, here's the issue. `self.stack.last()` returns a reference to the top element. `top.left.as_deref()` gives a reference to `top.left`'s content. When I push `left`, I'm pushing a copy of the `Option<Box<Node>>` reference... no wait.

`top.left` is `Option<Box<Node>>`. `top.left.as_deref()` gives `Option<&Node>`. When I push this `&Node` onto the stack, the stack now has two references pointing to nodes, but the parent's `left` field still points to the same child box.

So in Call 2, top = 2 (the reference), 2.left.as_deref() = Some(1) again (because 2.left still points to node 1). I'd push 1 again! Infinite loop / wrong behavior.

The issue is that descending left by pushing references doesn't "consume" the left pointer. In a real BST iteration, when you visit the leftmost node, you've "used up" its parent's left pointer.

Hmm, but with immutable references, I can't modify the parent's left field. 

Let me reconsider. The standard iterative in-order with a stack uses the fact that you pop before descending, or you mark visited.

Let me use a different, correct algorithm. The key realization: I should pop the node BEFORE descending into its left. Let me use the approach where I push nodes as I descend, but the descent happens based on what's currently on top, and I pop the top before processing its children.

Actually, the cleanest correct version:

```rust
fn next(&mut self) -> Option<Self::Item> {
    // Find leftmost
    while let Some(node) = self.stack.last().and_then(|n| n.left.as_deref()) {
        self.stack.push(node);
    }
    // Pop and yield
    let node = self.stack.pop()?;
    // Push right child
    if let Some(right) = node.right.as_deref() {
        self.stack.push(right);
    }

Time is up. Stop thinking and write the final answer now.