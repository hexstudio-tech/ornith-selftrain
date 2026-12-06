Let me analyze the test failures.

For `greedy_lines`:
- left: `["a b c"]` (my output)
- right: `["a b", "c"]` (expected)

So for input `"a b c"` at some width, the expected is `["a b", "c"]`. Let me think. The width must be 4. `"a b"` is 3 chars, `"a b c"` is 5 chars which is > 4. So the third word `c` starts a new line. That's correct behavior.

Wait, but my output gave `["a b c"]`. That means my greedy check failed. Let me look.

`cur_len` = length of "a b" = 3 (a=1, space=1, b=1). Then adding `c`: `cur_len + 1 + wlen` = 3 + 1 + 1 = 5. width = 4. 5 <= 4 is false. So it should push current and start new line.

Hmm, so why did my output give `["a b c"]`?

Wait, maybe the width isn't 4. Let me reconsider. Actually let me look at the test more carefully. The test at line 7. I don't have the test file. Let me think about what width would produce these.

Actually wait, the issue might be that the width is different. Let me reconsider. If width is 5, then `"a b c"` = 5 chars, which fits in 5, so output is `["a b c"]`. But expected is `["a b", "c"]`.

Hmm, so with width 5, expected `["a b", "c"]`? That means greedy: "a b" = 3 chars, then adding "c" would be 3 + 1 + 1 = 5 <= 5, so it fits. So output should be `["a b c"]`. But expected is `["a b", "c"]`.

Wait, that doesn't match either. Let me reconsider.

Actually, maybe the greedy rule is different. Let me re-read:

"Lines are filled greedily: a word goes on the current line if the line stays within `width` with one space before the word, otherwise it starts a new line."

So "the line stays within width with one space before the word". So current line + one space + word <= width. That's what I have.

Hmm. Let me reconsider the test. Maybe the width is 4 and my code has a bug.

Let me re-examine my code. Oh wait, maybe the test uses different input. Let me think about what input gives `["a b c"]` vs `["a b", "c"]`.

Actually, let me reconsider. Maybe the test input is `"a b c"` and width is 4. My code: 
- word "a": current empty, push. current = ["a"]
- word "b": cur_len = 1, 1 + 1 + 1 = 3 <= 4, push. current = ["a", "b"]
- word "c": cur_len = 3, 3 + 1 + 1 = 5 <= 4? No. So push current ["a", "b"], new line ["c"].

Result: `["a b", "c"]`. That matches expected!

But the failure shows my left output was `["a b c"]`. So something is wrong. Unless width is 5.

Hmm, wait. Let me reconsider. Maybe the test input isn't `"a b c"`. Let me look at line 7 of the test.

Actually, I don't have access to the test file content. But I can infer from the failure. The failure says:
- left: `["a b c"]`
- right: `["a b", "c"]`

So my function returned `["a b c"]` and expected is `["a b", "c"]`.

If width were 5 and input `"a b c"`, then with my greedy rule, `"a b c"` fits (5 <= 5), so I'd return `["a b c"]`. But expected `["a b", "c"]`. So the expected behavior must be that width is such that `"a b"` fits but `"a b c"` doesn't. That's width 4.

But then my code should produce `["a b", "c"]`. Unless my code has a bug.

Wait, let me recompute with width 4. Actually, maybe the width is 3? No.

Hold on. Let me reconsider. Maybe the issue is that the test's `justify` and `wrap` share something, and the failing test is actually testing with a specific width.

Actually, let me reconsider. Maybe the input is different. Let me think about the justified_lines test:

- left: `["the   quick", "brown   fox", "jumps  over", "the lazy dog"]`
- right: `["the   quick", "brown   fox", "jumps  over", "the    lazy", "dog"]`

So input is "the quick brown fox jumps over the lazy dog" with some width. Let me figure out width.

Expected lines:
- "the   quick" — "the" + spaces + "quick". the=3, quick=5. Total word chars = 8. width = 8 + 3 spaces = 11. So width = 11.
- "brown   fox" — brown=5, fox=3, total=8, +3 spaces = 11. Width 11.
- "jumps  over" — jumps=5, over=4, total=9, +2 spaces = 11. Width 11.
- "the    lazy" — the=3, lazy=4, total=7, +4 spaces = 11. Width 11.
- "dog" — last line.

So width = 11.

My output:
- "the   quick" — the=3, quick=5, total=8, +3 spaces = 11. ✓
- "brown   fox" — ✓
- "jumps  over" — ✓
- "the lazy dog" — this is wrong. It should be "the    lazy" and "dog" as separate lines.

So the issue is that my greedy wrapping put "the lazy dog" on one line. Let me check: "the lazy dog" = 3+1+4+1+3 = 12 chars > 11. So it should wrap.

Wait, but my output gave "the lazy dog" as one line. That means my greedy check allowed it. Let me recompute.

After "jumps  over" line, current is empty. Then:
- word "the": current empty, push. current = ["the"]
- word "lazy": cur_len = 3, 3 + 1 + 4 = 8 <= 11, push. current = ["the", "lazy"]
- word "dog": cur_len = 3 + 4 = 7, 7 + 1 + 3 = 11 <= 11, push. current = ["the", "lazy", "dog"]

Result: ["the", "lazy", "dog"] joined = "the lazy dog". 

But expected is "the    lazy" and "dog". So the expected behavior is that "dog" goes on a new line.

Wait, but 7 + 1 + 3 = 11 <= 11 should fit! So why does expected put "dog" on a new line?

Hmm, let me reconsider. Maybe "the lazy dog" — let me recount. the=3, space=1, lazy=4, space=1, dog=3. Total = 3+1+4+1+3 = 12. That's 12 chars, which is > 11.

Oh I see my error in the greedy check. `cur_len` is the sum of word lengths only (not spaces). So cur_len after ["the", "lazy"] = 3 + 4 = 7. Then adding "dog": 7 + 1 + 3 = 11 <= 11. So it fits according to my check, giving "the lazy dog" which is actually 12 chars.

Wait, that's a contradiction. If cur_len = 7 (sum of word chars "the" + "lazy" = 7), and I add "dog" (3 chars) with one space, the total is 7 + 1 + 3 = 11 characters. But "the lazy dog" is 12 characters!

Let me recount "the lazy dog": t-h-e (3) + space (1) + l-a-z-y (4) + space (1) + d-o-g (3) = 3+1+4+1+3 = 12.

But my formula says 7 + 1 + 3 = 11. The discrepancy is because cur_len only counts word characters, and there are 2 spaces between 3 words. So 7 (word chars) + 1 (space) + 3 (word chars) = 11, but there are actually 2 spaces. My formula only accounts for ONE space before the new word, not the existing spaces.

Ah, I see the bug! The greedy check `cur_len + 1 + wlen <= width` only adds one space for the new word, but `cur_len` already includes the word lengths but NOT the spaces between existing words. So the formula is wrong.

The correct way: the total line length when adding a word is `current_len_with_spaces + 1 + wlen` where `current_len_with_spaces` is the actual rendered length of the current line (including existing spaces). Or equivalently, `cur_len + (number of existing words) + 1 + wlen`.

Wait let me think. If current has `m` words, the rendered line has `cur_len` word chars + `(m-1)` spaces. Adding one more word adds 1 space + `wlen` chars. So new length = `cur_len + (m-1) + 1 + wlen` = `cur_len + m + wlen`.

Alternatively, compute the actual rendered length: `current.join(" ").chars().count() + 1 + wlen <= width`.

So my bug is that I used `cur_len` (sum of word lengths only) instead of the rendered length.

Let me fix: I should compute the current line's rendered length.

Let me rewrite the fill function to track the rendered length properly.

Actually, the cleanest is to compute `cur_len` as the sum of word chars plus the number of spaces. Let me track `current_len` as the total rendered length.

Let me rewrite:

```rust
fn fill_paragraph(words: &[String], width: usize) -> Vec<Vec<String>> {
    let mut lines: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut current_len: usize = 0; // rendered length including spaces

    for word in words {
        let wlen = word.chars().count();

        if wlen > width {
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
                current_len = 0;
            }
            let chars: Vec<char> = word.chars().collect();
            let chunks: Vec<&[char]> = chars.chunks(width).collect();
            let n = chunks.len();
            for (i, chunk) in chunks.into_iter().enumerate() {
                let piece: String = chunk.iter().collect();
                if i < n - 1 {
                    lines.push(vec![piece]);
                } else {
                    current.push(piece);
                    current_len += wlen; // piece length
                }
            }
        } else {
            if current.is_empty() {
                current.push(word.clone());
                current_len = wlen;
            } else if current_len + 1 + wlen <= width {
                current.push(word.clone());
                current_len += 1 + wlen;
            } else {
                lines.push(std::mem::take(&mut current));
                current_len = 0;
                current.push(word.clone());
                current_len = wlen;
            }
        }
    }

    if !current.is_empty() {
        lines.push(current);
    }

    lines
}
```

Now let me verify with the greedy_lines test. Input "a b c", width 4:
- "a": current empty, push, current_len = 1
- "b": current_len + 1 + 1 = 1 + 1 + 1 = 3 <= 4, push, current_len = 3
- "c": current_len + 1 + 1 = 3 + 1 + 1 = 5 <= 4? No. Push current ["a", "b"], new line ["c"], current_len = 1.

Result: `["a b", "c"]`. ✓ Matches expected.

Now justified_lines, width 11:
- "the": current_len = 3
- "quick": 3 + 1 + 5 = 9 <= 11, push, current_len = 9
- "brown": 9 + 1 + 5 = 15 <= 11? No. Push ["the", "quick"], new ["brown"], current_len = 5
- "fox": 5 + 1 + 3 = 9 <= 11, push, current_len = 9
- "jumps": 9 + 1 + 5 = 15 <= 11? No. Push ["brown", "fox"], new ["jumps"], current_len = 5
- "over": 5 + 1 + 4 = 10 <= 11, push, current_len = 10
- "the": 10 + 1 + 3 = 14 <= 11? No. Push ["jumps", "over"], new ["the"], current_len = 3
- "lazy": 3 + 1 + 4 = 8 <= 11, push, current_len = 8
- "dog": 8 + 1 + 3 = 12 <= 11? No. Push ["the", "lazy"], new ["dog"], current_len = 3

Result lines:
1. ["the", "quick"]
2. ["brown", "fox"]
3. ["jumps", "over"]
4. ["the", "lazy"]
5. ["dog"]

Justify (all but last):
1. "the   quick" — the=3, quick=5, total=8, gaps=1, remaining=11-8=3, base=3. "the" + 3 spaces + "quick" = "the   quick". ✓
2. "brown   fox" — same, "brown   fox". ✓
3. "jumps  over" — jumps=5, over=4, total=9, gaps=1, remaining=2, base=2. "jumps" + 2 spaces + "over" = "jumps  over". ✓
4. "the    lazy" — the=3, lazy=4, total=7, gaps=1, remaining=4, base=4. "the" + 4 spaces + "lazy" = "the    lazy". ✓
5. "dog" — last line, unchanged.

All match expected. 

Now let me double check the justified lines. For a single gap, base = remaining, extra = 0, so all good.

Let me also verify the overlong word logic once more. Consider a word longer than width. It starts a new line (unless current empty) and is cut into pieces of width chars. Each piece on its own line, last piece is a normal line that next words can continue.

My code handles this. For pieces i < n-1, push to lines. For last piece, add to current.

Wait, there's a subtle issue. When I cut a long word and the last piece goes to `current`, I set `current_len += wlen`. But actually the last piece has length `wlen - (n-1)*width`... no wait. Let me think. The word has `wlen` chars. Chunks of `width`. n chunks. The last chunk has `wlen - (n-1)*width` chars. But `current_len += wlen` is wrong!

Wait, no. Let me reconsider. The pieces: piece 0 has width chars, piece 1 has width chars, ..., piece n-1 has `wlen - (n-1)*width` chars. When I add the last piece to current, current_len should increase by the length of the last piece, which is `wlen - (n-1)*width`, NOT `wlen`.

Hmm, but actually since each full chunk is pushed to lines and only the last is added to current, the current_len should be the length of the last piece.

Let me fix: `current_len += piece_len` where piece_len = last chunk length.

Actually, let me just compute it correctly. Let me store the length of the piece.

```rust
for (i, chunk) in chunks.into_iter().enumerate() {
    let piece: String = chunk.iter().collect();
    let plen = piece.chars().count();
    if i < n - 1 {
        lines.push(vec![piece]);
    } else {
        current.push(piece);
        current_len += plen;
    }
}
```

That's correct. `plen` for the last chunk is its actual length.

Actually, since chunk is a &[char], `chunk.len()` gives the count. Let me use that.

Let me also double-check: when the long word starts a new line, I do `lines.push(std::mem::take(&mut current))` and reset current_len = 0. Then the chunks. Good.

But wait, there's an edge case. What if current is empty and we have a long word? Then we don't push (current empty), and we start adding pieces to current. The first full chunk (i=0) gets pushed to lines. Then subsequent chunks too. Last chunk stays in current. That's correct per spec: "A word longer than width starts a new line (unless the current line is empty) and is cut into pieces of width characters, each on its own line; the last piece is a normal line that the next words can continue."

So even if current is empty, the long word's pieces go on their own lines. My code does that. Good.

Now, let me reconsider the greedy_lines test more carefully. The test expects `["a b", "c"]` for width... I assumed 4. Let me make sure. Actually the failure shows my output was `["a b c"]`. With my original buggy code and width 4, I computed `["a b", "c"]`. But the failure shows `["a b c"]`. So the width must be 5, not 4!

Wait, let me recompute with width 5 and my ORIGINAL buggy code:
- "a": current_len (word sum) = 1
- "b": cur_len=1, 1+1+1=3 <= 5, push. cur_len = 3
- "c": cur_len=3, 3+1+1=5 <= 5, push. cur_len = 5

Result: `["a b c"]`. That matches the failure's left output!

So the width is 5, and the expected `["a b", "c"]`.

Hmm, but with width 5, "a b c" = 5 chars fits, so greedy would put it on one line. But expected is two lines. So the expected behavior must be different.

Wait, let me recompute "a b c" length. a(1) + space(1) + b(1) + space(1) + c(1) = 5. So it fits in width 5.

But expected is `["a b", "c"]`. That means with width 5, "a b c" should wrap. That contradicts greedy filling where "a b" = 3 chars, adding "c" gives 3 + 1 + 1 = 5 <= 5, fits.

Hmm, unless the width is 4 and my original code had a different bug.

Wait, let me recompute with width 4 and my ORIGINAL buggy code:
- "a": cur_len = 1
- "b": cur_len=1, 1+1+1=3 <= 4, push. cur_len = 3
- "c": cur_len=3, 3+1+1=5 <= 4? No. Push. Result `["a b", "c"]`.

So with width 4, my original code gives `["a b", "c"]` which matches expected. But the failure shows `["a b c"]`. So width must be 5.

But with width 5, expected `["a b", "c"]` requires that "a b c" wraps, which my corrected code (current_len tracks rendered length) would give:
- "a": current_len = 1
- "b": 1 + 1 + 1 = 3 <= 5, push, current_len = 3
- "c": 3 + 1 + 1 = 5 <= 5, push, current_len = 5

Result: `["a b c"]`. That does NOT match expected `["a b", "c"]`!

Hmm, so there's a contradiction. Let me reconsider.

Wait, maybe I'm miscounting. Let me reconsider the test. Maybe the input isn't "a b c" or the width isn't what I think.

Actually, I don't have the test file. Let me think about what input and width would produce:
- My (buggy) output: `["a b c"]`
- Expected: `["a b", "c"]`

For expected `["a b", "c"]`, we need "a b" to fit but "a b c" to not fit. "a b" = 3 chars, "a b c" = 5 chars. So width is 4 (3 fits, 5 doesn't, and 3+1+1=5 > 4).

For my buggy output `["a b c"]`, all on one line means my buggy check said "a b c" fits. With buggy code (cur_len = word sum only):
- If width = 5: cur_len after "a b" = 3 (just word chars), then 3 + 1 + 1 = 5 <= 5, fits. Output `["a b c"]`. ✓ matches buggy output.
- If width = 4: cur_len after "a b" = 3, then 3 + 1 + 1 = 5 <= 4? No, wouldn't fit. Output `["a b", "c"]`. ✗

So with buggy code, width 5 gives `["a b c"]`. With correct code, width 5 gives `["a b c"]` too (since 5 <= 5). But expected is `["a b", "c"]`.

This is contradictory unless... the width is 4 and my buggy code somehow gave `["a b c"]`.

Wait, let me recompute buggy code with width 4 once more, very carefully.

Original code:
```rust
let cur_len: usize = current.iter().map(|w| w.chars().count()).sum();
if current.is_empty() {
    current.push(word.clone());
} else if cur_len + 1 + wlen <= width {
    current.push(word.clone());
} else {
    lines.push(std::mem::take(&mut current));
    current.push(word.clone());
}
```

- "a": current empty, push. current = ["a"]
- "b": cur_len = 1 (sum of word lengths: "a" = 1). 1 + 1 + 1 = 3 <= 4? Yes. push. current = ["a", "b"]
- "c": cur_len = 2 (sum: "a" + "b" = 2). 2 + 1 + 1 = 4 <= 4? Yes. push. current = ["a", "b", "c"]

Result: `["a b c"]`. 

AH HA! Here's the bug. `cur_len` is the SUM of word lengths, which for ["a", "b"] is 1 + 1 = 2, NOT the rendered length 3. So the check `cur_len + 1 + wlen` undercounts by the number of spaces.

So with width 4, buggy code: cur_len=2, 2+1+1=4 <= 4, fits. Output `["a b c"]`. That matches the failure's left output!

And my corrected code: current_len tracks rendered length. After "a b", current_len = 3. Then 3 + 1 + 1 = 5 <= 4? No. Push. Output `["a b", "c"]`. ✓

So the width is 4. My corrected code fixes it. 

Let me re-verify justified_lines with width 11 using corrected code (I did this above and it matched). Good.

So the bug was that `cur_len` summed only word lengths, ignoring spaces between words. The fix is to track the actual rendered length.

Let me also reconsider: is there any test where the width could be different? Let me just make sure my corrected code is robust.

Let me also reconsider the justified_lines expected output once more:
- right: `["the   quick", "brown   fox", "jumps  over", "the    lazy", "dog"]`

My corrected output:
1. ["the", "quick"] → "the   quick" ✓
2. ["brown", "fox"] → "brown   fox" ✓
3. ["jumps", "over"] → "jumps  over" ✓
4. ["the", "lazy"] → "the    lazy" ✓
5. ["dog"] → "dog" ✓

Great.

Now let me also make sure I handle the `assert!` correctly. The task says "Both functions panic if width is 0." My `assert!(width != 0, ...)` does that. Good.

Let me also reconsider: the task says lengths counted in chars. In justify, I use `w.chars().count()` for word lengths and `width` is in chars. Good. In fill, `word.chars().count()` and `chunks(width)` where width is char count. Good.

Let me finalize the code.

Actually, let me reconsider one more edge case in the long word handling. When I reset `current_len = 0` after pushing current, and then add the last piece. Let me make sure current_len is properly maintained.

```rust
if wlen > width {
    if !current.is_empty() {
        lines.push(std::mem::take(&mut current));
        current_len = 0;
    }
    let chars: Vec<char> = word.chars().collect();
    let chunks: Vec<&[char]> = chars.chunks(width).collect();
    let n = chunks.len();
    for (i, chunk) in chunks.into_iter().enumerate() {
        let piece: String = chunk.iter().collect();
        let plen = chunk.len();
        if i < n - 1 {
            lines.push(vec![piece]);
        } else {
            current.push(piece);
            current_len += plen;
        }
    }
}
```

This looks correct.

Now, one concern: what if `width` is 0? We already assert. Good.

Let me also think: what if a word is exactly `width` long? Then `wlen > width` is false, so it's treated as normal. If it's the only word on a line, it fits exactly. Good. If there's already content, it won't fit (needs +1 space), so new line. Good.

Let me write the final version.

Actually, I realize I should double check: in the original code, `let wlen = word.chars().count();` — I need this for the long word case. Let me keep it.

Let me also reconsider whether I need `assert!` to be panic with a message or just panic. The task says "panic if width is 0". `assert!` panics with a message. That's fine.

Let me finalize.

Let me write clean code:

```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");

    let paragraphs = split_paragraphs(text);

    let mut result: Vec<String> = Vec::new();
    for (i, para) in paragraphs.iter().enumerate() {
        if i > 0 {
            result.push(String::new());
        }
        let lines = fill_paragraph(para, width);
        for line in lines {
            result.push(line.join(" "));
        }
    }

    result
}

pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");

    let paragraphs = split_paragraphs(text);

    let mut result: Vec<String> = Vec::new();
    for (i, para) in paragraphs.iter().enumerate() {
        if i > 0 {
            result.push(String::new());
        }
        let lines = fill_paragraph(para, width);
        let num_lines = lines.len();
        for (j, line) in lines.iter().enumerate() {
            if j < num_lines - 1 {
                result.push(justify_line(line, width));
            } else {
                result.push(line.join(" "));
            }
        }
    }

    result
}

fn split_paragraphs(text: &str) -> Vec<Vec<String>> {
    let mut paragraphs: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut in_paragraph = false;

    for line in text.lines() {
        if line.trim().is_empty() {
            if in_paragraph {
                paragraphs.push(std::mem::take(&mut current));
                in_paragraph = false;
            }
        } else {
            for word in line.split_whitespace() {
                current.push(word.to_string());
            }
            in_paragraph = true;
        }
    }
    if in_paragraph {
        paragraphs.push(current);
    }

    paragraphs
}

fn fill_paragraph(words: &[String], width: usize) -> Vec<Vec<String>> {
    let mut lines: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut current_len: usize = 0;

    for word in words {
        let wlen = word.chars().count();

        if wlen > width {
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
                current_len = 0;
            }
            let chars: Vec<char> = word.chars().collect();
            let chunks: Vec<&[char]> = chars.chunks(width).collect();
            let n = chunks.len();
            for (i, chunk) in chunks.into_iter().enumerate() {
                let piece: String = chunk.iter().collect();
                if i < n - 1 {
                    lines.push(vec![piece]);
                } else {
                    current.push(piece);
                    current_len += chunk.len();
                }
            }
        } else if current.is_empty() {
            current.push(word.clone());
            current_len = wlen;
        } else if current_len + 1 + wlen <= width {
            current.push(word.clone());
            current_len += 1 + wlen;
        } else {
            lines.push(std::mem::take(&mut current));
            current_len = 0;
            current.push(word.clone());
            current_len = wlen;
        }
    }

    if !current.is_empty() {
        lines.push(current);
    }

    lines
}

fn justify_line(words: &[String], width: usize) -> String {
    let k = words.len();
    if k <= 1 {
        return words[0].clone();
    }

    let total_word_chars: usize = words.iter().map(|w| w.chars().count()).sum();
    let gaps = k - 1;
    let remaining = width - total_word_chars;
    let base = remaining / gaps;
    let extra = remaining % gaps;

    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            let spaces = base + if i <= extra { 1 } else { 0 };
            for _ in 0..spaces {
                result.push(' ');
            }
        }
        result.push_str(word);
    }

    result
}
```

Wait, I need to double check the `extra` calculation in justify. The wider gaps come first. For gaps indexed 0..gaps, the first `extra` gaps get +1 space.

In my loop, `i` is the word index (0..k). The gap before word `i` (for i >= 1) is gap index `i-1`. So gap index `i-1 < extra` means gap gets +1. That is, `i - 1 < extra`, i.e., `i <= extra` (since i and extra are integers, `i - 1 < extra` ⟺ `i <= extra`).

Let me verify: if extra = 2, then gaps 0 and 1 get +1. Gap index `i-1`: for i=1, gap 0; i=2, gap 1; i=3, gap 2. So i=1 and i=2 get +1. `i <= extra` → i <= 2 → i=1,2. ✓

Good.

Let me verify with a multi-gap example. Suppose width = 15, words = ["a", "bb", "ccc", "dddd"]. Word chars: 1+2+3+4 = 10. gaps = 3. remaining = 5. base = 1, extra = 2. So gaps 0,1 get 2 spaces, gap 2 gets 1 space.
- "a" + 2 spaces + "bb" + 2 spaces + "ccc" + 1 space + "dddd"
- = "a  bb  ccc dddd"
- length: 1 + 2 + 2 + 2 + 3 + 1 + 4 = 15. ✓
- wider gaps first: gaps 0,1 have 2 spaces (wider), gap 2 has 1. ✓

Good.

Now let me reconsider: is there a possibility that a justified line has width less than needed? No, because greedy ensures lines fit within width, and justification fills exactly to width. The last line is not justified. Good.

Let me also make sure the single-word line is left as-is (not padded). My code returns `words[0].clone()` for k <= 1. Good. But wait, what if a single-word line should be left-aligned only (not right-padded)? The task says "A line with a single word is left as it is." So yes, return as-is. Good.

I think the code is correct now. Let me finalize.

Actually, let me reconsider the case where `width` could be 0 and the assert. The task says both functions panic if width is 0. My assert handles that. Good.

Let me also reconsider: the task says "there are no empty strings at the start or at the end." My code only adds empty strings between paragraphs (when i > 0). Since paragraphs are non-empty (they contain at least one word), and there are no leading/trailing blank line paragraphs (split_paragraphs only pushes non-empty current), there are no leading/trailing empty strings. Good.

Let me finalize and write the file.

One more consideration: I should double-check that `chunks` handles the char counting correctly. `chars.chunks(width)` splits a `Vec<char>` into chunks of `width` chars. Each chunk is `&[char]`, and `chunk.len()` gives the number of chars. Good.

Final code is ready. Let me write it.