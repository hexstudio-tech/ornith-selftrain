import re


class ConfigError(Exception):
    def __init__(self, line, reason):
        super().__init__(f"line {line}: {reason}")
        self.line, self.reason = line, reason


REF = re.compile(r"\$\$|\$\{([^}]*)\}")


def read(text):
    sections, lines = {}, {}
    current, key = "DEFAULT", None
    seen = set()
    for n, raw in enumerate(text.split("\n"), 1):
        stripped = raw.strip()
        if raw[:1] in (" ", "\t") and key is not None and stripped:
            sections[current][key] += "\n" + stripped
            continue
        key = None
        if not stripped or stripped[0] in ";#":
            continue
        if stripped.startswith("["):
            if not stripped.endswith("]"):
                raise ConfigError(n, "unclosed section header")
            current = stripped[1:-1].strip()
            if current in seen:
                raise ConfigError(n, f"duplicate section: {current}")
            seen.add(current)
            sections.setdefault(current, {})
            continue
        if "=" not in stripped:
            raise ConfigError(n, "missing '='")
        k, v = stripped.split("=", 1)
        k = k.strip().lower()
        section = sections.setdefault(current, {})
        if k in section:
            raise ConfigError(n, f"duplicate key: {k}")
        section[k] = v.strip()
        lines[(current, k)] = n
        key = k
    return sections, lines


def parse(text):
    raw, lines = read(text)
    done = {}

    def find(section, key):
        for s in (section, "DEFAULT"):
            if key in raw.get(s, {}):
                return s
        return None

    def expand(section, key, stack):
        if (section, key) in done:
            return done[(section, key)]
        if (section, key) in stack:
            raise ConfigError(lines[(section, key)], "reference cycle")
        stack = stack + [(section, key)]

        def repl(m):
            if m.group(0) == "$$":
                return "$"
            target = m.group(1)
            s, k = target.split(":", 1) if ":" in target else (section, target)
            found = find(s, k.lower())
            if found is None:
                raise ConfigError(lines[(section, key)], f"unknown reference: {m.group(0)}")
            return expand(found, k.lower(), stack)

        value = REF.sub(repl, raw[section][key])
        done[(section, key)] = value
        return value

    order = sorted(lines, key=lines.get)
    for section, key in order:
        expand(section, key, [])
    return {s: {k: done[(s, k)] for k in keys} for s, keys in raw.items() if keys or s != "DEFAULT"}
