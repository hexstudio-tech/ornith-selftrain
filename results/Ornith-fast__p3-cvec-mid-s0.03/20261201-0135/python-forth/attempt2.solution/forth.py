import re


class StackUnderflowError(Exception):
    """Exception raised when Stack is not full.
       message: explanation of the error.
    """

    def __init__(self, message):
        self.message = message


def _tokenize(text):
    return re.findall(r"-?\d+|[^\s]+", text)


def evaluate(input_data):
    if isinstance(input_data, str):
        input_data = [input_data]

    definitions = {}
    stack = []
    buffer = []
    defining = False
    name = None

    def pop(count):
        if len(stack) < count:
            raise StackUnderflowError("Insufficient number of items in stack")
        vals = stack[-count:]
        del stack[-count:]
        return vals

    def expand(tokens, skip):
        result = []
        for token in tokens:
            word = token.upper()
            if word == skip:
                continue
            if word in definitions:
                result.extend(expand(definitions[word], skip))
            else:
                result.append(token)
        return result

    def run(tokens):
        for token in tokens:
            word = token.upper()
            if re.fullmatch(r"-?\d+", token):
                stack.append(int(token))
            elif word == "+":
                a, b = pop(2)
                stack.append(a + b)
            elif word == "-":
                a, b = pop(2)
                stack.append(a - b)
            elif word == "*":
                a, b = pop(2)
                stack.append(a * b)
            elif word == "/":
                a, b = pop(2)
                if b == 0:
                    raise ZeroDivisionError("divide by zero")
                stack.append(a // b)
            elif word == "DUP":
                if not stack:
                    raise StackUnderflowError("Insufficient number of items in stack")
                stack.append(stack[-1])
            elif word == "DROP":
                pop(1)
            elif word == "SWAP":
                a, b = pop(2)
                stack.append(b)
                stack.append(a)
            elif word == "OVER":
                if len(stack) < 2:
                    raise StackUnderflowError("Insufficient number of items in stack")
                stack.append(stack[-2])
            elif word in definitions:
                run(definitions[word])
            else:
                raise ValueError("undefined operation")

    for line in input_data:
        for token in _tokenize(line):
            if not defining:
                if token == ":":
                    defining = True
                    buffer = []
                    name = None
                elif token == ";":
                    raise ValueError("no definition to end")
                else:
                    run([token])
            else:
                if name is None:
                    name = token
                    if re.fullmatch(r"-?\d+", name):
                        raise ValueError("illegal operation")
                elif token == ";":
                    definitions[name.upper()] = expand(buffer, name.upper())
                    buffer = []
                    name = None
                    defining = False
                else:
                    buffer.append(token)

    if defining:
        raise ValueError("missing ; to end definition")

    return stack
