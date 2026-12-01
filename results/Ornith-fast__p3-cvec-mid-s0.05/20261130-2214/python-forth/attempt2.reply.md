forth.py
```python
import re


class StackUnderflowError(Exception):
    """Exception raised when Stack is not full.
       message: explanation of the error.
    """

    def __init__(self, message):
        self.message = message


def evaluate(input_data):
    definitions = {}
    stack = []
    main_tokens = []

    def is_number(s):
        return re.fullmatch(r"-?\d+", s) is not None

    def looks_like_number(s):
        if re.fullmatch(r"-?\d+", s):
            return True
        if s == "-":
            return True
        return False

    def expand(tokens):
        result = []
        for token in tokens:
            upper = token.upper()
            if upper in definitions:
                result.extend(expand(definitions[upper]))
            else:
                result.append(token)
        return result

    def execute(tokens):
        for token in tokens:
            upper = token.upper()

            if is_number(token):
                stack.append(int(token))

            elif upper == "+":
                if len(stack) < 2:
                    raise StackUnderflowError("stack underflow")
                b = stack.pop()
                a = stack.pop()
                stack.append(a + b)

            elif upper == "-":
                if len(stack) < 2:
                    raise StackUnderflowError("stack underflow")
                b = stack.pop()
                a = stack.pop()
                stack.append(a - b)

            elif upper == "*":
                if len(stack) < 2:
                    raise StackUnderflowError("stack underflow")
                b = stack.pop()
                a = stack.pop()
                stack.append(a * b)

            elif upper == "/":
                if len(stack) < 2:
                    raise StackUnderflowError("stack underflow")
                b = stack.pop()
                a = stack.pop()
                if b == 0:
                    raise ZeroDivisionError("divide by zero")
                q = abs(a) // abs(b)
                if (a < 0) != (b < 0):
                    q = -q
                stack.append(q)

            elif upper == "DUP":
                if len(stack) < 1:
                    raise StackUnderflowError("stack underflow")
                stack.append(stack[-1])

            elif upper == "DROP":
                if len(stack) < 1:
                    raise StackUnderflowError("stack underflow")
                stack.pop()

            elif upper == "SWAP":
                if len(stack) < 2:
                    raise StackUnderflowError("stack underflow")
                stack[-1], stack[-2] = stack[-2], stack[-1]

            elif upper == "OVER":
                if len(stack) < 2:
                    raise StackUnderflowError("stack underflow")
                stack.append(stack[-2])

            elif upper in definitions:
                execute(definitions[upper])

            else:
                raise ValueError("undefined operation")

    for line in input_data:
        tokens = line.split()
        i = 0
        while i < len(tokens):
            token = tokens[i]
            upper = token.upper()

            if upper == ":":
                name = tokens[i + 1]
                i += 2
                body = []
                while i < len(tokens) and tokens[i] != ";":
                    body.append(tokens[i])
                    i += 1
                if i >= len(tokens):
                    raise ValueError("definition not terminated with ;")
                i += 1
                if looks_like_number(name):
                    raise ValueError("cannot redefine number")
                definitions[name.upper()] = expand(body)

            elif upper == ";":
                raise ValueError("definition not terminated with ;")

            else:
                main_tokens.append(token)
                i += 1

    execute(expand(main_tokens))
    return stack
```