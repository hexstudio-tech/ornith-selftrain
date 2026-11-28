Let me analyze the errors:

1. **Type mismatch errors (E0308)**: In `insert_after` and `insert_before`, I'm assigning `Some(new_box)` where `new_box` is `*mut Node<T>`, but the fields expect `NonNull<Node<T>>`. I need to wrap with `NonNull::new(new_box).unwrap()` or `unsafe { NonNull::new_unchecked(new_box) }`.

2. **E0503 errors**: In `cursor_front` and `cursor_back`, I'm borrowing `self` mutably and then trying to use `self.head`/`self.tail`. I need to read `self.head`/`self.tail` before creating the cursor, or restructure.

3. **E0599 error**: `boxed.as_ptr()` — `Box` doesn't have `as_ptr` as a method in this context; I should use `Box::as_ptr(&boxed)` or `boxed.as_ref().as_ptr()`. Actually, `Box` does have `as_ptr` but it's an associated function. Let me use `Box::as_ptr(&boxed)`.

Wait, actually `Box::as_ptr` exists but takes `&self`... no, looking at the error, it says "use associated function syntax instead" — `Box::<Node<T>>::as_ptr(&boxed)`. Actually in newer Rust, `Box::as_ptr` is a method. But the error says it's an associated function. Let me just use `Box::as_ptr(&boxed)`.

4. **Warning**: unnecessary `unsafe` block at line 261 — `node.as_ptr()` where `node` is `NonNull` — `NonNull::as_ptr()` is not unsafe in newer Rust. Let me remove the unsafe block.

Let me fix all these issues.

For the cursor_front/cursor_back issue, I need to read `self.head` and `self.tail` first:

```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    let current = self.head;
    Cursor {
        list: self,
        current,
    }
}
```

For the `Some(new_box)` issue, I need to convert `*mut Node<T>` to `NonNull<Node<T>>`:

```rust
let new_box = unsafe { NonNull::new_unchecked(new_node) };
```

Or use `NonNull::new(new_box).unwrap()`.

Let me rewrite the whole file carefully.

For the `take` method, let me reconsider. Actually, let me simplify. The issue with `take` is that I need to:
1. Get the node
2. Unlink it
3. Update cursor
4. Extract data
5. Free the box

Let me use `Box::from_raw` to get ownership, unlink, read data, then deallocate.

Actually, let me reconsider the whole `take` implementation. The cleanest way:

```rust
pub fn take(&mut self) -> Option<T> {
    let node = self.current?;
    unsafe {
        let mut boxed = Box::from_raw(node.as_ptr());
        let prev = boxed.prev;
        let next = boxed.next;
        
        // Update cursor
        self.current = prev.or(next);
        
        // Relink
        match (prev, next) {
            (Some(prev), Some(next)) => {
                (*prev.as_ptr()).next = next;
                (*next.as_ptr()).prev = prev;
            }
            (Some(prev), None) => {
                (*prev.as_ptr()).next = None;
                self.list.tail = Some(prev);
            }
            (None, Some(next)) => {
                (*next.as_ptr()).prev = None;
                self.list.head = Some(next);
            }
            (None, None) => {
                self.list.head = None;
                self.list.tail = None;
            }
        }
        
        self.list.len -= 1;
        
        // Extract data and free box
        let data = std::ptr::read(&mut boxed.data);
        drop(std::ptr::drop_in_place(&mut boxed.data));
        let layout = std::alloc::Layout::new::<Node<T>>();
        std::alloc::dealloc(Box::as_ptr(&boxed) as *mut u8, layout);
        
        Some(data)
    }
}
```

Wait, `Box::as_ptr` — let me check. In Rust, `Box::<T>::as_ptr` is a method that takes `&self`. Actually no. Let me look at the error again:

```
= note: found the following associated functions; to be used as methods, functions must have a `self` parameter
= note: the candidate is defined in an impl for the type `Box<T, A>`
help: use associated function syntax instead
   |
284 -                 std::alloc::dealloc(boxed.as_ptr() as *mut u8, layout);
284 +                 std::alloc::dealloc(Box::<Node<T>>::as_ptr(&boxed) as *mut u8, layout);
```

So `Box::as_ptr` is defined as an associated function (in this version). Let me use `Box::as_ptr(&boxed)`.

Actually, I recall that `Box::as_ptr` was recently stabilized as a method. But in this case, using `Box::as_ptr(&boxed)` should work.

Alternatively, I can store the raw pointer before converting to Box:

```rust
let node = self.current?;
let raw = node.as_ptr();
unsafe {
    let mut boxed = Box::from_raw(raw);
    ...
    std::alloc::dealloc(raw as *mut u8, layout);
}
```

That's cleaner. Let me use that approach.

Actually, let me reconsider. `std::ptr::read` on `boxed.data` — after I've already potentially moved things around. Let me be careful.

Actually, the cleanest approach for `take`:

```rust
pub fn take(&mut self) -> Option<T> {
    let node = self.current?;
    unsafe {
        let raw = node.as_ptr();
        let mut boxed = Box::from_raw(raw);
        let prev = boxed.prev;
        let next = boxed.next;
        
        self.current = prev.or(next);
        
        match (prev, next) {
            (Some(prev), Some(next)) => {
                (*prev.as_ptr()).next = next;
                (*next.as_ptr()).prev = prev;
            }
            (Some(prev), None) => {
                (*prev.as_ptr()).next = None;
                self.list.tail = Some(prev);
            }
            (None, Some(next)) => {
                (*next.as_ptr()).prev = None;
                self.list.head = Some(next);
            }
            (None, None) => {
                self.list.head = None;
                self.list.tail = None;
            }
        }
        
        self.list.len -= 1;
        
        // Move data out
        let data = std::ptr::read(&mut boxed.data);
        // Prevent Box drop from dropping data (already moved)
        drop(std::ptr::drop_in_place(&mut boxed.data));
        // Deallocate box memory
        let layout = std::alloc::Layout::new::<Node<T>>();
        std::alloc::dealloc(raw as *mut u8, layout);
        
        Some(data)
    }
}
```

This should work.

Now for the `insert_after` and `insert_before`, I need to convert `*mut` to `NonNull`:

```rust
let new_box = unsafe { NonNull::new_unchecked(new_node) };
```

Let me rewrite the whole file.

Let me also double check the `Iter::next` — the warning was about unnecessary unsafe. `NonNull::as_ptr()` is not unsafe anymore in recent Rust. Let me remove the unsafe block there.

Let me write the complete corrected file.

Actually, let me reconsider the `insert_after`/`insert_before` logic once more. When `self.current` is `Some(node)`:

For `insert_after`:
- new_node.prev = self.current (the node)
- new_node.next = node.next (whatever was after)
- If node.next exists, update that node's prev to new_box
- else update tail to new_box
- node.next = new_box

For `insert_before`:
- new_node.prev = node.prev
- new_node.next = self.current (the node)
- If node.prev exists, update that node's next to new_box
- else update head to new_box
- node.prev = new_box

This looks correct.

Let me also handle the `None` case for current:
- `insert_after` with no current (empty list): new node becomes both head and tail
- `insert_before` with no current (empty list): new node becomes both head and tail

Let me verify my code handles this. In `insert_after`:
```rust
match self.current {
    Some(node) => { ... }
    None => {
        // head is None here since list is empty
        self.list.head = Some(new_box);
    }
}
```

Wait, if current is None, the list is empty, so head is None and tail is None. So setting head = new_box is enough, tail will also be set... Actually no. Let me trace through. If current is None, the list must be empty (because current is either head or tail, and if either exists, current wouldn't be None). So both head and tail are None. Setting head = Some(new_box) is enough since tail is already None. But to be safe, let me set both.

Actually, wait. Can current be None while the list is non-empty? The cursor is created from head or tail. If the list is non-empty, head and tail are both Some. So current would be Some. If the list is empty, head and tail are None, so current is None. So current is None iff list is empty. Good.

So in the None branch, list is empty, head and tail are None. I just need to set head = Some(new_box) (and tail is already None). But let me set both for clarity.

Let me finalize.

Let me write out the complete file now.

For the `NonNull::new_unchecked`, I need `use std::ptr::NonNull;` which is already imported.

Let me also make sure the Drop implementation is correct. In Drop:

```rust
while let Some(node) = self.head {
    unsafe {
        let raw = node.as_ptr();
        let mut boxed = Box::from_raw(raw);
        self.head = boxed.next;
        let layout = std::alloc::Layout::new::<Node<T>>();
        std::alloc::dealloc(raw as *mut u8, layout);
    }
}
```

Wait, I dropped `boxed`'s data? No! In the original I had `std::ptr::drop_in_place(&mut boxed.data)`. Let me keep that. Actually, when `boxed` goes out of scope at the end of the loop iteration, its Drop will run, which drops the data. So I don't need `drop_in_place`. Let me just let the Box drop naturally.

```rust
while let Some(node) = self.head {
    unsafe {
        let raw = node.as_ptr();
        let boxed = Box::from_raw(raw);
        self.head = boxed.next;
        let layout = std::alloc::Layout::new::<Node<T>>();
        std::alloc::dealloc(raw as *mut u8, layout);
    }
}
```

Wait, but there's a borrow issue. `boxed.next` is accessed, then `boxed` is dropped at end of iteration. But `self.head = boxed.next` — `boxed` is owned, so reading `boxed.next` is fine. Then `boxed` is dropped (running Node's Drop, which drops data). Then we deallocate the raw memory. But wait — if we deallocate `raw` (which is `boxed.as_ptr()`), but `boxed` is still alive until the end of the block... Actually the order of operations:

1. `let boxed = Box::from_raw(raw);` — boxed is alive
2. `self.head = boxed.next;` — read boxed.next
3. `std::alloc::dealloc(raw as *mut u8, layout);` — deallocate the memory
4. End of block: boxed drops

The problem: at step 3, we deallocate the memory, but at step 4, boxed's Drop runs, which tries to access the (now freed) memory to drop `data`. That's use-after-free!

So I need to deallocate BEFORE boxed drops. Let me reorder:

```rust
while let Some(node) = self.head {
    unsafe {
        let raw = node.as_ptr();
        let boxed = Box::from_raw(raw);
        self.head = boxed.next;
        // Deallocate without dropping data
        std::ptr::drop_in_place(&mut boxed.data);
        let layout = std::alloc::Layout::new::<Node<T>>();
        std::alloc::dealloc(raw as *mut u8, layout);
    }
}
```

Hmm, but `drop_in_place(&mut boxed.data)` drops the data, then boxed drops again. Actually no — after `drop_in_place`, the data is marked as dropped, so Box's Drop won't re-drop it (Rust's drop tracking). Actually, `drop_in_place` just runs the destructor once and marks the memory as "already dropped". So Box's Drop won't run the destructor again. Good.

But wait, there's still the issue that Box's Drop will try to deallocate the memory too! Because `Box` owns the allocation. So if I deallocate manually AND Box drops (which deallocates), that's a double-free.

Let me think. `Box::from_raw` creates a Box that owns the allocation. When the Box drops, it will:
1. Drop the data (via Node's Drop)
2. Deallocate the memory

If I manually deallocate the memory, then Box's Drop will try to deallocate again → double free.

So I should NOT deallocate manually if I let the Box drop. OR I should prevent the Box from deallocating.

The cleanest: don't manually deallocate, just let the Box drop. But I need to read `boxed.next` before it drops, which I do.

```rust
while let Some(node) = self.head {
    unsafe {
        let boxed = Box::from_raw(node.as_ptr());
        self.head = boxed.next;
    }
    // boxed drops here, running Node's Drop which drops data and deallocates memory
}
```

This is the cleanest. `boxed` owns the allocation, drops the data, deallocates the memory. 

But wait, there's a subtle issue: `self.head = boxed.next;` — `boxed` is borrowed immutably here. Then `boxed` is dropped at end of block. No conflict. Good.

Actually, I realize the original approach with manual dealloc was overly complex. Let me simplify to just let Box drop.

But there's still a concern: the Box's Drop runs Node's Drop, which drops `data`. That's what we want. And it deallocates the memory. So the manual dealloc is not needed.

Let me simplify:

```rust
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        while let Some(node) = self.head {
            unsafe {
                let boxed = Box::from_raw(node.as_ptr());
                self.head = boxed.next;
                // `boxed` drops here, running Node's Drop (drops data and frees memory).
            }
        }
        self.head = None;
        self.tail = None;
        self.len = 0;
    }
}
```

This is clean and correct.

Now let me also reconsider `take`. In `take`, I need to extract the data and free the box WITHOUT dropping the data (since I'm returning it). So the manual approach is needed there. Let me keep my earlier version.

Actually, let me reconsider. For `take`, I want to:
1. Take ownership of the box
2. Unlink it
3. Extract data (move out)
4. Free the box memory WITHOUT dropping data

The issue: if I just `drop(boxed)`, it drops data. If I read data out and then drop, double drop. So I need to deallocate manually after moving data out, and prevent Box's Drop from deallocating.

Approach:
```rust
let raw = node.as_ptr();
let mut boxed = Box::from_raw(raw);
// ... unlink ...
let data = std::ptr::read(&mut boxed.data);
// Prevent double-free: forget the box so it doesn't deallocate
mem::forget(boxed);
std::alloc::dealloc(raw as *mut u8, layout);
```

Wait, but `std::ptr::read(&mut boxed.data)` copies the data out but doesn't drop it. Then `mem::forget(boxed)` prevents Box's Drop from running (which would drop data again AND deallocate). Then I manually deallocate. But the data was moved out via `read`, so it's not dropped. Good.

Actually, let me reconsider. `std::ptr::read` does a bitwise copy and leaves the source in an indeterminate state (logically dropped). The Box's Drop would then try to drop the source data again → double drop. So I need to prevent the Box's Drop from dropping data.

Two options:
A) `mem::forget(boxed)` — prevents the entire Box Drop (data drop + deallocate). Then I manually deallocate. The data was moved out, so it's owned by the caller.
B) `drop_in_place(&mut boxed.data)` then manually deallocate — but this drops the data, which we don't want since we moved it out.

Option A is cleaner. Let me use:

```rust
let data = std::ptr::read(&mut boxed.data);
mem::forget(boxed);
std::alloc::dealloc(raw as *mut u8, layout);
```

Hmm, but actually `std::ptr::read` leaves `boxed.data` in a moved-from state. If we `mem::forget(boxed)`, the Box (and thus data) is not dropped. Good. The data is now owned by `data` variable. We deallocate the raw memory. 

Wait, but there's a subtlety. After `std::ptr::read(&mut boxed.data)`, the memory at `boxed.data` contains a copy of the original data (bitwise). The `data` variable holds a copy. If we don't drop `boxed.data`, then we have two copies of the data in memory: one in `data` (which we return) and one in the (now to be deallocated) box. Since we deallocate the box memory, the second copy is just discarded (its memory is freed without dropping). That's fine because we never owned that second copy — it was never constructed, just copied.

Actually, `std::ptr::read` is exactly designed for this: read a value out of memory without dropping it. The source is left in a valid-but-unspecified state, and we must not drop it. By `mem::forget(boxed)`, we ensure the Box's Drop (which would drop data) doesn't run. 

Let me finalize the `take`:

```rust
pub fn take(&mut self) -> Option<T> {
    let node = self.current?;
    unsafe {
        let raw = node.as_ptr();
        let mut boxed = Box::from_raw(raw);
        let prev = boxed.prev;
        let next = boxed.next;
        
        // Move cursor to a neighbouring node, preferring next (towards back).
        self.current = prev.or(next);
        
        // Unlink the node from the list.
        match (prev, next) {
            (Some(prev), Some(next)) => {
                (*prev.as_ptr()).next = next;
                (*next.as_ptr()).prev = prev;
            }
            (Some(prev), None) => {
                (*prev.as_ptr()).next = None;
                self.list.tail = Some(prev);
            }
            (None, Some(next)) => {
                (*next.as_ptr()).prev = None;
                self.list.head = Some(next);
            }
            (None, None) => {
                self.list.head = None;
                self.list.tail = None;
            }
        }
        
        self.list.len -= 1;
        
        // Move the data out so it is not dropped with the box.
        let data = std::ptr::read(&mut boxed.data);
        // Prevent the Box from dropping the data (already moved) and from
        // deallocating, since we deallocate manually below.
        mem::forget(boxed);
        
        let layout = std::alloc::Layout::new::<Node<T>>();
        std::alloc::dealloc(raw as *mut u8, layout);
        
        Some(data)
    }
}
```

This is clean.

Now let me fix the cursor_front/cursor_back:

```rust
pub fn cursor_front(&mut self) -> Cursor<'_, T> {
    let current = self.head;
    Cursor {
        list: self,
        current,
    }
}

pub fn cursor_back(&mut self) -> Cursor<'_, T> {
    let current = self.tail;
    Cursor {
        list: self,
        current,
    }
}
```

Now the insert functions with NonNull:

```rust
pub fn insert_after(&mut self, element: T) {
    let new_node = Box::new(Node {
        prev: self.current,
        next: self.current.and_then(|node| unsafe { (*node.as_ptr()).next }),
        data: element,
    });
    let new_box = unsafe { NonNull::new_unchecked(new_node.as_ptr()) };
    let new_node_ref = unsafe { &mut *new_node.as_ptr() };

    match self.current {
        Some(node) => {
            if let Some(next) = new_node_ref.next {
                unsafe { (*next.as_ptr()).prev = Some(new_box) };
            } else {
                self.list.tail = Some(new_box);
            }
            unsafe { (*node.as_ptr()).next = Some(new_box) };
        }
        None => {
            self.list.head = Some(new_box);
            self.list.tail = Some(new_box);
        }
    }

    self.current = Some(new_box);
    self.list.len += 1;
}
```

Wait, there's a borrow issue. `new_node_ref` is a mutable borrow of the new node. Then I use `new_node_ref.next`. Then I do `(*node.as_ptr()).next = Some(new_box)`. This is fine since node is a different node. But `new_node_ref` borrows new_node mutably. After I finish using it, I can create another reference. Let me structure it to avoid borrow conflicts.

Actually, let me reconsider. `new_node_ref` borrows `new_node`. I read `new_node_ref.next`. Then I want to modify `*node.as_ptr()`. `node` is a `NonNull` from `self.current`, which is a different node than `new_node`. So no conflict. But Rust might complain about the borrow of `new_node` vs `self`. Hmm.

Actually, `new_node` is a local Box, not part of self. `self.current` is a field of self. They're separate. The mutable borrow of `new_node` (via new_node_ref) doesn't conflict with reading `self.current`. But then `(*node.as_ptr()).next = Some(new_box)` writes to `node`'s memory, which is separate from `new_node`. So no conflict.

But wait, `self.list.tail = Some(new_box)` writes to self.list.tail. Is there a conflict with new_node_ref? new_node_ref borrows new_node, not self. So no conflict. Good.

Let me simplify by not holding new_node_ref across the match. Let me read next first:

```rust
pub fn insert_after(&mut self, element: T) {
    let next = self.current.and_then(|node| unsafe { (*node.as_ptr()).next });
    let new_node = Box::new(Node {
        prev: self.current,
        next,
        data: element,
    });
    let new_box = unsafe { NonNull::new_unchecked(new_node.as_ptr()) };

    match self.current {
        Some(node) => {
            if let Some(next) = next {
                unsafe { (*next.as_ptr()).prev = Some(new_box) };
            } else {
                self.list.tail = Some(new_box);
            }
            unsafe { (*node.as_ptr()).next = Some(new_box) };
        }
        None => {
            self.list.head = Some(new_box);
            self.list.tail = Some(new_box);
        }
    }

    self.current = Some(new_box);
    self.list.len += 1;
}
```

This is cleaner. `next` is an `Option<NonNull>` computed upfront. Then I build the node. Then match on self.current.

Wait, but I compute `next` before building the node. `self.current.and_then(...)` borrows self.current immutably. Then `new_node` is built. Then I match on self.current. Since the immutable borrow ended, this is fine.

Let me do the same for insert_before:

```rust
pub fn insert_before(&mut self, element: T) {
    let prev = self.current.and_then(|node| unsafe { (*node.as_ptr()).prev });
    let new_node = Box::new(Node {
        prev,
        next: self.current,
        data: element,
    });
    let new_box = unsafe { NonNull::new_unchecked(new_node.as_ptr()) };

    match self.current {
        Some(node) => {
            if let Some(prev) = prev {
                unsafe { (*prev.as_ptr()).next = Some(new_box) };
            } else {
                self.list.head = Some(new_box);
            }
            unsafe { (*node.as_ptr()).prev = Some(new_box) };
        }
        None => {
            self.list.head = Some(new_box);
            self.list.tail = Some(new_box);
        }
    }

    self.current = Some(new_box);
    self.list.len += 1;
}
```

Good.

Now the Iter::next, remove unnecessary unsafe:

```rust
fn next(&mut self) -> Option<&'a T> {
    match self.next {
        None => None,
        Some(node) => {
            let node = node.as_ptr();
            let next = unsafe { (*node).next };
            self.next = next;
            unsafe { Some(&(*node).data) }
        }
    }
}
```

Hmm, `node.as_ptr()` where node is `NonNull` — `NonNull::as_ptr()` is safe in recent Rust. But `(*node).next` dereferences a raw pointer, which is unsafe. And `&(*node).data` also dereferences. So I need unsafe around those. Let me keep unsafe but wrap only the necessary parts:

```rust
fn next(&mut self) -> Option<&'a T> {
    match self.next {
        None => None,
        Some(node) => {
            unsafe {
                let node = node.as_ptr();
                let next = (*node).next;
                self.next = next;
                Some(&(*node).data)
            }
        }
    }
}
```

This keeps the unsafe where it's needed. The warning was because I had `unsafe { node.as_ptr() }` separately, and `NonNull::as_ptr()` is safe. Let me just wrap the whole thing appropriately.

Actually, `self.next = next;` inside unsafe — is that OK? `self.next` is a field assignment, which is safe. But it's inside the unsafe block. That's fine, just redundant. Let me keep it simple.

Let me write the final version.

Let me reconsider whether I need `use std::ops::Drop;` — I'm implementing Drop manually, so I need it in scope. Actually, `Drop` is in the prelude? No, `std::ops::Drop` is in the prelude since Rust 2021... Actually, `Drop` is in the prelude. Let me check. In Rust 2021, the prelude includes `Drop`? Let me just import it to be safe. Actually `std::ops::Drop` — hmm. Let me keep the import.

Wait, actually the prelude includes `std::ops::Drop`? Let me think... The standard prelude (prelude_v1) includes `Drop`? I believe `Drop` is NOT in the prelude. Let me import it. Actually, I recall `Drop` is in the prelude since... no. Let me just import `std::ops::Drop` to be safe.

Hmm, actually I'll just use `std::ops::Drop` fully qualified in the impl, or import it. Let me import it.

Let me now write the complete file.

Let me double-check the imports:
- `std::marker::PhantomData` ✓
- `std::mem` (for mem::forget) ✓
- `std::ops::Drop` ✓
- `std::ptr::NonNull` ✓
- `std::alloc` — I use it inline as `std::alloc::...`, so no import needed. Actually, `std::alloc` is accessible. Let me use it inline.

Wait, do I still use `mem::forget`? Yes in take. And `std::alloc` in take. Let me keep `use std::mem;`.

Let me finalize.

Actually, let me reconsider the `take` once more. There's a subtle issue with `mem::forget(boxed)` and then deallocating. After `std::ptr::read(&mut boxed.data)`, the data is moved out (bitwise copied to `data`). The `boxed` still "owns" the memory. `mem::forget(boxed)` prevents Box's Drop. Then I deallocate `raw`. 

But there's a concern: `boxed` is a `Box<Node<T>>`. When I do `mem::forget(boxed)`, the Box's drop glue (which would deallocate) is not run. Good. Then I manually deallocate `raw`. The data was already moved out via `read`, so no double-drop. 

But wait, is there any other drop that runs? `boxed.prev` and `boxed.next` are `Option<NonNull>`, which don't drop anything (NonNull doesn't drop). So the only thing to drop is `data`, which we've moved out. Good.

Let me also double check: after `std::ptr::read(&mut boxed.data)`, is `boxed` still usable? The data field is in a moved-from state. But we're not using it anymore (we forget the box and deallocate). So it's fine.

OK here's another thought. Instead of `mem::forget` + manual dealloc, I could do:

```rust
let data = std::ptr::read(&mut boxed.data);
// Drop only the data (already done via read, so skip)
// Actually, let's just deallocate properly
```

Hmm, the cleanest might be to not use Box at all and just deallocate manually. But Box::from_raw is convenient for ownership. Let me stick with mem::forget approach.

Actually, an even cleaner approach: use `Box::into_raw` won't help. Let me just go with:

```rust
let data = unsafe { std::ptr::read(&mut boxed.data) };
drop(boxed); // This would drop data (double) and deallocate
```

No, that double-drops. Let me stick with mem::forget + manual dealloc.

Hmm wait, actually there IS a cleaner way. Let me think about what happens if I just let the Box drop but move data out first:

```rust
let data = std::ptr::read(&mut boxed.data);
```

Now `boxed.data` is in a moved-from state. If `boxed` drops, it will try to drop `data` again → double free. So I MUST prevent the drop. `mem::forget` does that. Then manual dealloc.

Alternatively:
```rust
// Take ownership, unlink, then...
```

You know what, mem::forget + manual dealloc is fine and clear. Let me go with it.

Let me write the final complete file now.

One more check on variance. The struct has:
- `head: Option<NonNull<Node<T>>>` — NonNull is covariant in its type param, Node<T> is covariant in T (since its fields are Option<NonNull<Node<T>>>, Option<NonNull<Node<T>>>, T — all covariant). So NonNull<Node<T>> is covariant, Option<NonNull<Node<T>>> is covariant.
- `tail: Option<NonNull<Node<T>>>` — covariant
- `len: usize` — invariant but doesn't involve T
- `_marker: PhantomData<T>` — PhantomData is covariant in T

So LinkedList<T> is covariant in T. Good. No need for manual assertion.

Wait, but the task says to verify covariance. The test in pre_implemented uses `compile_fail` for Send/Sync assertions (IllegalSend, IllegalSync). Those test that Send/Sync are NOT auto-implemented incorrectly. Since I manually implement Send/Sync, the compile_fail tests should pass (they assert that a blanket `impl<T> Send for LinkedList<T>` doesn't exist, which is true since I only implement it for T: Send).

Actually wait, let me re-read those tests:

```rust
#[cfg(feature = "advanced")]
/// ```compile_fail
/// use doubly_linked_list::LinkedList;
/// trait AssertSend: Send {}
/// impl<T> AssertSend for LinkedList<T> {}
/// ```
pub struct IllegalSend;
```

This is a doctest with `compile_fail`. It tries to `impl<T> AssertSend for LinkedList<T>` where `AssertSend: Send`. This would require `LinkedList<T>: Send` for all T. Since my `Send` impl is `unsafe impl<T: Send> Send for LinkedList<T>`, this blanket impl would fail to compile because `LinkedList<T>` is not `Send` when `T` is not `Send`. So the `compile_fail` test passes (it fails to compile as expected). Good.

Similarly for Sync.

These tests are in the pre_implemented.rs as doctests. They'll be run as part of `cargo test`. Good.

Now, the main tests are in `tests/doubly-linked-list.rs` which I don't have access to, but I need my implementation to pass them. Let me make sure my implementation is correct.

Let me reconsider the Cursor's `current` field. It's `Option<NonNull<Node<T>>>`. When the list is empty, current is None. The cursor methods handle this.

Let me trace through some operations:

1. `push_back(1)`: cursor_back().insert_after(1). Initially empty, current = tail = None. insert_after with None: head = tail = Some(new_box). len = 1.
2. `push_back(2)`: cursor_back() → current = tail = Some(node for 1). insert_after(2): next = node1.next = None. new_node.prev = Some(node1), next = None. match Some(node1): next is None, so tail = Some(new_box2). node1.next = Some(new_box2). current = Some(new_box2). len = 2.
3. `push_front(0)`: cursor_front() → current = head = Some(node1). insert_before(0): prev = node1.prev = None. new_node.prev = None, next = Some(node1). match Some(node1): prev is None, so head = Some(new_box0). node1.prev = Some(new_box0). current = Some(new_box0). len = 3.

List: 0 <-> 1 <-> 2. head = node0, tail = node2. 

4. `pop_front()`: cursor_front().take(). current = head = node0. take: raw = node0. boxed = node0. prev = None, next = Some(node1). current = prev.or(next) = Some(node1). match (None, Some(node1)): node1.prev = None, head = Some(node1). len = 2. data = 0. Return Some(0). 

5. `pop_back()`: cursor_back().take(). current = tail = node2. take: prev = Some(node1), next = None. current = Some(node1). match (Some(node1), None): node1.next = None, tail = Some(node1). len = 1. data = 2. Return Some(2). 

List: 1. head = tail = node1. 

Looks correct.

Let me also check iteration. `iter()` → next = head = node1 (after pops). Iter::next returns &data = 1, next = node1.next = None. Then next returns None. 

Now let me also verify the seek methods work. seek_forward(n) calls next() n times. next() moves current forward. Good.

Let me also check peek_mut. `peek_mut()` returns `&mut T` for current. Good.

I think the implementation is correct. Let me write the final file.

Actually, let me reconsider one thing about `insert_after`/`insert_before` and the `self.current` borrow. When I do:

```rust
let next = self.current.and_then(|node| unsafe { (*node.as_ptr()).next });
```

This borrows self.current immutably. The closure captures `node` (a NonNull). Inside, `(*node.as_ptr()).next` reads node.next. This is a shared read. Fine. The borrow ends when `next` is computed. Good.

Then:
```rust
let new_node = Box::new(Node {
    prev: self.current,
    next,
    data: element,
});
```

`self.current` is moved here (Option<NonNull> is Copy since NonNull is Copy). So this reads self.current by value. Fine.

Then match on self.current (moved again, but it's Copy). Fine.

OK, let me write it.

Let me also double check: in `insert_after`, after building new_box, I do `self.current = Some(new_box)`. This updates the cursor's current to point to the new node. This is important for chaining operations. Good.

Now, one concern: the cursor's `list` field is `&'a mut LinkedList<T>`. When I do `self.current = Some(new_box)`, `self` is `&mut Cursor`, so I can mutate current. And `self.list` is `&mut LinkedList`, so `self.list.tail = ...` works via DerefMut. Good.

Wait, `self.list.tail = Some(new_box)` — `self.list` is `&mut LinkedList<T>`, and I'm accessing `.tail` field. This auto-derefs to `(*self.list).tail = ...`. Good.

Let me finalize.

Let me write out the complete corrected src/lib.rs.

Actually, I want to double-check the `NonNull::new_unchecked` usage. `Box::into_raw` returns `*mut Node<T>`. `NonNull::new_unchecked(raw)` creates a `NonNull<Node<T>>` (unsafe because raw could be null, but we know it's not since Box::new never returns null). Good.

Alternatively, `NonNull::new(raw).unwrap()` is safe but panics on null (which won't happen). `new_unchecked` is cleaner. Let me use `new_unchecked`.

Let me write the final file.

Let me reconsider the `Drop` for LinkedList once more. I'll let Box drop naturally:

```rust
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        while let Some(node) = self.head {
            unsafe {
                let boxed = Box::from_raw(node.as_ptr());
                self.head = boxed.next;
            }
            // `boxed` is dropped here, which drops `Node`'s data and frees the allocation.
        }
        self.head = None;
        self.tail = None;
        self.len = 0;
    }
}
```

Wait, `boxed.next` — after reading it, `boxed` is dropped at the end of the unsafe block. When boxed drops, Node's Drop runs, dropping data and deallocating. Good.

But there's a subtle issue: `self.head = boxed.next;` — `boxed` is borrowed immutably (reading .next). Then the unsafe block ends, boxed drops. No conflict. Good.

Actually, I realize there might be an issue with the borrow checker: `self.head` is read in the `while let Some(node) = self.head` and then `self.head = boxed.next` writes to it. But `node` is a copy of the Option<NonNull> value (NonNull is Copy, Option<NonNull> is Copy). So `node` doesn't borrow self.head. Good. And `boxed` is a separate local. So `self.head = ...` is fine.

Let me write the final version now.

Let me also make sure I handle the `iter` correctly. The `Iter` struct has `next: Option<NonNull<Node<T>>>`. When I create it, `next = self.head`. Good.

Final file:

```rust
//! ... (doc comments)

use std::marker::PhantomData;
use std::mem;
use std::ops::Drop;
use std::ptr::NonNull;

mod pre_implemented;

struct Node<T> {
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
    data: T,
}

pub struct LinkedList<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
    _marker: PhantomData<T>,
}

pub struct Cursor<'a, T> {
    list: &'a mut LinkedList<T>,
    current: Option<NonNull<Node<T>>>,
}

pub struct Iter<'a, T> {
    next: Option<NonNull<Node<T>>>,
    _marker: PhantomData<&'a T>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: None,
            len: 0,
            _marker: PhantomData,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn cursor_front(&mut self) -> Cursor<'_, T> {
        let current = self.head;
        Cursor {
            list: self,
            current,
        }
    }

    pub fn cursor_back(&mut self) -> Cursor<'_, T> {
        let current = self.tail;
        Cursor {
            list: self,
            current,
        }
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head,
            _marker: PhantomData,
        }
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Cursor<'_, T> {
    pub fn peek_mut(&mut self) -> Option<&mut T> {
        self.current.map(|node| unsafe { &mut *node.as_ptr() })
    }

    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&mut T> {
        let next = self.current.and_then(|node| unsafe { (*node.as_ptr()).next });
        self.current = next;
        self.current.map(|node| unsafe { &mut *node.as_ptr() })
    }

    pub fn prev(&mut self) -> Option<&mut T> {
        let prev = self.current.and_then(|node| unsafe { (*node.as_ptr()).prev });
        self.current = prev;
        self.current.map(|node| unsafe { &mut *node.as_ptr() })
    }

    pub fn take(&mut self) -> Option<T> {
        let node = self.current?;
        unsafe {
            let raw = node.as_ptr();
            let mut boxed = Box::from_raw(raw);
            let prev = boxed.prev;
            let next = boxed.next;

            self.current = prev.or(next);

            match (prev, next) {
                (Some(prev), Some(next)) => {
                    (*prev.as_ptr()).next = next;
                    (*next.as_ptr()).prev = prev;
                }
                (Some(prev), None) => {
                    (*prev.as_ptr()).next = None;
                    self.list.tail = Some(prev);
                }
                (None, Some(next)) => {
                    (*next.as_ptr()).prev = None;
                    self.list.head = Some(next);
                }
                (None, None) => {
                    self.list.head = None;
                    self.list.tail = None;
                }
            }

            self.list.len -= 1;

            let data = std::ptr::read(&mut boxed.data);
            mem::forget(boxed);
            let layout = std::alloc::Layout::new::<Node<T>>();
            std::alloc::dealloc(raw as *mut u8, layout);

            Some(data)
        }
    }

    pub fn insert_after(&mut self, element: T) {
        let next = self.current.and_then(|node| unsafe { (*node.as_ptr()).next });
        let new_node = Box::new(Node {
            prev: self.current,
            next,
            data: element,
        });
        let new_box = unsafe { NonNull::new_unchecked(new_node.as_ptr()) };

        match self.current {
            Some(node) => {
                if let Some(next) = next {
                    unsafe { (*next.as_ptr()).prev = Some(new_box) };
                } else {
                    self.list.tail = Some(new_box);
                }
                unsafe { (*node.as_ptr()).next = Some(new_box) };
            }
            None => {
                self.list.head = Some(new_box);
                self.list.tail = Some(new_box);
            }
        }

        self.current = Some(new_box);
        self.list.len += 1;
    }

    pub fn insert_before(&mut self, element: T) {
        let prev = self.current.and_then(|node| unsafe { (*node.as_ptr()).prev });
        let new_node = Box::new(Node {
            prev,
            next: self.current,
            data: element,
        });
        let new_box = unsafe { NonNull::new_unchecked(new_node.as_ptr()) };

        match self.current {
            Some(node) => {
                if let Some(prev) = prev {
                    unsafe { (*prev.as_ptr()).next = Some(new_box) };
                } else {
                    self.list.head = Some(new_box);
                }
                unsafe { (*node.as_ptr()).prev = Some(new_box) };
            }
            None => {
                self.list.head = Some(new_box);
                self.list.tail = Some(new_box);
            }
        }

        self.current = Some(new_box);
        self.list.len += 1;
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        match self.next {
            None => None,
            Some(node) => {
                unsafe {
                    let node = node.as_ptr();
                    let next = (*node).next;
                    self.next = next;
                    Some(&(*node).data)
                }
            }
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        while let Some(node) = self.head {
            unsafe {
                let boxed = Box::from_raw(node.as_ptr());
                self.head = boxed.next;
            }
        }
        self.head = None;
        self.tail = None;
        self.len = 0;
    }
}

unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}
```

Wait, I need to double check the `next` method in Cursor. Let me re-examine:

```rust
pub fn next(&mut self) -> Option<&mut T> {
    let next = self.current.and_then(|node| unsafe { (*node.as_ptr()).next });
    self.current = next;
    self.current.map(|node| unsafe { &mut *node.as_ptr() })
}
```

`self.current.and_then(...)` borrows self.current immutably, computes the next pointer. Then `self.current = next` mutates. Then map. This should work since the immutable borrow ended.

Hmm, but there's a subtlety: `self.current.map(...)` — `self.current` is `Option<NonNull<Node<T>>>`, and `NonNull` is Copy, so `.map` takes `self.current` by value (moves it), then... wait, `.map` takes `self` by value for Option. So `self.current.map(...)` moves self.current out. Then the returned Option is used, but self.current is now moved-from (None). Is that a problem?

Let me think. `Option::map(self, f)` takes self by value. So `self.current.map(...)` consumes self.current. After this, self.current is in a moved-from state (effectively None). But we don't use self.current after this in the function. So it's fine. The returned value is `Option<&mut T>`.

But wait, does moving self.current cause issues? `self.current` is `Option<NonNull<Node<T>>>`. Moving it just moves the Option value. Since NonNull is Copy, technically Option<NonNull> is Copy, so `.map` would copy it, not move it. Actually, `Option::map` takes `self` by value, but if the type is Copy, it copies. Either way, self.current retains its value (if copied) or is left as None (if moved). Since it's Copy, self.current is unchanged. So no issue.

Actually, let me be careful. For Copy types, `.map` copies self into the call. So self.current is unchanged. Good.

Hmm, but actually there's a subtle issue with returning `&mut T` that borrows from self.current. Let me think about lifetimes. `self.current.map(|node| unsafe { &mut *node.as_ptr() })` — the closure returns `&mut T` with lifetime tied to... hmm. The `node` is a `NonNull<Node<T>>` (copied from self.current). `&mut *node.as_ptr()` creates a `&mut T` that borrows from the memory pointed to by node, which is the actual node in the list (owned by self.list). So the returned reference is tied to self.list's lifetime, not self.current's. 

Wait, but the borrow checker might tie it to the local `node` variable. Let me think. `node.as_ptr()` returns `*mut Node<T>`. `&mut *that` creates `&mut T`. The lifetime of this reference is determined by the borrow checker. Since the pointer points to memory owned by self.list (the LinkedList), and we're creating a &mut through it, the reference's lifetime is bounded by... the unsafe block's scope? Or does it escape?

Actually, this is the classic pattern. The reference escapes the function. The lifetime is inferred from the function signature. Since `&mut *node.as_ptr()` creates a reference to memory that outlives the function (it's in the list), the borrow checker allows it to escape as long as the types line up. The `node` local is just a pointer; the reference doesn't borrow `node`, it borrows the pointed-to memory.

Hmm, but there could be an issue. Let me reconsider. When I do `self.current.map(|node| ...)`, the closure parameter `node` is `NonNull<Node<T>>`. Inside, `&mut *node.as_ptr()`. The reference points to `*node.as_ptr()` which is `Node<T>` memory. This memory is owned by the LinkedList (via the Box). So the reference is valid as long as the LinkedList keeps that node alive. Since self.list is `&'a mut LinkedList<T>`, and the reference is returned, the reference has lifetime 'a (or shorter). The borrow checker should accept this because the pointer's target outlives 'a (it's part of the list).

This is the standard pattern used in the reference implementation, so it should work. Let me keep it.

Actually, let me reconsider whether `.map` on self.current causes a borrow issue with the returned &mut. The returned &mut borrows from the list's memory, not from self.current. So no conflict with self being &mut.

Wait, self is &mut Cursor. self.list is &mut LinkedList. When I return &mut T from self.list's memory, that's a reborrow of *self.list. But I also mutate self.current (the cursor's field). These are different fields, so no conflict. Good.

Let me also reconsider: in `next`, I do `self.current = next;` then `self.current.map(...)`. The map reads self.current. Fine.

OK, I'm fairly confident. Let me also reconsider the `peek_mut`:

```rust
pub fn peek_mut(&mut self) -> Option<&mut T> {
    self.current.map(|node| unsafe { &mut *node.as_ptr() })
}
```

Same pattern. Returns &mut T from the list's memory. Good.

Now, one concern: `self.current.map(|node| ...)` — the closure captures nothing (node is the parameter). `node.as_ptr()` — NonNull::as_ptr is safe (no unsafe needed). `&mut *ptr` — derefer

Time is up. Stop thinking and write the final answer now.