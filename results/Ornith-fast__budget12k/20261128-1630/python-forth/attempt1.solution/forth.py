class StackUnderflowError(Exception):
    """Exception raised when Stack is not full.
       message: explanation of the error.
    """
    def __init__(self, message):
        self.message = message


def _is_number(token):
    """A number is a sequence of one or more ASCII digits,
    optionally preceded by a single minus sign."""
    if token.isdigit():
        return True
    if token.startswith('-') and len(token) > 1 and token[1:].isdigit():
        return True
    return False


def evaluate(input_data):
    stack = []
    definitions = {}

    def do_execute(tokens, index=0):
        i = index
        while i < len(tokens):
            raw = tokens[i]
            upper = raw.upper()

            if upper == ':':
                # begin a new word definition
                if i + 1 >= len(tokens):
                    raise ValueError("invalid definition")
                name = tokens[i + 1].upper()
                i += 2
                depth = 1
                defn = []
                while i < len(tokens):
                    t = tokens[i].upper()
                    if t == ':':
                        depth += 1
                        defn.append(tokens[i])
                    elif t == ';':
                        depth -= 1
                        if depth == 0:
                            i += 1
                            break
                        defn.append(tokens[i])
                    else:
                        defn.append(tokens[i])
                    i += 1
                if depth != 0:
                    raise ValueError("undefined operation")
                definitions[name] = defn

            elif upper == ';':
                raise ValueError("undefined operation")

            else:
                i = do_token(upper, raw, stack, definitions, i)

        return i

    def do_token(upper, raw, stack, definitions, i):
        if upper in definitions:
            do_execute(definitions[upper], 0)
        elif upper in ('+', '-', '*', '/'):
            if len(stack) < 2:
                raise StackUnderflowError("insufficient number of items in stack")
            b = stack.pop()
            a = stack.pop()
            if upper == '+':
                stack.append(a + b)
            elif upper == '-':
                stack.append(a - b)
            elif upper == '*':
                stack.append(a * b)
            elif upper == '/':
                if b == 0:
                    raise ZeroDivisionError("divide by zero")
                stack.append(int(a / b))
        elif upper in ('DUP', 'DROP', 'SWAP', 'OVER'):
            if upper == 'DUP':
                if len(stack) < 1:
                    raise StackUnderflowError("insufficient number of items in stack")
                stack.append(stack[-1])
            elif upper == 'DROP':
                if len(stack) < 1:
                    raise StackUnderflowError("insufficient number of items in stack")
                stack.pop()
            elif upper == 'SWAP':
                if len(stack) < 2:
                    raise StackUnderflowError("insufficient number of items in stack")
                stack[-1], stack[-2] = stack[-2], stack[-1]
            elif upper == 'OVER':
                if len(stack) < 2:
                    raise StackUnderflowError("insufficient number of items in stack")
                stack.append(stack[-2])
        elif _is_number(raw):
            stack.append(int(raw))
        else:
            raise ValueError("undefined operation")

        return i + 1

    for line in input_data:
        do_execute(line.split())

    return stack
