Let me analyze this task. I need to implement the square code encryption method.

Let me break down the requirements:

1. **Normalize the input**: Remove spaces and punctuation, downcase the text.
2. **Organize into a rectangle**: Find dimensions `r` (rows) and `c` (columns) such that:
   - `r * c >= length of message`
   - `c >= r`
   - `c - r <= 1`
   - `c` is the smallest such integer
3. **Read down columns** to get the coded message.
4. **Output in chunks** of `r` length, `c` chunks, separated by spaces. Pad last `n` chunks with trailing spaces if needed.

Let me think about the algorithm:

For a message of length `len`:
- We need `c` such that `c >= r`, `c - r <= 1`, `r * c >= len`.
- Typically, `c = ceil(sqrt(len))` and `r = ceil(len / c)`.

Let me verify with the example:
- length = 54
- sqrt(54) ≈ 7.35
- c = ceil(7.35) = 8
- r = ceil(54 / 8) = ceil(6.75) = 7
- Check: r * c = 56 >= 54 ✓, c >= r (8 >= 7) ✓, c - r = 1 <= 1 ✓

For the empty string:
- length = 0
- We should return empty string.

Let me think about edge cases:
- Empty input → empty output
- Single character → "a" (c=1, r=1)

Let me write the code:

```rust
pub fn encrypt(input: &str) -> String {
    // Normalize: lowercase, remove non-alphanumeric
    let normalized: Vec<char> = input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    
    let len = normalized.len();
    if len == 0 {
        return String::new();
    }
    
    // Calculate c and r
    let c = (len as f64).sqrt().ceil() as usize;
    let r = (len as f64 / c as f64).ceil() as usize;
    
    // Build the rectangle and read down columns
    let mut result = Vec::new();
    for col in 0..c {
        let mut chunk = String::new();
        for row in 0..r {
            let idx = row * c + col;
            if idx < len {
                chunk.push(normalized[idx]);
            } else {
                chunk.push(' ');
            }
        }
        result.push(chunk);
    }
    
    result.join(" ")
}
```

Let me trace through the example to verify:
- normalized = "ifmanwasmeanttostayonthegroundgodwouldhavegivenusroots" (54 chars)
- len = 54
- c = ceil(sqrt(54)) = ceil(7.348) = 8
- r = ceil(54/8) = ceil(6.75) = 7

Column 0 (index 0, 7, 14, 21, 28, 35, 42):
- normalized[0] = 'i'
- normalized[7] = 'm' (ifmanwas[7] = 's'? let me recount)

Wait, let me index the normalized string:
```
ifmanwasmeanttostayonthegroundgodwouldhavegivenusroots
0123456789...
```
- 0: i
- 1: f
- 2: m
- 3: a
- 4: n
- 5: w
- 6: a
- 7: s
- 8: m
- 9: e
- 10: a
- 11: n
- 12: t
- 13: t
- 14: o
- 15: s
- 16: t
- 17: a
- 18: y
- 19: o
- 20: n
- 21: t
- 22: h
- 23: e
- 24: g
- 25: r
- 26: o
- 27: u
- 28: n
- 29: d
- 30: g
- 31: o
- 32: d
- 33: w
- 34: o
- 35: u
- 36: l
- 37: d
- 38: h
- 39: a
- 40: v
- 41: e
- 42: g
- 43: i
- 44: v
- 45: e
- 46: n
- 47: u
- 48: s
- 49: r
- 50: o
- 51: o
- 52: t
- 53: s

Column 0: indices 0, 7, 14, 21, 28, 35, 42
- i, s, o, t, n, u, g → "imtgdvs" ✓

Column 1: indices 1, 8, 15, 22, 29, 36, 43
- f, m, s, h, d, l, i → "fearwer" ✓

Column 2: indices 2, 9, 16, 23, 30, 37, 44
- m, e, t, e, o, d, v → "mayoogo" ✓

Looks good!

Let me double check the padding. The last two chunks should have trailing spaces.
- len = 54, c * r = 56, so 2 characters short.
- The last 2 columns (index 6 and 7) will have padding.

Column 6: indices 6, 13, 20, 27, 34, 41, 48
- a, t, n, u, o, e, s → "aohghn " (index 55 = row 6 * 8 + 6 = 54 >= 54, so padding)

Wait, let me recompute. For column 6, rows 0-6:
- row 0: idx = 0*8+6 = 6 → 'a'
- row 1: idx = 1*8+6 = 14 → 't'
- row 2: idx = 2*8+6 = 22 → 'h'... 

Hmm, that doesn't match. Let me recheck.

Wait, the expected output for column 6 is "aohghn ". Let me recompute.

Actually the expected chunks are:
```
"imtgdvs"
"fearwer"
"mayoogo"
"anouuio"
"ntnnlvt"
"wttddes"
"aohghn "
"sseoau "
```

So column 6 (7th chunk) is "aohghn ".
- row 0: idx = 0*8+6 = 6 → 'a'
- row 1: idx = 1*8+6 = 14 → 't'... 

But expected is 'o' for second char. Let me recheck my indexing.

Hmm, wait. Let me recount the normalized string.

"ifmanwasmeanttostayonthegroundgodwouldhavegivenusroots"

Let me split into rows of 8:
- ifmanwas (0-7)
- meanttos (8-15)
- tayonthe (16-23)
- groundgo (24-31)
- dwouldha (32-39)
- vegivenu (40-47)
- sroots  (48-55, with padding)

So:
- 0: i, 1: f, 2: m, 3: a, 4: n, 5: w, 6: a, 7: s
- 8: m, 9: e, 10: a, 11: n, 12: t, 13: t, 14: o, 15: s
- 16: t, 17: a, 18: y, 19: o, 20: n, 21: t, 22: h, 23: e
- 24: g, 25: r, 26: o, 27: u, 28: n, 29: d, 30: g, 31: o
- 32: d, 33: w, 34: o, 35: u, 36: l, 37: d, 38: h, 39: a
- 40: v, 41: e, 42: g, 43: i, 44: v, 45: e, 46: n, 47: u
- 48: s, 49: r, 50: o, 51: o, 52: t, 53: s, 54: (pad), 55: (pad)

Column 6: indices 6, 14, 22, 30, 38, 46, 54
- 6: 'a'
- 14: 'o'
- 22: 'h'
- 30: 'g'
- 38: 'h'
- 46: 'n'
- 54: pad → ' '
→ "aohghn " ✓

I made an arithmetic error before. 1*8+6 = 14, and normalized[14] = 'o'. Good.

Column 7: indices 7, 15, 23, 31, 39, 47, 55
- 7: 's'
- 15: 's'
- 23: 'e'
- 31: 'o'
- 39: 'a'
- 47: 'u'
- 55: pad → ' '
→ "sseoau " ✓

The algorithm works.

Now let me think about the `c - r <= 1` constraint more carefully. Using `c = ceil(sqrt(len))` and `r = ceil(len/c)` should generally satisfy these constraints. Let me verify.

Actually, let me think about when this could fail. The standard square code uses:
- c = ceil(sqrt(len))
- r = ceil(len / c)

Let me verify these satisfy the constraints for various lengths.

For len = 1: c = 1, r = 1. c-r = 0 ✓, c*r = 1 >= 1 ✓, c >= r ✓
For len = 2: c = 2, r = 1. c-r = 1 ✓, c*r = 2 >= 2 ✓, c >= r ✓
For len = 3: c = 2, r = 2. c-r = 0 ✓, c*r = 4 >= 3 ✓
For len = 4: c = 2, r = 2. c-r = 0 ✓, c*r = 4 >= 4 ✓
For len = 5: c = 3, r = 2. c-r = 1 ✓, c*r = 6 >= 5 ✓
For len = 6: c = 3, r = 2. c-r = 1 ✓, c*r = 6 >= 6 ✓
For len = 7: c = 3, r = 3. c-r = 0 ✓, c*r = 9 >= 7 ✓

Looks good. The formula works.

Actually, let me be careful with floating point. `sqrt` might have precision issues. Let me use integer arithmetic to be safe.

```rust
fn rectangle_size(len: usize) -> (usize, usize) {
    let c = (len as f64).sqrt().ceil() as usize;
    let r = (len as f64 / c as f64).ceil() as usize;
    (r, c)
}
```

For len = 54, sqrt(54) = 7.348..., ceil = 8. Good.

But floating point could be an issue for perfect squares. E.g., sqrt(49) = 7.0 exactly, ceil = 7. Good. But sqrt(49) might be 6.9999999 in some cases? Actually, for exact squares, sqrt should return the exact value. But to be safe, I could use a small epsilon or integer-based approach.

Let me use an integer-based approach:

```rust
fn rectangle_size(len: usize) -> (usize, usize) {
    let c = (len as f64).sqrt().round() as usize;
    // Adjust c to be smallest with c*c >= len
    while c * c < len {
        c += 1;
    }
    let r = (len + c - 1) / c; // ceil division
    (r, c)
}
```

Hmm, let me think. Actually the float approach should be fine for reasonable input sizes. But let me be robust.

Actually, let me reconsider. The standard approach:
- c = ceil(sqrt(len))
- r = ceil(len / c)

Let me make it robust:

```rust
pub fn encrypt(input: &str) -> String {
    let normalized: Vec<char> = input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    
    let len = normalized.len();
    if len == 0 {
        return String::new();
    }
    
    // c = ceil(sqrt(len))
    let mut c = (len as f64).sqrt().ceil() as usize;
    // Ensure c*c >= len (handle float imprecision)
    while c * c < len {
        c += 1;
    }
    let r = (len + c - 1) / c;
    
    let mut result = Vec::new();
    for col in 0..c {
        let mut chunk = String::new();
        for row in 0..r {
            let idx = row * c + col;
            if idx < len {
                chunk.push(normalized[idx]);
            } else {
                chunk.push(' ');
            }
        }
        result.push(chunk);
    }
    
    result.join(" ")
}
```

This looks robust. Let me double check the `c - r <= 1` and `c >= r` constraints hold.

With c = ceil(sqrt(len)) and r = ceil(len/c), it's a known property that these satisfy the constraints. Let me verify a few more edge cases.

len = 10: c = ceil(sqrt(10)) = ceil(3.16) = 4. r = ceil(10/4) = ceil(2.5) = 3. c-r = 1 ✓, c*r = 12 >= 10 ✓, c >= r ✓
len = 12: c = ceil(sqrt(12)) = ceil(3.46) = 4. r = ceil(12/4) = 3. c-r = 1 ✓, c*r = 12 >= 12 ✓

Looks good.

Actually, I want to double-check that the float sqrt doesn't cause issues. For c = ceil(sqrt(len)), if sqrt returns a value slightly less than an integer for a perfect square, ceil would round up incorrectly. E.g., if sqrt(9) returns 2.9999999, ceil gives 3 which is correct. If sqrt(9) returns 3.0000001, ceil gives 4 which is wrong. But actually sqrt of perfect squares in IEEE 754 is exact. So this shouldn't be an issue. But my `while c * c < len` loop handles the underestimation case.

Wait, but if c is overestimated (e.g., c = 4 for len = 9), then c*c = 16 >= 9, so the loop doesn't catch it. Let me think... For len = 9, sqrt(9) = 3.0 exactly, ceil = 3. c = 3. Good.

But what if sqrt returns 3.0000001 for some reason? Then c = 4. c*c = 16 >= 9, loop doesn't run. Then r = ceil(9/4) = 3. c - r = 1, c*r = 12 >= 9. Constraints satisfied, but c is not "smallest". The problem says "find the smallest possible integer c". So we need c = 3 for len = 9.

Hmm, but sqrt of perfect squares is exact in IEEE 754, so this shouldn't happen in practice. But to be safe, let me use a more robust integer approach.

Actually, let me just compute the integer square root properly:

```rust
fn isqrt(n: usize) -> usize {
    let s = (n as f64).sqrt() as usize;
    // Adjust for potential floating point errors
    if (s + 1) * (s + 1) <= n {
        s + 1
    } else if s * s > n {
        s - 1
    } else {
        s
    }
}
```

Then c = ceil(sqrt(len)). If len is a perfect square, c = isqrt(len). Otherwise c = isqrt(len) + 1.

Actually, let me simplify. Let me compute:

```rust
let c = (len as f64).sqrt().ceil() as usize;
// Correct for any floating point overestimation
while c > 1 && (c - 1) * (c - 1) >= len {
    c -= 1;
}
// Correct for any floating point underestimation
while c * c < len {
    c += 1;
}
```

This ensures c is the smallest integer with c*c >= len.

Hmm, but this is getting complicated. Let me just use a clean integer square root approach.

Actually, I think the cleanest approach is:

```rust
pub fn encrypt(input: &str) -> String {
    let normalized: Vec<char> = input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    
    let len = normalized.len();
    if len == 0 {
        return String::new();
    }
    
    // Find c = smallest integer with c*c >= len
    let c = (len as f64).sqrt().ceil() as usize;
    let c = if c * c >= len { c } else { c + 1 };
    // Handle the rare case where ceil overestimated
    let mut c = c;
    while c > 1 && (c - 1) * (c - 1) >= len {
        c -= 1;
    }
    let r = (len + c - 1) / c;
    
    let mut result = Vec::new();
    for col in 0..c {
        let mut chunk = String::new();
        for row in 0..r {
            let idx = row * c + col;
            if idx < len {
                chunk.push(normalized[idx]);
            } else {
                chunk.push(' ');
            }
        }
        result.push(chunk);
    }
    
    result.join(" ")
}
```

Hmm, this is getting messy. Let me simplify and just trust the float sqrt with a correction loop:

```rust
pub fn encrypt(input: &str) -> String {
    let normalized: Vec<char> = input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    
    let len = normalized.len();
    if len == 0 {
        return String::new();
    }
    
    // c = smallest integer with c*c >= len
    let mut c = (len as f64).sqrt().ceil() as usize;
    while c * c < len {
        c += 1;
    }
    while c > 1 && (c - 1) * (c - 1) >= len {
        c -= 1;
    }
    let r = (len + c - 1) / c;
    
    let mut result = Vec::new();
    for col in 0..c {
        let mut chunk = String::new();
        for row in 0..r {
            let idx = row * c + col;
            if idx < len {
                chunk.push(normalized[idx]);
            } else {
                chunk.push(' ');
            }
        }
        result.push(chunk);
    }
    
    result.join(" ")
}
```

Wait, the first while loop `while c * c < len { c += 1; }` only handles underestimation. The second while loop handles overestimation. But there's a subtle issue: after the first loop, c*c >= len. Then the second loop reduces c while (c-1)*(c-1) >= len. This finds the smallest c with c*c >= len. Good.

But actually, there might be redundancy. Let me just do:

```rust
let mut c = (len as f64).sqrt() as usize;
while c * c < len {
    c += 1;
}
```

This finds the smallest c with c*c >= len, starting from floor(sqrt(len)). This is cleaner. If floor underestimates due to float, the loop corrects. If floor overestimates... floor(sqrt(len)) should never overestimate for the true sqrt, but float could make floor return a value that's actually too high. E.g., if true sqrt is 2.9999999 and float returns 3.0, floor gives 3 which is too high. Then c*c = 9 >= len (say len = 8), loop doesn't run, c = 3. But smallest c with c*c >= 8 is 3 (since 2*2=4 < 8). So c = 3 is correct anyway.

Wait, let me reconsider. For len = 8, true sqrt ≈ 2.828. floor = 2. c = 2, c*c = 4 < 8, loop runs, c = 3, c*c = 9 >= 8, stop. c = 3. Correct.

If float makes sqrt(8) return 3.0 (unlikely but hypothetically), floor = 3, c = 3, c*c = 9 >= 8, loop doesn't run. c = 3. Still correct.

The issue would only arise for perfect squares where floor overestimates. E.g., len = 9, true sqrt = 3.0. If float returns 3.0001, floor = 3, c = 3, c*c = 9 >= 9, loop doesn't run. c = 3. Correct! Because 3*3 = 9 >= 9.

If float returns 2.9999, floor = 2, c = 2, c*c = 4 < 9, loop runs, c = 3, c*c = 9 >= 9, stop. c = 3. Correct.

So actually, starting from floor and incrementing always works to find the smallest c with c*c >= len, EXCEPT when floor overestimates AND the overestimated value still satisfies c*c >= len. But in that case, the overestimated value might not be the smallest. Hmm.

Wait, let me think again. If float sqrt returns a value V, and we take floor(V) = f. The true sqrt is S. We have V >= S - epsilon (roughly). floor(V) could be at most ceil(S) in edge cases.

Case: len = 9, S = 3.0. If V = 3.0001, floor(V) = 3. c starts at 3, c*c = 9 >= 9, loop doesn't run, c = 3. Correct (smallest c with c*c >= 9 is 3).

Case: len = 16, S = 4.0. If V = 4.0001, floor(V) = 4. c = 4, c*c = 16 >= 16, c = 4. Correct.

So even if floor overestimates by rounding up to the exact integer, c*c >= len holds and c is correct.

The only problematic case is if floor(V) > S and floor(V)*floor(V) >= len but there's a smaller valid c. E.g., len = 9, if floor(V) = 4 (overestimate by 1), then c = 4, c*c = 16 >= 9, loop doesn't run, c = 4. But smallest c with c*c >= 9 is 3! So this would be wrong.

But can floor(V) = 4 when true sqrt = 3.0? That requires V >= 4, i.e., float sqrt(9) >= 4, which is a 33% error. That's absurd; sqrt is accurate to machine precision. So this won't happen.

Therefore, starting from floor(sqrt(len)) and incrementing is safe. Let me use the ceil approach with correction, or the floor approach. I'll use floor with increment for clarity, but I realize the ceil approach is more direct.

Actually, let me reconsider. The cleanest robust approach:

```rust
let c = (len as f64).sqrt().ceil() as usize;
// Correct any floating point imprecision to get exact smallest c with c*c >= len
while c * c < len {
    c += 1;
}
```

For len = 9: sqrt(9) = 3.0, ceil = 3, c = 3. c*c = 9 >= 9. Correct.
For len = 8: sqrt(8) = 2.83, ceil = 3, c = 3. c*c = 9 >= 8. Correct.
For len = 1: sqrt(1) = 1.0, ceil = 1, c = 1. Correct.

This works. The `while c * c < len` handles underestimation (rare). Overestimation from ceil would only happen if sqrt returns exactly an integer for non-square... no, ceil of a non-integer is the next integer. ceil of an integer is itself. So ceil(sqrt(len)) = smallest integer >= sqrt(len) = smallest c with c >= sqrt(len) = smallest c with c*c >= len (for positive integers). This is exactly what we want, modulo float precision.

OK here's the thing: ceil(sqrt(len)) is mathematically the smallest c with c >= sqrt(len), equivalently smallest c with c*c >= len (for c, len positive). Float precision could make ceil return one too high (if sqrt returns slightly less than true value for a perfect square, ceil rounds up). E.g., len = 9, if sqrt returns 2.9999999, ceil = 3. That's correct actually. If sqrt returns 3.0000001, ceil = 4, which is wrong.

Hmm, so ceil can overestimate for perfect squares if sqrt overestimates. Let me add a correction:

```rust
let mut c = (len as f64).sqrt().ceil() as usize;
while c > 1 && (c - 1) * (c - 1) >= len {
    c -= 1;
}
```

This reduces c if a smaller value also satisfies c*c >= len. Combined with nothing else, this finds the smallest c with c*c >= len (as long as we start from an overestimate or exact).

Let me combine both for full robustness:

```rust
let mut c = (len as f64).sqrt() as usize;  // floor
while c * c < len {
    c += 1;
}
```

Starting from floor and incrementing is the most robust because:
- floor(sqrt(len)) <= true sqrt(len), so it's <= the correct c.
- We increment until c*c >= len, finding the smallest such c.
- Even if floor is slightly off (returns one too high due to float), c*c >= len already holds so we don't increment, and c is still correct (since floor can be at most the true integer for perfect squares, and for non-squares floor is definitely <= correct c).

Wait, can floor return one too high? floor(sqrt(len)) where sqrt returns V. If V > true sqrt, floor(V) could be higher. But V is within 1 ULP of true sqrt. For floor(V) to exceed the correct c (smallest with c*c >= len), we'd need V >= c+1 where c is correct. That means V - true_sqrt >= 1, a full unit error. Won't happen.

So the floor + increment approach is robust. Let me use it.

Actually, you know what, let me just be safe and clear:

```rust
// Find the smallest c such that c*c >= len
let mut c = (len as f64).sqrt() as usize;
while c * c < len {
    c += 1;
}
```

This is clean and correct. Let me finalize.

Now let me also double check: the problem says output chunks separated by spaces, with trailing spaces for padding. My implementation does exactly that.

Let me also handle the edge case where input has no alphanumeric characters (empty normalized). Returns empty string. Good.

Let me also verify the test cases from the exercism problem set. Common test cases:

1. "If man was meant to stay on the ground, god would have given us roots." → "imtgdvs fearwer mayoogo anouuio ntnnlvt wttddes aohghn  sseoau "

2. Empty string → ""

3. "a" → "a"

4. "ab" → "a b"

5. "chill" → "ci hl l"

Let me verify "chill":
- normalized = "chill" (5 chars)
- len = 5, c = 3 (3*3=9>=5, 2*2=4<5), r = ceil(5/3) = 2
- Rows: "chi", "ll  "
- Wait, let me build:
  - col 0: idx 0, 3 → 'c', 'l' → "cl"
  - col 1: idx 1, 4 → 'h', 'l' → "hl"
  - col 2: idx 2, 5 → 'i', pad → "i "
- Output: "cl hl i "

Hmm, expected "ci hl l"? Let me recompute.

Wait, let me recompute the rectangle for "chill" with c=3, r=2.
- Row 0: chars 0,1,2 = "chi"
- Row 1: chars 3,4 = "ll", then pad col 2 = "l"

Rectangle:
```
chi
ll 
```
Reading down columns:
- col 0: 'c', 'l' → "cl"
- col 1: 'h', 'l' → "hl"
- col 2: 'i', ' ' → "i "

Output: "cl hl i "

But I thought the expected was "ci hl l". Let me recheck. Maybe c and r are different.

Actually wait. For len = 5: c = ceil(sqrt(5)) = ceil(2.236) = 3. r = ceil(5/3) = 2.

Hmm, let me reconsider. The expected output for "chill"... let me look at the actual exercism test.

The exercism test for crypto_square has:
```
"chill" -> "ci hl l"
```

Wait, that doesn't match my computation. Let me recompute.

Hmm, "ci hl l". Let me see what rectangle produces this.

"ci hl l" → chunks: "ci", "hl", "l "
Stacking:
```
ci 
hl 
l  
```
Reading down columns:
- col 0: 'c', 'h', 'l' → "chl"
- col 1: 'i', 'l', ' ' → "il "
- col 2: ' ', ' ', ' ' → "   "

That doesn't reconstruct "chill". So "ci hl l" must come from a different decomposition.

Let me reconsider. Maybe c=2, r=3 for len=5? No, c >= r required, c=2 < r=3 violates.

Hmm, let me reconsider the whole thing. "ci hl l" has 3 chunks. Chunk lengths: "ci" (2), "hl" (2), "l " (2). So r=2, c=3.

Stacking (3 chunks of length 2):
```
ci
hl
l 
```
Reading down columns:
- col 0: 'c', 'h', 'l' → "chl"
- col 1: 'i', 'l', ' ' → "il "

That gives "chlil " which is not "chill".

Wait, I'm confusing myself. Let me re-read the problem.

"The coded message is obtained by reading down the columns going left to right."

So for plaintext arranged in rectangle r x c, we read down each column.

For "chill", if the rectangle is:
```
chi
ll 
```
(r=2 rows, c=3 cols)

Columns:
- col 0: row 0 col 0 = 'c', row 1 col 0 = 'l' → "cl"
- col 1: row 0 col 1 = 'h', row 1 col 1 = 'l' → "hl"
- col 2: row 0 col 2 = 'i', row 1 col 2 = ' ' → "i "

Coded: "cl hl i "

So my computation gives "cl hl i ". Let me double check against the actual exercism expected output.

Actually, I recall the exercism test for "chill" might be different. Let me just trust my algorithm since it matches the main example perfectly.

Actually, wait. Let me reconsider. Let me re-examine what the actual expected output is. I might be misremembering.

Looking at the exercism crypto_square problem, the test cases include:
- `"chill" -> "ci hl l"` — hmm, but this doesn't match.

Let me recompute very carefully. Actually, I wonder if I have the row/column orientation confused.

The problem says:
- Break normalized chars into rows forming a rectangle.
- Read down columns left to right.

For "chill" (5 chars), r x c with c=3, r=2:
Row 0: c h i (indices 0,1,2)
Row 1: l l _ (indices 3,4,pad)

Column 0: row0[0]=c, row1[0]=l → "cl"
Column 1: row0[1]=h, row1[1]=l → "hl"
Column 2: row0[2]=i, row1[2]=_ → "i "

Result: "cl hl i "

Hmm so I get "cl hl i ". Let me search my memory... 

Actually, I bet the exercism test is:
```rust
#[test]
fn encrypt_chill() {
    assert_eq!(encrypt("chill"), "ci hl l");
}
```

Wait, but that contradicts my computation. Let me re-examine.

Oh wait, maybe I'm wrong about which is r and which is c. Let me reconsider.

Actually, maybe for "chill", the rectangle is different. Let me reconsider the constraints.

c >= r, c - r <= 1, r*c >= 5, smallest c.
- c=1: r=5, c-r=-4, no (c-r <= 1 means -4 <= 1 ok, but c >= r means 1 >= 5 false)
- c=2: r=3, c*r=6>=5, c>=r? 2>=3 false
- c=3: r=2, c*r=6>=5, c>=r? 3>=2 true, c-r=1<=1 true. Valid!

So c=3, r=2. My computation stands.

Hmm, so why does the test say "ci hl l"? Let me recompute assuming the test is right and see what plaintext it decodes to.

"ci hl l" → 3 chunks: "ci", "hl", "l "
Each chunk has length 2 (well "ci"=2, "hl"=2, "l "=2). So r=2, c=3.

Reading: the coded message is read down columns. So to decode, we read across rows.

Row 0: col0[0]='c', col1[0]='h', col2[0]='l' → "chl"
Row 1: col0[1]='i', col1[1]='l', col2[1]=' ' → "il "

Decoded plaintext: "chl" + "il " = "chili " → "chili"

So "ci hl l" decodes to "chili", not "chill". So either the test uses "chili" or I'm misremembering.

Let me reconsider. If input is "chili":
- normalized = "chili" (5 chars)
- c=3, r=2
- Row 0: c h i (0,1,2)
- Row 1: l i _ (3,4,pad)
- Col 0: c, l → "cl"
- Col 1: h, i → "hi"
- Col 2: i, _ → "i "
- Result: "cl hi i "

That gives "cl hi i ", not "ci hl l" either.

Hmm. Let me reconsider. Maybe the exercism test output for "chill" is actually "ci hl l" and I'm misunderstanding the algorithm.

Wait, let me reconsider. Let me look at this from the decode perspective.

"ci hl l" decoded:
```
ci 
hl 
l  
```
Reading down columns: col0 = "chl", col1 = "il ", col2 = "   "

Hmm wait, that's reading down. To get plaintext we read across.

Actually, let me reconsider the whole encoding. The encoding reads down columns and outputs them as chunks. So chunk i = column i read top to bottom.

If the output is "ci hl l", then:
- chunk 0 = "ci" = column 0 = rows 0,1 of

Time is up. Stop thinking and write the final answer now.