Let me analyze the failures.

**Failure 1: `KeyError: None` on `cur = sections[current]`**

This happens when there's a key line before any section is defined. According to the spec: "Keys before the first section belong to the section `DEFAULT`". So I need to default `current` to `"DEFAULT"` when a key line appears and `current` is `None`.

Wait, but the error is at line 58 which is `cur = sections[current]`. Let me look at the test:

```python
def test_default_section_and_empty_sections
```

The text probably has keys before any section. So `current` is `None`, and `sections[None]` fails. I need to handle the case where `current is None` by using `"DEFAULT"`.

Actually, let me reconsider. The spec says keys before the first section belong to `DEFAULT`. So when we encounter a key line and `current is None`, we should set `current = "DEFAULT"`.

But wait, there's a subtlety. The `get_section` function sets `current`. For the DEFAULT section, we should also create it lazily only if it has keys. Let me handle this: when a key line appears and `current is None`, set `current = "DEFAULT"` and create the section.

Let me modify:
```python
if "=" in line:
    key, value = line.split("=", 1)
    key = key.strip().lower()
    value = value.strip()
    if current is None:
        current = "DEFAULT"
    cur = sections.get(current)
    if cur is None:
        cur = get_section(current)
    ...
```

Actually simpler: create DEFAULT section when needed.

**Failure 2: `duplicate section` not raised**

The test:
```python
fails("[s]\n[t]\n[s]\n", 3, "duplicate section: s")
```

So a section listed twice should raise `duplicate section: NAME`. My current code doesn't check for duplicates. I need to add that check in `get_section`:

```python
def get_section(name):
    nonlocal current
    if name not in sections:
        sections[name] = {}
        section_order.append(name)
    else:
        raise ConfigError(lineno, f"duplicate section: {name}")
    current = name
    return sections[name]
```

But `lineno` is a local variable in the loop, and `get_section` is a nested function. I need to pass `lineno` to it or use nonlocal. Let me pass lineno.

Actually, `lineno` is defined in the loop body, and `get_section` is defined outside the loop. So `lineno` won't be in scope for `get_section` unless I use nonlocal or pass it. Let me pass `lineno` as a parameter.

**Failure 3: `test_default_values_are_found_from_every_section`**

```python
text = "home = /home/u\n[a]\ncache = ${home}/.cache\n[b]\nhome = /other\npath = ${home}\n"
assert parse(text) == {"DEFAULT": {"home": "/home/u"}, "a": {"cache": "/home/u/.cache"}, "b": {"home": "/other", "path": "/other"}}
```

This is the same KeyError issue - `home = /home/u` appears before any section, so `current` is `None`. Once I fix that, this should work.

Let me now rewrite the code.

For the `get_section` function, I'll pass `lineno`:

```python
def get_section(name, lineno):
    nonlocal current
    if name not in sections:
        sections[name] = {}
        section_order.append(name)
    else:
        raise ConfigError(lineno, f"duplicate section: {name}")
    current = name
    return sections[name]
```

And in the key handling:
```python
if "=" in line:
    key, value = line.split("=", 1)
    key = key.strip().lower()
    value = value.strip()
    if current is None:
        current = "DEFAULT"
    cur = sections.get(current)
    if cur is None:
        cur = get_section(current, lineno)
    if (current, key) in cur:
        raise ConfigError(lineno, f"duplicate key: {key}")
    cur[key] = value
    key_order.append((current, key))
    key_line[(current, key)] = lineno
    prev_continuable = True
    continue
```

Wait, but if `current` is None and we set it to "DEFAULT", then `sections.get("DEFAULT")` returns None (since DEFAULT hasn't been created yet), so we call `get_section("DEFAULT", lineno)` which creates it. Good.

Actually, let me simplify. Let me just always call get_section when current is None:

```python
if "=" in line:
    key, value = line.split("=", 1)
    key = key.strip().lower()
    value = value.strip()
    if current is None:
        current = "DEFAULT"
    cur = sections.get(current)
    if cur is None:
        cur = get_section(current, lineno)
    ...
```

This works.

Now, let me reconsider the continuation logic. The spec says:

"A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value: its text, with spaces around it removed, is added to the value after a `\n`. Anywhere else, such a line is read as a normal line."

So a continuation line that starts with space/tab but is NOT right after a key/continuation line should be "read as a normal line". What does "read as a normal line" mean? It means it goes through the normal parsing. If it has `=`, it's a key. If not, it's `missing '='`.

Hmm, wait. Let me think. A line starting with a space that's not a continuation... Let me re-read.

"Anywhere else, such a line is read as a normal line."

So if a line starts with a space/tab but the previous line wasn't a key/continuation, it's read normally. In my code, the continuation check is:
```python
if prev_continuable and line and (line[0] == " " or line[0] == "\t"):
```

If `prev_continuable` is False, this is skipped, and the line goes to normal parsing. In normal parsing, `stripped = line.strip()` removes leading spaces, so it's treated as a normal line. Good.

But wait, there's a subtle issue. What if a continuation line itself, when stripped, becomes empty? Like a line with just spaces. Let me check: `line` is non-empty (starts with space), `line.strip()` is empty. Then `cur[last_key] += "\n" + ""` = adds `\n`. Is that correct? The spec says "its text, with spaces around it removed, is added to the value after a `\n`". So if the text is empty, we add `\n`. Hmm, that seems odd but let me follow the spec literally.

Actually wait, let me reconsider. Let me re-read: "A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value: its text, with spaces around it removed, is added to the value after a `\n`."

So yes, even if the continuation text is empty, we add `\n`. But actually, would a line of just spaces count? It starts with a space. Hmm. Let me keep it as is for now, following the literal spec.

Actually, let me reconsider whether `line` should be checked for non-empty. The condition `line and (...)` ensures line is non-empty. A line of just spaces is non-empty (it has spaces). So it would be treated as continuation. Let me keep that.

Hmm, but actually there might be edge cases. Let me not overthink and follow the spec.

Now let me reconsider the continuation and `prev_continuable`. After a continuation line, `prev_continuable` stays True (so more continuations can chain). After a key line, it's True. After anything else, False. That matches "comes right after a key line (or after another such line)".

Now, one concern: the continuation check happens before we check if the line is a comment or section. But a continuation line "starts with a space or tab", and comments/sections don't start with space (well, `stripped[0]` would be `#` or `[`). Since continuation requires the raw line to start with space/tab, and a comment line `; comment` starts with `;` (not space), it won't be a continuation. Good. But what about `  ; comment`? That starts with space. Hmm. According to the spec, if the previous line was a key, then `  ; comment` starts with space and is a continuation, so its text `; comment` (stripped) is added to the value. Is that right?

The spec says: "A line whose first non-space character is `;` or `#` is a comment." This is a general rule. But the continuation rule says "A line that starts with a space or a tab and comes right after a key line... continues the value". 

There's a potential conflict. Which takes precedence? Let me think about the order of rules. The continuation rule is specifically about lines starting with space/tab after a key line. I think the continuation takes precedence because it's more specific. But let me reconsider.

Actually, let me re-read the spec order:
1. `[name]` section
2. `key = value`
3. Keys before first section → DEFAULT
4. Comment lines and empty lines
5. Continuation lines
6. `missing '='`
7. duplicate section/key

Hmm, the order in the spec lists comments before continuations. But logically, a line starting with space that follows a key is a continuation. Let me think about what makes sense.

Actually, I think the key insight is: a continuation line is identified by (a) starting with space/tab AND (b) previous line was key/continuation. If both are true, it's a continuation. Otherwise it's parsed normally.

For a line `  ; comment` after a key: it starts with space and previous was key, so it's a continuation. Its stripped text `; comment` is added. This seems intentional - if you want a comment, don't indent it.

But actually, I'm not 100% sure. Let me look at the test cases to figure out the intended behavior. But I don't have access to the full test file. Let me just go with: continuation takes precedence when the line starts with space/tab and prev was continuuable.

Hmm, wait. Let me reconsider. Let me re-read very carefully:

"A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the value: its text, with spaces around it removed, is added to the value after a `\n`. Anywhere else, such a line is read as a normal line."

"Anywhere else, such a line is read as a normal line." - "such a line" refers to "a line that starts with a space or a tab". So a line starting with space/tab that is NOT after a key/continuation is read as a normal line. This confirms: continuation takes precedence.

So my logic is correct. A `  ; comment` after a key is a continuation. OK.

But wait, there's still the question of whether a comment line (first non-space char is `;` or `#`) should be checked first. Let me re-read: "A line whose first non-space character is `;` or `#` is a comment." 

I think the continuation rule overrides. Because the continuation is specifically about lines starting with space/tab. A comment's first non-space char is `;` or `#`, meaning it does NOT start with space (unless indented). If indented and after a key, it's a continuation per the more specific rule.

Hmm, but this is ambiguous. Let me think about which interpretation the tests use. Since I can't see the tests, let me go with the interpretation that continuation takes precedence (my current logic), since the spec explicitly says "Anywhere else, such a line is read as a normal line" implying continuation is checked first.

Actually, wait. Let me reconsider. Let me re-read one more time. The way I read it:

- Rule A: line starts with space/tab AND after key/continuation → continuation
- Rule B: anywhere else, "such a line" (starts with space/tab) → normal line

So the distinction is only about whether it comes after a key/continuation. Both branches handle lines starting with space/tab. Lines NOT starting with space/tab go through normal parsing regardless.

So the flow is:
1. If line starts with space/tab:
   a. If after key/continuation → continuation
   b. Else → normal line
2. If line doesn't start with space/tab → normal line

This is exactly my logic. Good.

Now, let me also double check: in normal line parsing, after the continuation check fails, we do `stripped = line.strip()`. For a line starting with space that's not a continuation, `stripped` removes the leading space, and we check if it's empty, comment, section, key, or missing `=`. That's "read as a normal line". Good.

Now let me reconsider the DEFAULT section handling for the `lookup` function. The spec says: "if a key is not in the section, it is looked up in `DEFAULT`." My `lookup` does this. Good.

But there's a subtlety: what if the referenced section doesn't exist at all? E.g., `${nonexistent:key}`. Then `sections.get("nonexistent")` is None, and `ref_key in sections.get("DEFAULT", {})` - if key not in DEFAULT, returns None → unknown reference. Good.

Now, let me reconsider the expansion order and caching. The spec says: "Keys are expanded in file order and references from left to right, depth first."

My approach: iterate keys in file order (`key_order`), expand each. Use a cache so each key is expanded once. This gives "file order" for the top-level keys. For references, `expand_value` processes left to right, and recursively expands references depth-first. Good.

But wait, there's a subtlety with the cache and cycle detection. Let me think.

Consider:
```
[a]
x = ${b:y}
[b]
y = ${a:x}
```

Processing order: `(a, x)` first. We add `(a, x)` to `expanding`. Expand `${b:y}`. Look up `(b, y)`. Not in expanding. Add `(b, y)` to expanding. Expand `${a:x}`. Look up `(a, x)`. It IS in expanding → cycle. Report line of `(a, x)`. Good.

The cycle line is "the line of the key that is reached a second time". When we're expanding `(b, y)` and encounter `${a:x}`, we look up `(a, x)` which is in expanding. So `(a, x)` is reached a second time. We report `key_line[(a, x)]`. Good.

Now, the cache. When we finish expanding `(a, x)`, we store it in `expanded_cache`. Later, if another key references `(a, x)`, we use the cached value. But wait - the cached value is the fully expanded value. Is that correct?

Consider:
```
[a]
x = ${b:y}
[b]
y = hello
z = ${x}
```

Processing order: `(a, x)`, `(b, y)`, `(b, z)`.

Expand `(a, x)`: `${b:y}` → lookup `(b, y)` = "hello" → "hello". Cache `(a, x)` = "hello".
Expand `(b, y)`: already... wait, `(b, y)` is not in cache yet. Expand "hello" → "hello". Cache `(b, y)` = "hello".
Expand `(b, z)`: `${x}` → section is `b`, so lookup `(b, x)`. Not in `b`. Look in DEFAULT - not there. None → unknown reference.

Hmm wait, that's a problem. `${x}` in section `b` - the spec says `${key}` is replaced by the value of a key of the same section. So `${x}` in section `b` looks for `x` in section `b`. It's not there. Then "if a key is not in the section, it is looked up in `DEFAULT`". So look for `x` in DEFAULT. Not there. → unknown reference.

But intuitively, the user might expect `${x}` to reference the `x` in section `a`. But per spec, `${key}` refers to same section first, then DEFAULT. So it wouldn't find `a`'s x. That's per spec. OK.

Let me reconsider the caching issue more carefully. The concern is: does caching a value break cycle detection or correct expansion?

Since references are expanded depth-first and cached, once `(b, y)` is expanded to "hello", any future reference to it uses "hello". This is correct because "hello" has no references.

But what about a case where the cached value still contains references? That can't happen because we fully expand before caching. `expand_value` recursively expands all references. So the cached value is fully expanded. Good.

But wait, there's a subtle issue with cycle detection and caching. Consider:

```
[a]
x = ${y}
y = ${x}
```

Wait, both in section a. Processing order: `(a, x)`, `(a, y)`.

Expand `(a, x)`: adding `(a, x)` to expanding. `${y}` → section a, lookup `(a, y)`. Not in expanding. Add `(a, y)`. Expand `${x}` → lookup `(a, x)`. In expanding → cycle. Report line of `(a, x)`.

Good.

Now, is there a case where caching causes a wrong result? Let me think... The cache stores fully-expanded values. Since expansion is deterministic and references are fully resolved, caching is safe. The only concern is cycle detection, which uses the `expanding` set (not the cache). Since we add to `expanding` before recursing and remove after, and cache only after full expansion, cycles are detected correctly.

Actually wait, there's a subtle issue. Consider a key that's referenced multiple times but the first expansion encounters it in a cycle-free path, caches it, and then a second reference... no, that's fine.

Hmm, but actually let me reconsider. What if a key is expanded, cached, and then later the same key is referenced but we want to detect a cycle through it? No - if it's already cached (fully expanded), there's no cycle through it because it's fully resolved. Caching happens after full expansion, so no pending references. Good.

OK here's another subtle concern. The `expanding` set and the cache. When we process keys in file order, and a key is already cached, we skip it. But what if the key was cached during expansion of an earlier key? Then it's fully expanded and we just reuse. Good.

Let me now also handle: what if `current` is None when we hit a continuation line? That shouldn't happen because continuations only occur after key lines, and key lines set `current` (to DEFAULT if None). So `current` is never None during a continuation. Good.

Let me also reconsider: the spec says "Keys before the first section belong to the section `DEFAULT`, which is in the result only if it has keys." My code creates DEFAULT lazily when a key appears before any section. And DEFAULT is only in `section_order` if created. And it's only in the result if it has keys (which it is, since we only create it when adding a key). Good.

But wait, there's an ordering concern. If DEFAULT is created first (before section [a]), then `section_order` = ["DEFAULT", "a", "b"]. The result dict order would be DEFAULT, a, b. The test expects `{"DEFAULT": ..., "a": ..., "b": ...}`. Good, order matches.

But what if a section comes before DEFAULT keys? Like:
```
[a]
x = 1
home = /home/u
```
Then section_order = ["a"], and when we hit `home`, current is None → DEFAULT. section_order = ["a", "DEFAULT"]. Result: {"a": ..., "DEFAULT": ...}. Is that the expected order? The spec doesn't specify result order strictly, but tests might check. Let me not worry unless a test fails.

Now let me write the final code.

Actually, let me reconsider the `get_section` and `lineno` scoping. In Python, nested functions can read variables from the enclosing scope (closure), but `lineno` is a loop variable. If `get_section` reads `lineno` from the enclosing scope, it'll read the current value of `lineno` at call time. Since `get_section` is called within the loop iteration where `lineno` is set, it'll read the correct value. But to be safe and clear, let me pass `lineno` as a parameter.

Let me rewrite:

```python
class ConfigError(Exception):
    def __init__(self, line, reason):
        super().__init__(f"line {line}: {reason}")
        self.line = line
        self.reason = reason


def parse(text):
    lines = text.split("\n")

    sections = {}          # name -> {key: value}
    section_order = []     # section names in first-seen order
    key_order = []         # (section, key) in file order
    key_line = {}          # (section, key) -> line number
    current = None
    prev_continuable = False

    def get_section(name, lineno):
        nonlocal current
        if name not in sections:
            sections[name] = {}
            section_order.append(name)
        else:
            raise ConfigError(lineno, f"duplicate section: {name}")
        current = name
        return sections[name]

    for idx, raw in enumerate(lines):
        lineno = idx + 1
        line = raw.rstrip("\r")

        # Continuation: starts with space/tab and previous line was key/continuation
        if prev_continuable and line and (line[0] == " " or line[0] == "\t"):
            cur = sections[current]
            last_key = key_order[-1][1]
            cur[last_key] += "\n" + line.strip()
            prev_continuable = True
            continue

        stripped = line.strip()

        if stripped == "":
            prev_continuable = False
            continue
        if stripped[0] in (";", "#"):
            prev_continuable = False
            continue
        if stripped[0] == "[":
            if stripped[-1] != "]":
                raise ConfigError(lineno, "unclosed section header")
            name = stripped[1:-1].strip()
            get_section(name, lineno)
            prev_continuable = False
            continue

        if "=" in line:
            key, value = line.split("=", 1)
            key = key.strip().lower()
            value = value.strip()
            if current is None:
                current = "DEFAULT"
            cur = sections.get(current)
            if cur is None:
                cur = get_section(current, lineno)
            if (current, key) in cur:
                raise ConfigError(lineno, f"duplicate key: {key}")
            cur[key] = value
            key_order.append((current, key))
            key_line[(current, key)] = lineno
            prev_continuable = True
            continue

        raise ConfigError(lineno, "missing '='")

    # ---- Reference expansion ----
    expanded_cache = {}
    expanding = set()

    def lookup(ref_section, ref_key):
        sec = sections.get(ref_section)
        if sec is not None and ref_key in sec:
            return sec[ref_key]
        if ref_key in sections.get("DEFAULT", {}):
            return sections["DEFAULT"][ref_key]
        return None

    def expand_value(section, value, lineno):
        out = []
        i = 0
        n = len(value)
        while i < n:
            c = value[i]
            if c != "$":
                out.append(c)
                i += 1
                continue
            if i + 1 >= n:
                out.append("$")
                i += 1
                continue
            nxt = value[i + 1]
            if nxt == "$":
                out.append("$")
                i += 2
                continue
            if nxt == "{":
                end = value.find("}", i + 2)
                if end == -1:
                    out.append("$")
                    i += 1
                    continue
                ref = value[i + 2:end]
                if ":" in ref:
                    ref_section, ref_key = ref.split(":", 1)
                    ref_key = ref_key.strip().lower()
                else:
                    ref_section = section
                    ref_key = ref.strip().lower()
                resolved = lookup(ref_section, ref_key)
                if resolved is None:
                    raise ConfigError(lineno, f"unknown reference: ${{{ref}}}")
                key = (ref_section, ref_key)
                if key in expanding:
                    raise ConfigError(key_line[key], "reference cycle")
                expanding.add(key)
                out.append(expand_value(ref_section, resolved, key_line[key]))
                expanding.discard(key)
                i = end + 1
                continue
            out.append("$")
            i += 1
        return "".join(out)

    for section, key in key_order:
        if (section, key) in expanded_cache:
            continue
        expanding.add((section, key))
        expanded_cache[(section, key)] = expand_value(
            section, sections[section][key], key_line[(section, key)]
        )
        expanding.discard((section, key))

    result = {}
    for name in section_order:
        result[name] = {
            k: expanded_cache[(name, k)] for k in sections[name]
        }
    return result
```

Wait, there's an issue with the `ref_key` stripping. Let me reconsider. The spec says: "Keys are looked up in lower case". It doesn't say to strip spaces around the key in the reference. Let me re-read.

"`${key}` is replaced by the value of a key of the same section, `${section:key}` by a key of another section".

Hmm, for `${section:key}`, should I strip spaces around section and key? The spec doesn't explicitly say. Let me think about the example test:

```python
text = "home = /home/u\n[a]\ncache = ${home}/.cache\n[b]\nhome = /other\npath = ${home}\n"
```

Here `${home}` - no spaces. My code does `ref.strip().lower()` for the single-key case. Is stripping correct? Consider `${ home }`. Should that reference key `home`? The spec says "Keys are looked up in lower case". It doesn't mention stripping. Hmm.

Let me be careful. For the section:key case, `${section:key}`, the section and key are separated by `:`. Should I strip? Let me think about what's most likely intended.

Actually, let me reconsider. The spec for key=value says "both with spaces around them removed". For references, it just says keys are looked up in lower case. So maybe I shouldn't strip the reference keys?

But that seems fragile. Let me look at the test more carefully. The tests that pass currently include things. Let me check which tests passed. "3 failed, 7 passed". The 7 passed tests don't include the default values one (it failed). Let me think about what the passing tests check.

Hmm, I don't have full visibility. Let me consider both interpretations and pick the safer one.

Actually, let me reconsider. The reference format `${key}` and `${section:key}`. If I don't strip, then `${ home }` would look for key ` home ` which wouldn't match `home`. That seems wrong. But the spec is silent.

Let me look at the failing test again:
```python
assert parse(text) == {"DEFAULT": {"home": "/home/u"}, "a": {"cache": "/home/u/.cache"}, "b": {"home": "/other", "path": "/other"}}
```

Here `${home}` has no spaces. So stripping or not stripping gives the same result. The failure was the KeyError, not the stripping.

Let me keep the stripping for robustness, but let me reconsider whether it could break a test. If a test has `${home}` (no spaces), stripping is a no-op. If a test has `${section:key}` with no spaces, stripping is a no-op. So stripping only matters if there are spaces, which the spec doesn't clarify. I'll keep stripping since it's more forgiving and likely matches intent.

Hmm, actually wait. Let me reconsider. What if there's a test like `${a:b}` where the intent is exact matching? Stripping `a` and `b` gives `a` and `b`, same result. So stripping is safe for the common case.

But what about a section name with spaces? Like `${my section:key}`? Stripping gives `my section`. Hmm, section names keep their case but could they have spaces? The spec says section name is "the text between the brackets with spaces around it removed". So spaces inside are kept. If a reference uses `${my section:key}`, stripping the section part gives `my section`. That matches. OK, stripping is fine.

Actually, let me reconsider the stripping of the section part. In `${section:key}`, I split on `:` first, then strip each part. Let me make sure I strip the section part too. Currently:
```python
if ":" in ref:
    ref_section, ref_key = ref.split(":", 1)
    ref_key = ref_key.strip().lower()
```
I don't strip `ref_section`! Let me add that. Actually, should I strip the section name? Let me think. `${ section:key }` → ref = " section:key ". Split on `:` → ref_section = " section", ref_key = "key ". I strip ref_key but not ref_section. Let me strip both for consistency.

Hmm, but wait. What if the section name legitimately has leading/trailing spaces that matter? Unlikely. Let me strip both.

Actually, let me reconsider. Let me not overthink. Let me strip both ref_section and ref_key.

```python
if ":" in ref:
    ref_section, ref_key = ref.split(":", 1)
    ref_section = ref_section.strip()
    ref_key = ref_key.strip().lower()
else:
    ref_section = section
    ref_key = ref.strip().lower()
```

Wait, but should ref_section be lowercased? Section names keep their case. So no, ref_section should NOT be lowercased. Good, I only lowercase ref_key.

Hmm, but actually, let me reconsider whether to strip at all. Let me reconsider the exact spec wording once more: "After reading, values are expanded: `${key}` is replaced by the value of a key of the same section, `${section:key}` by a key of another section, and `$$` by `$`."

And: "Keys are looked up in lower case; if a key is not in the section, it is looked up in `DEFAULT`."

So the reference `${key}` - the "key" is the text between `${` and `}`. Is it stripped? The spec doesn't say. But given the key=value stripping convention, I'll assume references are also stripped. Actually, you know what, let me reconsider.

Let me think about it from the test's perspective. The passing tests presumably test references. Let me guess what they test. The failing test `test_default_values_are_found_from_every_section` uses `${home}` without spaces. Other reference tests probably use `${key}` and `${section:key}` without spaces too. So stripping doesn't matter for those.

But there might be a test that checks exact behavior with spaces. Without seeing it, I'll go with stripping as it's the more sensible interpretation.

Hmm, actually, let me reconsider. There's risk either way. Let me think about which is more likely to be tested.

Actually, I realize I should reconsider. Let me re-read: "the reference as written" for the unknown reference error. "Errors while expanding: `unknown reference: ${...}` (the reference as written)". So when reporting an unknown reference, we use "the reference as written". This suggests the ref string is used as-is (between `${` and `}`) for the error message. So `${home}` → "unknown reference: ${home}". My code uses `ref` (the content between braces) and formats as `${{{ref}}}` = `${ref}`. So `${home}` → `${home}`. Good.

If I strip ref for lookup but use unstripped ref for the error message, there could be inconsistency, but that's fine.

OK let me just go with stripping for lookup. Let me finalize.

Actually, let me reconsider one more time about whether to strip. Let me look at the exact phrasing for the value: "The key is the text before the first `=`, the value the text after it, both with spaces around them removed." This is explicit for key=value. For references, no such statement. 

I'll make a decision: I'll strip the reference key and section. This is consistent with the key=value convention and handles the common case. If tests fail, I'll reconsider.

Wait, actually, I want to be more careful. Let me reconsider not stripping. If the test has `${home}` and I don't strip, lookup key = "home" (lowercased). Same result. If the test has `${home}` and I strip, same. So for no-space cases, no difference.

The only difference is with spaces. And the spec doesn't clarify. So either way, no-space tests pass. I'll strip for robustness.

Hmm, but actually, there's a subtle risk. What if a test deliberately tests `${ home }` expecting it to be an unknown reference (because the key is ` home ` with spaces, which doesn't exist)? Then stripping would make it find `home`. But that seems like an unusual test. More likely, a test would expect `${ home }` to resolve to `home`. I'll strip.

OK, let me also double-check the `$$` handling. "`$$` by `$`". My code: if nxt == "$", append "$", i += 2. Good. "A `$` followed by anything else is kept as it is." So `$x` → `$x` (kept). My code: if nxt is not `$` and not `{`, append "$", i += 1. Then next iteration processes `x` normally. So `$x` → `$` + `x` = `$x`. Good.

What about `$` at end of string? `if i + 1 >= n: out.append("$"); i += 1`. Good.

What about `${` with no closing `}`? `end = value.find("}", i + 2); if end == -1: out.append("$"); i += 1`. So `${` without `}` → kept as `$` and then `{` processed normally → `${`. Good, "A `$` followed by anything else is kept as it is" - well, `${` is `$` followed by `{`, which is a reference attempt. If no closing `}`, we keep the `$` and move on. The `{` then becomes a literal. So `${` → `${`. Reasonable.

Now, what about `${}` (empty ref)? ref = "". `:` not in ref. ref_key = "".strip().lower() = "". lookup(section, "") → None (unless there's an empty key, unlikely). → unknown reference: ${}. Edge case, probably not tested.

OK, I think the logic is sound. Let me also reconsider the cycle detection line reporting once more.

"the line of a cycle is the line of the key that is reached a second time."

In my code, when expanding key K (in `expanding`), and we encounter a reference to key J, and J is in `expanding`, then J is reached a second time. We report `key_line[J]`. Good.

But wait, there's a subtlety. The `expanding` set contains keys that are currently being expanded (on the recursion stack). When we start expanding a top-level key, we add it. When we recurse into a reference, we add that. So if we encounter a reference to a key that's on the stack, it's a cycle. The "key reached a second time" is the one on the stack (J). We report its line. Good.

Let me trace through:
```
[a]
x = ${y}   (line 2)
y = ${x}   (line 3)
```
Process `(a, x)`: add to expanding. Expand `${y}`. lookup `(a, y)`. Not in expanding. Add `(a, y)`. Expand `${x}`. lookup `(a, x)`. In expanding → cycle. Report `key_line[(a, x)]` = 2.

Is that correct? The cycle is x → y → x. The key reached a second time is x (first reached when we started expanding x, second reached when y references x). So report line of x = 2. Good.

Now let me reconsider: what if the cycle is detected at the top level differently. Actually, my trace seems right.

Let me also handle a potential issue: the `expanding` set uses `(section, key)` tuples. But `lookup` returns values, and I compute `key = (ref_section, ref_key)`. This matches the `key_order` format. Good.

But wait, there's a subtle issue. The `expanding` set is shared across all top-level key expansions. When I finish expanding a top-level key, I remove it from `expanding`. But references within it were also added and removed during recursion. So after finishing a top-level key, `expanding` should be empty (all added keys were removed). Let me verify: for each key added, it's removed after its `expand_value` returns. So yes, `expanding` is empty between top-level iterations. Good.

Actually, hold on. There's a caching subtlety with cycle detection. Consider:

```
[a]
x = ${y}
y = ${x}
```

Process `(a, x)`: add `(a,x)`. Expand `${y}`. lookup `(a,y)`. Not expanding. Add `(a,y)`. Expand `${x}`. lookup `(a,x)`. In expanding → cycle, report line 2. Good.

Now consider a non-cycle that gets cached:
```
[a]
x = hello
y = ${x}
```
Process `(a, x)`: add `(a,x)`. Expand "hello" → "hello". Cache `(a,x)` = "hello". Remove `(a,x)`.
Process `(a, y)`: add `(a,y)`. Expand `${x}`. lookup `(a,x)`. Not in expanding (was removed). But it's in cache! Wait, my code doesn't check cache in `expand_value`. It just recurses. So it expands `(a, x)` again → "hello". That's fine, just redundant. Cache `(a,y)` = "hello". Remove `(a,y)`.

Hmm, so I don't use the cache inside `expand_value`. I only use it to skip top-level keys. That's fine for correctness. The cache avoids re-expanding, but since expansion is idempotent, not using it inside is also correct (just slightly less efficient). Actually, let me keep the cache for top-level skipping only, which is what I have.

Wait, but actually there's a subtle correctness issue with NOT using the cache inside expand_value. Consider a cycle that only forms through re-expansion... no, cycles are detected via the `expanding` set which is per-recursion-stack. The cache doesn't affect cycle detection. Let me think if there's any case where not using the cache inside causes a wrong cycle detection.

Consider:
```
[a]
x = ${y} ${y}
y = ${x}
```
Process `(a, x)`: add `(a,x)`. Expand `${y} ${y}`. First `${y}`: lookup `(a,y)`.

Time is up. Stop thinking and write the final answer now.