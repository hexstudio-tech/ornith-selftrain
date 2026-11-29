class StackUnderflowError(Exception):
    """Exception raised when Stack is not full.
       message: explanation of the error.
    """
    def __init__(self, message):
        self.message = message
        super().__init__(message)


def _is_number(token):
    try:
        int(token)
        return True
    except (ValueError, TypeError):
        return False


def _resolve(tokens, definitions):
    """Expand user-word references into their resolved (already-expanded) bodies.

    User words that are not yet defined are left as-is so they can be resolved
    later at execution time (forward references)."""
    result = []
    for token in tokens:
        if token in definitions:
            result.extend(definitions[token])
        else:
            result.append(token)
    return result


def _execute(token, stack, definitions):
    upper = token.upper()

    # User-defined word: its body has already been resolved at definition time,
    # so no further lookup is needed here (avoids infinite recursion).
    if upper in definitions:
        for body_token in definitions[upper]:
            _execute(body_token, stack, definitions)
        return

    if _is_number(token):
        stack.append(int(token))
        return

    if upper in ('+', '-', '*', '/'):
        if len(stack) < 2:
            raise StackUnderflowError("Insufficient number of items in stack")
        a = stack.pop()
        b = stack.pop()
        if upper == '+':
            stack.append(b + a)
        elif upper == '-':
            stack.append(b - a)
        elif upper == '*':
            stack.append(b * a)
        else:  # '/'
            if a == 0:
                raise ZeroDivisionError("divide by zero")
            stack.append(b // a)
        return

    if upper == 'DUP':
        if len(stack) < 1:
            raise StackUnderflowError("Insufficient number of items in stack")
        stack.append(stack[-1])
    elif upper == 'DROP':
        if len(stack) < 1:
            raise StackUnderflowError("Insufficient number of items in stack")
        stack.pop()
    elif upper == 'SWAP':
        if len(stack) < 2:
            raise StackUnderflowError("Insufficient number of items in stack")
        stack[-1], stack[-2] = stack[-2], stack[-1]
    elif upper == 'OVER':
        if len(stack) < 2:
            raise StackUnderflowError("Insufficient number of items in stack")
        stack.append(stack[-2])
    else:
        raise ValueError("undefined operation")


def evaluate(input_data):
    stack = []
    definitions = {}

    # Flatten every input line into a single token stream so definitions can
    # span multiple lines.
    tokens = []
    for line in input_data:
        tokens.extend(line.split())

    i = 0
    while i < len(tokens):
        token = tokens[i]
        if token == ':':
            i += 1
            if i >= len(tokens):
                raise ValueError("missing word name in definition")
            name = tokens[i]
            if _is_number(name):
                raise ValueError("cannot define number")
            name = name.upper()
            i += 1
            body = []
            while i < len(tokens) and tokens[i] != ';':
                body.append(tokens[i].upper())
                i += 1
            if i >= len(tokens):
                raise ValueError("missing semicolon in definition")
            i += 1  # skip the ';'
            # Snapshot the definition using the definitions known *so far*.
            definitions[name] = _resolve(body, definitions)
        else:
            i += 1
            _execute(token, stack, definitions)

    return stack
