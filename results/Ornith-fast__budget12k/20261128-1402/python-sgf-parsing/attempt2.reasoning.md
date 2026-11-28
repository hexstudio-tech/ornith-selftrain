Let me analyze the two failing tests.

**Test 1: `test_within_property_values_newlines_remain_as_newlines`**

```python
input_string = "(;A[hello\n\nworld])"
expected = SgfTree(properties={"A": ["hello\n\nworld"]})
```

So `hello\n\nworld` — newlines that are NOT preceded by a backslash should remain as newlines.

In my current code, in the `else` branch (character is not a backslash), I do:
```python
else:
    if c.isspace():
        chars.append(' ')
    else:
        chars.append(c)
    pos += 1
```

This converts ALL whitespace including newlines to spaces. But the spec says:
- Newlines are removed if they come immediately after a `\`, otherwise they remain as newlines.
- All whitespace characters other than newline are converted to spaces.

So newlines NOT preceded by backslash should remain as newlines. My code converts them to spaces. That's the bug.

I need to handle: if the character is a newline (`\n`), keep it as-is (don't convert to space). Only convert other whitespace (like tab, space, etc.) to spaces.

Let me fix:
```python
else:
    if c == '\n':
        chars.append(c)
    elif c.isspace():
        chars.append(' ')
    else:
        chars.append(c)
    pos += 1
```

**Test 2: `test_mixing_various_kinds_of_whitespace_and_escaped_characters_in_property_value`**

```python
input_string = "(;A[\\]b\nc\\\nd\t\te\\\\ \\\n\\]])"
expected = SgfTree(properties={"A": ["]b\ncd  e\\ ]"]})
```

Let me decode the input string. The Python literal is `"(;A[\\]b\nc\\\nd\t\te\\\\ \\\n\\]])"`.

Let me decode character by character:
- `(` 
- `;`
- `A`
- `[`
- `\\` → single backslash `\`
- `]`
- `b`
- `\n` → newline
- `c`
- `\\` → single backslash `\`
- `n`
- `\\` → single backslash `\`
- `d`
- `\t` → tab
- `\t` → tab
- `e`
- `\\` → single backslash `\`
- `\\` → single backslash `\`
- ` ` (space)
- ` ` (space)
- `\\` → single backslash `\`
- `\n` → newline
- `\\` → single backslash `\`
- `]`
- `]`
- `)`

Wait, let me be careful. Let me re-decode the raw literal string.

`"(;A[\\]b\nc\\\nd\t\te\\\\ \\\n\\]])"`

Let me go through the raw characters (as they appear in the source):
`(` `;` `A` `[` `\` `\` `]` `b` `\` `n` `c` `\` `\` `\` `\` `n` `\` `d` `\` `t` `\` `t` `e` `\` `\` `\` `\` ` ` `\` `\` `\` `n` `\` `\` `]` `]` `)`

Now Python interprets these escape sequences:
- `(` → `(`
- `;` → `;`
- `A` → `A`
- `[` → `[`
- `\\` → `\`
- `]` → `]`
- `b` → `b`
- `\n` → newline
- `c` → `c`
- `\\` → `\`
- `n` → `n`
- `\\` → `\`
- `d` → `d`
- `\t` → tab
- `\t` → tab
- `e` → `e`
- `\\` → `\`
- `\\` → `\`
- ` ` → space
- ` ` → space
- `\\` → `\`
- `\n` → newline
- `\\` → `\`
- `]` → `]`
- `]` → `]`
- `)` → `)`

So the actual input string (after Python parsing) is:
`(;A[\]b\n c\n...`

Wait let me reconstruct it properly. The actual string content:
`(` `;` `A` `[` `\` `]` `b` `\n` `c` `\` `n` `\` `d` `\t` `\t` `e` `\` `\` ` ` ` ` `\` `\n` `\` `]` `]` `)`

So the value part inside brackets is:
`\]b\n c\n...`

Let me write it out:
`[` then the content is: `\` `]` `b` `\n` `c` `\` `n` `\` `d` `\t` `\t` `e` `\` `\` ` ` ` ` `\` `\n` `\` `]` then `]`

So the content between `[` and `]` is:
`\]b\nc\nd\t\te\\ \\\n\]`

Wait, let me redo. After `[`:
- `\` (single backslash, from `\\`)
- `]` 
- `b`
- newline (from `\n`)
- `c`
- `\` (single backslash, from `\\`)
- `n`
- `\` (single backslash, from `\\`)
- `d`
- tab (from `\t`)
- tab (from `\t`)
- `e`
- `\` (single backslash, from `\\`)
- `\` (single backslash, from `\\`)
- ` ` (space)
- ` ` (space)
- `\` (single backslash, from `\\`)
- newline (from `\n`)
- `\` (single backslash, from `\\`)
- `]` (closing bracket)

So the value content is:
`\` `]` `b` `\n` `c` `\` `n` `\` `d` `\t` `\t` `e` `\` `\` ` ` ` ` `\` `\n` `\` `]`

Now let me parse this according to SGF rules to get the expected value `]b\ncd  e\ ]`.

Expected value: `]b\ncd  e\ ]`

Let me parse:
- `\` followed by `]`: `]` is non-whitespace, so inserted as-is → `]`
- `b` → `b`
- newline (not preceded by backslash) → newline `\n`
- `c` → `c`
- `\` followed by `n`: `n` is non-whitespace → inserted as-is → `n`
- `\` followed by `d`: `d` is non-whitespace → inserted as-is → `d`
- tab: whitespace other than newline → space
- tab: whitespace other than newline → space
- `e` → `e`
- `\` followed by `\`: second `\` is non-whitespace → inserted as-is → `\`
- ` ` (space): whitespace other than newline → space
- ` ` (space): whitespace other than newline → space
- `\` followed by newline: newline after backslash → removed
- `\` followed by `]`: `]` is non-whitespace → inserted as-is → `]`
- `]`: closing bracket → end

So the value is: `]` + `b` + `\n` + `c` + `n` + `d` + ` ` + ` ` + `e` + `\` + ` ` + ` ` + `` + `]`

= `]b\ncd  e\ ]`

Yes! That matches the expected value `]b\ncd  e\ ]`.

Now let me trace through my code to see what's wrong.

My `_parse_value` function:

```python
def _parse_value(s, pos):
    if pos >= len(s) or s[pos] != '[':
        raise ValueError("properties without delimiter")

    pos += 1  # skip '['

    chars = []
    while pos < len(s):
        c = s[pos]
        if c == ']':
            pos += 1
            break
        if c == '\\':
            pos += 1
            if pos >= len(s):
                raise ValueError("properties without delimiter")
            nxt = s[pos]
            if nxt == '\n':
                # newline immediately after backslash is removed
                pos += 1
            elif nxt.isspace():
                # other whitespace becomes a space
                chars.append(' ')
                pos += 1
            else:
                # any other character is inserted as-is
                chars.append(nxt)
                pos += 1
        else:
            if c.isspace():
                chars.append(' ')
            else:
                chars.append(c)
            pos += 1
    else:
        # ran off the end without a closing bracket
        raise ValueError("properties without delimiter")

    return ''.join(chars), pos
```

The issue is in the `else` branch: `if c.isspace()`. This includes newline. So a newline not preceded by backslash would be converted to a space. But it should remain a newline.

So the fix is to check for newline specifically:

```python
else:
    if c == '\n':
        chars.append(c)
    elif c.isspace():
        chars.append(' ')
    else:
        chars.append(c)
    pos += 1
```

Let me verify with test 2.

Test 2: `input_string = "(;A[hello\n\nworld])"`

After Python parsing: `(;A[hello<newline><newline>world])`

Value content: `hello<newline><newline>world`

Parse:
- `h`, `e`, `l`, `l`, `o` → `hello`
- newline (not preceded by backslash): with fix, append `\n`
- newline (not preceded by backslash): append `\n`
- `w`, `o`, `r`, `l`, `d` → `world`

Result: `hello\n\nworld` ✓

Now let me trace test 1 again with the fix.

Value content: `\` `]` `b` `\n` `c` `\` `n` `\` `d` `\t` `\t` `e` `\` `\` ` ` ` ` `\` `\n` `\` `]`

- `\`: backslash. pos += 1. nxt = `]`. Not newline, not space. Append `]`. pos += 1.
- `]`: Hmm wait, after processing the backslash, we're now at `]` (the one after backslash). Actually wait, let me re-trace.

The content after `[`:
Position 0: `\`
Position 1: `]`
Position 2: `b`
Position 3: `\n` (newline)
Position 4: `c`
Position 5: `\`
Position 6: `n`
Position 7: `\`
Position 8: `d`
Position 9: `\t` (tab)
Position 10: `\t` (tab)
Position 11: `e`
Position 12: `\`
Position 13: `\`
Position 14: ` ` (space)
Position 15: ` ` (space)
Position 16: `\`
Position 17: `\n` (newline)
Position 18: `\`
Position 19: `]`
Position 20: `]` (closing)

Wait, I need to recount. Let me re-derive the actual string.

The Python source literal: `"(;A[\\]b\nc\\\nd\t\te\\\\ \\\n\\]])"`

Let me carefully decode each escape:
- `(` → `(`
- `;` → `;`
- `A` → `A`
- `[` → `[`
- `\\` → `\`
- `]` → `]`
- `b` → `b`
- `\n` → `\n` (newline)
- `c` → `c`
- `\\` → `\`
- `n` → `n`
- `\\` → `\`
- `d` → `d`
- `\t` → `\t` (tab)
- `\t` → `\t` (tab)
- `e` → `e`
- `\\` → `\`
- `\\` → `\`
- ` ` → ` ` (space)
- ` ` → ` ` (space)
- `\\` → `\`
- `\n` → `\n` (newline)
- `\\` → `\`
- `]` → `]`
- `]` → `]`
- `)` → `)`

So the actual string is:
`(;A[` + `\` + `]b` + `\n` + `c` + `\` + `nd` + `\t` + `\t` + `e` + `\` + `\` + `  ` + `\` + `\n` + `\` + `]]` + `)`

Let me write it as a sequence of characters:
`(`, `;`, `A`, `[`, `\`, `]`, `b`, `\n`, `c`, `\`, `n`, `\`, `d`, `\t`, `\t`, `e`, `\`, `\`, ` `, ` `, `\`, `\n`, `\`, `]`, `]`, `)`

So the value content (between `[` and closing `]`) is:
`\`, `]`, `b`, `\n`, `c`, `\`, `n`, `\`, `d`, `\t`, `\t`, `e`, `\`, `\`, ` `, ` `, `\`, `\n`, `\`, `]`

That's 20 characters (indices 4-23, with `[` at index 3).

Wait, let me index the full string:
- 0: `(`
- 1: `;`
- 2: `A`
- 3: `[`
- 4: `\`
- 5: `]`
- 6: `b`
- 7: `\n`
- 8: `c`
- 9: `\`
- 10: `n`
- 11: `\`
- 12: `d`
- 13: `\t`
- 14: `\t`
- 15: `e`
- 16: `\`
- 17: `\`
- 18: ` `
- 19: ` `
- 20: `\`
- 21: `\n`
- 22: `\`
- 23: `]`
- 24: `]`
- 25: `)`

So value content is indices 4-23 (with `]` at index 23 being the closing bracket, and index 24 being... wait).

Hmm, there are two `]` at the end. Let me think. The SGF value is enclosed in `[` and `]`. The closing `]` should be the first `]` that's not escaped.

At index 22, we have `\`, then index 23 is `]`. So `\]` is an escaped `]`, which means the `]` at index 23 is part of the value, not the closing bracket. Then index 24 is the actual closing `]`.

Let me re-trace my parsing:

Start at index 3 (`[`), pos becomes 4.

Index 4: `\`. Backslash. pos → 5. nxt = s[5] = `]`. Not newline, not space. Append `]`. pos → 6.
Index 6: `b`. Not `]`, not `\`. Not space. Append `b`. pos → 7.
Index 7: `\n`. Not `]`, not `\`. With fix: `c == '\n'` → append `\n`. pos → 8.
Index 8: `c`. Append `c`. pos → 9.
Index 9: `\`. Backslash. pos → 10. nxt = s[10] = `n`. Not space. Append `n`. pos → 11.
Index 11: `\`. Backslash. pos → 12. nxt = s[12] = `d`. Not space. Append `d`. pos → 13.
Index 13: `\t`. Not `]`, not `\`. `c.isspace()` → append ` `. pos → 14.
Index 14: `\t`. Not `]`, not `\`. `c.isspace()` → append ` `. pos → 15.
Index 15: `e`. Append `e`. pos → 16.
Index 16: `\`. Backslash. pos → 17. nxt = s[17] = `\`. Not newline, not space (backslash is not space). Append `\`. pos → 18.
Index 18: ` `. Not `]`, not `\`. `c.isspace()` → append ` `. pos → 19.
Index 19: ` `. Not `]`, not `\`. `c.isspace()` → append ` `. pos → 20.
Index 20: `\`. Backslash. pos → 21. nxt = s[21] = `\n`. Is newline. Remove it. pos → 22.
Index 22: `\`. Backslash. pos → 23. nxt = s[23] = `]`. Not newline, not space. Append `]`. pos → 24.
Index 24: `]`. Closing bracket. pos → 25. Break.

Result chars: `]` + `b` + `\n` + `c` + `n` + `d` + ` ` + ` ` + `e` + `\` + ` ` + ` ` + `]`

= `]b\ncd  e\ ]`

Wait, let me concatenate: `]`, `b`, `\n`, `c`, `n`, `d`, ` `, ` `, `e`, `\`, ` `, ` `, `]`

= `]b` + `\n` + `cd` + `  ` + `e` + `\` + `  ` + `]`

= `]b\ncd  e\ ]`

Expected: `]b\ncd  e\ ]` ✓

So the fix is just to handle newline specially in the `else` branch.

Let me also double check the `\` followed by `\` case. In SGF, `\` followed by `\` — the second `\` is a non-whitespace character, so it's inserted as-is. So `\` `\` → `\`. Yes, my code does that (nxt = `\`, not space, append `\`). Good.

Now let me also reconsider the escape handling. The spec says:
- Any non-whitespace character after `\` is inserted as-is.
- Any whitespace character after `\` follows the above rules (newline removed, others → space).

Wait, let me re-read:
- Newlines are removed if they come immediately after a `\`, otherwise they remain as newlines.
- All whitespace characters other than newline are converted to spaces.
- `\` is the escape character.
  Any non-whitespace character after `\` is inserted as-is.
  Any whitespace character after `\` follows the above rules.

So after `\`:
- If next is newline → removed
- If next is other whitespace → space
- If next is non-whitespace → as-is

My code handles this correctly.

Now, one thing to double-check: what about a backslash followed by a backslash? The second backslash is non-whitespace, so it's inserted as-is. Good.

Let me finalize the fix. I just need to modify the `else` branch in `_parse_value`:

```python
else:
    if c == '\n':
        chars.append(c)
    elif c.isspace():
        chars.append(' ')
    else:
        chars.append(c)
    pos += 1
```

Let me write the complete file.

Actually, let me reconsider whether there could be any other issue. The tests that failed are only these two, both related to newline handling. So the fix should be sufficient.

Let me write the complete file with the fix.