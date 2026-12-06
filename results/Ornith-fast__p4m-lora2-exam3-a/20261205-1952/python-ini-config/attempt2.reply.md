Looking at the failures:

1. **`test_sections_and_keys`**: Keys must be stored lowercase (`Port` → `port`).
2. **`test_indented_lines_that_are_not_continuations`**: A section header with leading spaces (`  [s]`) should still be recognized as a section (checked via stripped line).
3. **`test_reading_errors`**: `Key` and `key` should collide — requires lowercasing keys before the duplicate check.

Let me apply these fixes.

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