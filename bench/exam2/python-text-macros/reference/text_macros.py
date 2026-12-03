import re

NAME = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")


class MacroError(Exception):
    def __init__(self, line, reason):
        super().__init__(f"line {line}: {reason}")
        self.line = line
        self.reason = reason


def _check_name(name, number):
    if not NAME.fullmatch(name):
        raise MacroError(number, f"invalid name: {name}")
    return name.lower()


def _expand_text(text, macros, number):
    out, i = [], 0
    while i < len(text):
        c = text[i]
        if c in "{}" and text[i:i + 2] == c * 2:
            out.append(c)
            i += 2
        elif c == "{":
            end = text.find("}", i)
            if end < 0:
                raise MacroError(number, "unclosed brace")
            name = text[i + 1:end]
            key = _check_name(name, number)
            if key not in macros:
                raise MacroError(number, f"unknown macro: {name}")
            out.append(macros[key])
            i = end + 1
        elif c == "}":
            raise MacroError(number, "unexpected closing brace")
        else:
            out.append(c)
            i += 1
    return "".join(out)


def expand(lines):
    macros, out = {}, []
    for number, line in enumerate(lines, 1):
        if line.startswith("#define "):
            name, _, text = line[len("#define "):].partition(" ")
            key = _check_name(name, number)
            macros[key] = _expand_text(text, macros, number)
        elif line.startswith("#undef "):
            name = line[len("#undef "):]
            if macros.pop(_check_name(name, number), None) is None:
                raise MacroError(number, f"unknown macro: {name}")
        else:
            out.append(_expand_text(line, macros, number))
    return out
