The error is clear. In the code:

```rust
if i + width >= chars.len() {
    current.push(piece);
    current_len += piece.chars().count();
    break;
}
```

`piece` is moved into `current.push(piece)`, then borrowed again. I need to compute the count before moving, or reorder.

Let me fix by computing the count first:

```rust
if i + width >= chars.len() {
    current_len += piece.chars().count();
    current.push(piece);
    break;
}
```

That fixes the borrow issue.

The warning about `current_len = 0;` being unused is just a warning, but I can clean it up. Actually, after `current.clear(); current_len = 0;`, then `current.push(word.to_string()); current_len = word_len;`. The `current_len = 0` is overwritten. I can just remove that line since I set current_len = word_len right after. But wait, in the else branch:

```rust
} else {
    lines.push(current.join(" "));
    current.clear();
    current_len = 0;
    current.push(word.to_string());
    current_len = word_len;
}
```

The `current_len = 0` is redundant since we set it to word_len. But actually it doesn't hurt. Let me just remove it to clean up the warning. Actually, I could just remove the `current_len = 0;` line. But to be safe and clean, let me restructure.

Actually, let me just fix the borrow issue and remove the redundant assignment.

Let me rewrite the wrap_words function more cleanly. Actually, let me keep it simple and just fix the two issues.

Let me reconsider the whole wrap_words logic to make sure it's correct.

The rules:
- Lines are filled greedily: a word goes on the current line if the line stays within `width` with one space before the word, otherwise it starts a new line.
- A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width` characters, each on its own line; the last piece is a normal line that the next words can continue.

Let me trace through my logic:

For each word:
- word_len = word.chars().count()
- if word_len > width:
  - if current is not empty, push current line, clear
  - cut word into pieces of width
  - for each piece except last: push as its own line
  - last piece: add to current (so next words can continue)
- else if current is empty:
  - push word to current
- else:
  - if word fits (word_len + 1 + current_len <= width): add to current
  - else: push current, start new with word

Wait, there's a subtle issue. When word_len > width and current is empty, we cut the word into pieces. The last piece goes to current. But what if the last piece is exactly width? Then current has a full line. That's fine.

Actually wait, let me reconsider. When we cut a word longer than width into pieces of width, each piece (except possibly the last) goes on its own line. The last piece is a "normal line that the next words can continue."

So if word = "abcdefghij" (10 chars), width = 3:
- pieces: "abc", "def", "ghi", "j"
- "abc", "def", "ghi" go on their own lines
- "j" goes on current, next words can continue

That seems right.

But what if word = "abcdefghij" (10 chars), width = 5:
- pieces: "abcde", "fghij"
- "abcde" goes on its own line
- "fghij" goes on current

Hmm, but "fghij" is exactly width. Should next words continue on it? The rule says "the last piece is a normal line that the next words can continue." So yes.

But wait, if the last piece is exactly width, then a next word can't be added (it would overflow). But that's handled by the greedy logic - it would start a new line.

Actually, let me reconsider. Is there an issue where the last piece equals width and we should treat it as a full line? The rule says the last piece is a normal line that next words can continue. So we just add it to current. If a next word doesn't fit, it starts a new line. Fine.

Let me also double check: what about a word exactly equal to width? word_len == width, not > width. So it goes to the else branch. If current is empty, it's added. If current has content, word_len + 1 + current_len would be > width (since word_len = width), so it starts a new line. Good.

Now let me reconsider the case where word_len > width and current is empty. We cut into pieces. The first pieces go to lines directly, last piece goes to current. Good.

But there's a subtle issue: what if current is not empty when we hit a long word? We push current and clear, then cut. Good.

Let me verify the greedy fill logic once more with a standard example.

text = "this is a test", width = 5
words = ["this", "is", "a", "test"]
- "this": current empty, push. current = ["this"], len = 4
- "is": word_len = 2, 2 + 1 + 4 = 7 > 5, so push "this", new current = ["is"], len = 2
- "a": word_len = 1, 1 + 1 + 2 = 4 <= 5, push. current = ["is", "a"], len = 4
- "test": word_len = 4, 4 + 1 + 4 = 9 > 5, push "is a", new current = ["test"], len = 4
- end: push "test"
- lines = ["this", "is a", "test"]

That's correct greedy wrapping.

Now let me fix the code. The main fix is the borrow issue.

Let me also handle the warning by removing the redundant `current_len = 0;`.

Actually, let me reconsider - in the else branch:
```rust
} else {
    lines.push(current.join(" "));
    current.clear();
    current_len = 0;
    current.push(word.to_string());
    current_len = word_len;
}
```

The `current_len = 0;` is redundant. I'll remove it.

Let me write the final version.

Actually, let me reconsider whether I should simplify. Let me just make the minimal fixes.

Fix 1: In the long word handling, compute count before move:
```rust
if i + width >= chars.len() {
    current_len += piece.chars().count();
    current.push(piece);
    break;
}
```

Fix 2: Remove redundant `current_len = 0;`.

Let me write the complete file.