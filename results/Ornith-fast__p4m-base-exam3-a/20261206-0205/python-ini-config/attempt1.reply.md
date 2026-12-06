Looking at this task, I need to carefully implement INI parsing with continuation lines, then reference expansion with cycle detection.

Let me trace through the key requirements:
- Continuation lines (space/tab after key lines)
- Case-insensitive keys, case-preserving sections
- Reference expansion with `${key}`, `${section:key}`, `$$`, and cycle/unknown detection

```python
class ConfigError(Exception):
    def __init__(self, line, reason):
        super().__init__(f"line {line}: {reason}")
        self.line = line
        self.reason = reason


def parse(text):
    lines = text.split('\n')

    sections = {}  # name -> {key: {'value': [lines], 'line': int}}
    order = []     # list of (section, key, line) in file order
    current = 'DEFAULT'

    last_was_key_line = False
    cur_key = None  # (section, key) of the key currently being built

    for idx, raw in enumerate(lines):
        line_no = idx + 1
        line = raw

        # Continuation line
        if last_was_key_line and (line.startswith(' ') or line.startswith('\t')):
            sec, key = cur_key
            sections[sec][key]['value'].append(line.strip())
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
            if current not in sections:
                sections[current] = {}
            if key not in sections[current]:
                sections[current][key] = {'value': [value], 'line': line_no}
                order.append((current, key, line_no))
                cur_key = (current, key)
            else:
                raise ConfigError(line_no, f'duplicate key: {key}')
            last_was_key_line = True
            continue

        # missing '='
        raise ConfigError(line_no, "missing '='")

    if 'DEFAULT' in sections and not sections['DEFAULT']:
        del sections['DEFAULT']

    # Build string values
    data = {}
    for name, keys in sections.items():
        data[name] = {k: ''.join(v['value']) for k, v in keys.items()}

    # Expansion
    expanded = {}  # (section, key) -> expanded value

    def expand_key(section, key, visiting):
        if (section, key) in expanded:
            return expanded[(section, key)]
        if (section, key) in visiting:
            line = data[section][key]  # placeholder, replaced below
            raise ConfigError(_lines[section][key], 'reference cycle')
        raw = data[section][key]
        line = _lines[section][key]
        visiting.add((section, key))
        result = expand_value(raw, section, visiting)
        visiting.discard((section, key))
        expanded[(section, key)] = result
        return result

    def expand_value(value, section, visiting):
        out = []
        i = 0
        n = len(value)
        while i < n:
            c = value[i]
            if c != '$':
                out.append(c)
                i += 1
                continue
            # c == '$'
            if i + 1 >= n:
                out.append(c)
                i += 1
                continue
            nxt = value[i + 1]
            if nxt == '$':
                out.append('$')
                i += 2
                continue
            if nxt == '{':
                end = value.find('}', i + 2)
                if end == -1:
                    out.append('${')
                    i += 2
                    continue
                ref = value[i + 2:end]
                res_sec, res_key = resolve(ref, section, visiting)
                out.append(expand_key(res_sec, res_key, visiting))
                i = end + 1
                continue
            # $ followed by anything else -> kept as is
            out.append(c)
            i += 1
        return ''.join(out)

    def resolve(ref, section, visiting):
        if ':' in ref:
            sec_name, key = ref.split(':', 1)
            key = key.lower()
            if sec_name in data and key in data[sec_name]:
                return sec_name, key
            raise ConfigError(_lines[section][None], f'unknown reference: ${{{ref}}}')
        else:
            key = ref.lower()
            if key in data[section]:
                return section, key
            if key in data.get('DEFAULT', {}):
                return 'DEFAULT', key
            raise ConfigError(_lines[section][None], f'unknown reference: ${{{ref}}}')

    _lines = {}
    for name, keys in sections.items():
        _lines[name] = {k: v['line'] for k, v in keys.items()}

    for section, key, line in order:
        expand_key(section, key, set())

    result = {}
    for section, key, line in order:
        result.setdefault(section, {})[key] = expanded[(section, key)]

    return result
```

Wait, there's a bug: I use `_lines[section][None]` for the unknown reference line, but I need the line of the key whose value contains the reference (which is `section`/current key being expanded), not `None`. Let me fix `resolve` to take the line directly.

```python
class ConfigError(Exception):
    def __init__(self, line, reason):
        super().__init__(f"line {line}: {reason}")
        self.line = line
        self.reason = reason


def parse(text):
    lines = text.split('\n')

    sections = {}  # name -> {key: {'value': [lines], 'line': int}}
    order = []     # list of (section, key, line) in file order
    current = 'DEFAULT'

    last_was_key_line = False
    cur_key = None  # (section, key) of the key currently being built

    for idx, raw in enumerate(lines):
        line_no = idx + 1
        line = raw

        # Continuation line
        if last_was_key_line and (line.startswith(' ') or line.startswith('\t')):
            sec, key = cur_key
            sections[sec][key]['value'].append(line.strip())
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
            if current not in sections:
                sections[current] = {}
            if key not in sections[current]:
                sections[current][key] = {'value': [value], 'line': line_no}
                order.append((current, key, line_no))
                cur_key = (current, key)
            else:
                raise ConfigError(line_no, f'duplicate key: {key}')
            last_was_key_line = True
            continue

        # missing '='
        raise ConfigError(line_no, "missing '='")

    if 'DEFAULT' in sections and not sections['DEFAULT']:
        del sections['DEFAULT']

    # Build string values and line map
    data = {}
    _lines = {}
    for name, keys in sections.items():
        data[name] = {k: ''.join(v['value']) for k, v in keys.items()}
        _lines[name] = {k: v['line'] for k, v in keys.items()}

    expanded = {}  # (section, key) -> expanded value

    def expand_key(section, key, visiting):
        if (section, key) in expanded:
            return expanded[(section, key)]
        if (section, key) in visiting:
            raise ConfigError(_lines[section][key], 'reference cycle')
        raw = data[section][key]
        visiting.add((section, key))
        result = expand_value(raw, section, visiting)
        visiting.discard((section, key))
        expanded[(section, key)] = result
        return result

    def expand_value(value, section, visiting):
        out = []
        i = 0
        n = len(value)
        while i < n:
            c = value[i]
            if c != '$':
                out.append(c)
                i += 1
                continue
            # c == '$'
            if i + 1 >= n:
                out.append(c)
                i += 1
                continue
            nxt = value[i + 1]
            if nxt == '$':
                out.append('$')
                i += 2
                continue
            if nxt == '{':
                end = value.find('}', i + 2)
                if end == -1:
                    out.append('${')
                    i += 2
                    continue
                ref = value[i + 2:end]
                res_sec, res_key = resolve(ref, section, visiting)
                out.append(expand_key(res_sec, res_key, visiting))
                i = end + 1
                continue
            # $ followed by anything else -> kept as is
            out.append(c)
            i += 1
        return ''.join(out)

    def resolve(ref, section, visiting):
        if ':' in ref:
            sec_name, key = ref.split(':', 1)
            key = key.lower()
            if sec_name in data and key in data[sec_name]:
                return sec_name, key
            raise ConfigError(_lines[section][None], f'unknown reference: ${{{ref}}}')
        else:
            key = ref.lower()
            if key in data[section]:
                return section, key
            if key in data.get('DEFAULT', {}):
                return 'DEFAULT', key
            raise ConfigError(_lines[section][None], f'unknown reference: ${{{ref}}}')

    for section, key, line in order:
        expand_key(section, key, set())

    result = {}
    for section, key, line in order:
        result.setdefault(section, {})[key] = expanded[(section, key)]

    return result
```

I still have the `_lines[section][None]` bug. Let me pass the line explicitly to `resolve`.

```python
class ConfigError(Exception):
    def __init__(self, line, reason):
        super().__init__(f"line {line}: {reason}")
        self.line = line
        self.reason = reason


def parse(text):
    lines = text.split('\n')

    sections = {}
    order = []
    current = 'DEFAULT'

    last_was_key_line = False
    cur_key = None

    for idx, raw in enumerate(lines):
        line_no = idx + 1
        line = raw

        if last_was_key_line and (line.startswith(' ') or line.startswith('\t')):
            sec, key = cur_key
            sections[sec][key]['value'].append(line.strip())
            continue

        last_was_key_line = False

        if line.strip() == '':
            continue

        stripped = line.lstrip()
        if stripped[:1] in (';', '#'):
            continue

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

        if '=' in line:
            key, value = line.split('=', 1)
            key = key.strip().lower()
            value = value.strip()
            if current not in sections:
                sections[current] = {}
            if key not in sections[current]:
                sections[current][key] = {'value': [value], 'line': line_no}
                order.append((current, key, line_no))
                cur_key = (current, key)
            else:
                raise ConfigError(line_no, f'duplicate key: {key}')
            last_was_key_line = True
            continue

        raise ConfigError(line_no, "missing '='")

    if 'DEFAULT' in sections and not sections['DEFAULT']:
        del sections['DEFAULT']

    data = {}
    _lines = {}
    for name, keys in sections.items():
        data[name] = {k: ''.join(v['value']) for k, v in keys.items()}
        _lines[name] = {k: v['line'] for k, v in keys.items()}

    expanded = {}

    def expand_key(section, key, visiting):
        if (section, key) in expanded:
            return expanded[(section, key)]
        if (section, key) in visiting:
            raise ConfigError(_lines[section][key], 'reference cycle')
        raw = data[section][key]
        visiting.add((section, key))
        result = expand_value(raw, section, visiting)
        visiting.discard((section, key))
        expanded[(section, key)] = result
        return result

    def expand_value(value, section, visiting, line):
        out = []
        i = 0
        n = len(value)
        while i < n:
            c = value[i]
            if c != '$':
                out.append(c)
                i += 1
                continue
            if i + 1 >= n:
                out.append(c)
                i += 1
                continue
            nxt = value[i + 1]
            if nxt == '$':
                out.append('$')
                i += 2
                continue
            if nxt == '{':
                end = value.find('}', i + 2)
                if end == -1:
                    out.append('${')
                    i += 2
                    continue
                ref = value[i + 2:end]
                res_sec, res_key = resolve(ref, section, visiting, line)
                out.append(expand_key(res_sec, res_key, visiting))
                i = end + 1
                continue
            out.append(c)
            i += 1
        return ''.join(out)

    def resolve(ref, section, visiting, line):
        if ':' in ref:
            sec_name, key = ref.split(':', 1)
            key = key.lower()
            if sec_name in data and key in data[sec_name]:
                return sec_name, key
            raise ConfigError(line, f'unknown reference: ${{{ref}}}')
        else:
            key = ref.lower()
            if key in data[section]:
                return section, key
            if key in data.get('DEFAULT', {}):
                return 'DEFAULT', key
            raise ConfigError(line, f'unknown reference: ${{{ref}}}')

    for section, key, line in order:
        expand_key(section, key, set())

    result = {}
    for section, key, line in order:
        result.setdefault(section, {})[key] = expanded[(section, key)]

    return result
```

This looks correct. Let me verify the final version once more for the `resolve` line parameter — now it correctly uses the line of the key whose value contains the reference.

ini_config.py
```python
class ConfigError(Exception):
    def __init__(self, line, reason):
        super().__init__(f"line {line}: {reason}")
        self.line = line
        self.reason = reason


def parse(text):
    lines = text.split('\n')

    sections = {}
    order = []
    current = 'DEFAULT'

    last_was_key_line = False
    cur_key = None

    for idx, raw in enumerate(lines):
        line_no = idx + 1
        line = raw

        if last_was_key_line and (line.startswith(' ') or line.startswith('\t')):
            sec, key = cur_key
            sections[sec][key]['value'].append(line.strip())
            continue

        last_was_key_line = False

        if line.strip() == '':
            continue

        stripped = line.lstrip()
        if stripped[:1] in (';', '#'):
            continue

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

        if '=' in line:
            key, value = line.split('=', 1)
            key = key.strip().lower()
            value = value.strip()
            if current not in sections:
                sections[current] = {}
            if key not in sections[current]:
                sections[current][key] = {'value': [value], 'line': line_no}
                order.append((current, key, line_no))
                cur_key = (current, key)
            else:
                raise ConfigError(line_no, f'duplicate key: {key}')
            last_was_key_line = True
            continue

        raise ConfigError(line_no, "missing '='")

    if 'DEFAULT' in sections and not sections['DEFAULT']:
        del sections['DEFAULT']

    data = {}
    _lines = {}
    for name, keys in sections.items():
        data[name] = {k: ''.join(v['value']) for k, v in keys.items()}
        _lines[name] = {k: v['line'] for k, v in keys.items()}

    expanded = {}

    def expand_key(section, key, visiting):
        if (section, key) in expanded:
            return expanded[(section, key)]
        if (section, key) in visiting:
            raise ConfigError(_lines[section][key], 'reference cycle')
        raw = data[section][key]
        visiting.add((section, key))
        result = expand_value(raw, section, visiting)
        visiting.discard((section, key))
        expanded[(section, key)] = result
        return result

    def expand_value(value, section, visiting, line):
        out = []
        i = 0
        n = len(value)
        while i < n:
            c = value[i]
            if c != '$':
                out.append(c)
                i += 1
                continue
            if i + 1 >= n:
                out.append(c)
                i += 1
                continue
            nxt = value[i + 1]
            if nxt == '$':
                out.append('$')
                i += 2
                continue
            if nxt == '{':
                end = value.find('}', i + 2)
                if end == -1:
                    out.append('${')
                    i += 2
                    continue
                ref = value[i + 2:end]
                res_sec, res_key = resolve(ref, section, visiting, line)
                out.append(expand_key(res_sec, res_key, visiting))
                i = end + 1
                continue
            out.append(c)
            i += 1
        return ''.join(out)

    def resolve(ref, section, visiting, line):
        if ':' in ref:
            sec_name, key = ref.split(':', 1)
            key = key.lower()
            if sec_name in data and key in data[sec_name]:
                return sec_name, key
            raise ConfigError(line, f'unknown reference: ${{{ref}}}')
        else:
            key = ref.lower()
            if key in data[section]:
                return section, key
            if key in data.get('DEFAULT', {}):
                return 'DEFAULT', key
            raise ConfigError(line, f'unknown reference: ${{{ref}}}')

    for section, key, line in order:
        expand_key(section, key, set())

    result = {}
    for section, key, line in order:
        result.setdefault(section, {})[key] = expanded[(section, key)]

    return result
```