Let me analyze this task carefully.

I need to implement a `parse(text) -> dict[str, dict[str, str]]` function in `ini_config.py` that parses an INI file into sections.

Let me break down the requirements:

## Lines

1. `[name]` starts a section; the name is the text between the brackets with spaces around it removed. A line starting with `[` without a closing `]` at its end is the error `unclosed section header`.

2. `key = value` sets a key in the current section. The key is the text before the first `=`, the value the text after it, both with spaces around them removed. Keys are case-insensitive and stored in lower case; section names keep their case.

3. Keys before the first section belong to the section `DEFAULT`, which is in the result only if it has keys.

4. A line whose first non-space character is `;` or `#` is a comment. Empty lines are ignored.

5. A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value: its text, with spaces around it removed, is added to the value after a `\n`. Anywhere else, such a line is read as a normal line.

6. Any other line without `=` is the error `missing '='`.

7. A section listed twice is the error `duplicate section: NAME`; a key set twice in the same section is `duplicate key: KEY` (with the key in lower case).

## References

After reading, values are expanded: `${key}` is replaced by the value of a key of the same section, `${section:key}` by a key of another section, and `$$` by `$`. A `$` followed by anything else is kept as it is. Keys are looked up in lower case; if a key is not in the section, it is looked up in `DEFAULT`. Referenced values are expanded too.

Errors while expanding: `unknown reference: ${...}` (the reference as written) and `reference cycle`. Keys are expanded in file order and references from left to right, depth first. The line of an unknown reference is the line of the key whose value contains it; the line of a cycle is the line of the key that is reached a second time.

## Errors

All errors raise `ConfigError`, with attributes `line` (from 1) and `reason`, and `str(error)` is `line N: reason`. When the file has several errors, the first line with an error is reported; the reading errors come before the expanding ones.

Let me think about the implementation.

### Parsing

First, I need to track line numbers. Let me split the text into lines.

Let me think about how to handle line numbers. The text is split by newlines. Line numbers start at 1.

Let me think about the parsing algorithm:

```python
def parse(text):
    lines = text.split('\n')
    # ...
```

Wait, but I need to be careful about the last line. If text ends with `\n`, split will produce an empty string at the end. Let me think... Actually, let me use `splitlines()` but that might have issues with line numbers. Let me use `split('\n')`.

Actually, let me think. If text = "a\nb\n", then `split('\n')` gives `['a', 'b', '']`. The last empty string is line 3. That's fine, it's an empty line and gets ignored.

Let me structure the parsing:

```python
def parse(text):
    lines = text.split('\n')
    sections = {}  # name -> list of (key, value, line, order)
    current = 'DEFAULT'
    sections.setdefault('DEFAULT', ...)
    
    # We need to track order of keys for expansion
    # We need to track line numbers
    
    last_key_line = None  # (section, key, line) for continuation
    ...
```

Hmm, let me think more carefully.

Let me track:
- `sections`: dict mapping section name (preserving case) to a dict of key -> (value, line)
- Actually I need to track order of keys too.

Let me think about the continuation logic. "A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value".

So I need to track whether the previous line was a "key line" (a line that set a key, i.e., `key = value`). 

Let me define: a "key line" is a line matching `key = value`. After such a line, subsequent lines starting with space/tab continue the value.

Wait, but what about a continuation line followed by another continuation line? "comes right after a key line (or after another such line)". So if line N is a key line, line N+1 starts with space (continues), line N+2 starts with space (continues again). Yes.

But what if line N is a key line, line N+1 is a continuation, line N+2 is a section header? Then line N+2 is a normal line.

Let me track `prev_was_key_line` boolean, reset it whenever we process a non-continuation line.

Actually, let me reconsider. The continuation applies to "a line that starts with a space or a tab and comes right after a key line". So the condition is:
- Line starts with space or tab
- AND the immediately preceding line was a key line (or was itself a continuation of a key line)

So I track whether the previous processed line was a key line or a continuation line. Let me call this `continuation_active`.

When I process a line:
- If it starts with space/tab AND continuation_active: it's a continuation. Add to current value. Keep continuation_active = True.
- Else: continuation_active = False. Process as normal line.

Wait, but the continuation must come "right after a key line". So after a section header or comment, continuation_active is False.

Let me re-read: "A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value".

So the "such line" refers to a continuation line. So a run of space/tab lines after a key line all continue.

OK here's my logic. Let me track `last_was_key_line`. Initially False (before any key line).

Actually, let me think about what counts as "a key line". A line `key = value`. So when I set a key, I set `last_was_key_line = True`. When I process a continuation, I keep `last_was_key_line = True`. When I process anything else (section header, comment, empty, error), I set `last_was_key_line = False`.

Wait, but there's subtlety. What if the continuation is part of a multi-line value, and then there's another continuation. Let me re-read.

"A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value: its text, with spaces around it removed, is added to the value after a `\n`."

So yes, `last_was_key_line` stays True through the continuation run.

Let me now think about the value storage. When a key is first set, value = text after `=`. When continued, value += '\n' + text (with spaces removed).

Now, for expansion, I need to know the line number of each key.

Let me store sections as: `sections[name] = {}` where `sections[name][key] = {'value': str, 'line': int, 'order': int}`.

Actually, let me keep it simpler. Let me store:
- `sections`: dict name -> dict key -> list of (value, line)

Hmm, but duplicate keys are errors. So there's at most one value per key.

Let me store `sections[name][key] = (value, line)`.

But I also need order for expansion. Let me keep a separate list of (section, key, line) in file order.

Actually, for expansion, "Keys are expanded in file order". So I need to expand keys in the order they appear in the file. Let me collect a list of (section, key, line) in order.

Let me think about the order. When a key is set, it's added in file order. Continuations modify the value but the key's position in order is its first appearance.

Let me now write the parsing:

```python
def parse(text):
    lines = text.split('\n')
    
    sections = {}  # name -> {key: (value, line)}
    order = []  # list of (section, key, line)
    current = 'DEFAULT'
    
    last_was_key_line = False
    current_value_lines = None  # for building continuation
    
    for idx, raw in enumerate(lines):
        line_no = idx + 1
        line = raw
        
        # Check for continuation
        if last_was_key_line and (line.startswith(' ') or line.startswith('\t')):
            # continuation
            # append to current value
            text_part = line.strip()
            # append to last key's value
            sec, key, ln = order[-1]  # hmm, need the last set key
            ...
            continue
        
        last_was_key_line = False
        
        # Empty line
        if line.strip() == '':
            continue
        
        # Comment
        stripped = line.lstrip()
        if stripped[:1] in (';', '#'):
            continue
        
        # Section header
        if line.startswith('['):
            # find closing ]
            if not line.endswith(']'):
                raise ConfigError(line_no, 'unclosed section header')
            name = line[1:-1].strip()
            if name in sections:
                raise ConfigError(line_no, f'duplicate section: {name}')
            sections[name] = {}
            current = name
            continue
        
        # key = value
        if '=' in line:
            key, value = line.split('=', 1)
            key = key.strip().lower()
            value = value.strip()
            if key not in sections[current]:
                sections[current][key] = (value, line_no)
                order.append((current, key, line_no))
            else:
                raise ConfigError(line_no, f'duplicate key: {key}')
            last_was_key_line = True
            continue
        
        # missing =
        raise ConfigError(line_no, "missing '='")
```

Wait, there's a problem with the continuation. I need to append to the last key's value. But `order[-1]` might not be the last key if... hmm. Actually, continuations only happen right after a key line, so `order[-1]` should be the current key being continued. But wait, what if there are continuations and the last entry in order is indeed the current key. Let me use a separate variable to track the current key being built.

Actually, let me track `current_key_info = (section, key, line)` when I set a key, and update it on continuation. Let me use a variable.

Let me reconsider. When I set a key, I create the value. When continuation happens, I append. Let me store the value as a mutable list of lines, then join at the end. Or store as string and rebuild.

Let me store the value as a list of strings (lines), and join with '\n' at the end.

```python
def parse(text):
    lines = text.split('\n')
    
    sections = {}  # name -> {key: {'value': [lines], 'line': int}}
    order = []  # list of (section, key, line)
    current = 'DEFAULT'
    
    last_was_key_line = False
    cur_key = None  # (section, key) of the key being built
    
    for idx, raw in enumerate(lines):
        line_no = idx + 1
        line = raw
        
        # Check for continuation
        if last_was_key_line and (line.startswith(' ') or line.startswith('\t')):
            text_part = line.strip()
            sec, key = cur_key
            sections[sec][key]['value'].append(text_part)
            # last_was_key_line stays True
            continue
        
        last_was_key_line = False
        
        # Empty line
        if line.strip() == '':
            continue
        
        # Comment
        stripped = line.lstrip()
        if stripped[:1] in (';', '#'):
            continue
        
        # Section header
        if line.startswith('['):
            if not line.endswith(']'):
                raise ConfigError(line_no, 'unclosed section header')
            name = line[1:-1].strip()
            if name in sections:
                raise ConfigError(line_no, f'duplicate section: {name}')
            sections[name] = {}
            current = name
            cur_key = None
            continue
        
        # key = value
        if '=' in line:
            key, value = line.split('=', 1)
            key = key.strip().lower()
            value = value.strip()
            if key not in sections[current]:
                sections[current][key] = {'value': [value], 'line': line_no}
                order.append((current, key, line_no))
                cur_key = (current, key)
            else:
                raise ConfigError(line_no, f'duplicate key: {key}')
            last_was_key_line = True
            continue
        
        # missing =
        raise ConfigError(line_no, "missing '='")
    
    # Now build the result with string values
    result = {}
    for name, keys in sections.items():
        result[name] = {k: ''.join(v['value']) for k, v in keys.items()}
    
    # Remove empty DEFAULT
    if 'DEFAULT' in result and not result['DEFAULT']:
        del result['DEFAULT']
    
    # Expansion
    ...
```

Wait, there's a subtle issue. The continuation appends to `sections[sec][key]['value']`. But `cur_key` is `(current, key)`. When a continuation happens, `current` hasn't changed (continuations come right after a key line, before any section change). So `cur_key` correctly identifies the key. Good.

But wait, there's an issue: what about the `DEFAULT` section and continuation. If keys are before the first section, they belong to DEFAULT. Continuations after those keys append to DEFAULT. That's handled since `current` starts as 'DEFAULT'.

Now, one issue: the empty DEFAULT check. `sections` might have 'DEFAULT' with no keys. Then result['DEFAULT'] is empty dict. I remove it. Good.

But actually, wait. Let me reconsider whether DEFAULT should be in `sections` from the start. If I do `sections.setdefault('DEFAULT', {})` at the start, then even with no keys, DEFAULT exists. Let me handle removal at the end.

Actually, let me not add DEFAULT initially. `current = 'DEFAULT'`, and keys get added to `sections['DEFAULT']` when the first key is set. So if no keys before first section, DEFAULT never appears. Good, no need to remove.

Hmm wait, but I reference `sections[current]` when setting a key. If current is 'DEFAULT' and it doesn't exist yet, I need to create it. Let me use `sections.setdefault(current, {})` when setting a key. Or initialize `sections['DEFAULT'] = {}` at start and remove at end if empty.

Let me initialize `sections = {'DEFAULT': {}}` and remove empty DEFAULT at end. That's cleaner.

Actually, let me reconsider. Let me just do:

```python
sections = {}
current = 'DEFAULT'
```

And when setting a key:
```python
if current not in sections:
    sections[current] = {}
```

Hmm, but for DEFAULT, I create it when first key is set. Then at the end, if DEFAULT is empty (no keys), it won't be in sections. Good.

Wait, but there might be a subtle issue. What if DEFAULT has keys, then a section, then more DEFAULT keys? No, once you set a section, current changes and stays until another section. So DEFAULT keys are all before the first section. That's fine.

Let me reconsider the empty DEFAULT removal. If I create sections['DEFAULT'] only when a key is set, then it's non-empty. So no removal needed. 

Now let me handle expansion.

### Expansion

"After reading, values are expanded: `${key}` is replaced by the value of a key of the same section, `${section:key}` by a key of another section, and `$$` by `$`. A `$` followed by anything else is kept as it is. Keys are looked up in lower case; if a key is not in the section, it is looked up in `DEFAULT`. Referenced values are expanded too."

So I need to expand references in values. References:
- `${key}` → value of key in same section (looked up in lower case; if not in section, look up in DEFAULT)
- `${section:key}` → value of key in another section
- `$$` → `$`
- `$` followed by anything else → kept as is (literal)

Wait, let me re-read: "A `$` followed by anything else is kept as it is." So `$x` (where x is not `{` or `$`) is kept as `$x` literally.

Errors:
- `unknown reference: ${...}` (the reference as written) — when a `${...}` reference can't be resolved
- `reference cycle` — when a key is reached a second time during expansion

"Keys are expanded in file order and references from left to right, depth first. The line of an unknown reference is the line of the key whose value contains it; the line of a cycle is the line of the key that is reached a second time."

So expansion is done per-key, in file order. For each key, expand its value by processing references left to right, depth first.

Let me think about the expansion algorithm. I'll write a function that expands a value given a section and a set of "visiting" keys (for cycle detection).

```python
def expand_value(value, section, visiting, sections):
    # returns expanded string
    result = []
    i = 0
    while i < len(value):
        c = value[i]
        if c == '$':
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
                        # no closing brace; ${ is kept as is? 
                        ...
                    ref = value[i+2:end]
                    # ref is either "key" or "section:key"
                    ...
                    i = end + 1
                    continue
                else:
                    # $ followed by anything else, kept as is
                    result.append(c)
                    i += 1
                    continue
            else:
                # $ at end of string, kept as is
                result.append(c)
                i += 1
                continue
        else:
            result.append(c)
            i += 1
    return ''.join(result)
```

Now for the reference resolution:

`${key}`: ref = "key". Look up key (lower case) in current section. If not found, look up in DEFAULT. If still not found, error `unknown reference: ${key}`.

`${section:key}`: ref = "section:key". Split on first ':'. section_name = part before, key = part after. Look up key (lower case) in section section_name (lower? no, section names keep case but keys are lower). Hmm, wait. Let me re-read.

"Keys are looked up in lower case; if a key is not in the section, it is looked up in `DEFAULT`."

For `${section:key}`, the section is specified. Is the section name matched by case? Section names keep their case in the result. So when referencing `${Section:key}`, do we match the section name exactly or case-insensitively?

Hmm, the spec says "Keys are looked up in lower case". It talks about keys, not sections. Let me assume section names are matched as-is (case-sensitive) for `${section:key}`. Actually wait, let me reconsider.

Actually, let me re-read: "`${section:key}` by a key of another section". And "Keys are looked up in lower case; if a key is not in the section, it is looked up in `DEFAULT`."

So for `${section:key}`, we look up key in section `section`. The section name is used as written? Let me think. The section names are stored with their case. When we do `${section:key}`, the section part... Hmm.

I think for `${section:key}`, the section name should be matched as written (case-sensitive), because section names keep their case and there's no mention of lowercasing them. But wait, that seems inconsistent. Let me think about what makes sense.

Actually, let me reconsider. The lookup logic: "Keys are looked up in lower case; if a key is not in the section, it is looked up in `DEFAULT`." This is a general rule. For `${key}`, key is looked up in current section (lowercased), then DEFAULT. For `${section:key}`, we go directly to section.

Hmm, but does `${section:key}` also fall back to DEFAULT? No, I think it goes directly to the specified section. If not found there, it's an unknown reference.

Wait, but actually let me reconsider. Let me re-read very carefully.

"`${key}` is replaced by the value of a key of the same section, `${section:key}` by a key of another section, and `$$` by `$`."

"Keys are looked up in lower case; if a key is not in the section, it is looked up in `DEFAULT`."

So the general rule is: to look up a key, lowercase it, check current section, then DEFAULT. But for `${section:key}`, the "section" is specified.

I think the interpretation is:
- `${key}`: look up key in current section (lowercased key), fall back to DEFAULT.
- `${section:key}`: look up key (lowercased) in the specified section. No DEFAULT fallback (since a specific section is given).

But wait, should section names be lowercased for matching? Let me think. Section names keep their case. So `${MySection:key}` would look in section "MySection". But what if the section is defined as "mysection"? Then it wouldn't match. Hmm.

Actually, I think section names should be matched as written. Let me go with that. But I'm not 100% sure. Let me reconsider.

Hmm, actually, let me reconsider the whole thing. The problem says "Keys are looked up in lower case". It specifically says keys, not sections. So sections are matched by their exact name. I'll go with case-sensitive section name matching for `${section:key}`.

Wait, but actually, let me reconsider. There might be a subtlety. Let me think about `${section:key}` where section matches current section. E.g., in section [A], `${A:key}`. That should work too, looking up key in section A.

OK let me also think about the fallback to DEFAULT. For `${key}` in section [A]: look up key in A, then DEFAULT. For `${section:key}`: look up in section directly.

Hmm, but what about `${key}` where the key is only in DEFAULT? Then it resolves from DEFAULT. And `${section:key}` where section is "DEFAULT"? Then it looks in DEFAULT.

Let me now think about the cycle detection and error reporting.

"Keys are expanded in file order and references from left to right, depth first. The line of an unknown reference is the line of the key whose value contains it; the line of a cycle is the line of the key that is reached a second time."

So I expand keys in file order. For each key, I call expand. During expansion, I track which keys are being expanded (the "visiting" stack). If I try to expand a key that's already in the visiting stack, it's a cycle. The error line is the line of the key reached a second time.

Wait, "the line of a cycle is the line of the key that is reached a second time." So when expanding key K, I look at its value, find references, and try to expand referenced keys. If a referenced key is already being expanded (in the current chain), then that key is "reached a second time", and the error line is that key's line.

Let me think about depth-first, left-to-right. So when expanding a value, I process references left to right. For each reference, I recursively expand the referenced key's value (depth first).

Let me structure:

```python
def expand_all(sections, order):
    # sections: name -> {key: (value, line)}  (value is string now)
    # order: list of (section, key, line)
    
    expanded = {}  # (section, key) -> expanded value
    
    def expand_key(section, key, visiting):
        # returns expanded value, or raises
        # check cache
        if (section, key) in expanded:
            return expanded[(section, key)]
        if (section, key) in visiting:
            # cycle
            line = ... # line of this key
            raise ConfigError(line, 'reference cycle')
        # get raw value
        raw_value, line = sections[section][key]
        visiting.add((section, key))
        result = expand_value(raw_value, section, visiting)
        visiting.discard((section, key))
        expanded[(section, key)] = result
        return result
```

Hmm wait, but there's a subtlety with caching and cycles. If a key is expanded successfully, cache it. If it's in the visiting set, it's a cycle.

But wait, the order of operations matters for cycle detection. Let me think.

"the line of a cycle is the line of the key that is reached a second time."

So during depth-first expansion, if we reach a key that's already in the current expansion chain, that's a cycle. The line reported is that key's line (the line where it was first defined, I think, or... "the line of the key that is reached a second time" — the key itself has a line, which is where it's defined).

Let me think about the visiting set. When I start expanding key K (line L_K), I add K to visiting. Then I process its value's references. For each reference to key M, I call expand_key(M). If M is already in visiting (i.e., M is an ancestor in the chain), then M is reached a second time → cycle, report line L_M.

Wait, "reached a second time" — M was reached once when we first started expanding it (added to visiting), and now it's reached again. So yes, report L_M.

Let me trace an example:
- [A], x = ${y}, y = ${x}
- order: (A, x, line1), (A, y, line2)
- Expand x (file order first). visiting = {A:x}. Value "${y}". Reference to y. Expand y. visiting = {A:x, A:y}. Value "${x}". Reference to x. Expand x. x is in visiting! Cycle. Report line of x = line1.

So the error is at line1 (x's line). "the line of a cycle is the line of the key that is reached a second time" — x is reached a second time (first at line1 when we started, now during y's expansion). So report x's line = line1. Yes.

Hmm wait, but let me reconsider. When we expand x the first time, we're at x's line (line1). We reference y, expand y (line2). y references x. Now we're trying to expand x again. x is reached a second time. Report x's line = line1.

But actually, the error should probably point to where the cycle is detected. Let me re-read: "the line of a cycle is the line of the key that is reached a second time." So it's the line of the key (x), which is line1. OK.

Hmm, but wait. Let me reconsider. Is it x's definition line or where x is referenced? I think it's x's definition line (the line where x is defined). Because "the line of the key" refers to the key's line, which is stored. Let me go with the key's definition line.

Now for unknown references:
"unknown reference: ${...} (the reference as written)". So if `${foo}` can't be resolved, error is `unknown reference: ${foo}`. The line is the line of the key whose value contains the reference.

Let me trace:
- [A], x = ${foo}
- Expand x. Value "${foo}". Reference to foo. Look up foo in A: not found. Look up in DEFAULT: not found (or DEFAULT doesn't exist). Error: `unknown reference: ${foo}` at x's line.

Now, the reference "as written" — for `${foo}`, it's `${foo}`. For `${section:key}`, it's `${section:key}`. So I report the exact text including braces.

Let me now think about the resolution logic more carefully.

```python
def resolve_reference(ref, current_section, visiting, sections, order_lines):
    # ref is the text inside ${...}
    # returns (section, key) to expand, or raises unknown reference
    
    if ':' in ref:
        section_name, key = ref.split(':', 1)
        key = key.strip().lower()
        # wait, should I strip the key? The spec says keys are stored lowercased with spaces removed.
        # For references, "Keys are looked up in lower case". Does it say spaces removed?
        # Hmm. Let me think. The key in the reference... let me not strip for now, just lowercase.
        # Actually, let me reconsider.
        section_name_lower = section_name.lower()  # ??? 
        ...
    else:
        key = ref.lower()
        section_name = current_section
        # fall back to DEFAULT
        ...
```

Hmm, wait. Let me reconsider whether to strip spaces in references. The spec says for `key = value`, spaces around key and value are removed. For references, it says "Keys are looked up in lower case". It doesn't explicitly say spaces are removed in references.

Let me think. `${ foo }` — is that a reference to key "foo" or to " foo "? Hmm. I think for safety, I should match exactly what's stored. Keys are stored lowercased with spaces removed. So a reference `${foo}` looks up "foo". A reference `${ foo }` would look up " foo " lowercased = " foo ", which wouldn't match "foo". 

But this is ambiguous. Let me think about what's most likely intended. I think references should be matched after lowercasing but I'm not sure about stripping. Let me not strip, just lowercase, to be safe... Actually, hmm.

Wait, let me reconsider. Let me re-read: "`${key}` is replaced by the value of a key of the same section". So `${key}` where key is the reference. "Keys are looked up in lower case". I think the key in the reference is used as-is (lowercased) to look up. I'll lowercase but not strip. Actually, let me reconsider by thinking about typical INI parsers.

Hmm, actually, I realize I'm overcomplicating. Let me just lowercase the key in the reference and look it up directly. No stripping. If tests fail, I'll reconsider.

Actually, wait. Let me reconsider the section name in `${section:key}`. Should it be lowercased? Section names keep their case. So `${MySection:key}` looks in section "MySection". But if I lowercase it, it'd look in "mysection". 

Let me think about consistency. The spec says "Keys are looked up in lower case". It's about keys. For sections, names keep their case. So I should NOT lowercase section names. Let me match section names as written.

Hmm, but that's a bit odd. Let me reconsider. Actually, you know what, let me reconsider whether sections should be case-insensitive too.

Re-reading: "section names keep their case." This is in contrast to keys which are lowercased. It's mentioned to clarify that section names are case-sensitive (kept as-is). So yes, section names are case-sensitive. `${MySection:key}` matches section "MySection" exactly.

OK so for `${section:key}`:
- section_name = ref.split(':', 1)[0] (as written, case-sensitive)
- key = ref.split(':', 1)[1].lower() (lowercased)
- Look up key in sections[section_name]. If found, expand. If not, unknown reference.

For `${key}`:
- key = ref.lower()
- Look up key in sections[current_section]. If found, expand. If not, look up in DEFAULT. If found, expand. If not, unknown reference.

Wait, but should `${key}` fall back to DEFAULT only, or also consider `${section:key}` syntax? No, `${key}` (no colon) is same-section with DEFAULT fallback. `${section:key}` is cross-section.

Hmm, wait. Let me reconsider the DEFAULT fallback for `${key}`. "if a key is not in the section, it is looked up in `DEFAULT`." So for `${key}`, first try current section, then DEFAULT.

But for `${section:key}`, no fallback (explicit section given). If not found, unknown reference.

Now, what about the case where `${section:key}` references the DEFAULT section explicitly, like `${DEFAULT:key}`? Then section_name = "DEFAULT", look up key in DEFAULT. That works.

Let me also consider: what if `${key}` where current section is DEFAULT? Then look up in DEFAULT, then DEFAULT (same). Fine.

Now, let me think about the order of expansion and error reporting. "Keys are expanded in file order". So I iterate over `order` (list of (section, key, line) in file order), and expand each. The first error encountered is raised.

But wait, there's caching. Once a key is expanded successfully, it's cached. So if key A references key B, and B was already expanded (in file order before A), B is cached. If B comes after A in file order, B gets expanded as part of A's expansion.

Hmm, but caching with cycle detection... Let me think. If I cache successfully-expanded keys, then a key that's part of a cycle would never be cached (it always errors). So no issue there.

But wait, there's a subtlety. Consider:
- [A], x = ${y}
- [A], y = hello
- order: (A, x, 1), (A, y, 2)
- Expand x first. visiting = {A:x}. Value "${y}". Reference y. Expand y. visiting = {A:x, A:y}. Value "hello". No references. y expands to "hello". Cache y. visiting = {A:x}. x expands to "hello". Cache x.
- Then expand y (already cached, return "hello").

Result: x = "hello", y = "hello". Good.

Now consider cycle:
- [A], x = ${y}
- [A], y = ${x}
- order: (A, x, 1), (A, y, 2)
- Expand x. visiting = {A:x}. Value "${y}". Reference y. Expand y. visiting = {A:x, A:y}. Value "${x}". Reference x. Expand x. x in visiting! Cycle. Report x's line = 1.

Error: line 1, reference cycle. Good.

Now, the caching: I cache a key only after successful expansion. During expansion, I use the visiting set for cycle detection. Let me make sure the cache check comes before the visiting check.

Actually, wait. Let me reconsider. If a key is in the cache, return cached value. If in visiting, cycle. Else expand.

But there's a subtle issue: what if during expansion of key A, we reference key B (not yet expanded), expand B, which references A (in visiting) → cycle at A. That's correct.

But what if B was already fully expanded and cached before A? Then referencing B returns cached value, no cycle. Good.

Let me code this up:

```python
def expand_all(order, sections):
    expanded = {}  # (section, key) -> value
    
    def expand_key(section, key, visiting):
        if (section, key) in expanded:
            return expanded[(section, key)]
        if (section, key) in visiting:
            line = sections[section][key][1]
            raise ConfigError(line, 'reference cycle')
        raw_value, line = sections[section][key]
        visiting.add((section, key))
        result = expand_value(raw_value, section, visiting)
        visiting.discard((section, key))
        expanded[(section, key)] = result
        return result
    
    for section, key, line in order:
        expand_key(section, key, set())
    
    return expanded
```

Wait, but I create a fresh visiting set for each top-level key. That's correct because each top-level key starts a new expansion chain.

Hmm, but there's a subtle issue with caching and the visiting set. When I expand a top-level key A, and it references B, B gets expanded and cached. Then when I later expand B as a top-level key, it's cached. Good.

But consider: A references B and C. B references A. So expanding A: visiting={A}, reference B, expand B: visiting={A,B}, B references A, A in visiting → cycle at A's line. Good.

Now, `expand_value`:

```python
def expand_value(value, section, visiting):
    result = []
    i = 0
    n = len(value)
    while i < n:
        c = value[i]
        if c == '$':
            if i + 1 < n:
                nxt = value[i+1]
                if nxt == '$':
                    result.append('$')
                    i += 2
                elif nxt == '{':
                    end = value.find('}', i+2)
                    if end == -1:
                        # no closing brace; ${ is kept as is?
                        result.append('${')
                        i += 2
                    else:
                        ref = value[i+2:end]
                        # resolve ref
                        expanded_section, expanded_key = resolve(ref, section, visiting)
                        val = expand_key(expanded_section, expanded_key, visiting)
                        result.append(val)
                        i = end + 1
                else:
                    # $ followed by anything else, kept as is
                    result.append(c)
                    i += 1
            else:
                # $ at end, kept as is
                result.append(c)
                i += 1
        else:
            result.append(c)
            i += 1
    return ''.join(result)
```

Wait, there's an issue. When I encounter `${`, I find the closing `}`. But what if there's a nested reference? INI references typically don't nest. Let me assume no nesting. So `${...}` where ... doesn't contain `}`.

But what about `$$`? `$$` → `$`. And `${...}` → reference. And `$x` → literal `$x`.

Hmm, but what about `$$$`? That's `$$` + `$`. `$$` → `$`, then `$` at end → literal `$`. So `$$$` → `$$`. Let me check my code: at i=0, c='$', nxt='$' → append '$', i=2. At i=2, c='$', i+1=3 >= n (n=3) → append '$', i=3. Result: '$$'. Correct.

What about `${a}$${b}`? Let me not worry about weird cases.

Now `resolve`:

```python
def resolve(ref, section, visiting):
    # ref is text inside ${...}
    if ':' in ref:
        section_name, key = ref.split(':', 1)
        key = key.lower()
        if section_name in sections:
            if key in sections[section_name]:
                return section_name, key
            else:
                raise ConfigError(sections[section_name]... , f'unknown reference: ${{{ref}}}')
        else

Time is up. Stop thinking and write the final answer now.