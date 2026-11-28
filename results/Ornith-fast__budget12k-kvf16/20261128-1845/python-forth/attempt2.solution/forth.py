import re

# A number is one or more ASCII digits, optionally preceded by a single '-'.
_NUMBER_RE = re.compile(r'-?[0-9]+')


class StackUnderflowError(Exception):
    """Exception raised when the stack is not sufficiently filled.
       message: explanation of the error.
    """

    def __init__(self, message):
        self.message = message
        super().__init__(message)


def evaluate(input_data):
    """Evaluate a Forth program and return the resulting stack."""
    if isinstance(input_data, str):
        input_data = [input_data]

    stack = []
    definitions = {}

    # Newlines act as whitespace; flatten all input into one token stream.
    tokens = []
    for line in input_data:
        tokens.extend(line.split())

    i = 0
    n = len(tokens)
    while i < n:
        token = tokens[i]
        if token == ':':
            i += 1
            if i >= n:
                raise ValueError("invalid definition: missing word name")
            name = tokens[i].upper()
            i += 1
            if _NUMBER_RE.fullmatch(name):
                raise ValueError("cannot redefine a number as a word")
            body = []
            while i < n and tokens[i] != ';':
                body.append(tokens[i])
                i += 1
            if i >= n:
                raise ValueError("invalid definition: missing ';'")
            i += 1  # consume ';'
            # Resolve references now, against the definitions available so far.
            definitions[name] = [_resolve(tok, definitions) for tok in body]
        else:
            _execute(_resolve(token, definitions), stack, definitions)
            i += 1

    return stack


def _resolve(token, definitions):
    """Turn a raw token into an instruction tuple.

    ('num', value), ('word', [instructions]), or ('op', name).
    User-word references are resolved against the current definitions,
    which is what gives Forth its definition-time scoping semantics.
    """
    if _NUMBER_RE.fullmatch(token):
        return ('num', int(token))
    upper = token.upper()
    if upper in definitions:
        return ('word', definitions[upper])
    return ('op', upper)


def _execute(instr, stack, definitions):
    kind = instr[0]
    if kind == 'word':
        for sub in instr[1]:
            _execute(sub, stack, definitions)
    elif kind == 'num':
        stack.append(instr[1])
    else:  # 'op'
        name = instr[1]
        if name == '+':
            _binary(stack, lambda a, b: a + b)
        elif name == '-':
            _binary(stack, lambda a, b: a - b)
        elif name == '*':
            _binary(stack, lambda a, b: a * b)
        elif name == '/':
            _divide(stack)
        elif name == 'DUP':
            _require(stack, 1)
            stack.append(stack[-1])
        elif name == 'DROP':
            _require(stack, 1)
            stack.pop()
        elif name == 'SWAP':
            _require(stack, 2)
            stack[-1], stack[-2] = stack[-2], stack[-1]
        elif name == 'OVER':
            _require(stack, 2)
            stack.append(stack[-2])
        else:
            raise ValueError("undefined operation")


def _require(stack, count):
    if len(stack) < count:
        raise StackUnderflowError("Insufficient number of items in stack")


def _binary(stack, op):
    _require(stack, 2)
    b = stack.pop()
    a = stack.pop()
    stack.append(op(a, b))


def _divide(stack):
    _require(stack, 2)
    b = stack.pop()
    a = stack.pop()
    if b == 0:
        raise ZeroDivisionError("divide by zero")
    # integer division truncating toward zero
    result = abs(a) // abs(b)
    if (a < 0) != (b < 0):
        result = -result
    stack.append(result)
