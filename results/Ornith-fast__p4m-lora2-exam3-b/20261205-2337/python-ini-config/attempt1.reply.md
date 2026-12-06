Looking at this task, I need to carefully implement INI parsing with continuation lines, section/key handling, and recursive reference expansion with cycle detection.

Let me analyze the key requirements:
- Parse lines tracking sections, keys, continuations, and line numbers
- Expand references (`${key}`, `${section:key}`, `$$`) recursively with depth-first, file-order processing
- Detect cycles and unknown references with proper line reporting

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

    def get_section(name):
        nonlocal current
        if name not in sections:
            sections[name] = {}
            section_order.append(name)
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
            get_section(name)
            prev_continuable = False
            continue

        if "=" in line:
            key, value = line.split("=", 1)
            key = key.strip().lower()
            value = value.strip()
            cur = sections[current]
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

Let me verify the logic once more against the spec, particularly the continuation chaining, the `$$` vs `${` handling order, and cycle line reporting.

The continuation logic correctly chains (a continuation line sets `prev_continuable = True`). The `$$` check comes before `${` so `$$$x` → `$` + `$x` correctly. Cycle detection uses the line of the key reached a second time. Reading errors (parsed line-by-line) naturally precede expansion errors.

ini_config.py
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

    def get_section(name):
        nonlocal current
        if name not in sections:
            sections[name] = {}
            section_order.append(name)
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
            get_section(name)
            prev_continuable = False
            continue

        if "=" in line:
            key, value = line.split("=", 1)
            key = key.strip().lower()
            value = value.strip()
            cur = sections[current]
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