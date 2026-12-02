import re


class StackUnderflowError(Exception):
    """Exception raised when Stack is not sufficiently filled.

    message: explanation of the error.
    """

    def __init__(self, message):
        self.message = message


# --- Built-in operations operating on the stack ---

def _pop_two(stack):
    if len(stack) < 2:
        raise StackUnderflowError("Insufficient number of items in stack")
    b = stack.pop()
    a = stack.pop()
    return a, b


def _add(stack):
    a, b = _pop_two(stack)
    stack.append(a + b)


def _sub(stack):
    a, b = _pop_two(stack)
    stack.append(a - b)


def _mul(stack):
    a, b = _pop_two(stack)
    stack.append(a * b)


def _div(stack):
    a, b = _pop_two(stack)
    if b == 0:
        raise ZeroDivisionError("divide by zero")
    # integer division truncating toward zero
    quotient = abs(a) // abs(b)
    if (a < 0) != (b < 0):
        quotient = -quotient
    stack.append(quotient)


def _dup(stack):
    if len(stack) < 1:
        raise StackUnderflowError("Insufficient number of items in stack")
    stack.append(stack[-1])


def _drop(stack):
    if len(stack) < 1:
        raise StackUnderflowError("Insufficient number of items in stack")
    stack.pop()


def _swap(stack):
    if len(stack) < 2:
        raise StackUnderflowError("Insufficient number of items in stack")
    stack[-1], stack[-2] = stack[-2], stack[-1]


def _over(stack):
    if len(stack) < 2:
        raise StackUnderflowError("Insufficient number of items in stack")
    stack.append(stack[-2])


_BUILTINS = {
    "+": _add,
    "-": _sub,
    "*": _mul,
    "/": _div,
    "DUP": _dup,
    "DROP": _drop,
    "SWAP": _swap,
    "OVER": _over,
}

_NUMBER_RE = re.compile(r"^-?\d+$")


def _is_number(token):
    return bool(_NUMBER_RE.match(token))


def _execute(tokens, stack, definitions):
    i = 0
    while i < len(tokens):
        token = tokens[i]
        if token == ":":
            if i + 1 >= len(tokens):
                raise ValueError("no word defined after ':'")
            name = tokens[i + 1]
            if _is_number(name):
                raise ValueError("Word cannot be defined")
            name = name.lower()
            j = i + 2
            body = []
            while j < len(tokens) and tokens[j] != ";":
                body.append(tokens[j])
                j += 1
            if j >= len(tokens):
                raise ValueError("no terminator ';' in definition")
            # Capture the current definitions so that references inside the
            # body resolve to whatever was defined at definition time.
            definitions[name] = (body, dict(definitions))
            i = j + 1
        elif _is_number(token):
            stack.append(int(token))
            i += 1
        elif token.lower() in definitions:
            body, captured_defs = definitions[token.lower()]
            _execute(body, stack, captured_defs)
            i += 1
        elif token.upper() in _BUILTINS:
            _BUILTINS[token.upper()](stack)
            i += 1
        else:
            raise ValueError("undefined operation")


def evaluate(input_data):
    stack = []
    definitions = {}
    all_tokens = []
    for line in input_data:
        all_tokens.extend(line.split())
    _execute(all_tokens, stack, definitions)
    return stack
