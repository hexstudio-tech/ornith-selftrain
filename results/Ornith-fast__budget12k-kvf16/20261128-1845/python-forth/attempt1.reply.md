# Analysis

I need to build a Forth evaluator supporting arithmetic, stack ops, and word definitions. Key design decisions:

- **Tokenization**: split on whitespace; a token is a number if it's pure ASCII digits, otherwise a word.
- **Case-insensitivity**: uppercase everything for lookup.
- **Definitions**: store the body as tokens, expanding at execution time (enables forward references and redefinition).
- **Errors**: `StackUnderflowError` (custom) for insufficient stack, `ZeroDivisionError` for `/0`, `ValueError` for undefined words.
- **Division**: truncation toward zero (matching `int(a/b)` semantics).

# Files

forth.py
```python
import re

_NUMBER_RE = re.compile(r'[0-9]+')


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

    # Flatten all input into a single token stream (newlines act as whitespace).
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
            body = []
            while i < n and tokens[i] != ';':
                body.append(tokens[i])
                i += 1
            if i >= n:
                raise ValueError("invalid definition: missing ';'")
            i += 1  # consume ';'
            definitions[name] = body
        else:
            _execute(token, stack, definitions)
            i += 1

    return stack


def _execute(token, stack, definitions):
    upper = token.upper()

    if upper in definitions:
        interpret(definitions[upper], stack, definitions)
    elif _NUMBER_RE.fullmatch(token):
        stack.append(int(token))
    elif upper == '+':
        _binary(stack, lambda a, b: a + b)
    elif upper == '-':
        _binary(stack, lambda a, b: a - b)
    elif upper == '*':
        _binary(stack, lambda a, b: a * b)
    elif upper == '/':
        _divide(stack)
    elif upper == 'DUP':
        _require(stack, 1)
        stack.append(stack[-1])
    elif upper == 'DROP':
        _require(stack, 1)
        stack.pop()
    elif upper == 'SWAP':
        _require(stack, 2)
        stack[-1], stack[-2] = stack[-2], stack[-1]
    elif upper == 'OVER':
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


def interpret(tokens, stack, definitions):
    for token in tokens:
        _execute(token, stack, definitions)
```