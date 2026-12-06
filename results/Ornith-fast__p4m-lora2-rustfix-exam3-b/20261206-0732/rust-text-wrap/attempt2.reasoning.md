The test failure shows:
- left: `["aa b c", "d e"]`
- right: `["aa  b c", "d e"]`

So the expected result is `"aa  b c"` (with two spaces between "aa" and "b"), but my code produced `"aa b c"` (with one space).

Let me analyze. The line is "aa b c" with width... let me figure out. The line has words "aa", "b", "c". 

Let me compute: word_len_sum = 2 + 1 + 1 = 4. gaps = 2. extra = width - 4 - 2 = width - 6.

For the result to be "aa  b c", we need the gap between "aa" and "b" to be 2 spaces, and between "b" and "c" to be 1 space.

So total spaces = 2 + 1 = 3. That means extra = 3, so width - 6 = 3, width = 9? Wait, extra is the number of extra spaces beyond the single space per gap. So total spaces = gaps + extra = 2 + extra. If total spaces = 3, then extra = 1.

So base = extra / gaps = 1 / 2 = 0. remainder = 1 % 2 = 1.

So the first gap gets base + 1 + (1 if i < remainder) = 0 + 1 + 1 = 2 spaces. The second gap gets base + 1 + 0 = 1 space. Total = 3 spaces. That matches "aa  b c".

But my code produced "aa b c" with 1 space between each. That means extra was computed as 0. So width - 6 = 0, width = 6? Then extra = 0, base = 0, remainder = 0. All gaps get 1 space. That gives "aa b c".

Hmm, so the test expects width such that extra = 1. Let me think about what the actual test is.

The test is `justified_lines`. Let me look at the test file reference: `tests/text_wrap.rs:50:5`.

The expected right is `["aa  b c", "d e"]`. So the line "aa b c" gets justified to "aa  b c".

Wait, but the input line must be "aa b c" (from wrap). Let me think about what width produces this.

Actually, let me reconsider. The line before justification is "aa b c". For this to be a single line in wrap, we need... Let me think. Words "aa", "b", "c". 

If width is such that "aa b c" fits but "aa b c X" doesn't.

Actually the key question: what width is being used? The test probably uses a specific width. Let me think about the expected output "aa  b c" which has 8 characters. So width is probably 8.

With width = 8: word_len_sum = 4, gaps = 2, extra = 8 - 4 - 2 = 2. base = 2/2 = 1, remainder = 0. So each gap gets base + 1 = 2 spaces. That gives "aa  b  c" (10 chars). That's not right either.

Hmm, let me reconsider. Expected "aa  b c" is 8 chars: a-a-space-space-b-space-c = 8. So total spaces = 3.

extra = total spaces - gaps = 3 - 2 = 1. So width - word_len_sum - gaps = 1, width - 4 - 2 = 1, width = 7.

With width = 7: extra = 1, base = 0, remainder = 1. First gap: 0 + 1 + 1 = 2 spaces. Second gap: 0 + 1 + 0 = 1 space. Total = 3 spaces. Result "aa  b c". 

So width = 7.

But my code produced "aa b c" which means extra = 0, width = 6.

Wait, that doesn't make sense. If width = 7, my code should compute extra = 7 - 4 - 2 = 1 correctly. Unless... the issue is something else.

Wait, let me re-read. The left is my output "aa b c", right is expected "aa  b c". 

Hmm, so my code produced "aa b c". Let me check my justify_line logic again.

```rust
fn justify_line(line: &str, width: usize) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() <= 1 {
        return line.to_string();
    }

    let n = words.len();
    let gaps = n - 1;
    let word_len_sum: usize = words.iter().map(|w| w.chars().count()).sum();
    let extra = width - word_len_sum - gaps;
    let base = extra / gaps;
    let remainder = extra % gaps;

    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            let spaces = base + 1 + if i < remainder { 1 } else { 0 };
            for _ in 0..spaces {
                result.push(' ');
            }
        }
        result.push_str(word);
    }
    result
}
```

This looks correct. If width = 7, extra = 1, base = 0, remainder = 1. For i=1 (word "b"): spaces = 0 + 1 + (1 < 1 ? 1 : 0) = 1 + 0 = 1. Wait, i < remainder means 1 < 1 which is false. So spaces = 1. For i=2 (word "c"): spaces = 0 + 1 + (2 < 1 ? ...) = 1.

Wait, that's wrong! The remainder check should be `i <= remainder` or `i < remainder`?

Let me think. We have `remainder` extra spaces to distribute. The first `remainder` gaps should get an extra space. The gaps are indexed 1 to n-1 (since i starts at 0 for the first word, gaps are between words at indices i-1 and i, for i from 1 to n-1).

So gap i (for i from 1 to n-1) should get extra space if i <= remainder.

Wait, let me reconsider. remainder = 1. We want the first 1 gap to get an extra space. The gaps are: gap between word 0 and word 1 (that's i=1), gap between word 1 and word 2 (that's i=2).

So gap at i=1 should get extra, gap at i=2 should not.

With condition `i < remainder`: i=1 < 1 is false. Wrong!
With condition `i <= remainder`: i=1 <= 1 is true. Correct!

So the bug is `i < remainder` should be `i <= remainder`.

Wait, but let me double check. remainder = extra % gaps. The number of gaps that get an extra space is `remainder`. The gaps are at positions i = 1, 2, ..., n-1. We want the first `remainder` of them (i.e., i = 1, 2, ..., remainder) to get the extra space.

So the condition should be `i <= remainder`.

Let me verify with a classic example. "this is a test" justified. Actually let me just fix the condition.

Actually wait, let me reconsider the standard algorithm. The typical approach:

```
for i in 0..n-1 {
    // gap i is between word i and word i+1
    base = extra / gaps
    extra_space = 1 if i < remainder else 0
    spaces = base + 1 + extra_space
}
```

Here gaps are indexed 0 to n-2 (between word i and word i+1). remainder gaps get extra space, the first `remainder` of them (i = 0 to remainder-1).

In my code, I iterate over words with index i (0 to n-1), and the gap before word i is at position i-1 in the 0-indexed gap scheme. So gap index = i - 1.

The condition for extra space: gap index < remainder, i.e., i - 1 < remainder, i.e., i < remainder + 1, i.e., i <= remainder.

So yes, `i <= remainder` is correct in my 1-indexed word loop.

Let me verify: remainder = 1. i=1: 1 <= 1 true (extra space). i=2: 2 <= 1 false. Correct.

So the fix is to change `if i < remainder` to `if i <= remainder`.

Let me double-check with another example to be sure. Suppose extra = 3, gaps = 2 (n=3 words). base = 1, remainder = 1. We want total extra spaces = 3, distributed as... first gap gets base+1+extra, second gets base+1. Total = (1+1+1) + (1+1) = 3 + 2 = 5 spaces. Wait that's total spaces = 5. extra = total - gaps = 5 - 2 = 3. Correct.

With condition i <= remainder: i=1: 1 <= 1 true, spaces = 1+1+1 = 3. i=2: 2 <= 1 false, spaces = 1+1 = 2. Total 5. Correct.

With condition i < remainder: i=1: 1 < 1 false, spaces = 2. i=2: 2 < 1 false, spaces = 2. Total 4. extra = 2. Wrong.

So indeed the fix is `i <= remainder`.

Let me update the code.

Actually, let me reconsider whether there might be other issues. The test that failed is only `justified_lines`. All others passed. So the wrap logic is fine, just the justify spacing is off.

Let me make the fix.