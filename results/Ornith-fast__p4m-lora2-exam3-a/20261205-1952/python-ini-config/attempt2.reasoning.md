Let me analyze the failures.

**Failure 1: `test_sections_and_keys`**
```
{'server': {'host': 'example.org', 'Port': '8080'}} != {'server': {'host': 'example.org', 'port': '8080'}}
```

So the key should be stored in lowercase. My code does `key = key.strip()` but doesn't lowercase it. I need to lowercase the key. Let me fix that.

Actually wait, I need to be careful. The key is stored in lowercase. So `key = key.strip().lower()`.

**Failure 2: `test_indented_lines_that_are_not_continuations`**
```python
def test_indented_lines_that_are_not_continuations():
    assert parse("[s]\n\n  key = v\n") == {"s": {"key": "v"}}
    assert parse("  [s]\n  a = 1\n    b\n") == {"s": {"a": "1\nb"}}
```

So the second test: `  [s]\n  a = 1\n    b\n`. The line `  [s]` starts with spaces but should still be recognized as a section header. My code checks `if line.startswith('[')` which fails because the line starts with spaces.

The spec says: "`[name]` starts a section". So a section header can have leading spaces? Let me re-read.

"A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value... Anywhere else, such a line is read as a normal line."

So `  [s]` starts with a space, but it's not after a key line, so it's read as a normal line. And a normal line that is a section header should be recognized. So I need to check the stripped line for section header, not the raw line.

Wait, but the continuation logic checks `line.startswith(' ')`. Let me think about the order of operations.

For `  [s]`:
- `last_was_key` is False (first line), so continuation check fails.
- Not empty.
- stripped starts with `[`.
- It should be recognized as a section header.

So I should check `stripped.startswith('[')` for section headers. Let me reconsider.

Actually, let me reconsider the whole structure. The continuation check happens first:
```python
if last_was_key and (line.startswith(' ') or line.startswith('\t')):
```

For `  [s]`, `last_was_key` is False, so we skip. Good.

Then:
```python
if line == '':
    continue
```
Not empty.

```python
stripped = line.lstrip()
if stripped[:1] in (';', '#'):
    continue
```
Not a comment.

Then I check `if line.startswith('[')`. This fails for `  [s]`. I should check `stripped.startswith('[')`.

But wait, there's a subtlety. What about the continuation line detection? A continuation line is one that starts with space/tab AND comes right after a key line. So `  [s]` with `last_was_key=True` would be treated as continuation. But in this test, `last_was_key` is False for the first line.

Let me re-examine. For `  [s]\n  a = 1\n    b\n`:
- Line 1: `  [s]` — not after key, so normal line. Section header (after strip). current_section = 's'.
- Line 2: `  a = 1` — not after key (well, last_was_key is False now since we processed a section). Normal line. Key 'a' = '1'. last_was_key = True, current_key = 'a'.
- Line 3: `    b` — starts with space, last_was_key is True. Continuation! So value becomes '1\nb'.

Result: `{"s": {"a": "1\nb"}}`. 

So I need to change `if line.startswith('[')` to `if stripped.startswith('[')`.

But wait, what about the continuation check? Let me reconsider. The continuation check is:
```python
if last_was_key and (line.startswith(' ') or line.startswith('\t')):
```

This is fine. But there's a subtle issue: what if a continuation line is actually a section header? Like `  [s]` after a key line. According to the spec, "A line that starts with a space or a tab and comes right after a key line... continues the value". So it would be treated as continuation. That seems to be the intended behavior.

Hmm, but actually let me reconsider. Let me re-read: "A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value: its text, with spaces around it removed, is added to the value after a `\n`. Anywhere else, such a line is read as a normal line."

So the continuation only applies right after a key line. If `  [s]` comes after a key line, it's a continuation. Otherwise it's a normal line (and can be a section header).

OK so my logic is: continuation check first, then normal line processing. That's correct.

Now for the section header detection, I should use `stripped.startswith('[')`.

But wait, there's the unclosed section header check. `if not line.endswith(']')`. Should this be on `line` or `stripped`? Let me think. If the line is `  [s` (with leading space), stripped is `[s`. Does it end with `]`? No. So unclosed. That's fine. Let me use `stripped` for consistency. Actually, let me think about what makes sense.

Hmm, actually let me reconsider. The spec says "`[name]` starts a section; the name is the text between the brackets with spaces around it removed." And "A line starting with `[` without a closing `]` at its end is the error `unclosed section header`."

So "A line starting with `[`". Does that mean the raw line or the stripped line? Given the test `  [s]` should be a valid section, "starting with [`" must mean after stripping leading whitespace. So I'll use `stripped`.

Let me use `stripped.startswith('[')` and `not stripped.endswith(']')`.

Actually wait, let me reconsider the endswith check. For `  [s]`, stripped is `[s]`, ends with `]`. Good. For `  [s`, stripped is `[s`, doesn't end with `]`. Good.

But what about trailing whitespace? Like `[s]  `? stripped is `[s]`. Ends with `]`. Good.

Hmm, but actually, should I strip the line first? Let me reconsider. The `stripped` variable is `line.lstrip()`. So it only removes leading whitespace. For the section check, that's what I want.

**Failure 3: `test_reading_errors`**
```python
fails("[s]\nKey = 1\nkey = 2\n", 3, "duplicate key: key")
```

So `Key = 1` and `key = 2` should be a duplicate. My code does `key = key.strip()` but doesn't lowercase. So `Key` and `key` are different keys. I need to lowercase: `key = key.strip().lower()`.

Then `Key` becomes `key`, and `key` becomes `key`, so duplicate. 

Let me now fix all three issues:
1. Lowercase the key: `key = key.strip().lower()`.
2. Use `stripped.startswith('[')` for section headers.

Wait, but there's a subtlety with the duplicate key error message. The spec says "a key set twice in the same section is `duplicate key: KEY` (with the key in lower case)." So the error message uses the lowercased key. Since I lowercase first, `key` is already lowercase. Good.

Let me also double check the section header detection doesn't break the continuation logic. Let me re-examine.

Actually, wait. There's a subtle issue with the section header check and continuation. Let me reconsider the order.

Currently:
```python
if last_was_key and (line.startswith(' ') or line.startswith('\t')):
    # continuation
    continue

last_was_key = False

if line == '':
    continue

stripped = line.lstrip()
if stripped[:1] in (';', '#'):
    continue

if stripped.startswith('['):  # changed from line.startswith('[')
    ...

if '=' in line:
    ...

raise ConfigError(line_no, "missing '='")
```

Hmm, wait. For the `=` check, should I use `line` or `stripped`? Let me think. The spec says `key = value`. If a line is `  key = value` (with leading spaces, not after a key), then... hmm. Actually, let me reconsider.

Actually, let me reconsider whether leading whitespace matters for the `=` check. Consider `  key = value`. This starts with a space. If it's not after a key line, it's a normal line. Should it be parsed as a key? 

Hmm, the test `test_indented_lines_that_are_not_continuations` has `  key = v`:
```python
assert parse("[s]\n\n  key = v\n") == {"s": {"key": "v"}}
```

So `  key = v` (with leading spaces) should be parsed as key='key', value='v'. So yes, the `=` check should work on the stripped line, or at least handle leading spaces.

Wait, but my current code uses `if '=' in line`. For `  key = v`, `'=' in line` is True. Then `key, value = line.split('=', 1)` gives `key = '  key '`, `value = ' v'`. Then `key = key.strip()` = 'key', `value = value.strip()` = 'v'. So it works even with leading spaces because I strip. Good.

But wait, there's a subtle issue. What if the line is `  key = v` and it's after a key line? Then it would be treated as continuation. But in the test, there's a blank line before it (`[s]\n\n  key = v`), so `last_was_key` is False. Good.

OK so for the `=` check, using `line` is fine because I strip the key and value.

Actually, let me reconsider. Should I use `stripped` for the `=` check? Let me think about edge cases. If I use `line`, then `'=' in line` checks the raw line. If I use `stripped`, `'=' in stripped` checks the stripped line. These are equivalent for the purpose of detecting `=` presence (stripping leading whitespace doesn't remove `=`). So it doesn't matter. I'll keep `line`.

Now, let me reconsider the section header check once more. I'll change `if line.startswith('[')` to `if stripped.startswith('[')`.

Let me also reconsider: the unclosed check. `if not line.endswith(']')`. For `  [s`, line is `  [s`, doesn't end with `]`. Good. But what if there's trailing content? Let me use `stripped` for consistency: `if not stripped.endswith(']')`.

Hmm, actually, let me reconsider. What if the line is `[s] # comment`? That's not a valid section header per the spec. But the spec doesn't mention comments on section lines. Let me not worry about that edge case.

Actually, let me reconsider whether to strip for the endswith check. Consider `[s]` — stripped is `[s]`, ends with `]`. Good. Consider `[s` — stripped is `[s`, doesn't end with `]`. Good. I'll use `stripped`.

Wait, but actually there might be an issue. What if the section name has trailing spaces like `[s] `? stripped is `[s]`, ends with `]`. Good. And the name extraction `line[1:-1].strip()` — for `[s] `, line[1:-1] is `s] `[1:-1]... wait let me recompute. `[s] ` has characters `[`, `s`, `]`, ` `. line[1:-1] is `s] `[1:-1]... no. line = `[s] `, line[1:-1] = `s] `[0:3] = `s]`? No.

Let me recompute. line = `[s] `. Indices: 0=`[`, 1=`s`, 2=`]`, 3=` `. line[1:-1] = line[1:3] = `s]`. That's wrong! It includes the `]`.

Hmm wait. line[1:-1] means from index 1 to index len-1 (exclusive). len = 4. So line[1:3] = indices 1,2 = `s]`. That's wrong.

But wait, in the original code, `name = line[1:-1].strip()`. For `[s]`, line[1:-1] = `s`. Good. For `[s] ` (trailing space), line[1:-1] = `s]`. Bad.

Hmm, but this is an edge case. Let me think about whether the tests would catch it. Actually, let me reconsider. Maybe I should strip the line first, then extract.

Let me use `stripped` for extraction too. stripped = `[s]` (after lstrip). Then name = stripped[1:-1].strip() = `s`. Good.

Actually, let me reconsider the whole section parsing. Let me use stripped:
```python
if stripped.startswith('['):
    if not stripped.endswith(']'):
        raise ConfigError(line_no, 'unclosed section header')
    name = stripped[1:-1].strip()
    ...
```

For `[s]`, stripped = `[s]`, name = `s`. Good.
For `[s] `, stripped = `[s]`, name = `s`. Good.
For `  [s]`, stripped = `[s]`, name = `s`. Good.
For `[s`, stripped = `[s`, doesn't end with `]`, unclosed. Good.

This is cleaner. Let me use stripped.

Now let me also reconsider the continuation detection. The continuation check uses `line.startswith(' ')`. Should it use stripped? No, because a continuation line must literally start with a space/tab. If I strip first, then `  key = v` would become `key = v` which doesn't start with space. So the continuation check must be on the raw line. Good, my code uses `line`.

Wait, but there's a subtle issue. The continuation check is:
```python
if last_was_key and (line.startswith(' ') or line.startswith('\t')):
```

For the test `  [s]\n  a = 1\n    b\n`:
- Line 3: `    b`. last_was_key is True (line 2 was a key). line starts with space. So continuation. value = '1\n' + 'b'.strip() = '1\nb'. Good.

Now let me reconsider: after processing the continuation, I set `last_was_key = True`. Is that correct? The spec says "comes right after a key line (or after another such line)". So yes, after a continuation line, another indented line is also a continuation. So setting `last_was_key = True` is correct.

But wait, there's a subtle issue. After a continuation, if the next line is NOT indented, then `last_was_key` should be reset. Let me check. In my code:
```python
last_was_key = False  # at the top, after the continuation check
```

Wait, let me re-read my code:
```python
if last_was_key and (line.startswith(' ') or line.startswith('\t')):
    sections[current_section][current_key] += '\n' + line.strip()
    last_was_key = True
    continue

last_was_key = False
```

So if the continuation check passes, I set last_was_key = True and continue. If it fails, I set last_was_key = False. Good.

But there's an issue: if the continuation check fails (line doesn't start with space), then last_was_key = False. Then the line is processed normally. If it's a key, last_was_key = True. If it's a section or comment or empty, last_was_key stays False. Good.

OK let me now also reconsider the `=` check with leading spaces. Actually, wait. Let me reconsider the case where a line starts with a space but is NOT after a key. Like `  key = v` (not after key). It's a normal line. My code:
- Continuation check: last_was_key is False, so skip.
- Not empty.
- Not comment.
- stripped.startswith('[')? No.
- '=' in line? Yes. key = '  key ', value = ' v'. Stripped: key='key', value='v'. Good.

So it works. But wait, should a line with leading spaces that's not a continuation be treated as a key? The spec says "Anywhere else, such a line is read as a normal line." So yes, `  key = v` is a normal line and should be parsed as a key. Good.

Now, let me reconsider the duplicate key test:
```python
fails("[s]\nKey = 1\nkey = 2\n", 3, "duplicate key: key")
```
- Line 1: `[s]`. Section 's'.
- Line 2: `Key = 1`. key = 'key' (lowercased), value = '1'. key_order['s'] = ['key'].
- Line 3: `key = 2`. key = 'key'. 'key' in sections['s']? Yes. Duplicate! Error: 'duplicate key: key'. Good.

Now let me also reconsider the first failure. The test `test_sections_and_keys`:
```
{'server': {'host': 'example.org', 'Port': '8080'}} != {'server': {'host': 'example.org', 'port': '8080'}}
```
So `Port` should be stored as `port`. My fix: `key = key.strip().lower()`. Good.

Let me now write the corrected code.

Actually, wait. Let me reconsider the order of operations for the section header. There's a subtle issue. The continuation check happens before the section check. So if a line starts with a space and comes after a key, it's a continuation even if it looks like a section header. That's per spec.

But what about a line like `  [s]` that comes after a key? It would be a continuation. Is that intended? Per spec, yes: "A line that starts with a space or a tab and comes right after a key line... continues the value". So `  [s]` after a key would be added to the value as `[s]` (stripped). Hmm, that's a bit odd but per spec.

OK let me finalize.

Actually, let me reconsider one more time the section header detection. I want to make sure I handle the case correctly. Let me re-examine the test:

```python
assert parse("  [s]\n  a = 1\n    b\n") == {"s": {"a": "1\nb"}}
```

- Line 1: `  [s]`. last_was_key is False. Continuation check fails. Not empty. stripped = `[s]`. Not comment. stripped.startswith('[')? Yes. stripped.endswith(']')? Yes. name = `s`. Section 's'. current_section = 's'.
- Line 2: `  a = 1`. last_was_key is False. Continuation check fails. Not empty. stripped = `a = 1`. Not comment. stripped.startswith('[')? No. '=' in line? Yes. key = 'a', value = '1'. key_order['s'] = ['a']. current_key = 'a'. last_was_key = True.
- Line 3: `    b`. last_was_key is True. line starts with space. Continuation! value = '1\n' + 'b' = '1\nb'. last_was_key = True.

Result: `{"s": {"a": "1\nb"}}`. 

Now let me write the final code.

Actually, I realize I should double-check: in the section header extraction, should I use `stripped[1:-1]` or `line[1:-1]`? Let me use `stripped[1:-1]` to handle leading/trailing spaces correctly.

Wait, but stripped only lstrips. So trailing spaces remain in stripped. For `[s] `, stripped = `[s] ` (lstrip doesn't remove trailing). Then stripped[1:-1] = `s] `[1:-1]... let me compute. stripped = `[s] `, indices: 0=`[`, 1=`s`, 2=`]`, 3=` `. stripped[1:-1] = stripped[1:3] = `s]`. Then .strip() = `s]`. That's wrong!

Hmm. So I need to handle trailing spaces. Let me reconsider.

Option 1: rstrip the line first. `line = raw_line.strip()` at the top? But that would break continuation detection which needs the raw line.

Option 2: For section extraction, use `stripped.strip()[1:-1]`. Let me compute. stripped = `[s] `, stripped.strip() = `[s]`, [1:-1] = `s`. Good.

Actually, let me reconsider. Maybe I should just rstrip when checking endswith and extracting. Let me define `trimmed = stripped.rstrip()` or just use `line.strip()` for the section part.

Hmm, but actually, does the test have trailing spaces on section headers? Probably not. But to be safe, let me handle it.

Let me reconsider. Actually, the cleanest approach: for section detection, work with the stripped line. Let me define:
```python
stripped = line.lstrip()
```
And for section:
```python
if stripped.startswith('['):
    if not stripped.endswith(']'):
        ...
    name = stripped[1:-1].strip()
```

For `[s] ` (trailing space), stripped = `[s] `. stripped.endswith(']')? No, it ends with space. So it would raise unclosed! That's wrong.

Hmm. So I need to rstrip too. Let me use `line.strip()` for the section check. But wait, the continuation check uses `line.startswith(' ')` on the raw line, which is fine.

Let me reconsider. Let me define a separate variable for the section check. Actually, let me just rstrip for the section part:

```python
if stripped.startswith('['):
    core = stripped.rstrip()
    if not core.endswith(']'):
        raise ConfigError(line_no, 'unclosed section header')
    name = core[1:-1].strip()
```

For `[s] `, core = `[s]`, ends with `]`, name = `s`. Good.
For `[s`, core = `[s`, doesn't end with `]`, unclosed. Good.
For `  [s]`, stripped = `[s]`, core = `[s]`, name = `s`. Good.

Hmm, but this is getting complicated. Let me think about whether trailing spaces on section headers are tested. Probably not, but let me be safe.

Actually, wait. Let me reconsider. Maybe the simplest robust approach is to strip the whole line for section detection. Let me reconsider the flow.

Actually, you know what, let me reconsider. The issue is only trailing whitespace on section headers. Let me just handle it by using `.strip()` on the relevant part.

Let me restructure:
```python
stripped = line.lstrip()
if stripped[:1] in (';', '#'):
    continue

if stripped.startswith('['):
    core = stripped.strip()  # remove leading and trailing whitespace
    if not core.endswith(']'):
        raise ConfigError(line_no, 'unclosed section header')
    name = core[1:-1].strip()
    ...
```

Wait, `stripped.strip()` — stripped already has leading whitespace removed, so `.strip()` just removes trailing. `core = stripped.strip()`. For `[s] `, core = `[s]`. Good.

Actually, `stripped` is `line.lstrip()`. `stripped.strip()` removes trailing whitespace. So core = `[s]`. Good.

Hmm, but actually, I realize the original code used `line[1:-1].strip()`. Let me just keep it simple and match the likely test expectations. The tests probably don't have trailing whitespace on section headers. But let me be robust anyway.

Let me reconsider. Actually, I'll keep it clean:

```python
if stripped.startswith('['):
    if not stripped.endswith(']'):
        raise ConfigError(line_no, 'unclosed section header')
    name = stripped[1:-1].strip()
```

If the test doesn't have trailing spaces, this works. But to be safe against trailing spaces, let me rstrip. Actually, let me just not overthink. The original code used `line[1:-1].strip()` and `line.endswith(']')`. The failing tests don't seem to involve trailing spaces on sections. Let me use stripped for the leading check but keep it simple.

Hmm, let me reconsider. The safest is to strip both ends for the section. Let me do:

```python
if stripped.startswith('['):
    core = stripped.rstrip()
    if not core.endswith(']'):
        raise ConfigError(line_no, 'unclosed section header')
    name = core[1:-1].strip()
```

Wait, `core = stripped.rstrip()`. Then `core[1:-1]` for `[s]` = `s`. For `[s] ` → core = `[s]` → `s`. Good.

Actually, I realize `stripped` already has leading whitespace removed, and `rstrip` removes trailing. So `core` is fully stripped. `core[1:-1]` extracts between brackets. `.strip()` handles any spaces inside brackets. Good.

Let me go with this.

Actually, let me simplify and just use `line.strip()` for the section detection since we've already passed the continuation check (which uses raw line):

Hmm, but I already computed `stripped = line.lstrip()`. Let me just use that and add rstrip for the section.

OK let me finalize the code. Let me also reconsider: do I even need `stripped` for the comment check? `stripped[:1] in (';', '#')`. Yes, for comments with leading spaces. Good.

Let me write the final version:

```python
class ConfigError(Exception):
    def __init__(self, line, reason):
        super().__init__(reason)
        self.line = line
        self.reason = reason

    def __str__(self):
        return f"line {self.line}: {self.reason}"


def parse(text):
    lines = text.split('\n')

    sections = {}
    section_order = []
    key_lines = {}
    key_order = {}

    current_section = None
    last_was_key = False
    current_key = None

    def ensure_section(name):
        if name not in sections:
            sections[name] = {}
            section_order.append(name)
            key_order[name] = []

    for i, raw_line in enumerate(lines):
        line_no = i + 1
        line = raw_line

        if last_was_key and (line.startswith(' ') or line.startswith('\t')):
            sections[current_section][current_key] += '\n' + line.strip()
            last_was_key = True
            continue

        last_was_key = False

        if line == '':
            continue

        stripped = line.lstrip()
        if stripped[:1] in (';', '#'):
            continue

        if stripped.startswith('['):
            core = stripped.rstrip()
            if not core.endswith(']'):
                raise ConfigError(line_no, 'unclosed section header')
            name = core[1:-1].strip()
            if name in sections:
                raise ConfigError(line_no, f'duplicate section: {name}')
            ensure_section(name)
            current_section = name
            current_key = None
            continue

        if '=' in line:
            key, value = line.split('=', 1)
            key = key.strip().lower()
            value = value.strip()
            sec = current_section if current_section is not None else 'DEFAULT'
            ensure_section(sec)
            if key in sections[sec]:
                raise ConfigError(line_no, f'duplicate key: {key}')
            sections[sec][key] = value
            key_lines[(sec, key)] = line_no
            key_order[sec].append(key)
            current_key = key
            last_was_key = True
            continue

        raise ConfigError(line_no, "missing '='")

    if not sections.get('DEFAULT'):
        sections.pop('DEFAULT', None)

    def expand_value(value, section, line, stack):
        result = []
        i = 0
        n = len(value)
        while i < n:
            c = value[i]
            if c == '$':
                if i + 1 < n and value[i + 1] == '$':
                    result.append('$')
                    i += 2
                elif i + 1 < n and value[i + 1] == '{':
                    end = value.find('}', i + 2)
                    if end == -1:
                        result.append(value[i:])
                        i = n
                    else:
                        ref = value[i + 2:end]
                        result.append(resolve(ref, section, line, stack))
                        i = end + 1
                else:
                    result.append(c)
                    i += 1
            else:
                result.append(c)
                i += 1
        return ''.join(result)

    def resolve(ref, section, line, stack):
        if ':' in ref:
            sec, key = ref.split(':', 1)
        else:
            sec, key = section, ref
        key = key.lower()

        target = None
        if sec in sections and key in sections[sec]:
            target = sec
        elif 'DEFAULT' in sections and key in sections['DEFAULT']:
            target = 'DEFAULT'

        if target is None:
            raise ConfigError(line, f'unknown reference: ${{{ref}}}')

        if (target, key) in stack:
            raise ConfigError(key_lines[(target, key)], 'reference cycle')

        return expand_value(
            sections[target][key], target, key_lines[(target, key)], stack + [(target, key)])

    order = [s for s in section_order if s != 'DEFAULT']
    if 'DEFAULT' in sections:
        order.append('DEFAULT')
    for sec in order:
        for key in key_order[sec]:
            sections[sec][key] = expand_value(
                sections[sec][key], sec, key_lines[(sec, key)], [(sec, key)])

    return sections
```

Wait, I need to double check the `unknown reference` format. The spec says: "the reference as written". So `${key}` → `unknown reference: ${key}`. And `${section:key}` → `unknown reference: ${section:key}`.

In my code, `ref` is the content between `${` and `}`. So for `${key}`, ref = `key`. The error should be `unknown reference: ${key}`. So I need to format as `${{{ref}}}`. Let me check: `f'unknown reference: ${{{ref}}}'`. In an f-string, `{{` is a literal `{`, and `}}` is a literal `}`. So `${{{ref}}}` = `$` + `{` + ref + `}` = `${ref_content}`. Wait let me count.

`${{{ref}}}`:
- `$` → `$`
- `{{` → `{`
- `{ref}` → ref value
- `}}` → `}`

So the result is `$` + `{` + ref + `}` = `${ref}`. 

For ref = `key`, result = `${key}`. Good.
For ref = `section:key`, result = `${section:key}`. Good.

The spec says "the reference as written". So `${key}` should be preserved as written, including case. Since ref is extracted as-is (not lowercased), this is correct. Good.

Now, let me reconsider the cycle error. "the line of a cycle is the line of the key that is reached a second time." My code checks `if (target, key) in stack`. The stack contains the keys currently being expanded. When we reach a key that's already in the stack, it's a cycle. The line reported is `key_lines[(target, key)]`, which is the line of that key. Good.

Wait, let me reconsider. The stack starts with `[(sec, key)]` for the initial key. Then when expanding, we add `(target, key)` to the stack. So the stack contains all keys currently being expanded (ancestors in the expansion tree). If we try to expand a key that's already in the stack, it's a cycle.

Let me trace a cycle:
```
[a]
x = ${y}
[b]
y = ${x}
```
- Expand a.x: stack = [(a, x)]. value = `${y}`. resolve(y, a): target = (b, y). Not in stack. Expand b.y: stack = [(a, x), (b, y)]. value = `${x}`. resolve(x, b): target = (a, x). In stack! Cycle. Line = key_lines[(a, x)] = line of a.x.

The spec says "the line of a cycle is the line of the key that is reached a second time." The key reached a second time is (a, x). Its line is the line of a.x. Good.

Now let me reconsider the "unknown reference" line. "The line of an unknown reference is the line of the key whose value contains it." My code passes `line` which is the line of the key whose value is being expanded. Good.

Let me reconsider the expansion order. "Keys are expanded in file order and references from left to right, depth first." My code expands keys in file order (via key_order). References are expanded left to right (via the while loop). Depth first (via recursion). Good.

Now, one concern: when I expand a value, I modify `sections[sec][key]` in place. Then when I later expand another key that references it, I use the already-expanded value. Is that correct?

Let me think. "Referenced values are expanded too." So when key A references key B, B's value is expanded. If I expand B when processing A, then B's stored value becomes expanded. Then if I process B later (in file order), I'd expand it again. But B's value is already expanded, so re-expanding should be a no-op (since references are already resolved to literal values).

Hmm, but wait. There's a subtlety. If B references C, and I expand A first (which expands B, which expands C), then when I process B in file order, B's value is already fully expanded. Re-expanding it: the references are already replaced, so no further expansion. Good.

But what about the line numbers for errors? If A references B, and B has an unknown reference, the error line should be... "the line of the key whose value contains it". B's value contains the unknown reference. So the line is B's line. In my code, when expanding A, I call resolve for `${B}`, which expands B's value with line = key_lines[(sec_B, B)]. If B has an unknown reference, the error is raised with line = key_lines[(sec_B, B)]. Good.

But wait, there's a subtlety with the stack and re-expansion. Let me think about whether re-expansion could cause issues.

Actually, let me reconsider. The issue is: when I expand A (which references B), I expand B's value. This modifies B's stored value. Then when I get to B in file order, I expand B again. But B's value is now fully expanded. So re-expansion is a no-op. Good.

But actually, there's a potential issue with the stack. When I expand A, the stack is [(A)]. Then I expand B with stack [(A), (B)]. If B references A, cycle detected. Good. But after A is fully expanded, B's stored value is updated. Then when I process B in file order, the stack is [(B)]. B's value is already expanded, so no references to resolve. Good.

Hmm, but wait. What if B's value, after being expanded by A's processing, still contains something that looks like a reference? No, because expansion replaces all references with their literal values. So re-expansion is a no-op.

Actually, wait. There's a subtle issue. Consider:
```
[a]
x = ${y}
[b]
y = ${x}
```
This is a cycle. When I expand a.x (stack [(a,x)]), I resolve ${y}, expand b.y (stack [(a,x),(b,y)]), resolve ${x}, x is in stack, cycle. Error at line of a.x. Good.

Now consider a non-cycle:
```
[a]
x = ${y}
[b]
y = hello
```
- Expand a.x (stack [(a,x)]): value `${y}`. resolve(y, a): target (b, y). Not in stack. Expand b.y (stack [(a,x),(b,y)]): value `hello`. No references. Returns `hello`. So a.x = `hello`.
- Expand b.y (stack [(b,y)]): value `hello`. No references. Returns `hello`.

Result: a.x = `hello`, b.y = `hello`. Good.

Now, there's a subtle issue with re-expansion and the stack. When I expand a.x, I expand b.y with stack [(a,x),(b,y)]. This modifies b.y's stored value to `hello`. Then when I process b.y in file order, I expand it with stack [(b,y)]. b.y's value is `hello`, no references. Good.

OK I think the logic is correct. Let me also reconsider: the spec says "References from left to right, depth first." My recursion is depth-first. Good.

Let me reconsider one more edge case: `$$`. The spec says "`$$` by `$`". My code: if value[i+1] == '$', append '$', i += 2. Good.

And "A `$` followed by anything else is kept as it is." My code: else branch, append '$', i += 1. Good.

Now, what about `${` without closing `}`? My code: `end = value.find('}', i + 2)`. If end == -1, append value[i:], i = n. So the rest of the string is kept as-is. Good. The spec doesn't explicitly mention this, but keeping it as-is seems reasonable. Actually, wait, let me reconsider. `${` followed by anything else... hmm. The spec says "`${key}` is replaced by the value of a key". If there's no closing `}`, it's not a valid reference. Keeping it as-is seems reasonable. Let me not worry about it.

Actually, wait. Let me reconsider. What if it's `${unknown`? Then end = -1, and I append `${unknown` as-is. But should this be an "unknown reference" error? The spec says "A `$` followed by anything else is kept as it is." Hmm, `${` — the `$` is followed by `{`. So it's a reference attempt. But without closing `}`... The spec is ambiguous. Let me keep it as-is (no error) since there's no valid reference syntax. Actually, I think this edge case is unlikely to be tested. Let me keep my current behavior.

Hmm, actually, let me reconsider. Let me re-read: "After reading, values are expanded: `${key}` is replaced by the value of a key of the same section, `${section:key}` by a key of another section, and `$$` by `$`. A `$` followed by anything else is kept as

Time is up. Stop thinking and write the final answer now.