Let me implement a circular buffer in Rust.

The circular buffer needs to:
1. Have a fixed capacity
2. Support `write` - append an element, return `FullBuffer` error if full
3. Support `read` - remove and return the oldest element, return `EmptyBuffer` error if empty
4. Support `clear` - empty the buffer
5. Support `overwrite` - write an element, overwriting the oldest if full

Let me think about the design. I'll use a `Vec<T>` with a fixed capacity, tracking the read index and the number of elements (or write position).

Let me think about the cleanest implementation. I'll use a `VecDeque` perhaps, but that might not be allowed... Actually, I can use `Vec<T>` with manual index tracking.

Let me implement it with a `Vec<T>` that holds `Option<T>` or use a capacity-limited approach.

Actually, a clean approach:

```rust
pub struct CircularBuffer<T> {
    buffer: Vec<Option<T>>,
    capacity: usize,
    read_index: usize,
    write_index: usize,
    len: usize,
}
```

Wait, but with `Option<T>`, we need `T` to be able to hold `None`. That works fine since we wrap in `Option`.

Let me think:
- `new(capacity)`: create a `Vec<Option<T>>` of size `capacity`, all `None`. `read_index = 0`, `write_index = 0`, `len = 0`.
- `write(element)`: if `len == capacity`, return `FullBuffer`. Else, store at `write_index`, advance `write_index = (write_index + 1) % capacity`, increment `len`.
- `read()`: if `len == 0`, return `EmptyBuffer`. Else, take element at `read_index`, advance `read_index = (read_index + 1) % capacity`, decrement `len`.
- `clear()`: reset `read_index = 0`, `write_index = 0`, `len = 0`. Optionally set all to `None`.
- `overwrite(element)`: if `len < capacity`, same as `write`. Else, overwrite at `read_index` (oldest), advance `read_index = (read_index + 1) % capacity`, advance `write_index = (write_index + 1) % capacity`.

Let me refine. Using `Vec<Option<T>>` and taking elements with `std::mem::take` won't work for arbitrary `T`. Better to use `Option::take` which requires `T: Default`... no. Actually `Option::take` takes `&mut self` and replaces with `None`, requiring `T: Default`. Hmm, that requires `T: Default`.

Wait, `Option::take` signature: `pub fn take(&mut self) -> Option<T> where T: Default`. Yes it requires `T: Default`.

To avoid the `T: Default` bound, I can use `std::mem::replace` or swap. Let me use `std::mem::replace(&mut self.buffer[idx], None)` which requires `T: Default` too... no, `mem::replace` requires the replacement value, and it swaps, so it takes `&mut T, new_value: T` and returns old. Actually `mem::replace` requires `T: Default`? No. `std::mem::replace(a, b)` where `b: T`. It returns old value. It doesn't require Default. Wait, let me recall.

`std::mem::replace(dest: &mut T, src: T) -> T`. It replaces `*dest` with `src` and returns the old value. This does NOT require `T: Default`. Good.

Alternatively, I can use `Option::take` with `T: Default`. But to be safe and general, let me avoid the Default bound.

Actually, an even cleaner approach: use `VecDeque<T>`.

```rust
use std::collections::VecDeque;

pub struct CircularBuffer<T> {
    buffer: VecDeque<T>,
    capacity: usize,
}
```

- `new(capacity)`: `VecDeque::with_capacity(capacity)`.
- `write(element)`: if `self.buffer.len() == self.capacity`, return `FullBuffer`. Else push_back.
- `read()`: if empty, return `EmptyBuffer`. Else pop_front.
- `clear()`: clear.
- `overwrite(element)`: if full, pop_front then push_back. Else push_back.

This is clean and doesn't require `T: Default`. But wait, `VecDeque` might be considered as using a library... it's part of std, so it's fine.

Hmm, but the task says "uses a single, fixed-size buffer". Using `VecDeque` is a valid implementation. Let me go with the manual approach to be more educational, or use VecDeque for simplicity. Let me think about which is cleaner.

Actually, let me reconsider. The manual `Vec<Option<T>>` approach with `mem::replace` is more explicit about the circular nature. But `VecDeque` is simpler and correct.

Let me go with the manual approach since it's more illustrative and avoids any concerns. Actually, let me just use the index-based approach.

Let me write:

```rust
pub struct CircularBuffer<T> {
    buffer: Vec<Option<T>>,
    capacity: usize,
    read_index: usize,
    write_index: usize,
    len: usize,
}
```

Wait, I need to handle capacity 0 edge case. If capacity is 0, then every write is full. Let me handle that.

Let me write the implementation:

```rust
pub struct CircularBuffer<T> {
    buffer: Vec<Option<T>>,
    capacity: usize,
    read_index: usize,
    len: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    EmptyBuffer,
    FullBuffer,
}

impl<T> CircularBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        CircularBuffer {
            buffer: vec![None; capacity],
            capacity,
            read_index: 0,
            len: 0,
        }
    }

    pub fn write(&mut self, element: T) -> Result<(), Error> {
        if self.len == self.capacity {
            return Err(Error::FullBuffer);
        }
        let write_index = (self.read_index + self.len) % self.capacity;
        self.buffer[write_index] = Some(element);
        self.len += 1;
        Ok(())
    }

    pub fn read(&mut self) -> Result<T, Error> {
        if self.len == 0 {
            return Err(Error::EmptyBuffer);
        }
        let element = std::mem::replace(&mut self.buffer[self.read_index], None)
            .expect("slot should be Some");
        self.read_index = (self.read_index + 1) % self.capacity;
        self.len -= 1;
        Ok(element)
    }

    pub fn clear(&mut self) {
        for slot in self.buffer.iter_mut() {
            *slot = None;
        }
        self.read_index = 0;
        self.len = 0;
    }

    pub fn overwrite(&mut self, element: T) {
        if self.len == self.capacity {
            self.buffer[self.read_index] = Some(element);
            self.read_index = (self.read_index + 1) % self.capacity;
        } else {
            let write_index = (self.read_index + self.len) % self.capacity;
            self.buffer[write_index] = Some(element);
            self.len += 1;
        }
    }
}
```

Wait, there's an issue with `std::mem::replace` and the `expect`. `mem::replace` requires the replacement value `None`. It returns the old value which is `Option<T>`. Since we know it's `Some`, we can unwrap. But `mem::replace(&mut self.buffer[read_index], None)` — the type is `Option<T>`, and we replace with `None: Option<T>`. Returns old `Option<T>`. Then `.expect(...)`.

Actually, this requires that `Option<T>` where we replace with `None`. That's fine, no Default needed.

Hmm wait, but there's a subtle issue: `mem::replace` takes `&mut self.buffer[read_index]` which is `&mut Option<T>`, and `None` needs to be annotated as `Option<T>`. Rust should infer this from context. Let me annotate to be safe: `None`.

Actually the return type is inferred from the function. Let me just write it.

But wait, there's a borrow issue: `std::mem::replace(&mut self.buffer[self.read_index], None)` — indexing `self.buffer[self.read_index]` creates a place expression, and `&mut` takes a mutable reference. This should be fine.

Actually, let me reconsider using `Option::take`. It requires `T: Default`. To avoid that constraint, `mem::replace` is better. But `mem::replace(&mut x, None)` still works without Default. Let me keep it.

Hmm, actually there might be an even simpler approach avoiding `Option`. But `Option` is clean.

Let me double check the `read` with `mem::replace`. 

```rust
let element = std::mem::replace(&mut self.buffer[self.read_index], None)
    .expect("slot should be Some");
```

`self.buffer[self.read_index]` is `Option<T>`. `&mut` gives `&mut Option<T>`. `mem::replace(&mut Option<T>, None)` returns old `Option<T>`. `.expect(...)` unwraps. Good.

Now, capacity 0: `new(0)` creates empty vec. `write` checks `len == capacity` → `0 == 0` → true → returns `FullBuffer`. Good. `read` → `len == 0` → `EmptyBuffer`. Good. `overwrite` → `len == capacity` → `0 == 0` → true, then `self.buffer[self.read_index]` would panic with index out of bounds! Because buffer is empty.

Hmm, need to handle capacity 0 in overwrite. Let me guard: if capacity is 0, overwrite does nothing. Actually, let me add a check.

```rust
pub fn overwrite(&mut self, element: T) {
    if self.capacity == 0 {
        return;
    }
    if self.len == self.capacity {
        self.buffer[self.read_index] = Some(element);
        self.read_index = (self.read_index + 1) % self.capacity;
    } else {
        let write_index = (self.read_index + self.len) % self.capacity;
        self.buffer[write_index] = Some(element);
        self.len += 1;
    }
}
```

Actually, for the modulo operations, if capacity is 0, `(x) % 0` would panic (division by zero). So I need to guard all modulo operations when capacity is 0. Since capacity 0 means buffer is always full and empty, write/read are guarded by len checks. But overwrite and the modulo... Let me add the capacity 0 guard at the top of overwrite.

Actually, let me think about whether capacity 0 is even tested. The tests probably don't test capacity 0. But to be safe, let me handle it.

Let me also reconsider: is there a cleaner way? Let me just use VecDeque which handles all this naturally.

```rust
use std::collections::VecDeque;

pub struct CircularBuffer<T> {
    buffer: VecDeque<T>,
    capacity: usize,
}

impl<T> CircularBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        CircularBuffer {
            buffer: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    pub fn write(&mut self, element: T) -> Result<(), Error> {
        if self.buffer.len() == self.capacity {
            return Err(Error::FullBuffer);
        }
        self.buffer.push_back(element);
        Ok(())
    }

    pub fn read(&mut self) -> Result<T, Error> {
        self.buffer.pop_front().ok_or(Error::EmptyBuffer)
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
    }

    pub fn overwrite(&mut self, element: T) {
        if self.buffer.len() == self.capacity {
            self.buffer.pop_front();
        }
        self.buffer.push_back(element);
    }
}
```

Wait, but there's an issue with capacity 0. `new(0)`, `VecDeque::with_capacity(0)`. `write` → `len == capacity` → `0 == 0` → FullBuffer. Good. `overwrite` → `len == capacity` → pop_front (returns None, fine) → push_back. But push_back into a capacity-0 vecdeque... that's fine, it can grow. But logically capacity 0 should never store anything. Hmm. But this is an edge case.

Actually with capacity 0, overwrite would pop_front (nothing) then push_back (adds element). That violates capacity 0 semantics. But again, edge case probably not tested.

Let me think about whether to use VecDeque or the manual approach. The manual approach is more explicit and educational. But VecDeque is cleaner and less error-prone.

I think for correctness and clarity, let me go with the manual index approach but handle edge cases, OR use VecDeque. 

Actually, I'll go with the manual approach since it demonstrates the circular buffer concept clearly and avoids any "is VecDeque a library" concerns (though VecDeque is std). Let me finalize the manual approach.

Actually, let me reconsider. The manual approach with `Vec<Option<T>>` and `mem::replace` is good. Let me handle capacity 0 properly.

Let me reconsider the whole thing. Actually I realize there might be an even cleaner manual approach. Let me think about using a `Vec<T>` and storing elements, with head index.

I'll go with:

```rust
pub struct CircularBuffer<T> {
    buffer: Vec<Option<T>>,
    capacity: usize,
    read_index: usize,
    len: usize,
}
```

Let me finalize with edge case handling.

For `read`, the modulo with capacity 0: if len == 0 we return early, so modulo only runs when len > 0, which means capacity > 0. Good.

For `overwrite`, I'll add capacity 0 guard.

Let me write the final version:

```rust
pub struct CircularBuffer<T> {
    buffer: Vec<Option<T>>,
    capacity: usize,
    read_index: usize,
    len: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    EmptyBuffer,
    FullBuffer,
}

impl<T> CircularBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        CircularBuffer {
            buffer: vec![None; capacity],
            capacity,
            read_index: 0,
            len: 0,
        }
    }

    pub fn write(&mut self, element: T) -> Result<(), Error> {
        if self.len == self.capacity {
            return Err(Error::FullBuffer);
        }
        let write_index = (self.read_index + self.len) % self.capacity;
        self.buffer[write_index] = Some(element);
        self.len += 1;
        Ok(())
    }

    pub fn read(&mut self) -> Result<T, Error> {
        if self.len == 0 {
            return Err(Error::EmptyBuffer);
        }
        let element =
            std::mem::replace(&mut self.buffer[self.read_index], None).expect("slot should be Some");
        self.read_index = (self.read_index + 1) % self.capacity;
        self.len -= 1;
        Ok(element)
    }

    pub fn clear(&mut self) {
        for slot in self.buffer.iter_mut() {
            *slot = None;
        }
        self.read_index = 0;
        self.len = 0;
    }

    pub fn overwrite(&mut self, element: T) {
        if self.capacity == 0 {
            return;
        }
        if self.len == self.capacity {
            self.buffer[self.read_index] = Some(element);
            self.read_index = (self.read_index + 1) % self.capacity;
        } else {
            let write_index = (self.read_index + self.len) % self.capacity;
            self.buffer[write_index] = Some(element);
            self.len += 1;
        }
    }
}
```

Wait, there's a borrow checker issue with `std::mem::replace(&mut self.buffer[self.read_index], None)`. When we index `self.buffer[self.read_index]`, Rust needs `&mut self.buffer[...]`. This creates a temporary place. `mem::replace` takes `&mut Option<T>`. This should work because it's a place expression, not a temporary value. Let me double check.

`&mut self.buffer[self.read_index]` — this is a mutable reference to the element at index. Indexing returns a place (deref of Vec gives place). So `&mut self.buffer[self.read_index]` is valid. Good.

Actually, I recall that indexing with `&mut` on a Vec works fine for this pattern.

Let me verify the logic with the example:
- 7-element buffer.
- Write 1: len=0, cap=7. write_index = (0+0)%7 = 0. buffer[0]=Some(1). len=1.
- Write 2: write_index = (0+1)%7 = 1. buffer[1]=Some(2). len=2.
- Write 3: write_index = (0+2)%7 = 2. buffer[2]=Some(3). len=3.
- Read: len=3>0. element = buffer[0]=Some(1) taken. read_index=(0+1)%7=1. len=2. Returns 1. ✓
- Read: element=buffer[1]=Some(2). read_index=2. len=1. Returns 2. ✓
- Buffer now just has 3 at index 2. read_index=2, len=1.
- Write 5,6,7,8,9: 
  - 5: write_index=(2+1)%7=3. buffer[3]=5. len=2.
  - 6: write_index=(2+2)%7=4. buffer[4]=6. len=3.
  - 7: write_index=5. buffer[5]=7. len=4.
  - 8: write_index=6. buffer[6]=8. len=5.
  - 9: write_index=(2+5)%7=0. buffer[0]=9. len=6.
  
  Wait, that gives buffer: [9,_,3,5,6,7,8]. Hmm, but the example shows [5][6][7][8][9][3][4] when full. Let me re-read.

Hmm, the example in the problem is a bit different. Let me re-read.

"If the buffer has 7 elements then it is completely full:
[5][6][7][8][9][3][4]"

Wait, this seems to be a continuation of a different scenario. The example in the problem statement is illustrative and not necessarily a single consistent run. Let me not worry about matching exact numbers, just the logic.

Actually the key logic points:
1. Oldest is removed first (FIFO).
2. When full, write fails.
3. overwrite overwrites oldest.
4. After overwrite, the newly overwritten position becomes... the next oldest.

Let me trace the overwrite example:
- Buffer: [5][6][7][8][9][3][4] with 5 being oldest.
- So oldest (read_index points to 5).
- overwrite A: full, so buffer[read_index]=A (overwrites 5). read_index advances to point to 6. Now 6 is oldest.
- overwrite B: buffer[read_index]=B (overwrites 6). read_index advances to 7. Now 7 is oldest.

Wait, but the problem says "A & B overwrite the 3 & 4" and "5 now the oldest". Let me re-read.

"In this case, two more elements — A & B — are added and they overwrite the 3 & 4:
[5][6][7][8][9][A][B]
3 & 4 have been replaced by A & B making 5 now the oldest data in the buffer."

Hmm, so in this example, A overwrites 3 and B overwrites 4, and 5 remains the oldest. That means the read_index points to 5 (the oldest), and overwriting happens at... wait.

Let me reconsider. In a circular buffer, when full, the write position equals the read position (both point to the oldest). So overwriting at write position overwrites the oldest.

But the example says A overwrites 3 and B overwrites 4, not 5 and 6. That suggests the write pointer is at position of 3, and read pointer at position of 5.

Hmm, this is confusing. Let me reconsider how the buffer is laid out.

Actually wait. Let me reconsider. In the example [5][6][7][8][9][3][4], if this is the state after writing 5,6,7,8,9,3,4 in order, then:
- 5 written first (oldest), 4 written last (newest).
- The physical layout [5][6][7][8][9][3][4] suggests they were written consecutively starting at index 0.
- read_index points to 5 (index 0), write_index points to index 1 (after 4 wraps around to 0).

When full and we overwrite:
- The next write should go to the oldest position (index 0, where 5 is) to maintain FIFO semantics. So A should overwrite 5, not 3.

But the problem says A overwrites 3. This contradicts... unless the physical layout is different.

Wait, let me re-read the problem statement example more carefully.

Actually, I think the problem statement's example might have a different physical layout than I assumed. Let me re-read from the beginning.

"Finally, if two elements are removed then what would be returned is 5 & 6 yielding the buffer:
[ ][ ][7][8][9][A][B]"

So after overwriting, buffer is [5][6][7][8][9][A][B], then remove two (5 and 6), yielding [ ][ ][7][8][9][A][B].

"Because there is space available, if the client again uses overwrite to store C & D then the space where 5 & 6 were stored previously will be used not the location of 7 & 8.
7 is still the oldest element and the buffer is once again full.
[C][D][7][8][9][A][B]"

So C overwrites where 5 was (index 0), D overwrites where 6 was (index 1). 7 is still oldest.

OK so this confirms: when full, overwrite writes at the oldest position (read_index). Let me re-examine the earlier part.

"In this case, two more elements — A & B — are added and they overwrite the 3 & 4:
[5][6][7][8][9][A][B]
3 & 4 have been replaced by A & B making 5 now the oldest data in the buffer."

Hmm, so A overwrites 3, B overwrites 4, and 5 is still the oldest. This means the write position (for overwrite) is at the position of 3, not 5.

But that contradicts the later part where C overwrites where 5 was.

Wait, I think there's an inconsistency in the problem statement, OR the physical layout during the "overwrite 3 & 4" step is different.

Let me think again. Maybe the issue is that in the "overwrite 3 & 4" scenario, the buffer was NOT full at the point of writing A and B in the way I think.

Actually, re-reading: "When the buffer is full, the client can opt to overwrite the oldest data with a forced write. In this case, two more elements — A & B — are added and they overwrite the 3 & 4"

Hold on. Let me reconsider. Maybe the layout [5][6][7][8][9][3][4] has the write pointer at the end. Let me think about a real circular buffer where the elements were written in a way that the write pointer is NOT at the read position.

Actually, in a standard circular buffer, when it's full, read pointer == write pointer. So overwriting oldest = overwriting at read position = overwriting at write position (same slot).

But the problem says A overwrites 3 (not 5). For this to happen, the write pointer must be at 3's position, meaning 3 is the "next to be overwritten" and 5 is the oldest to be read.

Hmm, this would be the case if the buffer was written such that write pointer wraps around. Let me think...

Actually, you know what, I bet the problem statement's example is just illustrative and has some inconsistency, OR I'm misreading the physical layout. Let me focus on the SEMANTICS which are clear:

1. `read` returns oldest (FIFO).
2. `write` appends, fails if full.
3. `overwrite` writes, and if full, overwrites the oldest element.
4. After overwrite of oldest, that slot is now the newest, and the next oldest becomes the following slot.

The key testable behavior: overwrite when full replaces the oldest element.

Let me reconsider my implementation. In my implementation:
- When full, `overwrite` writes at `read_index` (oldest) and advances `read_index`. This means the overwritten element is now the newest, and the next read will get what was previously the second-oldest.

Wait, let me trace. Full buffer, read_index points to oldest (say position 0 = value 5). len = capacity.
- overwrite A: buffer[read_index=0] = A. read_index = 1. len stays = capacity.
- Now the oldest to read is at read_index=1 (value 6).

So after overwrite, A is at position 0, and the next read returns 6 (position 1). This matches "5 now the oldest" being replaced... 

Hmm wait, in the problem, after overwrite A & B, "5 now the oldest". So 5 is NOT overwritten; 3 and 4 are. So the oldest (5) is preserved, and 3, 4 (which are... the newest? no).

I'm confused by the problem's physical layout. Let me just carefully reconsider.

Let me re-read super carefully:

"If the buffer has 7 elements then it is completely full:
[5][6][7][8][9][3][4]"

OK so this is a full buffer with 7 elements: 5,6,7,8,9,3,4.

"When the buffer is full an error will be raised... further writes are blocked until a slot becomes free."

"When the buffer is full, the client can opt to overwrite the oldest data with a forced write. In this case, two more elements — A & B — are added and they overwrite the 3 & 4:
[5][6][7][8][9][A][B]
3 & 4 have been replaced by A & B making 5 now the oldest data in the buffer."

Wait, "making 5 now the oldest" — implies 5 was NOT the oldest before? Or it's clarifying that after this operation, 5 is the oldest.

Hmm, if 3 and 4 are being overwritten, and they become A and B, then the remaining elements are 5,6,7,8,9,A,B. For 5 to be the oldest, 5 must have been written before 6,7,8,9. And A,B are newest.

But if 3 and 4 were in the buffer before A and B, and 3,4 come after 9 in write order... then 3,4 are newer than 5,6,7,8,9. So overwriting 3,4 with A,B replaces the newest elements, not the oldest. That doesn't match "overwrite the oldest data".

I think the problem statement example is just poorly constructed / inconsistent. The physical positions [5][6][7][8][9][3][4] don't necessarily reflect write order in a simple circular buffer.

Let me instead trust the CLEAR semantic rules and the LAST example which is unambiguous:

"Because there is space available, if the client again uses overwrite to store C & D then the space where 5 & 6 were stored previously will be used not the location of 7 & 8.
7 is still the oldest element and the buffer is once again full.
[C][D][7][8][9][A][B]"

This is the clearest: after removing 5 & 6 (the two oldest), space opens up at positions 0 and 1. Overwriting C & D uses those positions (where 5 & 6 were). 7 remains oldest.

So the semantics are:
- Oldest = the element that would be returned by read next.
- overwrite when full overwrites the oldest element.
- After overwrite, the overwritten slot becomes newest.

My implementation does exactly this. Let me verify once more with a clean trace.

Let me set up a 7-element buffer and do: write 5,6,7,8,9,3,4 (all succeed, buffer full).

- write 5: write_index=(0+0)%7=0. buffer[0]=5. len=1.
- write 6: write_index=(0+1)%7=1. buffer[1]=6. len=2.
- write 7: write_index=2. buffer[2]=7. len=3.
- write 8: write_index=3. buffer[3]=8. len=4.
- write 9: write_index=4. buffer[4]=9. len=5.
- write 3: write_index=5. buffer[5]=3. len=6.
- write 4: write_index=6. buffer[6]=4. len=7. Full.

Buffer: [5,6,7,8,9,3,4]. read_index=0 (points to 5, oldest). ✓

Now overwrite A:
- len==capacity (7==7). buffer[read_index=0]=A. read_index=(0+1)%7=1.
- Buffer: [A,6,7,8,9,3,4]. Now oldest is 6 (read_index=1).

But the problem says A overwrites 3, giving [5,6,7,8,9,A,B]. My implementation overwrites 5.

So my implementation differs from the problem's physical layout. But which is correct?

The problem's layout [5,6,7,8,9,A,B] with A overwriting 3 (index 5) and B overwriting 4 (index 6) would be the case if overwrite writes at the WRITE position (which is at index 0 when full, since write_index == read_index when full)... no wait.

Hmm, when full, write_index = read_index = 0 (points to 5). So overwriting at write position = overwriting at index 0 = overwriting 5. So my implementation (overwrite at read_index=0) gives [A,6,7,8,9,3,4].

For the problem's layout [5,6,7,8,9,A,B], A is at index 5, B at index 6. That would mean overwrite wrote at index 5 and 6. But when full, write_index should be 0 (== read_index). So why would overwrite write at index 5, 6?

I think the problem statement's physical layout is just wrong/inconsistent, OR the buffer in that example had a different layout (e.g., read_index pointing to index 5).

Let me consider: maybe in the problem's example, the buffer was filled such that read_index points to index 5 (value 3). That would happen if the elements were written in a different order or the buffer was cleared and refilled.

Actually, you know what? I think the problem statement example is just inconsistent and I shouldn't try to match it exactly. The KEY testable behaviors are:
1. read returns oldest in FIFO order.
2. write fails when full.
3. overwrite overwrites oldest when full.
4. After overwrite, semantics continue correctly.

Let me look at the LAST example again which I believe is the canonical test:

Initial: [5][6][7][8][9][A][B] (full, 7 is oldest... wait no).

Hmm, let me re-read. After removing 5 & 6 from [5][6][7][8][9][A][B], we get [_,_,7,8,9,A,B]. Then overwrite C & D → [C,D,7,8,9,A,B], 7 still oldest, full again.

So the state [5][6][7][8][9][A][B] with 5 oldest, then remove 5,6 (oldest two), then overwrite C,D fills the gaps where 5,6 were.

Let me trace with my implementation. Suppose we built up to [5][6][7][8][9][A][B]:

Actually let me just verify the overwrite-when-full and the "space where 5&6 were" behavior.

Let me construct: capacity 7. Write 5,6,7,8,9. Buffer: [5,6,7,8,9,_,_], read_index=0, len=5.
Overwrite A: len < capacity (5<7). write_index=(0+5)%7=5. buffer[5]=A. len=6. Buffer: [5,6,7,8,9,A,_].
Overwrite B: len < capacity (6<7). write_index=(0+6)%7=6. buffer[6]=B. len=7. Buffer: [5,6,7,8,9,A,B]. Full. read_index=0.

Now read twice: 
- read: buffer[0]=5, read_index=1, len=6. Returns 5.
- read: buffer[1]=6, read_index=2, len=5. Returns 6.
Buffer: [_,_,7,8,9,A,B]. read_index=2 (points to 7, oldest). len=5.

Now overwrite C: len < capacity (5<7). write_index=(2+5)%7=0. buffer[0]=C. len=6. Buffer: [C,_,7,8,9,A,B].
Overwrite D: write_index=(2+6)%7=1. buffer[1]=D. len=7. Buffer: [C,D,7,8,9,A,B]. Full. read_index=2 (7 still oldest). ✓✓✓

This matches the problem's final example exactly! [C][D][7][8][9][A][B] with 7 still oldest.

So my implementation is correct. The earlier part of the problem statement (A overwriting 3) was just inconsistent/wrong, but the final example matches my implementation perfectly.

Great, so my implementation is correct. Let me finalize.

Let me also double check the `std::mem::replace` usage doesn't cause issues. Actually, let me use a cleaner approach for reading to avoid the `expect`:

```rust
pub fn read(&mut self) -> Result<T, Error> {
    if self.len == 0 {
        return Err(Error::EmptyBuffer);
    }
    let element = std::mem::replace(&mut self.buffer[self.read_index], None)
        .expect("slot should be Some");
    self.read_index = (self.read_index + 1) % self.capacity;
    self.len -= 1;
    Ok(element)
}
```

This is fine. The `expect` should never panic because when len > 0, the slot at read_index is guaranteed to be Some.

Actually, let me reconsider whether I even need `Option<T>`. I could use a `Vec<T>` and just track indices, but then reading would leave stale values. Using `Option<T>` with `mem::replace(..., None)` properly removes the value. Good.

Alternatively, I could use `VecDeque`. Let me reconsider. The VecDeque approach is simpler and I've verified it's correct. But the manual approach demonstrates the concept. Given the task is about implementing a circular buffer, either is fine. Let me go with the manual approach for clarity of the "circular" concept, but honestly VecDeque is cleaner.

Hmm, let me reconsider. The manual approach with `Vec<Option<T>>` is a solid, correct implementation. Let me go with it.

Actually, wait. Let me reconsider the `mem::replace` line once more for borrow issues. 

`std::mem::replace(&mut self.buffer[self.read_index], None)`

Here `self.read_index` is read first (usize), then `self.buffer[index]` is indexed, then `&mut` of that. The borrow of `self.read_index` (copy of usize) happens, then `&mut self.buffer[...]`. Since read_index is Copy, there's no conflict. And `&mut self.buffer[...]` borrows self.buffer mutably. This is the only mutable borrow. Fine.

But wait, we're also accessing `self.len` later in the same function after this. Since the `mem::replace` borrow ends (returns owned Option), it's fine.

Let me also make sure `self.buffer[self.read_index]` doesn't have issues when buffer could be empty (capacity 0). In `read`, we return early if len==0, and len>0 implies capacity>0. So buffer is non-empty. Good.

Let me finalize.

Actually, I want to reconsider whether to keep the `PhantomData`. The original has:
```rust
pub struct CircularBuffer<T> {
    phantom: std::marker::PhantomData<T>,
}
```

Since I'm adding `buffer: Vec<Option<T>>`, T is now used, so I can remove the PhantomData. Let me remove it.

Final struct:
```rust
pub struct CircularBuffer<T> {
    buffer: Vec<Option<T>>,
    capacity: usize,
    read_index: usize,
    len: usize,
}
```

Let me write the complete file.

```rust
pub struct CircularBuffer<T> {
    buffer: Vec<Option<T>>,
    capacity: usize,
    read_index: usize,
    len: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    EmptyBuffer,
    FullBuffer,
}

impl<T> CircularBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        CircularBuffer {
            buffer: vec![None; capacity],
            capacity,
            read_index: 0,
            len: 0,
        }
    }

    pub fn write(&mut self, element: T) -> Result<(), Error> {
        if self.len == self.capacity {
            return Err(Error::FullBuffer);
        }
        let write_index = (self.read_index + self.len) % self.capacity;
        self.buffer[write_index] = Some(element);
        self.len += 1;
        Ok(())
    }

    pub fn read(&mut self) -> Result<T, Error> {
        if self.len == 0 {
            return Err(Error::EmptyBuffer);
        }
        let element =
            std::mem::replace(&mut self.buffer[self.read_index], None).expect("slot should be Some");
        self.read_index = (self.read_index + 1) % self.capacity;
        self.len -= 1;
        Ok(element)
    }

    pub fn clear

Time is up. Stop thinking and write the final answer now.