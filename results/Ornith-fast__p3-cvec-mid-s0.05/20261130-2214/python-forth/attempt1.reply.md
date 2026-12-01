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

    def is_number(s):
        return re.fullmatch(r"-?\d+", s) is not None

    def execute(tokens):
        for token in tokens:
            upper = token.upper()

            if is_number(token):
                stack.append(int(token))

            elif upper == "+":
                if len(stack) < 2:
                    raise StackUnderflowError("stack underflow for +")
                b = stack.pop()
                a = stack.pop()
                stack.append(a + b)

            elif upper == "-":
                if len(stack) < 2:
                    raise StackUnderflowError("stack underflow for -")
                b = stack.pop()
                a = stack.pop()
                stack.append(a - b)

            elif upper == "*":
                if len(stack) < 2:
                    raise StackUnderflowError("stack underflow for *")
                b = stack.pop()
                a = stack.pop()
                stack.append(a * b)

            elif upper == "/":
                if len(stack) < 2:
                    raise StackUnderflowError("stack underflow for /")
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
                    raise StackUnderflowError("stack underflow for DUP")
                stack.append(stack[-1])

            elif upper == "DROP":
                if len(stack) < 1:
                    raise StackUnderflowError("stack underflow for DROP")
                stack.pop()

            elif upper == "SWAP":
                if len(stack) < 2:
                    raise StackUnderflowError("stack underflow for SWAP")
                stack[-1], stack[-2] = stack[-2], stack[-1]

            elif upper == "OVER":
                if len(stack) < 2:
                    raise StackUnderflowError("stack underflow for OVER")
                stack.append(stack[-2])

            elif upper in definitions:
                execute(definitions[upper])

            else:
                raise ValueError(f"undefined word: {token}")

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
                definitions[name.upper()] = body

            elif upper == ";":
                raise ValueError("definition not terminated with ;")

            else:
                execute([token])
                i += 1

    return stack
```