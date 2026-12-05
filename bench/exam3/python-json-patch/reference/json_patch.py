import copy
import re


class PatchError(Exception):
    def __init__(self, index, reason):
        super().__init__(f"operation {index}: {reason}")
        self.index, self.reason = index, reason


class Fail(Exception):
    pass


def tokens(path):
    if path == "":
        return []
    if not isinstance(path, str) or not path.startswith("/"):
        raise Fail("invalid path")
    return [t.replace("~1", "/").replace("~0", "~") for t in path[1:].split("/")]


def index(lst, token, adding):
    if adding and token == "-":
        return len(lst)
    if not re.fullmatch(r"0|[1-9][0-9]*", token):
        raise Fail("not found")
    i = int(token)
    if i > len(lst) or (i == len(lst) and not adding):
        raise Fail("not found")
    return i


def parent(doc, toks):
    for t in toks[:-1]:
        doc = get_in(doc, t)
    if not isinstance(doc, (list, dict)):
        raise Fail("not found")
    return doc


def get_in(doc, t):
    if isinstance(doc, dict):
        if t not in doc:
            raise Fail("not found")
        return doc[t]
    if isinstance(doc, list):
        return doc[index(doc, t, False)]
    raise Fail("not found")


def get(doc, toks):
    for t in toks:
        doc = get_in(doc, t)
    return doc


def add(doc, toks, value):
    if not toks:
        return value
    p = parent(doc, toks)
    if isinstance(p, dict):
        p[toks[-1]] = value
    else:
        p.insert(index(p, toks[-1], True), value)
    return doc


def remove(doc, toks):
    if not toks:
        raise Fail("not found")
    p = parent(doc, toks)
    if isinstance(p, dict):
        if toks[-1] not in p:
            raise Fail("not found")
        return p.pop(toks[-1])
    return p.pop(index(p, toks[-1], False))


def same(a, b):
    if isinstance(a, bool) or isinstance(b, bool):
        return type(a) is type(b) and a == b
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(same(x, y) for x, y in zip(a, b))
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(same(a[k], b[k]) for k in a)
    if isinstance(a, (list, dict)) or isinstance(b, (list, dict)):
        return False
    return a == b


def step(doc, op):
    kind = op.get("op")
    need = {"add": ["value"], "remove": [], "replace": ["value"], "move": ["from"], "copy": ["from"], "test": ["value"]}
    if kind not in need or "path" not in op or any(k not in op for k in need[kind]):
        raise Fail("invalid operation")
    toks = tokens(op["path"])
    if kind == "add":
        return add(doc, toks, copy.deepcopy(op["value"]))
    if kind == "remove":
        remove(doc, toks)
        return doc
    if kind == "replace":
        get(doc, toks)
        if not toks:
            return copy.deepcopy(op["value"])
        remove(doc, toks)
        return add(doc, toks, copy.deepcopy(op["value"]))
    if kind == "test":
        if not same(get(doc, toks), op["value"]):
            raise Fail("test failed")
        return doc
    src = tokens(op["from"])
    if kind == "copy":
        return add(doc, toks, copy.deepcopy(get(doc, src)))
    if op["path"] == op["from"]:
        get(doc, src)
        return doc
    if op["path"].startswith(op["from"] + "/") or (op["from"] == "" and op["path"] != ""):
        raise Fail("move into itself")
    value = get(doc, src)
    if not src:
        return add(doc, toks, value)
    remove(doc, src)
    return add(doc, toks, value)


def apply(document, patch):
    doc = copy.deepcopy(document)
    for i, op in enumerate(patch):
        try:
            doc = step(doc, op)
        except Fail as e:
            raise PatchError(i, str(e)) from None
    return doc
