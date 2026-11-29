# Analysis

I need to build a Forth evaluator supporting arithmetic, stack manipulation, and word definitions. Let me design the solution:

1. **Tokenize** input by whitespace
2. **Distinguish numbers** (digit sequences, including negative) from words
3. **Handle definitions** `: name ... ;` by storing raw tokens (expanded lazily so redefinition works)
4. **Execute** builtins with proper error handling

Let me verify my understanding of key behaviors:
- `a b -` → `a - b` (pop b, then a)
- `a b /` → `a // b` (pop b, then a), with division-by-zero check
- `OVER` copies the second element to top
- Case-insensitivity via uppercasing word lookups

```path
forth.py
```

```python
import re


class StackUnderflowError(Exception):
    """Exception raised when Stack is not full.
       message: explanation of the error.
    """

    def __init__(self, message):
        self.message = message


def _is_number(token):
    return re.fullmatch(r'-?\d+', token) is not None


def _require(stack, n):
    if len(stack) < n:
        raise StackUnderflowError("Insufficient number of items in stack")


def _op_add(stack):
    _require(stack, 2)
    b = stack.pop()
    a = stack.pop()
    stack.append(a + b)


def _op_sub(stack):
    _require(stack, 2)
    b = stack.pop()
    a = stack.pop()
    stack.append(a - b)


def _op_mul(stack):
    _require(stack, 2)
    b = stack.pop()
    a = stack.pop()
    stack.append(a * b)


def _op_div(stack):
    _require(stack, 2)
    b = stack.pop()
    a = stack.pop()
    if b == 0:
        raise ZeroDivisionError("divide by zero")
    # integer division, truncated toward zero (ANS Forth behavior)
    quotient = abs(a) // abs(b)
    if (a < 0) != (b < 0):
        quotient = -quotient
    stack.append(quotient)


def _op_dup(stack):
    _require(stack, 1)
    stack.append(stack[-1])


def _op_drop(stack):
    _require(stack, 1)
    stack.pop()


def _op_swap(stack):
    _require(stack, 2)
    stack[-1], stack[-2] = stack[-2], stack[-1]


def _op_over(stack):
    _require(stack, 2)
    stack.append(stack[-2])


BUILTINS = {
    '+': _op_add,
    '-': _op_sub,
    '*': _op_mul,
    '/': _op_div,
    'DUP': _op_dup,
    'DROP': _op_drop,
    'SWAP': _op_swap,
    'OVER': _op_over,
}


def _execute_token(token, stack, definitions):
    upper = token.upper()
    if _is_number(token):
        stack.append(int(token))
    elif upper in definitions:
        for t in definitions[upper]:
            _execute_token(t, stack, definitions)
    elif upper in BUILTINS:
        BUILTINS[upper](stack)
    else:
        raise ValueError("undefined operation")


def evaluate(input_data):
    if isinstance(input_data, str):
        input_data = [input_data]

    stack = []
    definitions = {}

    tokens = []
    for line in input_data:
        tokens.extend(line.split())

    i = 0
    n = len(tokens)
    while i < n:
        token = tokens[i]
        if token.upper() == ':':
            i += 1
            if i >= n:
                raise ValueError("no word defined after ':'")
            name = tokens[i].upper()
            if _is_number(name):
                raise ValueError("word name cannot be a number")
            i += 1
            def_tokens = []
            while i < n and tokens[i].upper() != ';':
                def_tokens.append(tokens[i])
                i += 1
            if i >= n:
                raise ValueError("missing ';' to close definition")
            i += 1  # skip ';'
            definitions[name] = def_tokens
        else:
            _execute_token(token, stack, definitions)
        i += 1

    return stack
```

## Key design decisions

- **Lazy expansion of definitions**: I store the raw tokens of a definition and expand them at execution time. This means redefining a word correctly affects later uses, and a word can reference another word defined later in the program.
- **Case-insensitivity**: All word lookups (definitions and builtins) use the uppercased token, so `DUP`, `dup`, and `Dup` all work.
- **Number detection**: `-?\d+` matches positive and negative integer literals. Anything else is treated as a word.
- **Error handling**:
  - `StackUnderflowError("Insufficient number of items in stack")` — raised whenever an operation needs more stack items than available (matches the required message).
  - `ZeroDivisionError("divide by zero")` — when dividing by zero.
  - `ValueError("undefined operation")` — for unknown words.
- **Division** truncates toward zero, the standard ANS Forth behavior.