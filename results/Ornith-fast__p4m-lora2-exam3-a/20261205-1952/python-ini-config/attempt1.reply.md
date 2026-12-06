Looking at this task, I need to carefully implement INI parsing with continuation lines, and reference expansion with cycle/unknown detection.

Let me analyze the key requirements:
- Parse sections, keys (case-insensitive, lowercased), continuation lines
- Track line numbers for error reporting
- Expand references (`${key}`, `${section:key}`, `$$`) with depth-first, file-order expansion
- Handle `unknown reference` and `reference cycle` errors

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

    sections = {}          # name -> dict[key -> value]
    section_order = []     # section names in file order
    key_lines = {}         # (section, key) -> line number
    key_order = {}         # section -> list of keys in file order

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

        # continuation line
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

        if line.startswith('['):
            if not line.endswith(']'):
                raise ConfigError(line_no, 'unclosed section header')
            name = line[1:-1].strip()
            if name in sections:
                raise ConfigError(line_no, f'duplicate section: {name}')
            ensure_section(name)
            current_section = name
            current_key = None
            continue

        if '=' in line:
            key, value = line.split('=', 1)
            key = key.strip()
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

    _expand(sections, key_lines, key_order)

    return sections


def _expand(sections, key_lines, key_order):
    for sec in section_order_of(sections):
        for key in key_order.get(sec, []):
            sections[sec][key] = _expand_value(
                sections[sec][key], sec, key_lines[(sec, key)], [(sec, key)])


def section_order_of(sections):
    # preserve file order; DEFAULT last if present
    order = [s for s in sections if s != 'DEFAULT']
    if 'DEFAULT' in sections:
        order.append('DEFAULT')
    return order


def _expand_value(value, section, line, stack):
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
                    result.append(_resolve(ref, section, line, stack))
                    i = end + 1
            else:
                result.append(c)
                i += 1
        else:
            result.append(c)
            i += 1
    return ''.join(result)


def _resolve(ref, section, line, stack):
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
        raise ConfigError(line, f'unknown reference: ${{ {ref} }}'.replace(' { ', ' '))
        # fallback below
    # (clean version)
    raise ConfigError(line, f'unknown reference: ${{{ref}}}')

    value = sections[target][key]
    if (target, key) in stack:
        raise ConfigError(key_lines[(target, key)], 'reference cycle')
    return _expand_value(value, target, key_lines[(target, key)], stack + [(target, key)])
```

Wait, I left in some messy fallback code. Let me write the clean final version:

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

        if line.startswith('['):
            if not line.endswith(']'):
                raise ConfigError(line_no, 'unclosed section header')
            name = line[1:-1].strip()
            if name in sections:
                raise ConfigError(line_no, f'duplicate section: {name}')
            ensure_section(name)
            current_section = name
            current_key = None
            continue

        if '=' in line:
            key, value = line.split('=', 1)
            key = key.strip()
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

    order = [s for s in section_order if s != 'DEFAULT']
    if 'DEFAULT' in sections:
        order.append('DEFAULT')
    for sec in order:
        for key in key_order[sec]:
            sections[sec][key] = _expand_value(
                sections[sec][key], sec, key_lines[(sec, key)], [(sec, key)])

    return sections


def _expand_value(value, section, line, stack):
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
                    result.append(_resolve(ref, section, line, stack))
                    i = end + 1
            else:
                result.append(c)
                i += 1
        else:
            result.append(c)
            i += 1
    return ''.join(result)


def _resolve(ref, section, line, stack):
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

    return _expand_value(
        sections[target][key], target, key_lines[(target, key)], stack + [(target, key)])
```

I need to make `sections` accessible in `_resolve`. Let me use a class or closure. I'll use a module-level approach with a helper class:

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

        if line.startswith('['):
            if not line.endswith(']'):
                raise ConfigError(line_no, 'unclosed section header')
            name = line[1:-1].strip()
            if name in sections:
                raise ConfigError(line_no, f'duplicate section: {name}')
            ensure_section(name)
            current_section = name
            current_key = None
            continue

        if '=' in line:
            key, value = line.split('=', 1)
            key = key.strip()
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

    order = [s for s in section_order if s != 'DEFAULT']
    if 'DEFAULT' in sections:
        order.append('DEFAULT')
    for sec in order:
        for key in key_order[sec]:
            sections[sec][key] = _expand_value(
                sections[sec][key], sec, key_lines[(sec, key)], [(sec, key)])

    return sections


def _expand_value(value, section, line, stack):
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
                    result.append(_resolve(ref, section, line, stack))
                    i = end + 1
            else:
                result.append(c)
                i += 1
        else:
            result.append(c)
            i += 1
    return ''.join(result)


def _resolve(ref, section, line, stack):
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

    return _expand_value(
        sections[target][key], target, key_lines[(target, key)], stack + [(target, key)])
```

The `_resolve` function references module-level `sections` and `key_lines`, but those are local to `parse`. Let me use a small helper object to hold state:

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

        if line.startswith('['):
            if not line.endswith(']'):
                raise ConfigError(line_no, 'unclosed section header')
            name = line[1:-1].strip()
            if name in sections:
                raise ConfigError(line_no, f'duplicate section: {name}')
            ensure_section(name)
            current_section = name
            current_key = None
            continue

        if '=' in line:
            key, value = line.split('=', 1)
            key = key.strip()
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

    order = [s for s in section_order if s != 'DEFAULT']
    if 'DEFAULT' in sections:
        order.append('DEFAULT')
    for sec in order:
        for key in key_order[sec]:
            sections[sec][key] = _expand_value(
                sections[sec][key], sec, key_lines[(sec, key)], [(sec, key)])

    return sections


def _expand_value(value, section, line, stack):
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
                    result.append(_resolve(ref, section, line, stack))
                    i = end + 1
            else:
                result.append(c)
                i += 1
        else:
            result.append(c)
            i += 1
    return ''.join(result)


def _resolve(ref, section, line, stack):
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

    return _expand_value(
        sections[target][key], target, key_lines[(target, key)], stack + [(target, key)])
```

I'll use a closure-based approach where `_resolve` is defined inside `parse` so it has access to `sections` and `key_lines`:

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

        if line.startswith('['):
            if not line.endswith(']'):
                raise ConfigError(line_no, 'unclosed section header')
            name = line[1:-1].strip()
            if name in sections:
                raise ConfigError(line_no, f'duplicate section: {name}')
            ensure_section(name)
            current_section = name
            current_key = None
            continue

        if '=' in line:
            key, value = line.split('=', 1)
            key = key.strip()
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

ini_config.py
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

        if line.startswith('['):
            if not line.endswith(']'):
                raise ConfigError(line_no, 'unclosed section header')
            name = line[1:-1].strip()
            if name in sections:
                raise ConfigError(line_no, f'duplicate section: {name}')
            ensure_section(name)
            current_section = name
            current_key = None
            continue

        if '=' in line:
            key, value = line.split('=', 1)
            key = key.strip()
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