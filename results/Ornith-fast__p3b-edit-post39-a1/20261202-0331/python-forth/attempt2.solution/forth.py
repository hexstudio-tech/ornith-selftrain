import re


class StackUnderflowError(Exception):
    """Exception raised when the stack is not sufficiently filled."""

    def __init__(self, message):
        self.message = message
        super().__init__(message)


TOKEN_RE = re.compile(r'-?\d+|[^\s]+')
NUMBER_RE = re.compile(r'-?\d+')


def _is_number(token):
    return bool(NUMBER_RE.fullmatch(token))


def _require(stack, n):
    if len(stack) < n:
        raise StackUnderflowError("Insufficient number of items in stack")


def _add(stack):
    _require(stack, 2)
    b = stack.pop()
    a = stack.pop()
    stack.append(a + b)


def _sub(stack):
    _require(stack, 2)
    b = stack.pop()
    a = stack.pop()
    stack.append(a - b)


def _mul(stack):
    _require(stack, 2)
    b = stack.pop()
    a = stack.pop()
    stack.append(a * b)


def _div(stack):
    _require(stack, 2)
    b = stack.pop()
    a = stack.pop()
    if b == 0:
        raise ZeroDivisionError("divide by zero")
    q = abs(a) // abs(b)
    if (a < 0) != (b < 0):
        q = -q
    stack.append(q)


def _dup(stack):
    _require(stack, 1)
    stack.append(stack[-1])


def _drop(stack):
    _require(stack, 1)
    stack.pop()


def _swap(stack):
    _require(stack, 2)
    b = stack.pop()
    a = stack.pop()
    stack.append(b)
    stack.append(a)


def _over(stack):
    _require(stack, 2)
    b = stack.pop()
    a = stack.pop()
    stack.append(a)
    stack.append(b)
    stack.append(a)


BUILTINS = {
    '+': _add,
    '-': _sub,
    '*': _mul,
    '/': _div,
    'DUP': _dup,
    'DROP': _drop,
    'SWAP': _swap,
    'OVER': _over,
}


def evaluate(input_data):
    stack = []
    definitions = {}      # name -> list of compiled items
    executing = set()     # names currently being executed (cycle detection)

    tokens = []
    for line in input_data:
        tokens.extend(re.findall(r'-?\d+|[^\s]+', line))

    def compile_body(body, compiling):
        compiled = []
        for token in body:
            upper = token.upper()
            if _is_number(token):
                compiled.append(('num', int(token)))
            elif upper in definitions:
                compiled.append(('word', definitions[upper]))
            elif upper in compiling:
                raise ValueError("circular definition")
            elif upper in BUILTINS:
                compiled.append(('builtin', BUILTINS[upper]))
            else:
                raise ValueError("undefined operation")
        return compiled

    def execute(compiled):
        for item in compiled:
            kind = item[0]
            if kind == 'num':
                stack.append(item[1])
            elif kind == 'builtin':
                item[1](stack)
            elif kind == 'word':
                execute(item[1])

    def process(tokens, index):
        while index < len(tokens):
            token = tokens[index]
            upper = token.upper()

            if upper == ':':
                if index + 1 >= len(tokens):
                    raise ValueError("invalid definition: missing word name")
                name = tokens[index + 1]
                if _is_number(name):
                    raise ValueError("illegal operation")
                j = index + 2
                body = []
                while j < len(tokens) and tokens[j] != ';':
                    body.append(tokens[j])
                    j += 1
                if j >= len(tokens):
                    raise ValueError("invalid definition: missing ';'")
                # Early binding: resolve references to the definitions that
                # exist at the moment of definition.
                definitions[name.upper()] = compile_body(body, {name.upper()})
                index = j + 1

            elif _is_number(token):
                stack.append(int(token))
                index += 1

            elif upper in definitions:
                if upper in executing:
                    raise ValueError("circular definition")
                executing.add(upper)
                execute(definitions[upper])
                executing.discard(upper)
                index += 1

            elif upper in BUILTINS:
                BUILTINS[upper](stack)
                index += 1

            else:
                raise ValueError("undefined operation")

        return index

    process(tokens, 0)
    return stack
