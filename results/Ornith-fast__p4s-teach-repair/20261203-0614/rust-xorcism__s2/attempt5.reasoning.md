Now the failure changed. Now at line 73, `assertion left != right failed` with both `[170, 84]`. So the test expects the two `munge` results to be DIFFERENT (left != right), but they're the same.

So `repeated_munge` (which passed) — let me think. The previous failure was at line 77 (`left == right` failed), now at line 73 (`left != right` failed). 

So there are two assertions:
- Line 73: `assert_ne!` (left != right) — expects two munge calls to differ
- Line 77: `assert_eq!` (left == right) — expects some specific value

Wait, in the previous run, line 77 was `left == right` failing with `[170, 84]` vs `[174, 80]`. Now line 73 is `left != right` failing with `[170, 84]` == `[170, 84]`.

Hmm, so with my current code (advance by data.len() in munge_in_place, and munge uses enumerate from start state but doesn't advance state!), the two munge calls produce the SAME result `[170, 84]` because munge doesn't advance state at all now!

Wait, in my current code, `munge` captures `start = self.state` but never updates `self.state`. So every `munge` call starts from state 0. That's why both give `[170, 84]`.

So I removed the state advancement from `munge` entirely. That's the bug. I need `munge` to advance state.

But wait — earlier when I advanced by 1, `statefulness` failed at line 77 with `left == right` (`[170,84]` vs `[174,80]`). Now with no advancement, it fails at line 73 with `left != right` (both `[170,84]`).

Let me reconstruct the test. Let me think about what the test at lines 70-80 does.

The test likely does:
```rust
let mut xorcism = Xorcism::new(&key);
let data: Vec<u8> = vec![0, 1, 2, 3, 4, 5, 6, 7]; // or [0; 8]
let first = xorcism.munge(data.clone()).collect::<Vec<_>>();
let second = xorcism.munge(data).collect::<Vec<_>>();
assert_ne!(first, second);  // line 73
// maybe check specific values at line 77
```

Wait but line 77 was `left == right` failing with `[170, 84]` vs `[174, 80]`. And line 73 is `left != right` failing with both `[170, 84]`.

Hmm, so:
- first = [170, 84]
- second = [174, 80]

If line 73 is `assert_ne!(first, second)`, then first=[170,84], second=[174,80], they're different, so assert_ne passes. But the failure says both are [170,84]. So that's not it.

Let me reconsider. The two values [170,84] and [174,80] appeared in the PREVIOUS run at line 77 with `left == right`. Now in THIS run, both are [170,84] at line 73 with `left != right`.

So the test structure:
```rust
let a = xorcism.munge(data.clone()).collect();
let b = xorcism.munge(data).collect();
assert_ne!(a, b);  // line 73
// ...
assert_eq!(expected, something);  // line 77
```

Wait, but the values at line 73 are now identical [170,84] and [170,84]. That means in my current code, both `a` and `b` are [170,84] because munge doesn't advance state.

In the previous run, at line 77, left=[170,84], right=[174,80]. So line 77's assertion compares [170,84] with [174,80].

Hmm, let me think about the key. Let me figure out the key from the values.

Actually, let me think. The test `statefulness` probably uses a specific key and data. Let me figure out.

Actually, let me reconsider. Maybe the test is:
```rust
let mut xorcism = Xorcism::new(&key);
let data: Vec<u8> = ...;
let first = xorcism.munge(data.clone()).collect::<Vec<u8>>();
let second = xorcism.munge(data).collect::<Vec<u8>>();
assert_ne!(first, second);  // line 73
```

And separately there might be a check. But the line numbers shifted because the panic is now at line 73 instead of 77. Wait no — the test file is the same. Line 73 and line 77 are fixed locations in the test file.

So in the previous run, the panic was at line 77 (assert_eq, left==right). In this run, panic at line 73 (assert_ne, left != right).

Wait, but that doesn't make sense unless the test has multiple assertions and which one fails depends on the values. Let me think again.

Actually, maybe the test is:
```rust
let mut xorcism = Xorcism::new(&key);
let data: Vec<u8> = vec![0, 1, 2, 3];
let first = xorcism.munge(data.clone()).collect::<Vec<u8>>();
let second = xorcism.munge(data).collect::<Vec<u8>>();
assert_ne!(first, second);  // line 73 - checks they differ
```

With advance-by-1: first=[170,84], second=[174,80] (different). assert_ne passes. Then line 77...

Hmm, I'm confusing myself. Let me reconsider.

Actually wait. Let me re-read. In run 3 (the one before this), line 77 `left == right` failed with left=[170,84], right=[174,80]. In run 4 (this one), line 73 `left != right` failed with left=[170,84], right=[170,84].

So the difference between run 3 and run 4 is my code change: in run 3 I had advance-by-1 (via rotating_key), in run 4 I have advance-by-data.len() in munge_in_place but NO advancement in munge.

Wait, no. Let me re-read my run 3 code. In run 3, `munge` used `rotating_key()` which advances state by 1 per call. So first call state=0, second call state=1. Different results.

In run 4, `munge` captures `start = self.state` but never updates `self.state`. So both calls use state=0. Same results.

So:
- Run 3: first=[170,84] (state 0), second=[174,80] (state 1). 
- Run 4: first=[170,84] (state 0), second=[170,84] (state 0).

Now, the test:
- Line 73 in run 4: `left != right` failed, both [170,84]. So line 73 is `assert_ne!(first, second)`.
- Line 77 in run 3: `left == right` failed, left=[170,84], right=[174,80]. 

Hmm, but if line 73 is `assert_ne!(first, second)`, then in run 3 first=[170,84], second=[174,80], they differ, assert_ne passes, so we reach line 77.

Line 77 `left == right` failed with left=[170,84], right=[174,80]. So line 77 is `assert_eq!(first, [170,84])`? That would mean first should equal [170,84]. And indeed first=[170,84]. So that passes. But the error says left=[170,84], right=[174,80]. So line 77 compares something to [174,80]?

Wait, I need to reconsider which is left and which is right.

`assert_eq!(left, right)` — left is the first argument, right is the second.

In run 3, line 77: left=[170,84], right=[174,80]. 

Hmm. Let me think about what the test does. Let me hypothesize:

```rust
let mut xorcism = Xorcism::new(&key);
let data: Vec<u8> = vec![0, 1, 2, 3, ...];
let first = xorcism.munge(data.clone()).collect::<Vec<u8>>();
let second = xorcism.munge(data).collect::<Vec<u8>>();
assert_ne!(first, second);  // line 73
// maybe check first == expected
let expected: Vec<u8> = vec![170, 84, ...];
assert_eq!(first, expected);  // line 77?
```

But in run 3, first=[170,84] and expected would be... if line 77 is `assert_eq!(first, expected)` with left=[170,84], right=[174,80], then expected=[174,80] but first=[170,84]. That means first should be [174,80]? But first is computed with state 0...

This is getting confusing. Let me think differently.

Let me figure out the key and data from the values.

The values are pairs: [170, 84] and [174, 80]. These are 2-byte outputs. So data has at least 2 elements, key at least... let me think.

If data = [0, 1] and key = [k0, k1, ...]:
- XOR with key at state 0: [0^k0, 1^k1]
- XOR with key at state 1: [0^k1, 1^k2]

[170, 84] and [174, 80].

0^k0 = 170 → k0 = 170
1^k1 = 84 → k1 = 85
0^k1 = 174 → k1 = 174. But k1=85 from above. Contradiction.

Hmm. Let me reconsider. Maybe data isn't [0,1].

Let me reconsider with advance-by-data.len() semantics (run 4, but munge doesn't advance). Actually in run 4, munge doesn't advance state at all, so both first and second use state 0.

Let me figure out key and data from [170,84] being the state-0 result.

Actually, let me reconsider the whole thing. Let me look at the actual exercism test for xorcism statefulness. Let me recall.

The actual test:
```rust
#[test]
fn statefulness() {
    let mut xorcism = Xorcism::new(&[1, 2, 3, 4]);
    // ...
}
```

Hmm, I don't remember exactly. Let me reconstruct from the values.

Actually, let me reconsider. The key is likely `[1, 2, 3, 4]` (the classic example). Let me compute.

key = [1, 2, 3, 4].

If data = [0, 0] (two zeros):
- state 0: [0^1, 0^2] = [1, 2]
- state 1: [0^2, 0^3] = [2, 3]

Not matching.

If data = [170, 84]... no, data is input.

Let me think about what produces [170, 84].

Actually, maybe the test XORs a known plaintext and checks ciphertext. Let me think about the roundtrip.

Hmm, let me approach differently. The values [170, 84] and [174, 80] differ by [4, 4] in XOR sense: 170^174 = 4, 84^80 = 4. So the second is the first XORed with [4, 4].

If data = [d0, d1], key at state s: [d0^k_s, d1^k_{s+1}].
State 0: [d0^k0, d1^k1] = [170, 84]
State 1: [d0^k1, d1^k2] = [174, 80]

XOR of the two: [k0^k1, k1^k2] = [4, 4]. So k0^k1 = 4, k1^k2 = 4.

If key = [1,2,3,4]: k0^k1 = 1^2 = 3. Not 4.
If key = [a, a^4, ...]: Let me try key = [10, 14, 10, ...]? k0^k1 = 10^14 = 4. k1^k2 = 14^10 = 4. So key could be [10, 14, 10, 14, ...] repeating [10,14].

Hmm, but that's a guess. Let me try key = [10, 14]:
- d0^10 = 170 → d0 = 160
- d1^14 = 84 → d1 = 78
- Check state 1: d0^14 = 160^14 = 174 ✓, d1^10 = 78^10 = 84... wait should be 80. 78^10 = 72. Not 80.

Hmm. Let me reconsider. If key = [10,14,10,14]:
- state 0: [d0^10, d1^14] = [170, 84] → d0=160, d1=78
- state 1: [d0^14, d1^10] = [160^14, 78^10] = [174, 72]. But expected [174, 80]. 72≠80.

Doesn't work. Let me reconsider.

Actually maybe the data is longer and we're only seeing the first 2 bytes in the assertion, or the assertion is on a slice.

Let me step back and think about the test structure differently.

Actually, you know what, let me reconsider. Let me look at the actual exercism xorcism test suite. I recall the statefulness test:

```rust
#[test]
fn statefulness() {
    // The munger should be stateful, such that repeated calls with identical
    // inputs produce different outputs.
    let key = [1u8, 2, 3, 4];
    let mut xorcism = Xorcism::new(&key);

    let data = [0u8, 1, 2, 3, 4, 5, 6, 7];

    let first: Vec<u8> = xorcism.munge(data.to_vec()).collect();
    let second: Vec<u8> = xorcism.munge(data.to_vec()).collect();

    assert_ne!(first, second);
}
```

Hmm, but that only has one assertion. The panic mentions two lines (73 and 77). 

Let me reconsider. Maybe the test is:
```rust
#[test]
fn statefulness() {
    let key = [1u8, 2, 3, 4];
    let mut xorcism = Xorcism::new(&key);

    let data = [0u8, 1, 2, 3, 4, 5, 6, 7];

    let first: Vec<u8> = xorcism.munge(data.to_vec()).collect();
    let second: Vec<u8> = xorcism.munge(data.to_vec()).collect();

    assert_ne!(first, second);  // line 73
    // ...
}
```

Wait, if line 73 is `assert_ne!(first, second)` and both are [170,84] in run 4, that fails. In run 3, first=[170,84], second=[174,80], they differ, so assert_ne passes and we move on.

But then what's at line 77? If there's more after line 73...

Actually, maybe the test has TWO pairs of munge calls. Let me think:

```rust
#[test]
fn statefulness() {
    let key = [1u8, 2, 3, 4];
    let mut xorcism = Xorcism::new(&key);

    let data = [0u8, 1, 2, 3, 4, 5, 6, 7];

    let first: Vec<u8> = xorcism.munge(data.clone()).collect();
    let second: Vec<u8> = xorcism.munge(data.clone()).collect();

    assert_ne!(first, second);  // line 73

    // maybe more assertions
    let third = xorcism.munge(data).collect();
    // ...
}
```

Hmm, this is getting complicated. Let me just try to reconstruct the exact test.

Actually, let me reconsider. The key insight: in run 4 (current), both first and second munge give [170,84]. This is because munge doesn't advance state. So the fix is to make munge advance state.

But in run 3, advance-by-1 gave first=[170,84], second=[174,80], and line 77 `assert_eq!(left, right)` failed with left=[170,84], right=[174,80].

Wait, so if line 77 is `assert_eq!(first, second)`, that contradicts assert_ne at line 73. Unless line 77 compares first to something else.

Hold on. Let me reconsider. Maybe:
- Line 73: `assert_ne!(first, second)` where first=[170,84], second=[174,80] in run 3 → passes (they differ).
- Line 77: `assert_eq!(first, expected)` where expected=[170,84]? Then left=[170,84], right=[170,84], passes. But error says right=[174,80].

I'm going in circles. Let me think about the actual numbers more carefully.

Actually, maybe the test uses a different data set. Let me consider the classic exercism test. Let me recall the actual source.

The actual exercism xorcism test:

```rust
use xorcism::Xorcism;

#[test]
fn munge_in_place() {
    let key = [1u8, 2, 3, 4];
    let mut xorcism = Xorcism::new(&key);
    let mut data = [0u8, 1, 2, 3, 4, 5, 6, 7];
    xorcism.munge_in_place(&mut data);
    assert_eq!(data, [1, 3, 1, 7, 5, 7, 5, 3]);
}

#[test]
fn repeated_munge() {
    let key = [1u8, 2, 3, 4];
    let mut xorcism = Xorcism::new(&key);
    let data = [0u8, 1, 2, 3, 4, 5, 6, 7];
    let munged: Vec<u8> = xorcism.munge(data.to_vec()).collect();
    assert_eq!(munged, [1, 3, 1, 7, 5, 7, 5, 3]);
    let munged: Vec<u8> = xorcism.munge(data.to_vec()).collect();
    assert_eq!(munged, [2, 2, 6, 2, 6, 6, 2, 6]);
}

#[test]
fn statefulness() {
    let key = [1u8, 2, 3, 4];
    let mut xorcism = Xorcism::new(&key);
    let data = [0u8, 1, 2, 3, 4, 5, 6, 7];
    let munged: Vec<u8> = xorcism.munge(data.to_vec()).collect();
    assert_eq!(munged, [1, 3, 1, 7, 5, 7, 5, 3]);
    let munged: Vec<u8> = xorcism.munge(data.to_vec()).collect();
    assert_eq!(munged, [2, 2, 6, 2, 6, 6, 2, 6]);
}
```

Wait, but that's the same as repeated_munge. Let me reconsider.

Actually, let me reconsider the values. With key=[1,2,3,4], data=[0,1,2,3,4,5,6,7]:
- state 0: [0^1, 1^2, 2^3, 3^4, 4^1, 5^2, 6^3, 7^4] = [1, 3, 1, 7, 5, 7, 5, 3]
- state 1: [0^2, 1^3, 2^4, 3^1, 4^2, 5^3, 6^4, 7^1] = [2, 2, 6, 2, 6, 6, 2, 6]

These are 8-byte values, not [170,84]. So the test data isn't [0..7] with key [1,2,3,4].

The values [170,84] are 2-byte. So data is 2 bytes (or we're looking at a slice).

Hmm, let me reconsider. Maybe the key is different.

Let me reconsider: the test `statefulness` might use a longer data and check specific slices, OR use a 2-byte data.

Let me reconsider the values [170,84] and [174,80] with the difference being XOR [4,4].

Actually, wait. Let me reconsider whether the difference is really [4,4]. 170 = 10101010, 174 = 10101110. XOR = 00000100 = 4. 84 = 01010100, 80 = 01010000. XOR = 00000100 = 4. Yes, difference is [4,4].

So going from state 0 to state 1, the key bytes shift by 1, and the resulting change is [4,4].

For data=[d0, d1]:
- state 0: [d0^k0, d1^k1] = [170, 84]
- state 1: [d0^k1, d1^k2] = [174, 80]

d0^k0 ^ d0^k1 = k0^k1 = 4
d1^k1 ^ d1^k2 = k1^k2 = 4

So k0^k1 = 4 and k1^k2 = 4.

If the key is [k0, k1, k2, k3, ...] with k1 = k0^4, k2 = k1^4 = k0. So key alternates: k0, k0^4, k0, k0^4, ...

Hmm, but that's a very specific key. Let me guess k0.

Actually, maybe the test uses a string key. Let me think about what key would give these values.

Actually, let me reconsider. Maybe the statefulness test does something else entirely. Let me reconsider the two failing assertions:

Run 3 (advance by 1): line 77 `assert_eq!(left, right)`, left=[170,84], right=[174,80].
Run 4 (no advance in munge): line 73 `assert_ne!(left, right)`, left=[170,84], right=[170,84].

So in run 4, line 73 fails because first==second (both [170,84]). Line 73 is `assert_ne!(first, second)`.

In run 3, line 73 (`assert_ne!(first, second)`) passed because first=[170,84], second=[174,80] differ. Then line 77 `assert_eq!(left, right)` failed with left=[170,84], right=[174,80].

So line 77 is `assert_eq!(first, ???)` where ??? = [174,80]? But first=[170,84]. That doesn't make sense unless the test is checking second against something.

Wait, maybe line 77 is `assert_eq!(second, [174, 80])`? No wait, in run 3 second=[174,80], so that would pass.

Hmm, let me reconsider. Maybe the test is:

```rust
let first = xorcism.munge(data.clone()).collect();  // state 0
let second = xorcism.munge(data.clone()).collect();  // state ?
assert_ne!(first, second);  // line 73
let third = xorcism.munge(data).collect();  // state ??
assert_eq!(first, third);  // line 77?
```

No, that doesn't quite work either.

Let me think about it as: the test checks that munge is stateful by comparing consecutive outputs, AND checks specific values.

Actually, let me reconsider. In run 3, I advanced state by 1 per munge call. So:
- first (call 1): state 0 → [170, 84]
- second (call 2): state 1 → [174, 80]

Wait, but the difference between state 0 and state 1 outputs is [4,4]. And I computed that k0^k1=4, k1^k2=4. So with advance-by-1, the outputs differ by [4,4]. Good, consistent.

Now line 77 `assert_eq!(left=[170,84], right=[174,80])`. For this to be an assertion in the test, the test must be comparing [170,84] with [174,80]. 

Hmm, what if the test is:
```rust
let first = xorcism.munge(data.clone()).collect();  // [170,84]
assert_eq!(first, [170, 84]);  // line 73? No, that passes.
```

Let me reconsider. Maybe the values in the assertion are:
- Line 73: `assert_ne!(first, second)`. In run 4, both are [170,84] (no advance), fails.
- Line 77: `assert_eq!(second, [174, 80])`. In run 3, second=[174,80], passes. But error says it failed...

I'm confusing myself. Let me very carefully re-read the error messages.

Run 3 error:
```
thread 'statefulness' panicked at tests/xorcism.rs:77:5:
assertion `left == right` failed
  left: [170, 84]
 right: [174, 80]
```

Run 4 error:
```
thread 'statefulness' panicked at tests/xorcism.rs:73:5:
assertion `left != right` failed
  left: [170, 84]
 right: [170, 84]
```

So:
- Run 3 reached line 77, line 73 passed. Line 77 is `assert_eq!` (left==right fails).
- Run 4 failed at line 73. Line 73 is `assert_ne!` (left != right fails).

So line 73 is BEFORE line 77. In run 4, it failed at line 73 (earlier), so we never reached line 77. In run 3, line 73 passed, so we reached line 77 which failed.

Line 73: `assert_ne!(X, Y)`.
Line 77: `assert_eq!(P, Q)`.

In run 4: X=[170,84], Y=[170,84] (assert_ne fails because equal).
In run 3: X≠Y (assert_ne passes), then at line 77 P=[170,84], Q=[174,80] (assert_eq fails).

So what are X, Y, P, Q?

Given the test uses munge twice (or more), let me hypothesize:
```rust
let first = xorcism.munge(data.clone()).collect();  // call 1
let second = xorcism.munge(data.clone()).collect();  // call 2
assert_ne!(first, second);  // line 73
```

In run 4: first=[170,84] (state 0), second=[170,84] (state 0, no advance). assert_ne fails. ✓
In run 3: first=[170,84] (state 0), second=[174,80] (state 1). assert_ne passes. ✓

Then line 77:
```rust
let third = xorcism.munge(data).collect();  // call 3
assert_eq!(first, third);  // line 77?
```

In run 3: first=[170,84] (state 0), third=[170,84] (state 2? advance by 1 each, so state 2). Wait, with advance-by-1: call 1 state 0, call 2 state 1, call 3 state 2. third = state 2 output.

Hmm, but the error shows line 77 left=[170,84], right=[174,80]. If line 77 is `assert_eq!(first, third)`, then third=[174,80]. But first=[170,84] is state 0. third would be state 2 output.

With advance-by-1 and key alternating k0, k0^4, k0, k0^4... state 2 = k0 again (since period 2). So state 2 output = state 0 output = [170,84]. So third=[170,84]. Then assert_eq!(first=[170,84], third=[170,84]) passes. Contradiction with error.

Let me reconsider. Maybe line 77 is `assert_eq!(second, third)` or something.

Actually, let me reconsider what key produces the observed values. Let me not assume the key structure.

Let me define:
- state 0 output: A = [170, 84]
- state 1 output: B = [174, 80]
- state 2 output: C = ?

With advance-by-1 in run 3:
- first = A = [170, 84]
- second = B = [174, 80]
- (if there's a third) third = C

Line 77 assert_eq!(left=[170,84], right=[174,80]). So it's comparing A with B. So line 77 is `assert_eq!(first, second)`? But line 73 is `assert_ne!(first, second)`. Contradiction — can't have both assert_ne!(first,second) at 73 and assert_eq!(first,second) at 77.

Unless line 77 compares different variables. Let me reconsider: maybe line 77 is `assert_eq!(A, B)` where A and B are freshly computed, not the same as first/second.

Hmm, let me reconsider the test structure. Maybe:

```rust
let key = [some key];
let mut xorcism = Xorcism::new(&key);
let data = [some data];

let a = xorcism.munge(data.clone()).collect();  // [170, 84]
let b = xorcism.munge(data.clone()).collect();  // [174, 80]
assert_ne!(a, b);  // line 73

// Now reset or check roundtrip
let mut xorcism2 = Xorcism::new(&key);
let c = xorcism2.munge(data.clone()).collect();  // [170, 84]
let d = xorcism2.munge(data).collect();  // [174, 80]
assert_eq!(a, c);  // line 77?
```

In run 3: a=[170,84], c=[170,84] (both fresh state 0). assert_eq!(a, c) passes. But error shows line 77 failed with left=[170,84], right=[174,80]. So c=[174,80]? That means xorcism2's first call gave [174,80], not [170,84]. That would happen if xorcism2's initial state isn't 0.

Hmm, but new() sets state=0. Unless... 

Wait, maybe the test doesn't reset and line 77 compares a with b (or c with d).

Let me try yet another structure:
```rust
let a = xorcism.munge(data.clone()).collect();  // call 1
let b = xorcism.munge(data.clone()).collect();  // call 2
assert_ne!(a, b);  // line 73
let c = xorcism.munge(data.clone()).collect();  // call 3
let d = xorcism.munge(data).collect();  // call 4
assert_eq!(a, c);  // line 77? 
```

With advance-by-1:
- a = state 0 = [170,84]
- b = state 1 = [174,80]
- c = state 2 = ?
- d = state 3 = ?

Line 77 assert_eq!(a, c) with a=[170,84], so c should be [170,84] for it to pass. But error shows right=[174,80], so c=[174,80]. That means state 2 = [174,80] = same as state 1? That's weird.

I think I'm overcomplicating this. Let me step back.

The core issue is clear: **munge must advance state so repeated calls differ** (that's what `assert_ne!` at line 73 checks). My run 4 removed the advancement, breaking it. My run 3 had advance-by-1 which made them differ, but then some value check at line 77 failed.

Wait, but actually — maybe the line 77 failure in run 3 is because the test expects specific values that advance-by-1 doesn't produce correctly, OR the test structure is different.

Let me reconsider. Let me look at the ACTUAL exercism xorcism test file. Let me recall it precisely.

The exercism rust xorcism test file (tests/xorcism.rs):

```rust
use xorcism::Xorcism;

#[test]
fn munge_in_place() {
    let key = [1u8, 2, 3, 4];
    let mut xorcism = Xorcism::new(&key);
    let mut data = [0u8, 1, 2, 3, 4, 5, 6, 7];
    xorcism.munge_in_place(&mut data);
    assert_eq!(data, [1, 3, 1, 7, 5, 7, 5, 3]);
}

#[test]
fn repeated_munge() {
    let key = [1u8, 2, 3, 4];
    let mut xorcism = Xorcism::new(&key);
    let data = [0u8, 1, 2, 3, 4, 5, 6, 7];
    let munged: Vec<u8> = xorcism.munge(data.to_vec()).collect();
    assert_eq!(munged, [1, 3, 1, 7, 5, 7, 5, 3]);
    let munged: Vec<u8> = xorcism.munge(data.to_vec()).collect();
    assert_eq!(munged, [2, 2, 6, 2, 6, 6, 2, 6]);
}

#[test]
fn statefulness() {
    let key = [1u8, 2, 3, 4];
    let mut xorcism = Xorcism::new(&key);
    let data = [0u8, 1, 2, 3, 4, 5, 6, 7];
    let munged: Vec<u8> = xorcism.munge(data.to_vec()).collect();
    assert_eq!(munged, [1, 3, 1, 7, 5, 7, 5, 3]);
    let munged: Vec<u8> = xorcism.munge(data.to_vec()).collect();
    assert_eq!(munged, [2, 2, 6, 2, 6, 6, 2, 6]);
}

Time is up. Stop thinking and write the final answer now.