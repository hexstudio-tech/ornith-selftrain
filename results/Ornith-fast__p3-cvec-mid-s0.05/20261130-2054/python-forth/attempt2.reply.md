forth.py
```python
import re


class StackUnderflowError(Exception):
    """Exception raised when Stack is not full.
       message: explanation of the error.
    """

    def __init__(self, message):
        self.message = message


_NUM_RE = re.compile(r'-?\d+')


def _tokenize(line):
    tokens = []
    i = 0
    n = len(line)
    while i < n:
        c = line[i]
        if c.isspace():
            i += 1
        elif c == ';':
            tokens.append(';')
            i += 1
        elif c.isdigit() or (c == '-' and i + 1 < n and line[i + 1].isdigit()):
            j = i + 1
            while j < n and line[j].isdigit():
                j += 1
            tokens.append(line[i:j])
            i = j
        else:
            j = i
            while j < n and not line[j].isspace() and line[j] != ';':
                j += 1
            tokens.append(line[i:j])
            i = j
    return tokens


def evaluate(input_data):
    definitions = {}
    stack = []

    def pop():
        if not stack:
            raise StackUnderflowError("Insufficient number of items in stack")
        return stack.pop()

    def process(tokens, is_definition=False):
        i = 0
        while i < len(tokens):
            token = tokens[i]
            i += 1
            if token == ';':
                if is_definition:
                    return
                continue
            word = token.upper()

            if _NUM_RE.fullmatch(token):
                stack.append(int(token))
            elif word in definitions:
                process(definitions[word])
            elif word == '+':
                b = pop()
                a = pop()
                stack.append(a + b)
            elif word == '-':
                b = pop()
                a = pop()
                stack.append(a - b)
            elif word == '*':
                b = pop()
                a = pop()
                stack.append(a * b)
            elif word == '/':
                b = pop()
                a = pop()
                if b == 0:
                    raise ZeroDivisionError("divide by zero")
                q = abs(a) // abs(b)
                if (a < 0) != (b < 0):
                    q = -q
                stack.append(q)
            elif word == 'DUP':
                if len(stack) < 1:
                    raise StackUnderflowError("Insufficient number of items in stack")
                stack.append(stack[-1])
            elif word == 'DROP':
                pop()
            elif word == 'SWAP':
                if len(stack) < 2:
                    raise StackUnderflowError("Insufficient number of items in stack")
                stack[-1], stack[-2] = stack[-2], stack[-1]
            elif word == 'OVER':
                if len(stack) < 2:
                    raise StackUnderflowError("Insufficient number of items in stack")
                stack.append(stack[-2])
            else:
                raise ValueError("undefined operation")

    for line in input_data:
        tokens = _tokenize(line)
        i = 0
        while i < len(tokens):
            token = tokens[i]
            i += 1
            if token == ';':
                continue
            word = token.upper()
            if word == ':':
                if i >= len(tokens):
                    raise ValueError("undefined operation")
                name = tokens[i].upper()
                i += 1
                if _NUM_RE.fullmatch(name):
                    raise ValueError("cannot redefine numbers")
                if name in ('+', '-', '*', '/', 'DUP', 'DROP', 'SWAP', 'OVER'):
                    raise ValueError("cannot redefine builtins")
                if name in definitions:
                    raise ValueError("cannot redefine words")
                body = []
                while i < len(tokens) and tokens[i] != ';':
                    body.append(tokens[i])
                    i += 1
                if i >= len(tokens):
                    raise ValueError("undefined operation")
                i += 1  # skip ';'
                definitions[name] = body
            else:
                process([token])

    return stack
```