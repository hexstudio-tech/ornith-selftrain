Looking at the failures, I need to fix several issues:

1. **Case-insensitive word lookup**: I stored definitions with the original-case key but looked up with uppercase. Need to store with uppercase keys.
2. **Redefine number error message**: Must be `"illegal operation"` not `"1 cannot be redefined"`.
3. **Override ordering**: User-defined words must be checked before builtins in `_resolve_body` so overrides work.

The snapshot-at-definition-time approach for scoping/recursion is correct (the token counting for `: foo foo 1 + ;` gives `[11]` as shown).

forth.py
```python
import re


class StackUnderflowError(Exception):
    """Exception raised when Stack is not full.
       message: explanation of the error.
    """
    def __init__(self, message):
        self.message = message


def _is_number(token):
    """A number is a sequence of one or more digits, optionally with a leading sign."""
    return re.match(r'^-?\d+$', token) is not None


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
    result = abs(a) // abs(b)
    if (a < 0) != (b < 0):
        result = -result
    stack.append(result)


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


def _resolve_body(tokens, definitions):
    resolved = []
    for token in tokens:
        upper = token.upper()
        if _is_number(token):
            resolved.append(('num', int(token)))
        elif upper in definitions:
            resolved.append(('word', definitions[upper]))
        elif upper in BUILTINS:
            resolved.append(('builtin', upper))
        else:
            raise ValueError("undefined operation")
    return resolved


def _execute(instrs, stack):
    for kind, value in instrs:
        if kind == 'num':
            stack.append(value)
        elif kind == 'builtin':
            BUILTINS[value](stack)
        else:
            _execute(value, stack)


def evaluate(input_data):
    stack = []
    definitions = {}
    in_definition = False
    def_word = None
    def_tokens = []

    for line in input_data:
        tokens = line.split()
        i = 0
        while i < len(tokens):
            token = tokens[i]
            upper = token.upper()

            if in_definition:
                if token == ';':
                    if _is_number(def_word):
                        raise ValueError("illegal operation")
                    definitions[def_word.upper()] = _resolve_body(def_tokens, definitions)
                    in_definition = False
                    def_word = None
                    def_tokens = []
                    i += 1
                else:
                    def_tokens.append(token)
                    i += 1
            else:
                if upper == ':':
                    if i + 1 >= len(tokens):
                        raise ValueError("undefined operation")
                    def_word = tokens[i + 1]
                    def_tokens = []
                    in_definition = True
                    i += 2
                elif _is_number(token):
                    stack.append(int(token))
                    i += 1
                elif upper in definitions:
                    _execute(definitions[upper], stack)
                    i += 1
                elif upper in BUILTINS:
                    BUILTINS[upper](stack)
                    i += 1
                else:
                    raise ValueError("undefined operation")

    if in_definition:
        raise ValueError("undefined operation")

    return stack
```