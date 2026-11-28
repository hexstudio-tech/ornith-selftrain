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

    def _execute(tokens, index=0):
        i = index
        while i < len(tokens):
            raw = tokens[i]
            upper = raw.upper()

            if upper in definitions:
                # Expand the (already captured) definition in place.
                expanded = definitions[upper]
                i = _execute(expanded, 0)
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
                i += 1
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
                i += 1
            elif _is_number(raw):
                stack.append(int(raw))
                i += 1
            else:
                raise ValueError("undefined operation")

        return i

    for line in input_data:
        tokens = line.split()
        i = 0
        while i < len(tokens):
            raw = tokens[i]
            upper = raw.upper()

            if upper == ':':
                if i + 1 >= len(tokens):
                    raise ValueError("invalid definition")
                name = tokens[i + 1].upper()

                # A word name that is a number cannot be defined.
                if _is_number(tokens[i + 1]):
                    raise ValueError("cannot redefine numbers")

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

                # Capture the current definition of referenced words.
                definitions[name] = expand(defn)

            elif upper == ';':
                raise ValueError("undefined operation")

            else:
                if upper in definitions:
                    expanded = definitions[upper]
                    i = _execute(expanded, 0)
                elif upper in ('+', '-', '*', '/'):
                    _execute(upper, stack)
                elif upper in ('DUP', 'DROP', 'SWAP', 'OVER'):
                    _execute(upper, stack)
                elif _is_number(raw):
                    stack.append(int(raw))
                    i += 1
                else:
                    raise ValueError("undefined operation")

    return stack


def _execute(op, stack, definitions=None):
    if op in ('+', '-', '*', '/'):
        if len(stack) < 2:
            raise StackUnderflowError("insufficient number of items in stack")
        b = stack.pop()
        a = stack.pop()
        if op == '+':
            stack.append(a + b)
        elif op == '-':
            stack.append(a - b)
        elif op == '*':
            stack.append(a * b)
        elif op == '/':
            if b == 0:
                raise ZeroDivisionError("divide by zero")
            stack.append(int(a / b))
    elif op == 'DUP':
        if len(stack) < 1:
            raise StackUnderflowError("insufficient number of items in stack")
        stack.append(stack[-1])
    elif op == 'DROP':
        if len(stack) < 1:
            raise StackUnderflowError("insufficient number of items in stack")
        stack.pop()
    elif op == 'SWAP':
        if len(stack) < 2:
            raise StackUnderflowError("insufficient number of items in stack")
        stack[-1], stack[-2] = stack[-2], stack[-1]
    elif op == 'OVER':
        if len(stack) < 2:
            raise StackUnderflowError("insufficient number of items in stack")
        stack.append(stack[-2])
    else:
        raise ValueError("undefined operation")
