Let me analyze this task carefully.

I need to implement `parse(text) -> dict[str, dict[str, str]]` in `ini_config.py`.

Let me break down the requirements:

## Parsing

### Lines
- `[name]` starts a section; name is text between brackets with spaces around removed. A line starting with `[` without closing `]` at its end is error `unclosed section header`.
- `key = value` sets a key in current section. Key is text before first `=`, value is text after it, both with spaces around removed. Keys case-insensitive stored lowercase; section names keep case.
- Keys before first section belong to `DEFAULT`, which is in result only if it has keys.
- A line whose first non-space character is `;` or `#` is a comment. Empty lines ignored.
- A line that starts with space or tab and comes right after a key line (or after another such line) continues the value: its text with spaces around removed is added to value after `\n`. Anywhere else, such a line is read as normal line.
- Any other line without `=` is error `missing '='`.
- A section listed twice is error `duplicate section: NAME`; a key set twice in same section is `duplicate key: KEY` (key in lowercase).

### References
After reading, values expanded:
- `${key}` replaced by value of key of same section
- `${section:key}` by a key of another section
- `$$` by `$`
- A `$` followed by anything else is kept as is.
- Keys looked up in lowercase; if a key not in section, looked up in DEFAULT.
- Referenced values expanded too.

Errors while expanding:
- `unknown reference: ${...}` (reference as written)
- `reference cycle`
- Keys expanded in file order, references left to right, depth first.
- Line of unknown reference is line of key whose value contains it.
- Line of cycle is line of key reached a second time.

### Errors
All errors raise `ConfigError` with attributes `line` (from 1) and `reason`, and `str(error)` is `line N: reason`. When file has several errors, first line with error reported; reading errors come before expanding ones.

Let me think about the structure.

First, I need to parse the file line by line, tracking:
- Current section
- Line numbers
- Keys and their values (with continuation)
- Order of keys (for expansion in file order)

Let me think about the data structures.

I'll store sections as dicts. But I also need to track order and line numbers for expansion.

Let me think about the parsing algorithm.

```python
def parse(text):
    lines = text.split('\n')
    # But careful with line endings? Let's assume \n.
```

Wait, I need to be careful about line splitting. Let me use splitlines() or split('\n'). Let me think. If the file uses `\r\n`, then split('\n') leaves `\r` at end. Let me handle that. Actually, let me use splitlines() which handles various line endings. But splitlines() also splits on other Unicode line boundaries. Hmm. Let me just split on '\n' and strip '\r'.

Actually, let me think about what "line" means. The line number is from 1. Let me split the text into lines.

Let me consider: `text.split('\n')`. This gives lines without the `\n`. If there's a trailing `\n`, the last element is empty string, which is fine (empty line ignored).

Let me handle `\r` by stripping it. Actually, let me strip `\r` from each line.

Hmm, but what about continuation lines? "A line that starts with a space or a tab". If I strip `\r`, that's fine.

Let me think about the parsing more carefully.

State:
- `sections`: dict mapping section name (preserving case) to dict of key -> value
- `section_order`: list of section names in order of first appearance
- `key_order`: for each section, list of keys in order they appear (for expansion in file order)
- `key_line`: for each section+key, the line number
- `current_section`: the current section name

Wait, but for expansion, "Keys are expanded in file order". So within a section, keys are expanded in the order they appear in the file. And sections... in what order? Probably the order they appear. Let me think.

Actually, "Keys are expanded in file order and references from left to right, depth first." So the order of expansion is: for each key in file order (across all sections? or per section?), expand its value.

Hmm, let me think. The expansion happens for all values. The order matters for error reporting (first error reported). Let me think about what "file order" means globally.

I think the natural interpretation: iterate over all keys in the order they appear in the file (across sections), and for each, expand its value. References are resolved left to right, depth first.

Let me reconsider. Let me store keys in a global list in file order, each with (section, key, value, line). Then expand in that order.

Actually wait, but the result is `dict[str, dict[str, str]]`. So I need to produce sections with keys. Let me store the raw values first, then expand.

Let me structure:

```python
def parse(text):
    lines = text.split('\n')
    # track line numbers
    
    sections = {}  # name -> {key: value}
    section_order = []  # order of sections
    current = None  # current section name
    key_lines = {}  # (section, key) -> line number
    key_order = []  # list of (section, key) in file order
    
    def get_section(name):
        if name not in sections:
            sections[name] = {}
            section_order.append(name)
        return sections[name]
    
    i = 0
    n = len(lines)
    prev_was_continuation = False  # whether previous line was a continuation
    prev_was_key = False  # whether previous line was a key line
    
    while i < n:
        line = lines[i]
        lineno = i + 1
        # strip \r
        line = line.rstrip('\r')  # hmm, or strip('\r')?
        ...
```

Wait, let me reconsider the continuation logic. "A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value".

So continuation requires:
1. Line starts with space or tab.
2. The previous line was a key line OR a continuation line.

"Anywhere else, such a line is read as a normal line." So if a line starts with space/tab but the previous line was NOT a key or continuation, then it's read as a normal line. A normal line that starts with space/tab... what happens? Let me think.

A normal line:
- If first non-space char is `;` or `#`, it's a comment.
- If it's `[...]`, section header.
- If it has `=`, key=value.
- Otherwise, `missing '='`.

So a line starting with space/tab that's not a continuation: its first non-space char determines. If it's `;` or `#`, comment. If it has `=`, key=value (but which section? current section). Otherwise missing '='.

Hmm wait, but actually let me reconsider. Let me re-read:

"A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value: its text, with spaces around it removed, is added to the value after a `\n`. Anywhere else, such a line is read as a normal line."

So the continuation is a special case. Otherwise, the line (even if it starts with space/tab) is treated as a normal line.

Let me think about the state machine. I need to track whether the previous line was a "key line" or "continuation line".

Let me define:
- `last_was_continuable`: True if the previous line was a key line or a continuation line.

Actually, let me track `prev_is_continuation`. Let me think.

At the start of processing a line:
- If line starts with space/tab AND prev_is_continuation is True: it's a continuation.
- Else: process as normal line, and set prev_is_continuation based on whether it was a key line.

Wait, but "comes right after a key line (or after another such line)". "another such line" = another continuation line. So continuation can chain.

So:
- A continuation line sets prev_is_continuation = True (for the next line).
- A key line sets prev_is_continuation = True.
- Any other line sets prev_is_continuation = False.

Let me code:

```python
prev_is_continuation = False

for i, raw in enumerate(lines):
    lineno = i + 1
    line = raw.rstrip('\r')  # handle \r\n
    
    # Check continuation
    if line and (line[0] == ' ' or line[0] == '\t') and prev_is_continuation:
        # continuation
        value_part = line.strip()
        # append to current section's current key
        ...
        prev_is_continuation = True
        continue
    
    # Normal line processing
    stripped = line.strip()
    if stripped == '':
        prev_is_continuation = False
        continue
    if stripped[0] in (';', '#'):
        prev_is_continuation = False
        continue
    if stripped[0] == '[':
        # section header
        ...
        prev_is_continuation = False
        continue
    # key = value or missing '='
    if '=' in line:
        key, value = split on first =
        ...
        prev_is_continuation = True
        continue
    else:
        raise ConfigError(lineno, "missing '='")
```

Wait, there's subtlety. For the continuation check, I check `line[0]` (the raw line, not stripped). Because "starts with a space or a tab". So I check the raw line's first character.

But for normal line processing, I use `stripped` to check first non-space char.

Let me reconsider the section header parsing.

`[name]` starts a section; name is text between brackets with spaces around removed. A line starting with `[` without closing `]` at its end is error `unclosed section header`.

So:
- Line starts with `[` (after stripping? or raw?). Hmm. Let me think. The stripped line starts with `[`. Actually, since we already checked continuation, and stripped[0] == '['.

Wait, but what if the line is `  [name]` (leading spaces)? stripped[0] would be `[`. Is that a section header? Let me re-read.

"`[name]` starts a section". Hmm. The spec says "A line starting with `[`". Does that mean the raw line starts with `[`, or the stripped line?

Let me think about the continuation logic. A line starting with space/tab that's not a continuation is "read as a normal line". So `  [name]` (with leading spaces, not a continuation) would be read as a normal line. As a normal line, first non-space char is `[`, so it's a section header.

Hmm, but actually, let me reconsider. Let me re-read the section header rule: "`[name]` starts a section; the name is the text between the brackets with spaces around it removed."

I think for robustness, I'll check if the stripped line starts with `[`. Let me consider the unclosed case: "A line starting with `[` without a closing `]` at its end". So if stripped starts with `[` but doesn't end with `]`, error.

Wait, "at its end" - the end of the line. So the line must end with `]`.

Let me parse: stripped = `[name]`. Find the content between first `[` and last `]`? Or between `[` and the matching `]`?

Hmm. Let me think. `[name]` - name is between brackets. Let me find the first `[` and the last `]`. Actually, let me think about edge cases.

What about `[a] [b]`? stripped starts with `[`, ends with `]`. Content between first `[` and last `]` is `a] [b`. Hmm, that seems odd. But maybe that's fine, edge case.

Actually, let me reconsider. The simplest: the line is `[name]`. So stripped[0] == '[' and stripped[-1] == ']'. The name is stripped[1:-1] with spaces removed (stripped). Wait, "spaces around it removed" - so name = stripped[1:-1].strip()? Or just the content with leading/trailing spaces removed.

Let me do: `name = stripped[1:-1].strip()`. Hmm, but "spaces around it removed" - I think strip() handles that.

Wait, but what about `[name]` where there might be trailing content? Let me just go with: if stripped starts with `[`:
- if stripped doesn't end with `]`: error `unclosed section header`.
- else: name = stripped[1:-1].strip().

Hmm, but actually, let me reconsider whether to use stripped or raw for the `[` check. Let me reconsider the continuation interaction.

Consider a line `  [name]` that is a continuation (previous was key). Then it starts with space and prev_is_continuation is True, so it's a continuation. Its text with spaces removed is added to the value. So `  [name]` as continuation adds `[name]` to the value. OK.

Consider a line `  [name]` that is NOT a continuation. Then it's a normal line. stripped[0] == '[', so section header. name = `name`.

Hmm, but is that intended? A section header with leading spaces? The spec says "A line starting with `[`". If we interpret strictly, the raw line must start with `[`. But then `  [name]` (leading spaces, not continuation) would not be a section header, and would be... missing '='? That seems wrong.

Let me go with stripped for the section check. Actually, let me reconsider. Let me re-read once more.

Actually, I realize the continuation check uses raw line (`line[0] == ' '`), and normal line processing uses stripped. So for a non-continuation line with leading spaces, we use stripped. I'll check stripped[0] == '[' for section.

Hmm, wait. But actually there's a subtlety. Let me reconsider: should the section header detection use the raw line or stripped line? Let me think about what makes sense and is most likely tested.

I'll go with: after the continuation check fails, I compute `stripped = line.strip()`. Then:
- if stripped is empty: ignore.
- if stripped[0] in ';#': comment.
- if stripped[0] == '[': section.
- elif '=' in line: key=value. (Should I check '=' in stripped or line? Let me check in the line. Actually, let me check in stripped to be safe... hmm. Let me think. `key = value` - the `=` is there. If I check `=` in line, that's fine. Let me check in the original line.)

Wait, actually, let me reconsider. For key=value, "The key is the text before the first `=`, the value the text after it, both with spaces around them removed." So I split on first `=`. Let me use `line.split('=', 1)`. But should I use the raw line or stripped? Let me use the stripped line to avoid leading/trailing space issues. Actually, the key and value are stripped individually, so it doesn't matter much. Let me use `line` (the \r-stripped line).

Hmm, wait. Let me reconsider. If I use `line.split('=', 1)`, and line is `  key = value  `, then key = `  key ` -> strip -> `key`, value = ` value  ` -> strip -> `value`. Good.

But what if the line is `key=value` with no spaces? key = `key`, value = `value`. Good.

Let me reconsider: should I check `=` in the stripped line or the raw line? If the line is `  =value` (leading spaces then =), stripped is `=value`, split gives key = '', value = 'value'. Empty key. Hmm, edge case. Let me not worry too much.

Actually, let me reconsider the whole approach. Let me use the stripped line for everything except the continuation check (which uses raw line).

Wait, but there's an issue. For the continuation check, I need the raw line to check if it starts with space/tab. But I also need to know if prev_is_continuation. Let me restructure.

Let me reconsider: what if a line is just whitespace, like `   `? stripped is empty. Is it a continuation? It starts with space, but... "comes right after a key line". Hmm. If prev_is_continuation is True and line is `   ` (whitespace), is it a continuation? Its text with spaces removed is empty, so it adds empty string after `\n`? That would add a `\n` to the value. Hmm.

Let me reconsider. "A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value: its text, with spaces around it removed, is added to the value after a `\n`."

So even if the text is empty, it adds `\n`? Let me think. If line is `   `, text with spaces removed is ``, added after `\n`. So value becomes `value\n`. Hmm, that seems odd but let me follow the spec.

Actually wait, but should an empty/whitespace line be a continuation? Let me reconsider. The spec says "Empty lines are ignored." So maybe empty lines (including whitespace-only?) are ignored, even as potential continuations.

Hmm, this is ambiguous. Let me think. "Empty lines are ignored." I think an empty line (after stripping, it's empty) is ignored. But a line with content that starts with space is a continuation.

Let me reconsider the order of checks. For a line starting with space/tab:
- If prev_is_continuation: it's a continuation (add text after \n).
- Else: normal line.

For a normal line that is empty (stripped empty): ignored.

But what about a line `   ` (whitespace only) when prev_is_continuation is True? Is it a continuation or empty? 

Let me think about the most sensible interpretation. I'll say: if the line starts with space/tab and prev_is_continuation, it's a continuation regardless of content. So `   ` would add `\n` (empty text). Hmm.

Actually, wait. Let me reconsider. Let me re-read: "A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value: its text, with spaces around it removed, is added to the value after a `\n`."

So the condition for continuation is: starts with space/tab AND (previous line was key OR continuation). The text added is the line with spaces removed. If that's empty, we add empty after \n, effectively just adding \n.

But then "Empty lines are ignored" - an empty line doesn't start with space/tab (it's empty, no characters). So empty lines are separate.

Hmm, but a whitespace-only line `   ` starts with space. So it's a continuation if prev_is_continuation.

Let me go with: continuation if (line starts with space or tab) and prev_is_continuation. Then text = line.strip(). Add value + '\n' + text.

Wait, but actually, should I add '\n' + text even if text is empty? Let me reconsider. If text is empty, value + '\n' + '' = value + '\n'. That adds a trailing newline. Hmm.

Let me reconsider. Maybe I should only add if there's content? The spec says "its text, with spaces around it removed, is added to the value after a `\n`". So it's always added after \n. Even if empty. Let me follow literally.

Hmm, but actually, let me reconsider whether whitespace-only lines should be continuations. Let me think about typical INI behavior. Usually continuation lines have content. But the spec is explicit. Let me follow it literally: if line starts with space/tab and prev_is_continuation, it's a continuation, add stripped text after \n.

Actually, wait. Let me reconsider. Let me re-read the empty line rule: "Empty lines are ignored." I'll interpret "empty" as truly empty (length 0) or whitespace-only? Let me think about which is more likely.

Hmm. Let me consider: a line that is just `\n` (empty). stripped is ''. It doesn't start with space (no chars). So it's not a continuation. It's empty, ignored. Good.

A line `   ` (spaces). It starts with space. If prev_is_continuation, it's a continuation with empty text. If not, it's a normal line, stripped is '', ignored.

I think either interpretation is probably fine for tests, but let me follow the literal spec. Let me reconsider once more.

Actually, you know what, let me reconsider. I think the cleaner interpretation: 

For continuation, the line must start with space/tab AND not be empty (well, it starts with space so it's not empty). And prev_is_continuation.

Let me just go with the literal interpretation.

Now, let me think about the value storage. Values can be multi-line (continuations). I'll store them as strings with `\n` separators.

Now for expansion.

After parsing, I have sections with keys and values. I need to expand references.

Let me store:
- `sections`: dict name -> dict key -> value (raw)
- For each (section, key), the line number.
- Order of keys in file order.

Let me think about expansion algorithm.

"After reading, values are expanded: `${key}` is replaced by the value of a key of the same section, `${section:key}` by a key of another section, and `$$` by `$`. A `$` followed by anything else is kept as it is. Keys are looked up in lower case; if a key is not in the section, it is looked up in `DEFAULT`. Referenced values are expanded too."

So expansion is recursive. `${key}`: look up key (lowercase) in current section; if not found, look up in DEFAULT. Then expand that value too.

`${section:key}`: look up key (lowercase) in section (the section name as written? or lowercased?). Hmm. "by a key of another section". Section names keep their case. So `${section:key}` - the section part is the section name. But how is it matched? Section names keep case, so I think the section part is matched as-is (case-sensitive). But keys are looked up in lowercase.

Wait, let me re-read: "Keys are looked up in lower case; if a key is not in the section, it is looked up in `DEFAULT`."

So for `${key}`: key looked up in lowercase in current section, then DEFAULT.

For `${section:key}`: section is the section name (case-sensitive match), key looked up in lowercase in that section.

Hmm, but what about `${SECTION:key}` where SECTION is uppercase? Section names keep case, so I think we match the section name exactly as written. Let me go with that.

Actually wait, let me reconsider. Let me re-read: "section names keep their case." This is about storing section names. For lookup, `${section:key}` - I'll match the section name exactly.

`$$` -> `$`.

`$` followed by anything else is kept as is. So `$x` -> `$x`, `$ ` -> `$ `, etc.

Errors:
- `unknown reference: ${...}` (the reference as written). So if `${key}` doesn't resolve, error `unknown reference: ${key}`.
- `reference cycle`.

"Keys are expanded in file order and references from left to right, depth first."

So the expansion order: for each key in file order, expand its value. Within a value, references are resolved left to right. Depth first: when we encounter `${key}`, we fully expand that value (recursively) before continuing.

"The line of an unknown reference is the line of the key whose value contains it; the line of a cycle is the line of the key that is reached a second time."

So for unknown reference: the line is where the reference appears (the line of the key whose value contains the reference).

For cycle: the line of the key reached a second time.

Let me think about the expansion algorithm with cycle detection.

I'll do a recursive expansion with a "visiting" set (or stack) to detect cycles.

Let me define a function `expand(section, key, value, visiting)`:
- Scans `value` for references.
- For each reference, resolves and recursively expands.
- If a key is currently being expanded (in visiting), it's a cycle.

Wait, but the cycle detection is at the key level. Let me think.

"reference cycle" - the line of the key that is reached a second time.

So when expanding key K in section S, we add (S, K) to visiting. If during expansion we encounter a reference to (S, K) again, that's a cycle, and the line is the line of (S, K).

Let me think about the algorithm:

```python
def expand_value(section, value, visiting):
    # visiting: set of (section, key) currently being expanded
    result = []
    i = 0
    while i < len(value):
        c = value[i]
        if c == '$':
            # check next char
            if i + 1 < len(value):
                nxt = value[i+1]
                if nxt == '$':
                    result.append('$')
                    i += 2
                    continue
                elif nxt == '{':
                    # find closing }
                    end = value.find('}', i+2)
                    if end == -1:
                        # no closing brace; $ followed by { ... kept as is?
                        # "$ followed by anything else is kept as is"
                        result.append('$')
                        i += 1
                        continue
                    ref = value[i+2:end]
                    # ref is like "key" or "section:key"
                    ...
                    i = end + 1
                    continue
                else:
                    # $ followed by something else, kept as is
                    result.append('$')
                    i += 1
                    continue
            else:
                result.append('$')
                i += 1
                continue
        else:
            result.append(c)
            i += 1
    return ''.join(result)
```

Now for the reference resolution:

`ref` is the content between `${` and `}`.
- If ref contains `:`: split into section and key. section = part before first `:`, key = part after. Look up key (lowercase) in section (case-sensitive). If not found, error `unknown reference: ${ref}`.
- Else: key = ref. Look up key (lowercase) in current section, then DEFAULT. If not found, error.

Wait, but for `${section:key}`, is the section matched case-sensitively? Let me reconsider. Section names keep case. So `${MySection:key}` looks up in section `MySection`. I'll match case-sensitively.

Hmm, but wait. Let me reconsider. Actually, let me reconsider whether the section part should be lowercased. The spec says "Keys are looked up in lower case". It doesn't say sections. And "section names keep their case". So sections are case-sensitive. OK.

Now, cycle detection. When we resolve a reference to (section, key), we need to expand that value too. Before expanding, check if (section, key) is in visiting. If so, it's a cycle.

But wait, the cycle error line is "the line of the key that is reached a second time". So when we're about to expand (section, key) and it's already in visiting, we report the line of (section, key).

Let me restructure:

```python
def expand_key(section, key, visiting):
    if (section, key) in visiting:
        raise ConfigError(key_line[(section, key)], 'reference cycle')
    visiting.add((section, key))
    value = sections[section][key]
    expanded = expand_value(section, value, visiting)
    visiting.discard((section, key))
    return expanded
```

Wait, but there's subtlety. The cycle is detected when a key is reached a second time. Let me think about the order.

Actually, let me reconsider. The `visiting` set tracks keys currently being expanded. When we start expanding a key, we add it. If we encounter a reference to a key that's already in visiting, cycle.

But the "reached a second time" - the line is the line of that key. Let me use the line of the key being re-referenced.

Hmm, let me think about a concrete example:
```
[section]
a = ${b}
b = ${a}
```
Expanding a: visiting = {a}. a's value is `${b}`. Resolve b: not in visiting. Expand b: visiting = {a, b}. b's value is `${a}`. Resolve a: a is in visiting! Cycle. Line of a.

So the error is `reference cycle` at line of a. Good.

But wait, which key's line? "the line of the key that is reached a second time". a is reached a second time (when b references a). So line of a. Yes.

Let me make sure the algorithm reports line of a. When expanding b, we encounter `${a}`, resolve to (section, a). Check visiting: a is in visiting. So raise ConfigError(line of a, 'reference cycle'). Good.

Now, order of expansion. "Keys are expanded in file order". So I iterate over keys in file order and expand each. But wait, do I expand all keys, or just report the first error?

"When the file has several errors, the first line with an error is reported". So I expand keys in file order, and the first error encountered is reported.

But here's a subtlety: when I expand key A (in file order), and A references B, I expand B recursively. If B has an error, is that reported when expanding A, or when expanding B later?

"Keys are expanded in file order and references from left to right, depth first." So depth first: when expanding A, I fully expand its references first. So if B (referenced by A) has an error, it's reported during A's expansion, before B's own expansion in file order.

Hmm, but "the first line with an error is reported". So I need to find the error with the smallest line number? Or the first error in expansion order?

Wait, let me re-read: "When the file has several errors, the first line with an error is reported". So among all errors, the one with the smallest line number? Or the first one encountered in the expansion process?

Hmm. Let me think. Reading errors come before expanding errors. Among reading errors, the first (smallest line). Among expanding errors... 

Actually, I think "the first line with an error is reported" means the error with the smallest line number. But let me reconsider.

Actually, let me reconsider. For reading errors, they're detected during parsing, line by line. The first one (smallest line) is reported.

For expanding errors, they're detected during expansion. The expansion is depth-first, file order. But the reported error is "the first line with an error". 

Hmm, let me think about whether it's the smallest line number or the first in expansion order.

Consider:
```
[section]
b = ${a}
a = ${unknown}
```
Expanding in file order: first b. b's value is `${a}`. Expand a. a's value is `${unknown}`. unknown is not found. Error `unknown reference: ${unknown}` at line of a (line 3).

Then if we continued, we'd expand a (line 4... wait a is line 3). Hmm.

Actually in this case, expanding b first triggers expanding a, which errors. The error line is 3 (line of a). 

But what if:
```
[section]
a = ${unknown}
b = ${a}
```
Expanding a first: a's value `${unknown}`, error at line 2.

So the first error in expansion order. But is it always the smallest line? Let me think of a case where expansion order differs from line order.

```
[section]
a = ${b}
b = ${unknown}
```
Expanding a first (line 2): a's value `${b}`, expand b (line 3): b's value `${unknown}`, error at line 3.

So error at line 3. If we expanded b first (line 3), same error. So same.

Another case:
```
[section]
a = ${b}
b = ${a}
c = ${unknown}
```
Expanding a (line 2): cycle at line 2 (a reached second time). Error at line 2.

If we expanded c first, error at line 4. But a is first in file order, so we expand a first, get cycle at line 2.

So the first error in expansion order (file order, depth first). Is that the same as smallest line? In this case, line 2. Yes.

Hmm, but consider:
```
[section]
a = ${c}
b = ${unknown}
c = ${a}
```
Expanding a (line 2): a's value `${c}`, expand c (line 4): c's value `${a}`, a is in visiting, cycle at line 2.

So error at line 2.

But b (line 3) has `${unknown}` which would error at line 3. But a is expanded first, so cycle at line 2 is reported.

Is line 2 the smallest? Yes. So in this case, expansion order = smallest line.

Let me think of a case where they differ. 

Actually, I think for depth-first expansion in file order, the first error encountered might not always be the smallest line number. Let me construct:

```
[section]
a = ${b}
b = ${a}
```
Wait, I did this. Cycle at line 2.

Hmm, let me think. When expanding a (line 2), we get cycle at line 2. That's the smallest line.

Let me think about when a later key's expansion produces an earlier line error. That can't happen because references only go to keys, and we expand depth-first. The error line is always the line of some key being expanded. And we expand in file order. So the first error is at the smallest line among... hmm.

Actually, wait. Let me reconsider. When we expand key A (line 2), and it references B (line 5), and B references unknown (line 6). The error is at line 6 (of unknown, which is in B's value at line 5... wait, the line of the unknown reference is the line of the key whose value contains it, which is B at line 5).

Wait, let me re-read: "The line of an unknown reference is the line of the key whose value contains it". So if B's value (B is at line 5) contains `${unknown}`, the error line is 5.

So expanding A (line 2) triggers B (line 5) triggers error at line 5.

Now if there's another key C (line 3) that references unknown directly. Expanding A first: error at line 5. Expanding C: error at line 3. But A is first in file order.

Hmm wait, but does expanding A actually complete before C? No! Depth first: expanding A fully (including B) before moving to C. So if A's expansion (via B) errors at line 5, we report line 5, and never get to C.

But the smallest line error is at line 3 (C). So expansion order != smallest line here!

Wait, let me re-read the spec: "When the file has several errors, the first line with an error is reported". Hmm. "the first line with an error". This suggests the smallest line number. But then it says "the reading errors come before the expanding ones".

Hmm, let me reconsider. Maybe "the first line with an error" means the first error encountered in the processing order (reading first, then expanding in file order depth-first).

Actually, I think there might be ambiguity, but let me reconsider. Let me re-read very carefully.

"Errors while expanding: `unknown reference: ${...}` (the reference as written) and `reference cycle`. Keys are expanded in file order and references from left to right, depth first. The line of an unknown reference is the line of the key whose value contains it; the line of a cycle is the line of the key that is reached a second time."

"When the file has several errors, the first line with an error is reported; the reading errors come before the expanding ones."

Hmm. "the first line with an error is reported". I think this means: among all the errors, report the one with the smallest line number. But the processing order (file order, depth first) determines which error is found first, and since we report the first one found... 

Wait, actually, I think the intent is: we process in a specific order, and the first error we encounter is reported. The phrase "the first line with an error" might just be describing that we report the first error (which happens to have the smallest line in most cases).

But my counterexample shows they can differ. Let me reconsider.

Actually, let me reconsider my counterexample. Is it valid?

```
[section]
a = ${b}
b = ${unknown}
c = ${d}
```
Wait, let me make it so that expanding a later key gives an earlier line.

Hmm, actually, the issue is: when we expand A first (depth first), we might encounter an error at a later line before we even get to expand C (which is at an earlier line than the error). But wait, C is at line 3, and the error from A's expansion is at line 3 (b is at line 3). Let me redo.

```
[section]
a = ${b}      # line 2
b = ${unknown} # line 3
c = ${unknown} # line 4
```
Expanding a (line 2): a references b (line 3). Expand b: b references unknown, error at line 3.

So error at line 3. Now, c (line 4) also has an error, but we report line 3 first. And line 3 is the smallest. OK.

Let me try to make the error from A's expansion be at a line LARGER than C's line.

```
[section]
a = ${b}      # line 2
b = ${unknown} # line 3
c = ${unknown} # line 1... 
```
No, c can't be at line 1 if a is at line 2.

The keys are in file order. So if A is expanded first, A's line is <= C's line. And A's expansion errors at some line >= A's line. C's error is at C's line >= A's line.

Hmm, so can A's expansion error at a line > C's line?

A is at line 2. A references B. B is at line 5. B errors at line 5. C is at line 3, errors at line 3.

So A's expansion errors at line 5, C errors at line 3. A is expanded first (file order), so we report line 5. But smallest line is 3.

Wait, but is this a valid scenario? Let me construct:

```
[section]
a = ${b}      # line 2
c = ${unknown} # line 3
d = ${unknown} # line 4
b = ${unknown} # line 5
```

Expanding a (line 2): references b (line 5). Expand b: references unknown

Time is up. Stop thinking and write the final answer now.