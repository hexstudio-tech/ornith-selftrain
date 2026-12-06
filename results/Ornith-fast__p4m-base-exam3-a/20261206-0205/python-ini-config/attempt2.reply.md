The bug is that I forgot to pass the `line` argument when calling `expand_value` from `expand_key`. Let me fix it.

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
        result = expand_value(raw, section, visiting, _lines[section][key])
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