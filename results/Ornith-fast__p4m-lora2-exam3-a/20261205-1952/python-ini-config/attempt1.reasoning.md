Let me analyze this task carefully.

I need to implement `parse(text) -> dict[str, dict[str, str]]` in `ini_config.py`.

Let me break down the requirements:

## Parsing

### Lines
- `[name]` starts a section; the name is the text between the brackets with spaces around it removed. A line starting with `[` without a closing `]` at its end is the error `unclosed section header`.
- `key = value` sets a key in the current section. The key is the text before the first `=`, the value the text after it, both with spaces around them removed. Keys are case-insensitive and stored in lower case; section names keep their case.
- Keys before the first section belong to the section `DEFAULT`, which is in the result only if it has keys.
- A line whose first non-space character is `;` or `#` is a comment. Empty lines are ignored.
- A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value: its text, with spaces around it removed, is added to the value after a `\n`. Anywhere else, such a line is read as a normal line.
- Any other line without `=` is the error `missing '='`.
- A section listed twice is the error `duplicate section: NAME`; a key set twice in the same section is `duplicate key: KEY` (with the key in lower case).

### References
After reading, values are expanded: `${key}` is replaced by the value of a key of the same section, `${section:key}` by a key of another section, and `$$` by `$`. A `$` followed by anything else is kept as it is. Keys are looked up in lower case; if a key is not in the section, it is looked up in `DEFAULT`. Referenced values are expanded too.

Errors while expanding: `unknown reference: ${...}` (the reference as written) and `reference cycle`. Keys are expanded in file order and references from left to right, depth first. The line of an unknown reference is the line of the key whose value contains it; the line of a cycle is the line of the key that is reached a second time.

### Errors
All errors raise `ConfigError`, with attributes `line` (from 1) and `reason`, and `str(error)` is `line N: reason`. When the file has several errors, the first line with an error is reported; the reading errors come before the expanding ones.

Let me think about the structure.

First, I'll parse the file into sections. I need to track:
- The order of sections (file order)
- The order of keys within each section (file order)
- The value of each key (possibly with continuations)
- The line number of each key

Let me think about the data structure. I'll use:
- `sections`: an ordered dict of section name -> dict of key -> value
- `key_lines`: mapping of (section, key) -> line number
- `section_order`: list of section names in order

Wait, but for references, I need to expand in file order. Let me think.

Let me parse line by line.

```python
def parse(text):
    lines = text.split('\n')
    # ...
```

Wait, I need to be careful about line endings. Let me use `splitlines()` or `split('\n')`. Actually, `splitlines()` handles `\r\n` etc. But the task says values are joined with `\n`. Let me think about whether to use `splitlines` or `split('\n')`.

Hmm, the continuation lines are joined with `\n`. If the input has `\r\n`, then using `splitlines` would strip the `\r`. Let me use `split('\n')` to be safe, but then `\r` would remain. Actually, let me think about what's most likely expected.

Let me use `split('\n')` and handle `\r` if needed. Actually, let me just use `splitlines()` for simplicity, but that might cause issues with `\r`. Let me think...

Actually, the safest is probably to split on `\n` and strip trailing `\r`. But let me not overthink. Let me use `splitlines()`.

Hmm, wait. Let me reconsider. The continuation value is added "after a `\n`". So if I have:

```
key = value
    continued
```

The value becomes `value\ncontinued`.

Let me think about the parsing algorithm.

State:
- `current_section`: the current section name (starts as None, meaning DEFAULT)
- `sections`: ordered dict
- `key_lines`: dict mapping (section, key) -> line
- `key_order`: to track order of keys within a section

Let me track line numbers. Lines are 1-indexed.

Let me write the parser:

```python
def parse(text):
    lines = text.split('\n')
    
    sections = {}  # name -> dict[key -> value]
    section_order = []
    key_lines = {}  # (section, key) -> line
    
    current_section = None
    last_was_key = False  # whether the previous line was a key line (for continuation)
    
    for i, raw_line in enumerate(lines):
        line_no = i + 1
        line = raw_line
        
        # Check for continuation: starts with space or tab, and comes right after a key line
        if (line.startswith(' ') or line.startswith('\t')) and last_was_key:
            # continuation
            value = line.strip()
            # add to current section's current key
            # which key? The most recent key in current_section
            ...
            last_was_key = True  # continues count as key line? 
            continue
```

Wait, the continuation rule: "A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value". So after a continuation line, another continuation line also continues. So `last_was_key` should remain True after a continuation.

But wait, "Anywhere else, such a line is read as a normal line." So if a continuation line doesn't follow a key line or another continuation line, it's read normally. A normal line that starts with space/tab... would it be a missing '=' error? Let me think.

Actually, let me re-read: "A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value: its text, with spaces around it removed, is added to the value after a `\n`. Anywhere else, such a line is read as a normal line."

So a line starting with space/tab:
- If it comes right after a key line (or another continuation line): it's a continuation.
- Otherwise: it's read as a normal line.

A normal line starting with space/tab: it would need to be a key=value, comment, section, or else missing '='. Hmm, but a line starting with space that's not a continuation... Let me think about what "read as a normal line" means. It means we process it through the normal line processing (check for comment, section, key=value, etc.).

Wait, but actually, let me reconsider. Let me re-read the order of checks.

Let me think about the processing order for a line:
1. Is it a continuation? (starts with space/tab AND previous line was a key/continuation)
2. Is it a comment? (first non-space char is `;` or `#`)
3. Is it empty? (empty lines ignored)
4. Is it a section header? (starts with `[`... but wait, a section header starts with `[`, which is not a space)
5. Does it have `=`? If yes, key=value. If no, missing '='.

Hmm, let me reconsider the order. Let me think about what "Empty lines are ignored" means. An empty line is a line with no characters? Or a line with only whitespace? Let me assume empty means literally empty (length 0). Actually, "Empty lines are ignored" - I'll interpret as lines that are empty (possibly after stripping? or truly empty?).

Hmm, let me think. A line with only spaces - is it empty? Let me consider. If a line is "   " (only spaces), first non-space character... there is none. So it's not a comment. Is it empty? Ambiguous.

Let me think about the continuation logic more carefully. The continuation only applies if the previous line was a key line. After an empty line, `last_was_key` would be reset. So a line starting with space after an empty line would be read as normal.

Let me reconsider. Let me define `last_was_key` as True only when we've just processed a key line or a continuation line. When we process any other line (comment, section, empty, missing '='), we reset it to False.

Actually wait, but the continuation line itself: after processing it, does it count as "a key line" for the next line? The task says "comes right after a key line (or after another such line)". "another such line" = another continuation line. So yes, after a continuation, the next continuation-capable line continues.

So `last_was_key` stays True after a continuation.

Let me now think about which key a continuation applies to. It applies to the most recently set key in the current section. So I need to track the "current key".

Let me track `current_key` = the key of the most recent key line in the current section.

Let me restructure:

```python
def parse(text):
    lines = text.split('\n')
    
    sections = {}  # name -> dict[key -> value]
    section_order = []
    key_lines = {}  # (section, key) -> line
    
    current_section = None
    last_was_key = False
    current_key = None  # the key being continued
    
    for i, raw_line in enumerate(lines):
        line_no = i + 1
        line = raw_line
        
        # Check for continuation
        if (line.startswith(' ') or line.startswith('\t')) and last_was_key:
            value_part = line.strip()
            # append to current_key's value
            sections[current_section][current_key] += '\n' + value_part
            last_was_key = True
            continue
        
        # Reset last_was_key for non-continuation
        last_was_key = False
        
        # Empty line?
        if line == '':
            continue
        
        # Comment?
        stripped = line.lstrip()
        if stripped[:1] in (';', '#'):
            continue
        
        # Section header?
        if line.startswith('['):
            # find closing ]
            if not line.endswith(']'):
                raise ConfigError(line_no, 'unclosed section header')
            name = line[1:-1].strip()
            if name in sections:
                raise ConfigError(line_no, f'duplicate section: {name}')
            sections[name] = {}
            section_order.append(name)
            current_section = name
            current_key = None
            continue
        
        # key = value?
        if '=' in line:
            key, value = line.split('=', 1)
            key = key.strip()
            value = value.strip()
            sec = current_section if current_section is not None else 'DEFAULT'
            if key in sections[sec]:
                raise ConfigError(line_no, f'duplicate key: {key}')
            sections[sec][key] = value
            key_lines[(sec, key)] = line_no
            current_key = key
            last_was_key = True
            continue
        
        # missing '='
        raise ConfigError(line_no, "missing '='")
```

Wait, there's an issue with the section header check. The task says "A line starting with `[` without a closing `]` at its end is the error `unclosed section header`." So I check `line.startswith('[')` and `not line.endswith(']')`.

But what about a line like `[name]`? That has closing `]`. Good.

What about a line like `[name` (no closing)? Error. Good.

But wait, what if the line is `[name] extra`? It ends with `a`, not `]`. So it would be "unclosed section header". Hmm, but actually it does have a closing bracket. Let me re-read: "A line starting with `[` without a closing `]` at its end". So the closing `]` must be at the end. So `[name] extra` would be an error. OK.

Hmm, but actually, is that right? Let me reconsider. Maybe I should find the last `]`? No, the task explicitly says "without a closing `]` at its end". So `endswith(']')` is the check.

Now, there's a subtlety. What if a line starts with `[` but is actually meant to be a key=value? Like `[key] = value`? Hmm. `[key] = value` starts with `[`, so it's treated as a section header. It ends with `e`, not `]`, so "unclosed section header". That seems odd but follows the rules.

Actually wait, let me reconsider the order of checks. Should section detection come before or after key=value detection? The task lists them in this order:
- `[name]` section
- `key = value`
- comment
- empty
- continuation
- missing '='

But logically, I think the order should be:
1. Continuation (special case)
2. Comment
3. Empty
4. Section
5. Key=value
6. Missing '='

Hmm, but actually the order between these matters for edge cases. Let me think.

A line starting with `[` - is it a section or could it be key=value? If it has `=`, like `[a=b]`... hmm. Let me think about `[a] = b`. This starts with `[`. If I check section first: it doesn't end with `]`, so unclosed section header error. If I check key=value first: it has `=`, so key=`[a] `, value=` b`, stripped: key=`[a]`, value=`b`. 

Which is correct? The task says section headers start with `[`. I think section detection should come first for lines starting with `[`. But actually, let me reconsider.

Hmm, the task description order is:
1. `[name]` starts a section
2. `key = value`
...

So section is listed first. But I think for a line starting with `[`, we should treat it as a section header attempt. Let me go with section detection first (for lines starting with `[`).

Actually, wait. Let me reconsider. What if the line is `[section]`? It starts with `[`, ends with `]`. Section. Good.

What if the line is `key = value`? Doesn't start with `[`. Key=value. Good.

I think checking section first (when line starts with `[`) is fine.

But there's a subtle issue: what if a line starts with `[` but there's no `]`? Then it's unclosed section header. But what if it also would be a valid key=value? Like `[a = b`? Starts with `[`, doesn't end with `]`, so unclosed section header. I think that's the intended behavior.

Let me reconsider whether section check should come before or after the continuation check. A continuation line starts with space/tab. A section header starts with `[`. These are mutually exclusive (a line can't start with both space and `[`). So order doesn't matter between them.

Now, let me reconsider the comment check vs continuation. A comment line's first non-space char is `;` or `#`. A continuation line starts with space/tab. So a line like `  ; comment` starts with space. Is it a continuation or a comment?

The task says: "A line whose first non-space character is `;` or `#` is a comment." And "A line that starts with a space or a tab and comes right after a key line ... continues the value."

Hmm, conflict. If a line is `  ; comment` and the previous line was a key, is it a continuation (adding `; comment` to the value) or a comment?

Let me re-read carefully. "A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value: its text, with spaces around it removed, is added to the value after a `\n`."

So the continuation rule applies to any line starting with space/tab that follows a key line. It doesn't exclude comments. So `  ; comment` following a key would be a continuation, adding `; comment` to the value.

But then "Anywhere else, such a line is read as a normal line." So if `  ; comment` doesn't follow a key line, it's read as a normal line, which would be a comment.

So the continuation check comes before the comment check. Let me make sure my code does that. Yes, in my code, continuation is checked first.

Hmm wait, but let me reconsider. Is that really the intent? Let me re-read once more.

"A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value: its text, with spaces around it removed, is added to the value after a `\n`. Anywhere else, such a line is read as a normal line."

OK so "such a line" = a line that starts with a space or tab. "Anywhere else" = a line starting with space/tab that does NOT come right after a key line. In that case, it's read as a normal line.

So the logic is:
- If line starts with space/tab AND follows a key/continuation line: continuation.
- Else if line starts with space/tab: normal line processing.

And normal line processing includes comment detection. So `  ; comment` following a key = continuation; `  ; comment` not following a key = comment.

OK my code handles this correctly since continuation is checked first.

Now let me reconsider: after a continuation line, `last_was_key` stays True. After a comment (even an indented one that's a continuation), it stays True. After a non-continuation indented line (read as normal), it's reset to False.

Wait, in my code, when a continuation happens, I do `last_was_key = True` and continue. Good. When a normal line is processed (comment, empty, section, key, missing), I set `last_was_key = False` at the start (after the continuation check). Let me double check.

In my code:
```python
if (line.startswith(' ') or line.startswith('\t')) and last_was_key:
    # continuation
    ...
    last_was_key = True
    continue

last_was_key = False
```

Yes, after the continuation check fails (either not starting with space/tab, or last_was_key is False), I set last_was_key = False. Then process normally. Good.

Now, there's a subtle issue. What if a continuation line is empty? Like the line is just "" (empty). It doesn't start with space/tab (it's empty), so it's not a continuation. It's an empty line, ignored. And last_was_key = False. Good.

What if a continuation line is "   " (only spaces)? It starts with space. If last_was_key is True, it's a continuation, and `line.strip()` = "", so we add "\n" to the value. Hmm, that adds an empty line to the value. Is that right? The task says "its text, with spaces around it removed, is added to the value after a `\n`". So the text is "" (after stripping), added after "\n". So value += "\n". That seems consistent with the rules, even if weird.

OK let me not worry about that edge case too much.

Now, let me reconsider the DEFAULT section. "Keys before the first section belong to the section `DEFAULT`, which is in the result only if it has keys." So if there are keys before any section, they go into DEFAULT. If DEFAULT has no keys, it's not in the result.

In my code, `current_section` starts as None, and keys go to `current_section if current_section is not None else 'DEFAULT'`. So keys before the first section go to DEFAULT. Good. And DEFAULT is only added to the result if it has keys (which it will be if we added keys to it). Good.

But wait, what if a section is literally named "DEFAULT"? Then it's the same as the special DEFAULT. Hmm. The task says keys before the first section belong to DEFAULT. If there's an explicit `[DEFAULT]` section, then keys in it also go to DEFAULT. I think they'd merge. Let me not worry about that edge case; it's probably fine.

Actually, let me reconsider. If someone writes `[DEFAULT]` explicitly, then `current_section = 'DEFAULT'`, and keys go to sections['DEFAULT']. And keys before the first section also go to sections['DEFAULT']. So they merge. That seems reasonable.

Now, the result. The task says `parse(text) -> dict[str, dict[str, str]]`. So the result is a dict of section -> dict of key -> value.

I should return `sections` (which is already in the right format). But I need to make sure DEFAULT is only included if it has keys. Since I only add DEFAULT to sections when there are keys, that's fine. But wait, what if someone explicitly writes `[DEFAULT]` with no keys? Then sections['DEFAULT'] = {} (empty). Should it be in the result? The task says DEFAULT is in the result only if it has keys. So an empty DEFAULT should not be in the result.

Hmm, let me handle that. After parsing, if sections.get('DEFAULT') is empty (or doesn't exist), remove it.

Actually, let me reconsider. If someone writes `[DEFAULT]` explicitly with keys, then it should be in the result. If they write `[DEFAULT]` with no keys, then... hmm. The task says "Keys before the first section belong to the section DEFAULT, which is in the result only if it has keys." This specifically talks about keys before the first section. But if there's an explicit `[DEFAULT]` section with no keys, should it be in the result?

I think the safest interpretation: DEFAULT is in the result only if it has keys (regardless of how they got there). So if sections['DEFAULT'] is empty, remove it.

Let me add that at the end:
```python
if not sections.get('DEFAULT'):
    sections.pop('DEFAULT', None)
```

Wait, but this would remove an explicitly-defined empty DEFAULT section too. Is that correct? Hmm. Let me think. The task says DEFAULT is in the result only if it has keys. So yes, an empty DEFAULT (even if explicitly defined) should not be in the result. Let me go with that.

Actually, wait. Let me reconsider. Maybe I'm overcomplicating. Let me re-read: "Keys before the first section belong to the section `DEFAULT`, which is in the result only if it has keys."

I think this is just saying: the DEFAULT section (created implicitly for keys before the first section) only appears in the result if it actually has keys. This is a natural consequence - if there are no keys before the first section, there's no DEFAULT section.

But to be safe, let me handle the case where DEFAULT might be empty (either implicitly or explicitly). I'll remove it if empty.

Hmm, but actually, if someone explicitly writes `[DEFAULT]` with no keys, should it appear? Let me think about the general principle. Other empty sections - do they appear? The task doesn't say. I think all explicitly-defined sections appear, even if empty. But DEFAULT is special.

Ugh, this is ambiguous. Let me just go with: DEFAULT appears only if it has keys. So remove empty DEFAULT.

Actually, let me reconsider. Let me think about what makes sense. The result is `dict[str, dict[str, str]]`. For explicitly defined sections, they should appear even if empty (they're sections). For DEFAULT, it's special: only appears if it has keys.

But if someone writes `[DEFAULT]` explicitly with no keys, then it's an explicitly defined empty section. Should it appear? By the "all sections appear" rule, yes. By the "DEFAULT only if keys" rule, no.

I'll go with removing empty DEFAULT to be safe, since the task explicitly says DEFAULT is in the result only if it has keys.

Hmm, wait, but actually, let me reconsider. Let me re-read one more time: "Keys before the first section belong to the section `DEFAULT`, which is in the result only if it has keys."

OK here's my final interpretation: The DEFAULT section is created for keys before the first section. It appears in the result only if it has keys. I'll remove it if empty. This handles both the implicit case and the explicit empty case.

Now let me move on to references.

### References

"After reading, values are expanded: `${key}` is replaced by the value of a key of the same section, `${section:key}` by a key of another section, and `$$` by `$`. A `$` followed by anything else is kept as it is. Keys are looked up in lower case; if a key is not in the section, it is looked up in `DEFAULT`. Referenced values are expanded too."

So I need to expand references in values. Let me think about the expansion algorithm.

A value can contain references like `${key}`, `${section:key}`, `$$`. And `$` followed by anything else is kept as-is.

Let me write a function that expands a value given a section context.

```python
def expand(value, section, ...):
    result = []
    i = 0
    while i < len(value):
        c = value[i]
        if c == '$':
            if i + 1 < len(value):
                next_c = value[i+1]
                if next_c == '$':
                    result.append('$')
                    i += 2
                elif next_c == '{':
                    # find closing }
                    end = value.find('}', i+2)
                    if end == -1:
                        # no closing } - how to handle?
                        ...
                    ref = value[i+2:end]
                    # expand ref
                    ...
                    i = end + 1
                else:
                    # $ followed by anything else - kept as is
                    result.append(c)
                    i += 1
            else:
                # $ at end of string
                result.append(c)
                i += 1
        else:
            result.append(c)
            i += 1
    return ''.join(result)
```

Now, for the reference `${key}` or `${section:key}`:
- If it contains `:`, then it's `${section:key}`. Split on first `:`. section and key.
- Otherwise, it's `${key}`.

Then look up the key:
- Keys are looked up in lower case.
- If a key is not in the section, it is looked up in DEFAULT.

Wait, let me re-read: "Keys are looked up in lower case; if a key is not in the section, it is looked up in `DEFAULT`."

So for `${key}`: look up key (lowercased) in current section. If not found, look up in DEFAULT.

For `${section:key}`: look up key (lowercased) in section. Hmm, does the DEFAULT fallback apply here? Let me re-read.

"`${section:key}` by a key of another section" - so it's a key of another section. "Keys are looked up in lower case; if a key is not in the section, it is looked up in `DEFAULT`."

Hmm, the DEFAULT fallback. Does it apply to `${section:key}` too? Let me think. The phrase "if a key is not in the section" - which section? For `${key}`, the section is the current section. For `${section:key}`, the section is the specified section.

I think the DEFAULT fallback applies to both. So for `${section:key}`: look up key in section. If not found, look up in DEFAULT.

Hmm, but actually, let me reconsider. Let me re-read the whole thing.

"`${key}` is replaced by the value of a key of the same section, `${section:key}` by a key of another section, and `$$` by `$`. A `$` followed by anything else is kept as it is. Keys are looked up in lower case; if a key is not in the section, it is looked up in `DEFAULT`. Referenced values are expanded too."

OK so "Keys are looked up in lower case; if a key is not in the section, it is looked up in `DEFAULT`." This is a general rule for key lookup. So for any reference, look up the key (lowercased) in the target section; if not found, look up in DEFAULT.

Wait, but for `${section:key}`, the target section is `section`. So look up key in `section`, then DEFAULT.

Hmm, but actually, I wonder if the DEFAULT fallback only applies to `${key}` (same section) and not `${section:key}`. Let me think about the semantics.

Actually, I think the most natural reading is: the lookup function takes a section and a key, looks up the key in that section (lowercased), and if not found, looks in DEFAULT. This applies to both `${key}` (section = current) and `${section:key}` (section = specified).

Let me go with that.

Now, errors:
- `unknown reference: ${...}` (the reference as written). So if the key is not found (not in the section, not in DEFAULT), it's an unknown reference error. The reference as written is `${...}`.
- `reference cycle`. If there's a cycle in the expansion.

"The line of an unknown reference is the line of the key whose value contains it; the line of a cycle is the line of the key that is reached a second time."

So the line number for errors comes from the key whose value contains the reference (for unknown reference) or the key reached a second time (for cycle).

"Keys are expanded in file order and references from left to right, depth first."

So I expand keys in file order (the order they appear in the file). For each key, I expand its value, processing references from left to right. Depth first means when I expand a reference, I fully expand the referenced value before continuing.

Let me think about the order of expansion. "Keys are expanded in file order". So I iterate over keys in the order they appear in the file. For each key, I expand its value.

But wait, the expansion of a value might reference other keys, which are expanded too (depth first). So the "file order" applies to the top-level keys.

Hmm, let me think about this more carefully. Let me consider the expansion as a recursive process.

Actually, let me reconsider. I think the process is:
1. For each key in file order, expand its value.
2. Expanding a value means processing references. For each reference, look up the referenced key and expand its value (recursively).

The "depth first" means we fully expand a referenced value before moving to the next reference.

The line number for errors:
- Unknown reference: the line of the key whose value contains the reference.
- Cycle: the line of the key reached a second time.

Let me think about how to track line numbers. Each key has a line number (key_lines). When I expand a value for a key, I know the key's line number. If there's an unknown reference in that value, the error's line is the key's line number.

For a cycle: when I'm expanding key A's value, which references key B, and B's value references A (directly or indirectly), then when I reach A again, it's a cycle. The line is A's line number.

Let me think about the recursion. I'll maintain a stack of keys being expanded. When I expand a key, I add it to the stack. If I try to expand a key that's already in the stack, it's a cycle.

Let me write the expansion:

```python
def expand_key(section, key, stack, ...):
    if (section, key) in stack:
        raise ConfigError(key_lines[(section, key)], 'reference cycle')
    stack = stack + [(section, key)]
    value = sections[section][key]
    expanded = expand_value(value, section, stack, ...)
    return expanded
```

Wait, but I need to be careful. The cycle detection: "the line of a cycle is the line of the key that is reached a second time." So when I'm about to expand a key that's already in the stack, that key is reached a second time. Its line number is the error's line.

Let me reconsider the order of checks. When expanding a value, I encounter a reference `${key}`. I look up the key. If found, I expand its value. Before expanding, I check if it's in the stack. If yes, cycle.

But wait, there's a subtlety. The reference lookup itself might fail (unknown reference). Which error takes precedence? Let me think.

When I encounter `${key}`:
1. Look up the key in the section, then DEFAULT.
2. If not found, unknown reference error.
3. If found, check for cycle, then expand.

So the unknown reference check comes before the cycle check. That makes sense.

But actually, let me reconsider. The cycle check happens when we're about to expand a referenced key. The unknown reference check happens when we can't find the key. So:

```python
def resolve_reference(ref, current_section, stack):
    # ref is the content inside ${...}
    if ':' in ref:
        sec, key = ref.split(':', 1)
    else:
        sec, key = current_section, ref
    key = key.lower()
    # look up
    if sec in sections and key in sections[sec]:
        target_section = sec
    elif 'DEFAULT' in sections and key in sections['DEFAULT']:
        target_section = 'DEFAULT'
    else:
        raise ConfigError(key_lines[...], f'unknown reference: ${{...}}')
    # expand
    return expand_key(target_section, key, stack)
```

Hmm wait, but the line number for unknown reference is "the line of the key whose value contains it". So it's the line of the current key being expanded, not the referenced key. Let me track that.

Let me restructure. I'll pass the current key's line number to the expansion function.

Actually, let me reconsider the whole structure. Let me have:
- `expand_value(value, current_section, current_line, stack)`: expands a value string, processing references. Returns the expanded string.
- The references are resolved by looking up keys and calling `expand_key`.

Wait, but `expand_value` needs to know the current line for error reporting. Let me pass it.

Let me reconsider. Actually, the line for an unknown reference is "the line of the key whose value contains it". So when expanding key K's value, if there's an unknown reference, the error line is K's line. So I pass K's line to expand_value.

Let me write:

```python
def expand_value(value, current_section, current_line, stack):
    result = []
    i = 0
    while i < len(value):
        c = value[i]
        if c == '$':
            if i + 1 < len(value) and value[i+1] == '$':
                result.append('$')
                i += 2
            elif i + 1 < len(value) and value[i+1] == '{':
                end = value.find('}', i+2)
                if end == -1:
                    # no closing }
                    result.append(value[i:])
                    i = len(value)
                else:
                    ref = value[i+2:end]
                    resolved = resolve_reference(ref, current_section, current_line, stack)
                    result.append(resolved)
                    i = end + 1
            else:
                result.append(c)
                i += 1
        else:
            result.append(c)
            i += 1
    return ''.join(result)
```

Hmm, what about `${` without a closing `}`? The task doesn't explicitly say. Let me think. "A `$` followed by anything else is kept as it is." So `${` - the `$` is followed by `{`, which is part of a reference attempt. Hmm.

Actually, let me reconsider. The reference syntax is `${...}`. If there's no closing `}`, then... Let me think about what "the reference as written" means for the error. If it's `${key` (no closing), then the reference as written is `${key`? Or `${key}`?

Hmm, this is getting complicated. Let me assume that references always have closing `}`. If not, I'll handle it gracefully.

Actually, let me reconsider. Let me think about `${` at the end. Like value = "abc${". Then `$` is followed by `{`. I look for `}`. Not found. So... I'll just keep it as is? Or treat `$` as "followed by anything else"?

Hmm. Let me think about "A `$` followed by anything else is kept as it is." So if `$` is followed by `{` but there's no valid reference, maybe the `$` is kept as is. But then `{` would be processed next... 

This is ambiguous. Let me handle it by: if `$` is followed by `{` but no closing `}`, treat the `$` as "followed by anything else" and keep it as `$`, then continue processing from `{`. Actually, that might cause issues.

Let me just handle the common case and assume references have closing braces. For robustness, if no closing `}`, I'll keep the `$` and move on.

Actually, let me reconsider. Let me think about what a reasonable test would check. Probably:
- `${key}` -> value of key
- `${section:key}` -> value of key in section
- `$$` -> `$`
- `$x` -> `$x` (kept as is)
- `${unknown}` -> unknown reference error
- cycles -> reference cycle error

Let me handle the closing brace issue by: if `$` is followed by `{` and there's a closing `}`, process as reference. Otherwise, keep `$` as is and move to next char.

Hmm, but actually, if there's `${key` with no closing brace, should it be an unknown reference? The reference as written would be `${key`. Let me think... I'll keep it simple: if no closing brace, treat `$` as literal and continue.

Wait, but that might not match. Let me reconsider. Actually, let me look at the "reference as written" for the error. If the reference is `${key}`, the error is `unknown reference: ${key}`. So the reference as written includes the braces.

Let me just go with: find the closing `}`. If found, process. If not found, keep `$` literal and move on (or maybe keep the whole `${...}` as literal?).

Hmm, let me reconsider. Actually, I bet the test cases will have well-formed references with closing braces. Let me handle the no-closing-brace case by keeping the `$` literal and moving to the next character. This is a reasonable fallback.

Actually, wait. Let me reconsider. Let me re-read: "A `$` followed by anything else is kept as it is." So `$` followed by `{` where `{` doesn't form a valid reference... hmm. Actually, `{` is a specific character. Let me think of `$` followed by `{` as a reference attempt. If it's not a valid reference (no closing brace), then... 

You know what, let me just handle it as: if `$` is followed by `{`, find closing `}`. If found, it's a reference. If not found, keep `$` as is (per "followed by anything else") and move past `$` only. Then `{` is processed as a normal char.

Let me go with that.

Now, `resolve_reference`:

```python
def resolve_reference(ref, current_section, current_line, stack):
    if ':' in ref:
        sec, key = ref.split(':', 1)
    else:
        sec, key = current_section, ref
    key = key.lower()
    # look up in sec, then DEFAULT
    if sec is not None and sec in sections and key in sections[sec]:
        target_section = sec
    elif 'DEFAULT' in sections and key in sections['DEFAULT']:
        target_section = 'DEFAULT'
    else:
        raise ConfigError(current_line,

Time is up. Stop thinking and write the final answer now.