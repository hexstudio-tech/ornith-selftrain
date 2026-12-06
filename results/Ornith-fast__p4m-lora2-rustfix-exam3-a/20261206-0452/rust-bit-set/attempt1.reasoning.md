Let me implement the `BitSet` struct. I need to implement all the methods and traits.

Let me think about the design:
- `words: Vec<u64>` stores bits. Each `u64` word holds 64 values.
- Value `n` is stored in word `n / 64`, bit `n % 64`.
- Memory grows only up to the largest value ever inserted. So when we insert a value, we grow the vector to accommodate it. We should NOT shrink on remove.

Let me implement each method:

`new()` and `Default`:
```rust
pub fn new() -> Self {
    BitSet { words: Vec::new() }
}
```
Default is derived.

`insert(value) -> bool`:
```rust
pub fn insert(&mut self, value: usize) -> bool {
    let word_idx = value / 64;
    let bit_idx = value % 64;
    if word_idx >= self.words.len() {
        self.words.resize_with(word_idx + 1, || 0);
    }
    let word = &mut self.words[word_idx];
    let bit = 1u64 << bit_idx;
    let was_present = (*word & bit) != 0;
    *word |= bit;
    !was_present
}
```

`remove(value) -> bool`:
```rust
pub fn remove(&mut self, value: usize) -> bool {
    let word_idx = value / 64;
    let bit_idx = value % 64;
    if word_idx >= self.words.len() {
        return false;
    }
    let word = &mut self.words[word_idx];
    let bit = 1u64 << bit_idx;
    let was_present = (*word & bit) != 0;
    *word &= !bit;
    was_present
}
```

Note: we don't shrink on remove, so memory grows only up to largest inserted.

`contains(value) -> bool`:
```rust
pub fn contains(&self, value: usize) -> bool {
    match self.words.get(value / 64) {
        Some(word) => (*word & (1u64 << (value % 64))) != 0,
        None => false,
    }
}
```

`len()` - number of values:
```rust
pub fn len(&self) -> usize {
    self.words.iter().map(|w| w.count_ones() as usize).sum()
}
```

`is_empty()`:
```rust
pub fn is_empty(&self) -> bool {
    self.len() == 0
}
```

`min()`:
```rust
pub fn min(&self) -> Option<usize> {
    for (word_idx, word) in self.words.iter().enumerate() {
        if *word != 0 {
            return Some(word_idx * 64 + word.trailing_zeros() as usize);
        }
    }
    None
}
```

`max()`:
```rust
pub fn max(&self) -> Option<usize> {
    for (word_idx, word) in self.words.iter().rev().enumerate() {
        if *word != 0 {
            let word_idx = self.words.len() - 1 - word_idx;
            return Some(word_idx * 64 + (63 - word.leading_zeros()) as usize);
        }
    }
    None
}
```

`is_subset(&other)`:
```rust
pub fn is_subset(&self, other: &BitSet) -> bool {
    // for every set bit in self, it must be set in other
    for (word_idx, word) in self.words.iter().enumerate() {
        match other.words.get(word_idx) {
            Some(other_word) if word & other_word == word => {}
            _ => return false,
        }
    }
    true
}
```

Now for `iter()`:
```rust
pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
    self.words.iter().enumerate().flat_map(|(word_idx, word)| {
        (0..64).filter(move |&bit_idx| (word & (1u64 << bit_idx)) != 0).map(move |bit_idx| word_idx * 64 + bit_idx as usize)
    })
}
```

Wait, `impl Iterator` needs to be `+ '_` if it borrows self. Let me use that.

Actually let me think about the closure capturing. `word_idx` is a copy (usize), `word` is a reference. The filter uses `word`. Let me be careful.

Actually, let me write it more carefully:
```rust
pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
    self.words.iter().enumerate().flat_map(|(word_idx, word)| {
        (0..64)
            .filter(move |&bit_idx| (word & (1u64 << bit_idx)) != 0)
            .map(move |bit_idx| word_idx * 64 + bit_idx as usize)
    })
}
```

Here `word` is `&u64`, and the filter closure captures `word` by reference (move). `word_idx` is `usize`, captured by move (copy). This should work.

`for n in &set` - implement `IntoIterator` for `&BitSet`:
```rust
impl<'a> IntoIterator for &'a BitSet {
    type Item = usize;
    type IntoIter = std::iter::Copied<impl Iterator<Item = usize> + 'a>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter().copied()
    }
}
```

Hmm, the associated type is a bit tricky. Let me use a concrete type. Actually, `Copied` requires specifying the iterator type. Let me just do:

```rust
impl<'a> IntoIterator for &'a BitSet {
    type Item = usize;
    type IntoIter = std::iter::Copied<std::iter::FlatMap<...>>;
}
```

That's too verbose. Let me use a helper. Actually, I can define the iterator type as a named struct. But that's more work.

Alternatively, I can make `iter()` return a concrete type. Let me create a custom iterator struct.

Actually, the simplest approach: use `Box<dyn Iterator>`? No, that adds heap allocation.

Let me think. The `flat_map` returns a `FlatMap` whose type depends on the closures. This is hard to name.

Let me create a custom iterator struct instead.

```rust
pub struct Iter<'a> {
    words: &'a [u64],
    word_idx: usize,
    bit_idx: usize,
}

impl<'a> Iterator for Iter<'a> {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        loop {
            let word = self.words.get(self.word_idx)?;
            let bit = 1u64 << self.bit_idx;
            if word & bit != 0 {
                let value = self.word_idx * 64 + self.bit_idx;
                self.advance();
                return Some(value);
            }
            self.advance();
        }
    }
}
```

Hmm, but I need an `advance` method. Let me restructure.

Actually, let me just do the flat_map approach but name the type. Let me think about what type `flat_map` produces.

`self.words.iter().enumerate()` produces `Enumerate<Iter<'a>>` where items are `(usize, &u64)`.

`flat_map(closure)` where closure returns `(0..64).filter(...).map(...)`. The filter produces `Filter<MoveClosure>`, map produces `Map<Filter<MoveClosure>, MoveClosure>`.

The closure passed to flat_map captures `word` and `word_idx`. The return type is `Map<Filter<...>, ...>`.

So `IntoIter` = `FlatMap<Enumerate<Iter<'a>>, impl FnMut((usize, &u64)) -> Map<Filter<...>, ...>>`.

This is hard to name because of the closures.

Let me just create a custom iterator struct. It's cleaner.

```rust
pub struct Iter<'a> {
    words: &'a [u64],
    current_word: usize,
    current_bit: usize,
}

impl<'a> Iter<'a> {
    fn new(words: &'a [u64]) -> Self {
        Iter { words, current_word: 0, current_bit: 0 }
    }
}

impl<'a> Iterator for Iter<'a> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        while self.current_word < self.words.len() {
            let word = self.words[self.current_word];
            if self.current_bit < 64 {
                let bit = 1u64 << self.current_bit;
                if word & bit != 0 {
                    let value = self.current_word * 64 + self.current_bit;
                    self.advance();
                    return Some(value);
                }
                self.current_bit += 1;
            } else {
                self.current_word += 1;
                self.current_bit = 0;
            }
        }
        None
    }
}
```

Wait, there's a subtle bug. When `current_bit` reaches 64, we move to next word. But the logic: if `current_bit < 64`, check bit. If not set, increment bit. If bit == 64, next iteration goes to else branch. That works.

Actually let me simplify. Let me handle it cleanly:

```rust
fn next(&mut self) -> Option<usize> {
    while self.current_word < self.words.len() {
        let word = self.words[self.current_word];
        // find next set bit at or after current_bit
        let mask = !((1u64 << self.current_bit) - 1); // bits from current_bit upward
        // but if current_bit is 64, 1<<64 overflows
        ...
    }
}
```

Hmm, the shift overflow issue. Let me stick with the simple loop approach.

Let me rewrite:
```rust
fn next(&mut self) -> Option<usize> {
    loop {
        if self.current_word >= self.words.len() {
            return None;
        }
        let word = self.words[self.current_word];
        let bit = 1u64 << self.current_bit;
        if word & bit != 0 {
            let value = self.current_word * 64 + self.current_bit;
            self.current_bit += 1;
            return Some(value);
        }
        if self.current_bit + 1 == 64 {
            self.current_word += 1;
            self.current_bit = 0;
        } else {
            self.current_bit += 1;
        }
    }
}
```

This works. Let me trace: current_word=0, current_bit=0. word has bit 5 set. We check bits 0-4, none set, increment bit. At bit 5, set, return 5, current_bit=6. Good. Eventually current_bit reaches 63, check, then current_bit+1==64, move to next word, bit=0. Good.

Now `iter()`:
```rust
pub fn iter(&self) -> Iter<'_> {
    Iter::new(&self.words)
}
```

`IntoIterator` for `&BitSet`:
```rust
impl<'a> IntoIterator for &'a BitSet {
    type Item = usize;
    type IntoIter = Iter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
```

Now for `collect()` - `BitSet` should implement `FromIterator<usize>`. This is needed for `collect()`.

```rust
impl FromIterator<usize> for BitSet {
    fn from_iter<I: IntoIterator<Item = usize>>(iter: I) -> Self {
        let mut set = BitSet::new();
        for value in iter {
            set.insert(value);
        }
        set
    }
}
```

`extend(values)` - implement `Extend<usize>`:
```rust
impl Extend<usize> for BitSet {
    fn extend<I: IntoIterator<Item = usize>>(&mut self, iter: I) {
        for value in iter {
            self.insert(value);
        }
    }
}
```

Now the operators.

`&a | &b` - union:
```rust
impl BitOr<&BitSet> for &BitSet {
    type Output = BitSet;
    fn bit_or(self, other: &BitSet) -> BitSet {
        let mut result = self.clone();
        result |= *other;
        result
    }
}
```

Hmm, but `result |= *other` uses `BitOrAssign`. Let me implement `BitOrAssign` first, then use it.

Actually, let me implement both assign and non-assign.

`a |= &b`:
```rust
impl BitOrAssign<&BitSet> for BitSet {
    fn bit_or_assign(&mut self, other: &BitSet) {
        let len = self.words.len().max(other.words.len());
        self.words.resize_with(len, || 0);
        for (i, word) in other.words.iter().enumerate() {
            self.words[i] |= word;
        }
    }
}
```

`&a | &b`:
```rust
impl BitOr<&BitSet> for &BitSet {
    type Output = BitSet;
    fn bit_or(self, other: &BitSet) -> BitSet {
        let mut result = self.clone();
        result |= other;
        result
    }
}
```

Wait, `result |= other` where `other: &BitSet`. `BitOrAssign<&BitSet>` is implemented, so `|=` works with `&BitSet`. Good.

`&a & &b` - intersection:
```rust
impl BitAnd<&BitSet> for &BitSet {
    type Output = BitSet;
    fn bit_and(self, other: &BitSet) -> BitSet {
        let len = self.words.len().min(other.words.len());
        let mut result = BitSet { words: Vec::with_capacity(len) };
        for i in 0..len {
            result.words.push(self.words[i] & other.words[i]);
        }
        result
    }
}
```

`a &= &b`:
```rust
impl BitAndAssign<&BitSet> for BitSet {
    fn bit_and_assign(&mut self, other: &BitSet) {
        let len = self.words.len().min(other.words.len());
        self.words.truncate(len);
        for i in 0..len {
            self.words[i] &= other.words[i];
        }
        // Note: this may shrink, but that's fine for intersection.
    }
}
```

Hmm, but the task says "Memory grows only up to the largest value ever inserted." For intersection, shrinking is fine since it's a new operation. Actually, `&=` changes `a`. If we truncate, memory shrinks. That's acceptable I think. The requirement is about growth, not about preventing shrink. Let me keep it.

Actually wait, let me reconsider. The requirement "Memory grows only up to the largest value ever inserted" is a statement about the growth behavior. It doesn't prohibit shrinking. So truncation in `&=` is fine.

`&a - &b` - difference (values of a not in b):
```rust
impl Sub<&BitSet> for &BitSet {
    type Output = BitSet;
    fn sub(self, other: &BitSet) -> BitSet {
        let len = self.words.len().max(other.words.len());
        let mut result = BitSet { words: Vec::with_capacity(len) };
        for i in 0..len {
            let a = self.words.get(i).copied().unwrap_or(0);
            let b = other.words.get(i).copied().unwrap_or(0);
            result.words.push(a & !b);
        }
        result
    }
}
```

Actually, I can just clone self and subtract:
```rust
fn sub(self, other: &BitSet) -> BitSet {
    let mut result = self.clone();
    result -= other;
    result
}
```

`a -= &b`:
```rust
impl SubAssign<&BitSet> for BitSet {
    fn sub_assign(&mut self, other: &BitSet) {
        let len = self.words.len().max(other.words.len());
        self.words.resize_with(len, || 0);
        for (i, word) in other.words.iter().enumerate() {
            self.words[i] &= !word;
        }
    }
}
```

`&a ^ &b` - symmetric difference:
```rust
impl BitXor<&BitSet> for &BitSet {
    type Output = BitSet;
    fn bit_xor(self, other: &BitSet) -> BitSet {
        let len = self.words.len().max(other.words.len());
        let mut result = BitSet { words: Vec::with_capacity(len) };
        for i in 0..len {
            let a = self.words.get(i).copied().unwrap_or(0);
            let b = other.words.get(i).copied().unwrap_or(0);
            result.words.push(a ^ b);
        }
        result
    }
}
```

`a ^= &b`:
```rust
impl BitXorAssign<&BitSet> for BitSet {
    fn bit_xor_assign(&mut self, other: &BitSet) {
        let len = self.words.len().max(other.words.len());
        self.words.resize_with(len, || 0);
        for (i, word) in other.words.iter().enumerate() {
            self.words[i] ^= word;
        }
    }
}
```

Now `Clone` and `==`. Clone is derived. For `==`, I need to implement `PartialEq`. Two sets are equal when they have the same values. Since we don't shrink on remove, two sets with same values might have different `words` vectors (e.g., one had a large value removed). So I can't just compare `words` directly. I need to compare by values.

The cleanest way: compare `len()` and check subset both ways, or compare iterated values.

```rust
impl PartialEq for BitSet {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.is_subset(other)
    }
}
```

Wait, `is_subset` checks that all bits in self are in other. If `len()` is equal and self is subset of other, then they're equal. That works.

Actually, let me double check `is_subset`. It checks for every set bit in self, it's set in other. If self.len() == other.len() and self ⊆ other, then since they have the same number of elements and self is a subset, they must be equal. Yes.

But wait, there's a subtlety with `is_subset`. Let me re-examine:
```rust
pub fn is_subset(&self, other: &BitSet) -> bool {
    for (word_idx, word) in self.words.iter().enumerate() {
        match other.words.get(word_idx) {
            Some(other_word) if word & other_word == word => {}
            _ => return false,
        }
    }
    true
}
```

This checks each word in self. `word & other_word == word` means all bits in word are set in other_word. Good. If self has a word at index that other doesn't have, returns false. Good.

Now `Hash`? Not required. Skip.

`Debug` for `{:?}`:
```rust
impl std::fmt::Debug for BitSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{")?;
        for (i, n) in self.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{n}")?;
        }
        write!(f, "}")
    }
}
```

This produces `{1, 5, 64}` and `{}` for empty. Good.

Now let me also think about `PartialEq` deriving. The struct has `#[derive(Default, Clone)]`. I'll add `PartialEq` manually.

Let me also consider: should I implement `Default`? It's derived. Good.

Let me also think about whether `new()` needs to be explicit. The derive(Default) gives `default()`. `new()` I implement.

Let me now also reconsider the `iter` type and `IntoIterator`. Let me make sure the `Iter` struct is public so `iter()` return type is named. Actually, `impl Iterator` in return position would also work but naming it is cleaner for `IntoIterator`.

Let me write the full file.

Actually, wait. Let me reconsider the `min` and `max` with the `word_idx * 64`. `word_idx` is usize, `64` is fine. `word.trailing_zeros()` returns u32. `as usize`. Good.

For `max`, `word.leading_zeros()` returns u32. `63 - leading_zeros`. If word != 0, leading_zeros < 64, so 63 - leading_zeros is in 0..63. Good. The bit position within word is `63 - leading_zeros`.

Let me verify: word = 0b10 (bit 1 set). leading_zeros = 62. 63 - 62 = 1. Correct, bit 1.

word = 1 (bit 0 set). leading_zeros = 63. 63 - 63 = 0. Correct.

Good.

Now let me reconsider `insert` resize. `resize_with(word_idx + 1, || 0)`. This grows the vector. Good.

Let me reconsider `remove` - we don't shrink. Good.

Now, one concern: the task says "Memory grows only up to the largest value ever inserted." This means if you insert 1000, remove it, then insert 500, the memory stays at 1000+ words. Our implementation never shrinks, so this holds. Good.

Let me also double check `len()`. It counts set bits across all words. Since we never shrink, removed bits contribute 0. Good.

Let me write the complete file now.

Actually, let me reconsider the `Iter` iterator implementation once more for correctness.

```rust
pub struct Iter<'a> {
    words: &'a [u64],
    current_word: usize,
    current_bit: usize,
}

impl<'a> Iter<'a> {
    fn new(words: &'a [u64]) -> Self {
        Iter { words, current_word: 0, current_bit: 0 }
    }
}

impl<'a> Iterator for Iter<'a> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        loop {
            if self.current_word >= self.words.len() {
                return None;
            }
            let word = self.words[self.current_word];
            let bit = 1u64 << self.current_bit;
            if word & bit != 0 {
                let value = self.current_word * 64 + self.current_bit;
                self.current_bit += 1;
                return Some(value);
            }
            if self.current_bit + 1 == 64 {
                self.current_word += 1;
                self.current_bit = 0;
            } else {
                self.current_bit += 1;
            }
        }
    }
}
```

Wait, there's an edge case. When `current_bit` is 63 and bit not set, `current_bit + 1 == 64`, so we move to next word and reset bit to 0. Good. When `current_bit` is 63 and bit is set, we return value and set current_bit to 64. Next call: word = current_word (same), bit = 1 << 64 = overflow! 

Wait, `1u64 << 64` is undefined behavior / panics in debug. Let me check. After returning a value at bit 63, current_bit becomes 64. Next call: `if self.current_word >= self.words.len()` - if there's a next word, we proceed. `let bit = 1u64 << self.current_bit;` where current_bit = 64. This panics in debug mode (shift overflow) or gives wrong result in release.

I need to handle this. Let me restructure so that after processing bit 63, we move to next word before checking.

Let me change the logic: after finding a set bit, if current_bit was 63, move to next word and reset.

```rust
fn next(&mut self) -> Option<usize> {
    loop {
        if self.current_word >= self.words.len() {
            return None;
        }
        let word = self.words[self.current_word];
        let bit = 1u64 << self.current_bit;
        if word & bit != 0 {
            let value = self.current_word * 64 + self.current_bit;
            if self.current_bit == 63 {
                self.current_word += 1;
                self.current_bit = 0;
            } else {
                self.current_bit += 1;
            }
            return Some(value);
        }
        if self.current_bit == 63 {
            self.current_word += 1;
            self.current_bit = 0;
        } else {
            self.current_bit += 1;
        }
    }
}
```

Now current_bit never reaches 64. When it's 63 and we check, either we find the bit (and advance past), or we advance past. So current_bit stays in 0..63. Good.

Let me trace: word 0 has bit 63 set. current_word=0, current_bit=0..62 not set, advance bit. At bit 63, word & bit != 0, value = 63, current_bit==63 so current_word=1, current_bit=0. Return 63. Next call: current_word=1, etc. Good.

If word 0 has no bits set, we go through bits 0-62, then at bit 63 not set, current_word=1, current_bit=0. Good.

Great, this is correct.

Now let me also double-check: what if words is empty? current_word=0 >= 0 (len 0), return None immediately. Good.

Let me finalize.

Let me also reconsider whether I should implement `FromIterator` and `Extend` - yes for collect and extend.

Let me also think about whether `BitSet` should implement `Default` explicitly. It's derived. Fine.

Now, one more thing: the `PartialEq` implementation. Let me make sure it handles the case correctly. Actually, comparing `self.len() == other.len() && self.is_subset(other)`. 

Consider self = {1, 5}, other = {1, 5, 64}. len differs (2 vs 3), so not equal. Good.

Consider self = {1, 5, 64}, other = {1, 5}. len differs. Not equal. Good.

Consider self = {1, 5}, other = {1, 5}. len equal, subset true. Equal. Good.

Consider self = {1}, other = {2}. len equal (1), subset: bit 1 in self, is it in other? other word 0 = 0b10, self word 0 = 0b01. word & other_word = 0b01 & 0b10 = 0 != 0b01. So not subset. Not equal. Good.

Great.

Let me write the complete file.

Actually, I realize I should double check the `BitAnd` intersection. When we do `&`, we take min length words and AND them. Words beyond min length are not included, which is correct since those bits aren't in both. Good.

For `Sub` (difference), I clone self and subtract other. Let me use the resize approach in sub_assign and reuse. Actually let me just implement sub directly too for clarity, or use the assign. Let me use assign-based for consistency:

```rust
impl Sub<&BitSet> for &BitSet {
    type Output = BitSet;
    fn sub(self, other: &BitSet) -> BitSet {
        let mut result = self.clone();
        result -= other;
        result
    }
}
```

And sub_assign:
```rust
impl SubAssign<&BitSet> for BitSet {
    fn sub_assign(&mut self, other: &BitSet) {
        let len = self.words.len().max(other.words.len());
        self.words.resize_with(len, || 0);
        for (i, word) in other.words.iter().enumerate() {
            self.words[i] &= !word;
        }
    }
}
```

This works. After `&=`, bits in other are cleared from self. Words beyond other's length are unchanged (they were already 0 in other, so !word = all ones, no change). Good.

Now let me reconsider: for `&=` (BitAndAssign), I truncate to min length. Is that OK? The result only keeps words present in both. Bits beyond min length aren't in both, so they should be 0. Truncating is fine. But it shrinks memory. That's acceptable.

Hmm, but actually, let me reconsider whether truncation could cause issues with the "memory grows only up to largest inserted" invariant. The invariant is about growth. `&=` is a set operation that produces a new set state. Shrinking is fine. I'll keep it.

Actually, wait. Let me reconsider. Maybe I should not truncate to be safe, but it doesn't matter for correctness. Let me keep truncate for efficiency, or actually, let me think about whether tests might check memory. Unlikely. Let me keep it simple and correct.

Actually, let me reconsider. For intersection via `&=`, if I truncate, then a subsequent insert could... no, insert resizes as needed. Fine.

Let me finalize the code.

Let me also add `#[derive(PartialEq)]`? No, I'll implement manually. Actually I can't derive PartialEq and also... well I can just implement it manually. Let me remove any derive and implement manually.

The struct currently has `#[derive(Default, Clone)]`. I'll keep that and add manual PartialEq.

Let me write it all out.

```rust
/// A set of usize values, one bit each.
#[derive(Default, Clone)]
pub struct BitSet {
    words: Vec<u64>,
}

impl BitSet {
    pub fn new() -> Self {
        BitSet { words: Vec::new() }
    }

    pub fn insert(&mut self, value: usize) -> bool {
        let word_idx = value / 64;
        let bit = 1u64 << (value % 64);
        if word_idx >= self.words.len() {
            self.words.resize_with(word_idx + 1, || 0);
        }
        let word = &mut self.words[word_idx];
        let was_present = *word & bit != 0;
        *word |= bit;
        !was_present
    }

    pub fn remove(&mut self, value: usize) -> bool {
        let word_idx = value / 64;
        let bit = 1u64 << (value % 64);
        match self.words.get_mut(word_idx) {
            Some(word) => {
                let was_present = *word & bit != 0;
                *word &= !bit;
                was_present
            }
            None => false,
        }
    }

    pub fn contains(&self, value: usize) -> bool {
        match self.words.get(value / 64) {
            Some(word) => *word & (1u64 << (value % 64)) != 0,
            None => false,
        }
    }

    pub fn len(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn min(&self) -> Option<usize> {
        for (word_idx, word) in self.words.iter().enumerate() {
            if *word != 0 {
                return Some(word_idx * 64 + word.trailing_zeros() as usize);
            }
        }
        None
    }

    pub fn max(&self) -> Option<usize> {
        for (offset, word) in self.words.iter().rev().enumerate() {
            if *word != 0 {
                let word_idx = self.words.len() - 1 - offset;
                return Some(word_idx * 64 + (63 - word.leading_zeros()) as usize);
            }
        }
        None
    }

    pub fn is_subset(&self, other: &BitSet) -> bool {
        for (word_idx, word) in self.words.iter().enumerate() {
            match other.words.get(word_idx) {
                Some(other_word) if word & other_word == word => {}
                _ => return false,
            }
        }
        true
    }

    pub fn iter(&self) -> Iter<'_> {
        Iter::new(&self.words)
    }
}

impl PartialEq for BitSet {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.is_subset(other)
    }
}

impl FromIterator<usize> for BitSet {
    fn from_iter<I: IntoIterator<Item = usize>>(iter: I) -> Self {
        let mut set = BitSet::new();
        for value in iter {
            set.insert(value);
        }
        set
    }
}

impl Extend<usize> for BitSet {
    fn extend<I: IntoIterator<Item = usize>>(&mut self, iter: I) {
        for value in iter {
            self.insert(value);
        }
    }
}

impl<'a> IntoIterator for &'a BitSet {
    type Item = usize;
    type IntoIter = Iter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

// Operators

impl BitOr<&BitSet> for &BitSet {
    type Output = BitSet;
    fn bit_or(self, other: &BitSet) -> BitSet {
        let mut result = self.clone();
        result |= other;
        result
    }
}

impl BitOrAssign<&BitSet> for BitSet {
    fn bit_or_assign(&mut self, other: &BitSet) {
        let len = self.words.len().max(other.words.len());
        self.words.resize_with(len, || 0);
        for (i, word) in other.words.iter().enumerate() {
            self.words[i] |= word;
        }
    }
}

impl BitAnd<&BitSet> for &BitSet {
    type Output = BitSet;
    fn bit_and(self, other: &BitSet) -> BitSet {
        let len = self.words.len().min(other.words.len());
        let mut result = BitSet { words: Vec::with_capacity(len) };
        for i in 0..len {
            result.words.push(self.words[i] & other.words[i]);
        }
        result
    }
}

impl BitAndAssign<&BitSet> for BitSet {
    fn bit_and_assign(&mut self, other: &BitSet) {
        let len = self.words.len().min(other.words.len());
        self.words.truncate(len);
        for i in 0..len {
            self.words[i] &= other.words[i];
        }
    }
}

impl Sub<&BitSet> for &BitSet {
    type Output = BitSet;
    fn sub(self, other: &BitSet) -> BitSet {
        let mut result = self.clone();
        result -= other;
        result
    }
}

impl SubAssign<&BitSet> for BitSet {
    fn sub_assign(&mut self, other: &BitSet) {
        let len = self.words.len().max(other.words.len());
        self.words.resize_with(len, || 0);
        for (i, word) in other.words.iter().enumerate() {
            self.words[i] &= !word;
        }
    }
}

impl BitXor<&BitSet> for &BitSet {
    type Output = BitSet;
    fn bit_xor(self, other: &BitSet) -> BitSet {
        let len = self.words.len().max(other.words.len());
        let mut result = BitSet { words: Vec::with_capacity(len) };
        for i in 0..len {
            let a = self.words.get(i).copied().unwrap_or(0);
            let b = other.words.get(i).copied().unwrap_or(0);
            result.words.push(a ^ b);
        }
        result
    }
}

impl BitXorAssign<&BitSet> for BitSet {
    fn bit_xor_assign(&mut self, other: &BitSet) {
        let len = self.words.len().max(other.words.len());
        self.words.resize_with(len, || 0);
        for (i, word) in other.words.iter().enumerate() {
            self.words[i] ^= word;
        }
    }
}

impl std::fmt::Debug for BitSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{")?;
        for (i, n) in self.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{n}")?;
        }
        write!(f, "}")
    }
}

// Iterator

pub struct Iter<'a> {
    words: &'a [u64],
    current_word: usize,
    current_bit: usize,
}

impl<'a> Iter<'a> {
    fn new(words: &'a [u64]) -> Self {
        Iter { words, current_word: 0, current_bit: 0 }
    }
}

impl<'a> Iterator for Iter<'a> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        loop {
            if self.current_word >= self.words.len() {
                return None;
            }
            let word = self.words[self.current_word];
            let bit = 1u64 << self.current_bit;
            if word & bit != 0 {
                let value = self.current_word * 64 + self.current_bit;
                if self.current_bit == 63 {
                    self.current_word += 1;
                    self.current_bit = 0;
                } else {
                    self.current_bit += 1;
                }
                return Some(value);
            }
            if self.current_bit == 63 {
                self.current_word += 1;
                self.current_bit = 0;
            } else {
                self.current_bit += 1;
            }
        }
    }
}
```

Wait, in `bit_or`, I do `result |= other` where `other: &

Time is up. Stop thinking and write the final answer now.