Let me implement a `TreeMap<K, V>` as a binary search tree using `Option<Box<Node>>`.

Let me think about the design:

```rust
use std::marker::PhantomData;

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

Wait, the original struct is:
```rust
pub struct TreeMap<K, V> {
    _todo: PhantomData<(K, V)>,
}
```

I need to change it to have a `root` field and `len`. Let me remove the PhantomData.

Let me implement each method.

### `new()`
```rust
pub fn new() -> Self {
    TreeMap { root: None, len: 0 }
}
```

### `len()`
```rust
pub fn len(&self) -> usize {
    self.len
}
```

### `is_empty()`
```rust
pub fn is_empty(&self) -> bool {
    self.len == 0
}
```

### `insert(key, value) -> Option<V>`
Returns the old value if the key was there.

```rust
pub fn insert(&mut self, key: K, value: V) -> Option<V> {
    match self.root.as_mut() {
        Some(node) => insert_rec(node, key, value),
        None => {
            self.root = Some(Box::new(Node {
                key,
                value,
                left: None,
                right: None,
            }));
            self.len += 1;
            None
        }
    }
}
```

Hmm, but there's a borrow issue. Let me think. `insert_rec` needs to handle the recursion. Let me write a helper.

Actually, let me write a recursive helper that returns the old value.

```rust
fn insert_rec(node: &mut Node<K, V>, key: K, value: V) -> Option<V> {
    if key < node.key {
        match node.left.as_mut() {
            Some(left) => insert_rec(left, key, value),
            None => {
                node.left = Some(Box::new(Node {
                    key,
                    value,
                    left: None,
                    right: None,
                }));
                None
            }
        }
    } else if key > node.key {
        match node.right.as_mut() {
            Some(right) => insert_rec(right, key, value),
            None => {
                node.right = Some(Box::new(Node {
                    key,
                    value,
                    left: None,
                    right: None,
                }));
                None
            }
        }
    } else {
        // key == node.key, replace value
        let old = std::mem::replace(&mut node.value, value);
        Some(old)
    }
}
```

Wait, but the task says "returns the old value if the key was there (the key stays the old one)". So when the key is duplicated, we keep the old key and replace the value. My implementation does that.

But wait, there's a subtle issue with the borrow checker. `self.root.as_mut()` borrows `self.root` mutably, and then I call `insert_rec`. That should be fine because it's a temporary borrow.

Actually, let me restructure to avoid issues. Let me write it as a method that mutates self.root.

Actually, let me use a cleaner approach with an internal recursive function operating on `&mut Option<Box<Node>>`.

```rust
fn insert_rec(node: &mut Option<Box<Node<K, V>>>, key: K, value: V) -> Option<V> {
    match node {
        Some(boxed) => {
            if key < boxed.key {
                insert_rec(&mut boxed.left, key, value)
            } else if key > boxed.key {
                insert_rec(&mut boxed.right, key, value)
            } else {
                let old = std::mem::replace(&mut boxed.value, value);
                Some(old)
            }
        }
        None => {
            *node = Some(Box::new(Node {
                key,
                value,
                left: None,
                right: None,
            }));
            None
        }
    }
}
```

Then:
```rust
pub fn insert(&mut self, key: K, value: V) -> Option<V> {
    let old = insert_rec(&mut self.root, key, value);
    if old.is_none() {
        self.len += 1;
    }
    old
}
```

Wait, but if the key already existed, we don't increment len. If it's a new key, we increment len. But `insert_rec` returns `None` when a new node is inserted OR when... hmm, actually `insert_rec` returns `None` only when a new node is inserted (the `None` branch). When the key exists, it returns `Some(old)`. So `old.is_none()` correctly identifies new insertions. 

Actually, let me be careful: the `None` branch returns `None`, and the "key exists" branch returns `Some(old)`. So yes, `old.is_none()` means new insertion.

### `get(&key) -> Option<&V>`
```rust
pub fn get(&self, key: &K) -> Option<&V> {
    let mut current = &self.root;
    while let Some(node) = current {
        match key.cmp(&node.key) {
            Ordering::Less => current = &node.left,
            Ordering::Greater => current = &node.right,
            Ordering::Equal => return Some(&node.value),
        }
    }
    None
}
```

### `get_mut(&key) -> Option<&mut V>`
```rust
pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
    let mut current = self.root.as_mut();
    while let Some(node) = current {
        match key.cmp(&node.key) {
            Ordering::Less => current = node.left.as_mut(),
            Ordering::Greater => current = node.right.as_mut(),
            Ordering::Equal => return Some(&mut node.value),
        }
    }
    None
}
```

### `contains_key(&key) -> bool`
```rust
pub fn contains_key(&self, key: &K) -> bool {
    self.get(key).is_some()
}
```

### `remove(&key) -> Option<V>`
This is the tricky one, especially for nodes with two children.

For a node with two children, the standard approach is to find the in-order successor (smallest in right subtree) or predecessor (largest in left subtree), replace the node's key/value with that, and then delete the successor/predecessor node (which has at most one child).

Let me implement it.

```rust
pub fn remove(&mut self, key: &K) -> Option<V> {
    // helper that removes from a subtree and returns the removed value if found
    fn remove_rec<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>, key: &K) -> Option<V> {
        match node {
            None => None,
            Some(boxed) => {
                match key.cmp(&boxed.key) {
                    Ordering::Less => {
                        let result = remove_rec(&mut boxed.left, key);
                        if result.is_some() {
                            Some(boxed.value.clone... 
                        }
                    }
                    ...
                }
            }
        }
    }
}
```

Hmm, this is getting complicated. Let me think of a cleaner approach.

Actually, I'll do the removal recursively. Let me write a helper that removes a node and returns the removed value.

Let me use the approach: find the node. When found:
- If it has no children: just remove it.
- If it has one child: replace it with its child.
- If it has two children: find the minimum of the right subtree, copy its key/value to the current node, then remove that minimum from the right subtree.

Let me write:

```rust
fn remove_rec<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>, key: &K) -> Option<V> {
    match node {
        None => None,
        Some(boxed) => {
            match key.cmp(&boxed.key) {
                Ordering::Less => remove_rec(&mut boxed.left, key),
                Ordering::Greater => remove_rec(&mut boxed.right, key),
                Ordering::Equal => {
                    // found the node
                    let mut result = None;
                    // handle the three cases
                    match (boxed.left.take(), boxed.right.take()) {
                        (None, None) => {
                            // no children, node is removed (already taken)
                            result = Some(boxed.value);
                        }
                        (Some(_left), None) => {
                            // only left child: but we took left and right. 
                            // We need to put left back.
                            boxed.right = None;
                            boxed.left = Some(_left);
                            result = Some(boxed.value);
                        }
                        (None, Some(_right)) => {
                            boxed.left = None;
                            boxed.right = Some(_right);
                            result = Some(boxed.value);
                        }
                        (Some(_left), Some(_right)) => {
                            // two children: find min of right subtree
                            // find min
                            let (min_key, min_value) = find_min(_right);
                            boxed.key = min_key;
                            boxed.value = min_value;
                            boxed.right = Some(_right);
                            // now remove the old min from right subtree
                            // but we already took _right out... 
                        }
                    }
                    result
                }
            }
        }
    }
}
```

This is getting messy. Let me restructure.

Let me separate the "find min" and "remove min" operations.

Actually, let me write a cleaner version. I'll find the node, and for the two-children case, I'll find the successor value and then remove the successor key from the right subtree.

Let me reconsider. Here's a cleaner recursive approach:

```rust
fn remove_rec<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>, key: &K) -> Option<V> {
    match node {
        None => None,
        Some(boxed) => {
            if *key < boxed.key {
                remove_rec(&mut boxed.left, key)
            } else if *key > boxed.key {
                remove_rec(&mut boxed.right, key)
            } else {
                // Found the node to remove.
                match (&boxed.left, &boxed.right) {
                    // Case 1: no left child, replace with right child (or None)
                    (None, _) => {
                        let old = boxed.right.take();
                        *node = old;
                        Some(boxed.value)
                    }
                    // Case 2: no right child, replace with left child
                    (_, None) => {
                        let old = boxed.left.take();
                        *node = old;
                        Some(boxed.value)
                    }
                    // Case 3: two children
                    (Some(_), Some(_)) => {
                        // Find the minimum node in the right subtree
                        let mut cursor = &mut *boxed;
                        while let Some(left) = &mut cursor.left {
                            cursor = left;
                        }
                        // cursor is now the minimum of the right subtree
                        let min_key = cursor.key;
                        let min_value = cursor.value;
                        // Replace current node's key/value with min's
                        boxed.key = min_key;
                        boxed.value = min_value;
                        // Remove the min node from the right subtree (recursively)
                        let removed = remove_rec(&mut boxed.right, &min_key);
                        removed
                    }
                }
            }
        }
    }
}
```

Wait, there's an issue with Case 3. When I find the minimum of the right subtree, I traverse down the left children. But then when I do `remove_rec(&mut boxed.right, &min_key)`, it will find the min again and remove it. That works because the min has no left child (by definition of min), so it falls into Case 1.

But wait, there's a borrow issue. Let me check: `cursor = &mut *boxed` where `boxed` is `&mut Box<Node>`. Then `while let Some(left) = &mut cursor.left`. This walks down. But then I use `boxed` again. Since `cursor` is a separate mutable reference that's dropped after the while loop... Actually, `cursor` lives until the end of the match arm. Hmm.

Let me restructure to avoid the borrow issue. Let me find the min key/value first, then drop the cursor.

Actually, the issue is that `cursor` borrows `boxed` mutably for the duration of the while loop. After the while loop, `cursor` no longer points anywhere (it's at the min node), but the borrow might still be considered active. Let me scope it.

```rust
(Some(_), Some(_)) => {
    // Find the minimum node in the right subtree
    let (min_key, min_value) = {
        let mut cursor = &mut **boxed;
        while let Some(left) = &mut cursor.left {
            cursor = left;
        }
        (cursor.key, cursor.value)
    };
    // Replace current node's key/value with min's
    boxed.key = min_key;
    boxed.value = min_value;
    // Remove the min node from the right subtree (recursively)
    let removed = remove_rec(&mut boxed.right, &min_key);
    removed
}
```

Here I copy `cursor.key` and `cursor.value` (K and V, but they're moved out... actually `cursor.key` is `K` which may not be Copy). Hmm, `cursor.key` moves the key out of the node. That's fine since we're going to remove it anyway. But wait, `cursor.value` also moves out. Then we put them into `boxed`.

Actually wait, there's a subtlety. `cursor` is `&mut Node`. `cursor.key` moves `K` out of `*cursor`. That's fine. `cursor.value` moves `V` out. But we've already moved `cursor.key`, so accessing `cursor.value` — is that allowed? Yes, moving one field out of a struct through a mutable reference is allowed as long as you don't use the struct after. Actually, partial moves through a reference... Let me think.

`cursor.key` — this is `(*cursor).key`, moving the key field out. Then `cursor.value` — `(*cursor).value`, moving the value field out. Since these are different fields, this is allowed (partial move). The remaining fields `left` and `right` are still there. OK.

But actually, I realize I don't even need to move the min out. Let me just read it. But K and V might not be Copy. Hmm. For the find, I need to get the key and value to store in boxed. Let me move them out.

Actually, let me reconsider. The min node has no left child (by definition). So when I recursively call `remove_rec(&mut boxed.right, &min_key)`, it will traverse to the min node and remove it via Case 1 (no left child).

But wait, there's a problem. After I move `cursor.key` and `cursor.value` out, the cursor node still has its `left` and `right`. The min node's `right` might have a child. So when `remove_rec` processes the min node, it's Case 1 (no left child, replace with right). Good.

But actually, I realize moving `cursor.key` and `cursor.value` out while `cursor` is a reference is a partial move, which is fine. But then the borrow of `boxed` via `cursor` ends when the block ends. Good.

Hmm wait, but there's still a potential issue. Let me reconsider whether I even need to move. Let me use `std::mem::take` or just swap.

Alternative cleaner approach: use `std::mem::replace` or `std::mem::take`.

Let me reconsider the whole thing. Actually, let me just do the find-min by traversing and then remove it.

Let me reconsider using a cleaner structure. Here's another common approach:

```rust
fn remove_rec<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>, key: &K) -> Option<V> {
    if let Some(boxed) = node {
        match key.cmp(&boxed.key) {
            Ordering::Less => return remove_rec(&mut boxed.left, key),
            Ordering::Greater => return remove_rec(&mut boxed.right, key),
            Ordering::Equal => {
                // node found
            }
        }
    } else {
        return None;
    }
    
    // We're here means node was found (boxed is Some)
    // ... handle cases
}
```

Hmm, this is getting complicated with the scoping. Let me just write it carefully.

Let me define the Node and use a clean recursive function.

```rust
fn remove_rec<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>, key: &K) -> Option<V> {
    match node {
        None => None,
        Some(boxed) => match key.cmp(&boxed.key) {
            Ordering::Less => remove_rec(&mut boxed.left, key),
            Ordering::Greater => remove_rec(&mut boxed.right, key),
            Ordering::Equal => {
                if boxed.left.is_none() {
                    // No left child; replace node with right child.
                    let old = std::mem::take(node);
                    Some(old.unwrap().value)
                } else if boxed.right.is_none() {
                    // No right child; replace node with left child.
                    let old = std::mem::take(node);
                    Some(old.unwrap().value)
                } else {
                    // Two children: find in-order successor (min of right subtree).
                    // Get the successor's key/value.
                    let succ = find_min_node(&mut boxed.right).unwrap();
                    let succ_key = succ.key;
                    let succ_value = succ.value;
                    boxed.key = succ_key;
                    boxed.value = succ_value;
                    // Now remove the successor from the right subtree.
                    remove_rec(&mut boxed.right, &succ_key)
                }
            }
        },
    }
}
```

Wait, `find_min_node` returns a `&mut Node`, and I'm moving out of it. Let me write `find_min_node`:

```rust
fn find_min_node<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>) -> Option<&mut Node<K, V>> {
    match node {
        Some(boxed) => {
            let mut cur = boxed.as_mut();
            while let Some(left) = cur.left.as_mut() {
                cur = left;
            }
            Some(cur)
        }
        None => None,
    }
}
```

Then in the two-children case:
```rust
let succ = find_min_node(&mut boxed.right).unwrap();
let succ_key = succ.key;  // move out
let succ_value = succ.value;  // move out
boxed.key = succ_key;
boxed.value = succ_value;
remove_rec(&mut boxed.right, &succ_key)
```

Hmm, but `succ` borrows `boxed.right` mutably. After the block where I extract `succ_key` and `succ_value`, `succ` is still alive (it's used in `boxed.key = succ_key`... no wait, that uses `succ_key`, not `succ`). Actually `succ` is used to extract `succ_key` and `succ_value`. After that, is `succ` still borrowed? The variables `succ_key` and `succ_value` are copies of the moved values, so `succ`'s borrow... 

Actually, moving out of `*succ` (partial move) leaves `succ` pointing to a partially-moved node. The borrow of `boxed.right` through `succ` — since we did a partial move, the borrow might still be considered live for `succ`. Then `boxed.key = succ_key` tries to borrow `boxed` mutably, which conflicts with `succ`'s borrow.

This is a problem. Let me scope `succ`:

```rust
} else {
    // Two children: find in-order successor (min of right subtree).
    let (succ_key, succ_value) = {
        let succ = find_min_node(&mut boxed.right).unwrap();
        (succ.key, succ.value)
    };
    boxed.key = succ_key;
    boxed.value = succ_value;
    remove_rec(&mut boxed.right, &succ_key)
}
```

By scoping, `succ` is dropped at the end of the inner block, releasing the borrow. Then `boxed.key = succ_key` works. Good.

But wait, there's still a subtle issue. `find_min_node(&mut boxed.right)` borrows `boxed.right`. But `boxed` itself is `&mut Box<Node>` from the match. So `boxed.right` is a field access. Taking `&mut boxed.right` while `boxed` is borrowed... that's fine, it's a unique borrow.

Actually, hmm, `boxed` is `&mut Box<Node<K,V>>` (from `Some(boxed)` in the match on `&mut Option<Box<Node>>`). Wait, `node` is `&mut Option<Box<Node<K,V>>>`. `Some(boxed)` pattern binds `boxed` to `&mut Box<Node<K,V>>`. Then `boxed.left` is `Option<Box<Node>>` accessed through the mutable reference. `&mut boxed.left` gives `&mut Option<Box<Node>>`. Good.

`find_min_node(&mut boxed.right)` — this takes `&mut boxed.right` which is `&mut Option<Box<Node>>`. Returns `Option<&mut Node>`. Good.

OK so the scoping approach works. Let me also double check the `find_min_node` while loop:

```rust
fn find_min_node<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>) -> Option<&mut Node<K, V>> {
    match node {
        Some(boxed) => {
            let mut cur: &mut Node<K, V> = boxed.as_mut();
            while let Some(left) = cur.left.as_mut() {
                cur = left;
            }
            Some(cur)
        }
        None => None,
    }
}
```

`boxed.as_mut()` gives `Option<&mut Node>`. `let mut cur = boxed.as_mut()` — wait, that gives `Option<&mut Node>`, not `&mut Node`. Let me fix.

```rust
fn find_min_node<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>) -> Option<&mut Node<K, V>> {
    match node {
        Some(boxed) => {
            let mut cur: &mut Node<K, V> = boxed.as_mut().unwrap();
            while let Some(left) = cur.left.as_mut() {
                cur = left;
            }
            Some(cur)
        }
        None => None,
    }
}
```

`boxed.as_mut()` returns `Option<&mut Node<K,V>>`. `.unwrap()` gives `&mut Node<K,V>`. Then the while loop: `cur.left.as_mut()` returns `Option<&mut Node>`. `Some(left)` binds `left` to `&mut Node`. `cur = left`. Good. Returns `Some(cur)`.

Alternatively, I can inline the successor finding and removal. Let me reconsider.

Actually, an even cleaner approach for the two-children case: instead of finding the min and then removing it separately, I can do it in one traversal. But the two-step is clearer. Let me keep it but make sure borrows work.

Actually, let me reconsider. There might be an issue: after I do `boxed.key = succ_key` and `boxed.value = succ_value`, then `remove_rec(&mut boxed.right, &succ_key)`. But `boxed` is `&mut Box<Node>`, and I'm taking `&mut boxed.right`. That should be fine.

Wait, actually there's a subtle issue with removing by key when there are duplicate keys. But in a TreeMap, keys are unique (insert replaces). So there won't be duplicate keys. The successor key is unique. Good.

Let me reconsider: is `remove_rec(&mut boxed.right, &succ_key)` going to correctly find and remove the successor? The successor is the min of the right subtree. `remove_rec` compares `succ_key` with nodes. At `boxed.right`, `succ_key` vs `boxed.right.key`: since succ is the min of the right subtree, `succ_key < boxed.right.key` (or equal if right is just the succ). It'll go left until it finds the succ. At the succ node, `succ_key == succ_node.key`, and succ has no left child, so it's Case 1 (no left child, replace with right). Good.

Wait, but what if the right subtree's min is `boxed.right` itself (i.e., `boxed.right` has no left child)? Then `find_min_node` returns `boxed.right` itself. We move out its key/value. Then `remove_rec(&mut boxed.right, &succ_key)` finds it at the top: `succ_key == boxed.right.key`, no left child, so Case 1: `std::mem::take(node)` removes it. Good.

Hmm, but there's a subtle issue. When I move out `succ.key` and `succ.value` via the scoping block, the succ node still exists in the tree (with its fields moved out, but left/right intact). Then `remove_rec` will properly remove it. But wait — after the scoping block, `succ` reference is gone, but the node is still in `boxed.right`. Then `remove_rec(&mut boxed.right, &succ_key)` operates on the tree. Good.

But actually, hold on. There's a concern: I moved `succ.key` and `succ.value` out, leaving `succ` node with default... no, not default, just the remaining fields (`left`, `right`). The node is still a valid `Node` with `left` and `right` filled. So `remove_rec` will handle it. Good.

Actually, wait. Let me reconsider. After the scoping block `{ let succ = ...; (succ.key, succ.value) }`, the `succ` reference is dropped. But does dropping it do anything? `succ` is just a reference (`&mut Node`), dropping it doesn't free anything. The actual `Box<Node>` is still allocated in the tree. Good. So the node still exists with its left/right children. Then `remove_rec` removes it properly. 

But hold on, actually there IS a problem. When I move `succ.key` and `succ.value` out of the node, and then the scoping block ends, the node still has valid `left` and `right` fields. But the key and value have been moved out. So the node now has uninitialized... no, Rust doesn't have uninitialized. Partial move means `key` and `value` are "moved out" — the node is in a partially-moved state but still usable for its remaining fields. Since we only use `left` and `right` in `remove_rec`, this is fine.

OK, I think this works. But let me simplify by not doing partial moves. Instead, I can use `std::mem::replace` or just read the values without moving.

Hmm, but K and V aren't necessarily Copy. So I can't just read them. Let me think.

Alternative: swap the whole node. Actually, let me just find the successor's key/value by moving, using the scoping block. That's fine.

Actually, wait. Let me reconsider. There's an even simpler approach that avoids moving: I can swap the contents.

Let me reconsider the two-children case more carefully. The cleanest implementation:

```rust
} else {
    // Two children.
    // Find and remove the successor (min of right subtree), 
    // but keep its value to place into the current node.
    let successor_value = remove_min(&mut boxed.right).unwrap();
    boxed.key = successor_value.0;  // hmm
}
```

Let me write a `remove_min` that removes the min node and returns its key/value:

```rust
fn remove_min<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>) -> Option<(K, V)> {
    match node {
        None => None,
        Some(boxed) => {
            if boxed.left.is_none() {
                // This is the min. Remove it and return its key/value.
                let old = std::mem::take(node);
                let boxed = old.unwrap();
                Some((boxed.key, boxed.value))
            } else {
                let result = remove_min(&mut boxed.left);
                result
            }
        }
    }
}
```

Then in the two-children case:
```rust
} else {
    let (succ_key, succ_value) = remove_min(&mut boxed.right).unwrap();
    boxed.key = succ_key;
    boxed.value = succ_value;
    // The successor has been removed from the right subtree.
    Some(succ_value)  // wait, need to return the original node's value
}
```

Wait, I need to return the value of the node being removed (the one matching `key`), not the successor's value. Let me re-examine.

When we find the node to remove (matching `key`), we want to return its original value. In the two-children case, we replace its key/value with the successor's, then remove the successor. The value we return should be the original node's value.

So:
```rust
Ordering::Equal => {
    if boxed.left.is_none() {
        let old = std::mem::take(node);
        Some(old.unwrap().value)
    } else if boxed.right.is_none() {
        let old = std::mem::take(node);
        Some(old.unwrap().value)
    } else {
        // Two children.
        let old_value = boxed.value;  // hmm, this moves boxed.value out
        // Actually let me use mem::take or store it.
        ...
    }
}
```

Hmm, moving `boxed.value` out is a partial move. Let me instead capture it before.

Actually, let me restructure. Let me capture the value to return first:

```rust
Ordering::Equal => {
    // We will return this node's original value.
    // Determine the replacement.
    let replacement = match (&boxed.left, &boxed.right) {
        (None, _) => boxed.right.take(),
        (_, None) => boxed.left.take(),
        (Some(_), Some(_)) => {
            // Two children: successor is min of right subtree.
            let (succ_key, succ_value) = remove_min(&mut boxed.right).unwrap();
            boxed.key = succ_key;
            // keep boxed.value for now, we'll return it
            boxed.right = ... // wait, remove_min took care of removing it
            None // placeholder
        }
    };
    ...
}
```

This is getting complicated. Let me just carefully write it.

Let me define the return value explicitly:

```rust
Ordering::Equal => {
    let original_value = std::mem::take(&mut boxed.value);
    // Now boxed.value is default (V: Default needed? No, mem::take requires Default).
}
```

Hmm, `std::mem::take` requires `V: Default`. That's too restrictive. Let me avoid it.

OK here's my plan. Let me capture the value to return, then handle replacement, all without partial move issues by using local variables.

```rust
Ordering::Equal => {
    // Case A: no left child -> replace with right child.
    if boxed.left.is_none() {
        let removed = std::mem::take(node);
        // removed is Option<Box<Node>>
        Some(removed.unwrap().value)
    }
    // Case B: no right child -> replace with left child.
    else if boxed.right.is_none() {
        let removed = std::mem::take(node);
        Some(removed.unwrap().value)
    }
    // Case C: two children -> successor replacement.
    else {
        // Find successor (min of right subtree), get its key/value.
        let (succ_key, succ_value) = remove_min(&mut boxed.right).unwrap();
        // Replace current node's key with successor's key.
        boxed.key = succ_key;
        // The value to return is the current node's original value.
        // But we need to preserve boxed.value... 
        // Actually, we want to set boxed.value = succ_value, and return original.
        // Let's capture original first.
        ...
    }
}
```

The issue is I need both the original value (to return) and the successor value (to place). Let me capture the original value first via a move, then place the successor value.

```rust
else {
    // Two children.
    // Capture the successor's key/value.
    let (succ_key, succ_value) = remove_min(&mut boxed.right).unwrap();
    // Capture original value to return.
    let original_value = boxed.value;  // move out — partial move
    boxed.value = succ_value;
    boxed.key = succ_key;
    Some(original_value)
}
```

Wait, `let original_value = boxed.value;` moves `boxed.value` out. Then `boxed.value = succ_value;` puts the successor value in. This is fine — partial move then reassign. No borrow conflict because these are sequential statements, not simultaneous borrows.

But wait, `remove_min(&mut boxed.right)` borrows `boxed.right` mutably. That borrow ends when `remove_min` returns (it returns owned `(K, V)`, no borrows). So after that line, no borrow of `boxed.right` is active. Then `let original_value = boxed.value;` — borrow of `boxed.value` (move). Then reassign. All sequential. 

But hold on, `boxed` is `&mut Box<Node>`, and we're accessing `boxed.right`, then `boxed.value`, then `boxed.key`, `boxed.value`. All through the same `boxed` mutable reference. Since these are sequential (not overlapping borrows), it's fine.

Let me double-check `remove_min`:
```rust
fn remove_min<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>) -> Option<(K, V)> {
    match node {
        None => None,
        Some(boxed) => {
            if boxed.left.is_none() {
                let removed = std::mem::take(node);
                let node = removed.unwrap();
                Some((node.key, node.value))
            } else {
                remove_min(&mut boxed.left)
            }
        }
    }
}
```

`std::mem::take(node)` requires `Option<Box<Node>>: Default`. `Option<T>: Default` always (returns `None`). So `std::mem::take(node)` gives `None` and sets `*node = None`. Then `removed.unwrap()` gives the boxed node. Good. Returns its key and value.

Wait, but `std::mem::take(node)` where `node: &mut Option<Box<Node>>`. `take` signature: `pub fn take<T: Default>(dest: &mut T) -> T`. So `T = Option<Box<Node>>`, which is `Default`. Returns `None`, sets `*dest = None`. Good.

Hmm, but actually there's a subtlety. `boxed.left.is_none()` — `boxed` is `&mut Box<Node>`, `boxed.left` is `Option<Box<Node>>`. `.is_none()` borrows it immutably, returns bool. Fine.

Then `remove_min(&mut boxed.left)` — recursive call on the left child. Good.

Wait, but in `remove_min`, when we find the min (no left child), we replace it with its right child. `std::mem::take(node)` sets `*node = None`, removing the min node entirely. But the min node might have a right child! We'd lose it!

Let me reconsider. The min node has no left child, but it might have a right child. When we remove it, we should replace it with its right child.

```rust
fn remove_min<K: Ord, V>(node: &mut Option<Box<Node<K, V>>>) -> Option<(K, V)> {
    match node {
        None => None,
        Some(boxed) => {
            if boxed.left.is_none() {
                // Min node found. Replace with its right child.
                let old = boxed.right.take();
                let key = boxed.key;
                let value = boxed.value;
                *node = old;
                Some((key, value))
            } else {
                remove_min(&mut boxed.left)
            }
        }
    }
}
```

Here, `boxed.right.take()` moves the right child out (leaving `None`). Then we capture `boxed.key` and `boxed.value`. Then `*node = old` sets the parent's reference to the right child. Return key/value.

Wait, order matters. `boxed.right.take()` — moves right out. Then `boxed.key` and `boxed.value` — move those out. Then `*node = old`. But `node` and `boxed` — `boxed` is `&mut Box<Node>` derived from `node` (via `Some(boxed)` pattern on `&mut Option<Box<Node>>`). So `boxed` borrows `*node`. Then `*node = old` writes through `node` while `boxed` is still borrowing. Borrow conflict!

Let me reorder: capture everything first, then assign.

```rust
if boxed.left.is_none() {
    let old_right = boxed.right.take();
    let key = boxed.key;
    let value = boxed.value;
    drop(boxed); // can't drop a reference explicitly, but it goes out of scope
    *node = old_right;
    Some((key, value))
}
```

Hmm, `boxed` is bound in the `Some(boxed)` match arm, so it lives for the whole arm. I can't easily drop it early. Let me use a scoping block:

```rust
if boxed.left.is_none() {
    let result = {
        let key = boxed.key;
        let value = boxed.value;
        let old_right = boxed.right.take();
        (key, value, old_right)
    };
    let (key, value, old_right) = result;
    *node = old_right;
    Some((key, value))
}
```

Wait, but within the block, `boxed.key`, `boxed.value`, `boxed.right.take()` are all sequential borrows of `boxed` (mutable). Since they're sequential (each completes before the next), it's fine. The block ends, releasing the `boxed` borrow. Then `*node = old_right` — but `node` is the outer reference. Is `boxed` still borrowing `node`? After the block, `boxed` is dropped (scope ends), so the borrow is released. Then `*node = old_right` is fine.

Hmm, wait, actually `boxed` is `&mut *node` essentially. Let me think about the lifetimes. `node: &mut Option<Box<Node>>`. `Some(boxed)` pattern: `boxed: &mut Box<Node>`, and `boxed` borrows `*node` mutably. So `boxed` and any use of `*node` conflict.

In the block:
```rust
let result = {
    let key = boxed.key;       // reads *boxed.key, immutable borrow of boxed
    let value = boxed.value;   // reads *boxed.value
    let old_right =

Time is up. Stop thinking and write the final answer now.