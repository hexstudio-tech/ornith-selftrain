Let me implement the square code encryption method.

The task:
1. Normalize input: remove spaces and punctuation, downcase.
2. Break into rows forming a rectangle.
3. Determine c (columns) and r (rows) such that:
   - r * c >= length
   - c >= r
   - c - r <= 1
4. Read down columns left to right.
5. Output in chunks of length r, separated by spaces, c chunks total. Pad last n chunks with trailing space if short.

Let me think about the algorithm.

First normalize: lowercase, keep only alphanumeric characters.

Then compute length L.

Find c and r:
- c = ceil(sqrt(L))
- r = ceil(L / c)

Actually let's verify: we want smallest c such that r*c >= L, c >= r, c - r <= 1.

c = ceil(sqrt(L)), r = ceil(L/c). Let me check with L=54. sqrt(54) ≈ 7.348, ceil = 8. So c = 8. r = ceil(54/8) = ceil(6.75) = 7. c - r = 1 <= 1. Good.

For edge cases: L = 0, return empty string.

Let me write the code.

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

    let c = (len as f64).sqrt().ceil() as usize;
    let r = (len as f64 / c as f64).ceil() as usize;

    // Build the rectangle rows
    // Read down columns
    let mut chunks = Vec::new();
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
        chunks.push(chunk);
    }

    chunks.join(" ")
}
```

Wait, let me double check the padding. The task says: "For phrases that are n characters short of the perfect rectangle, pad each of the last n chunks with a single trailing space."

The perfect rectangle is r x c, which has r*c characters. Our message is len characters. So n = r*c - len. The last n chunks get a trailing space.

In my code, for each column, I iterate rows 0..r, and if idx >= len I push a space. Since we fill row by row, the padding happens at the end of columns. Let me verify.

For L=54, c=8, r=7, r*c = 56, n = 2. The last 2 chunks should have a trailing space.

Column 0: rows 0-6, idx = 0, 8, 16, 24, 32, 40, 48. All < 54. No padding.
Column 6: idx = 6, 14, 22, 30, 38, 46, 54. idx 54 >= 54, so one space at the end.
Column 7: idx = 7, 15, 23, 31, 39, 47, 55. idx 55 >= 54, one space at the end.

So columns 6 and 7 get a trailing space. That matches "sseoau " and "aohghn " being the last two chunks. 

Let me verify the output: 
Column 0: i(0) m(8) t(16) g(24) v(32) f(40) d(48) = "imtgdvs"
Column 1: f(1) e(9) a(17) w(25) e(33) a(41) r(49) = "fearwer"
...

Great, matches.

Let me also handle the case where the sqrt calculation might have floating point issues. For large numbers, floating point sqrt might be slightly off. But for this exercise, it should be fine. Let me use a more robust approach.

Actually, let me be careful with floating point. Let me compute c as the smallest integer whose square >= len.

```rust
let mut c = (len as f64).sqrt().ceil() as usize;
// adjust for floating point errors
while c * c < len {
    c += 1;
}
```

Actually ceil(sqrt(len)) should give the right c. But let me add a safety check.

Hmm, actually let me reconsider. The condition is:
- r * c >= L
- c >= r
- c - r <= 1

If c = ceil(sqrt(L)), then c^2 >= L. And r = ceil(L/c). Let me verify c >= r and c - r <= 1.

Since c^2 >= L, we have c >= L/c, so c >= ceil(L/c) = r... wait not exactly. c >= L/c means c >= L/c, and r = ceil(L/c) >= L/c. So we need c >= r. Since c >= L/c and r = ceil(L/c), is c >= r? 

c >= L/c. r = ceil(L/c) is the smallest integer >= L/c. If c is an integer and c >= L/c, then c >= ceil(L/c) = r. Yes. So c >= r.

c - r <= 1? r = ceil(L/c). We have L/c <= c (since c^2 >= L). Also, since c = ceil(sqrt(L)), (c-1)^2 < L, so c^2 - 2c + 1 < L, meaning L > c^2 - 2c + 1 = c(c-2)+1. So L/c > c - 2 + 1/c. Thus r = ceil(L/c) > c - 2 + 1/c, meaning r >= c-1 (since r is integer and L/c > c-2). Actually L/c > c - 2 + 1/c >= c - 2 + something. ceil of something > c-2 would be >= c-1. So r >= c - 1, i.e., c - r <= 1. 

So the formula c = ceil(sqrt(L)), r = ceil(L/c) works.

Let me finalize the code.

Actually, I want to make sure about the is_ascii_alphanumeric. The problem says "English text" and "normalized characters". Let me keep it simple with alphanumeric check. But what about non-ASCII? The problem says English text, so ASCII should be fine. But to be safe, maybe use char methods. Let me use `.is_alphanumeric()` which works for all chars, but then `.to_lowercase()` for unicode. Actually for English text ASCII is fine. Let me use is_alphanumeric and to_ascii_lowercase. Hmm, but is_alphanumeric includes unicode. Let me just use a filter that keeps alphanumeric.

Actually let me reconsider. The standard approach: filter out non-alphanumeric. Let me use:

```rust
.filter(|c| c.is_alphanumeric())
```

This handles unicode too. And to_lowercase for unicode. But the test cases are English, so ASCII is fine. Let me use is_alphanumeric and to_ascii_lowercase to be safe, but actually if there's unicode, to_ascii_lowercase won't lowercase it. Let me just use the simple ASCII approach since the problem is about English text.

Let me write final code:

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

    let c = (len as f64).sqrt().ceil() as usize;
    let r = (len as f64 / c as f64).ceil() as usize;

    let mut chunks = Vec::with_capacity(c);
    for col in 0..c {
        let mut chunk = String::with_capacity(r);
        for row in 0..r {
            let idx = row * c + col;
            if idx < len {
                chunk.push(normalized[idx]);
            } else {
                chunk.push(' ');
            }
        }
        chunks.push(chunk);
    }

    chunks.join(" ")
}
```

This looks good. Let me trace through once more to be sure.

For the example, L=54, c=8, r=7. Output should be "imtgdvs fearwer mayoogo anouuio ntnnlvt wttddes aohghn  sseoau ".

Let me verify chunk 6 (column 6):
idx for row 0: 0*8+6 = 6 -> 'i'... wait let me index the normalized string.

normalized = "ifmanwasmeanttostayonthegroundgodwouldhavegivenusroots"

Index:
0: i
1: f
2: m
3: a
4: n
5: w
6: a
7: s
8: m
9: e
10: a
11: n
12: t
13: t
14: o
15: s
16: t
17: a
18: y
19: o
20: n
21: t
22: h
23: e
24: g
25: r
26: o
27: u
28: n
29: d
30: g
31: o
32: d
33: w
34: o
35: u
36: l
37: d
38: h
39: a
40: v
41: e
42: g
43: e
44: v
45: e
46: n
47: u
48: s
49: r
50: o
51: o
52: t
53: s

Column 6: rows 0-6, idx = 6, 14, 22, 30, 38, 46, 54
- idx 6: 'a'
- idx 14: 'o'
- idx 22: 'h'
- idx 30: 'g'
- idx 38: 'h'
- idx 46: 'n'
- idx 54: out of range -> ' '
So chunk = "aohghn " ✓

Column 7: idx = 7, 15, 23, 31, 39, 47, 55
- idx 7: 's'
- idx 15: 's'
- idx 23: 'e'
- idx 31: 'o'
- idx 39: 'a'
- idx 47: 'u'
- idx 55: out of range -> ' '
So chunk = "sseoau " ✓

Great, matches expected output.

The code is correct. Let me finalize.

I'll only modify src/lib.rs. Cargo.toml doesn't need changes.