class StackUnderflowError(Exception):
    """Exception raised when the stack is not sufficiently filled.
       message: explanation of the error.
    """

    def __init__(self, message):
        self.message = message
        super().__init__(message)


def evaluate(input_data):
    """Evaluate a simple subset of Forth and return the resulting stack."""
    if isinstance(input_data, str):
        input_data = [input_data]

    stack = []
    definitions = {}

    def is_number(token):
        try:
            int(token)
            return True
        except ValueError:
            return False

    def need(n):
        if len(stack) < n:
            raise StackUnderflowError("Insufficient number of items in stack")

    def execute_word(token):
        lower = token.lower()

        # User-defined words take precedence and are resolved at execution time.
        if lower in definitions:
            for word in definitions[lower]:
                execute_word(word)
        elif is_number(token):
            stack.append(int(token))
        elif lower == '+':
            need(2)
            b = stack.pop()
            a = stack.pop()
            stack.append(a + b)
        elif lower == '-':
            need(2)
            b = stack.pop()
            a = stack.pop()
            stack.append(a - b)
        elif lower == '*':
            need(2)
            b = stack.pop()
            a = stack.pop()
            stack.append(a * b)
        elif lower == '/':
            need(2)
            b = stack.pop()
            a = stack.pop()
            if b == 0:
                raise ZeroDivisionError("divide by zero")
            stack.append(a // b)
        elif lower == 'dup':
            need(1)
            stack.append(stack[-1])
        elif lower == 'drop':
            need(1)
            stack.pop()
        elif lower == 'swap':
            need(2)
            stack[-1], stack[-2] = stack[-2], stack[-1]
        elif lower == 'over':
            need(2)
            stack.append(stack[-2])
        else:
            raise ValueError("undefined operation")

    # Flatten all input lines into a single token stream.
    tokens = []
    for line in input_data:
        tokens.extend(line.split())

    i = 0
    while i < len(tokens):
        token = tokens[i]
        if token.lower() == ':':
            # Parse ": name definition ;"
            if i + 1 >= len(tokens) or is_number(tokens[i + 1]):
                raise ValueError("undefined command")
            name = tokens[i + 1]
            j = i + 2
            body = []
            while j < len(tokens) and tokens[j].lower() != ';':
                body.append(tokens[j])
                j += 1
            if j >= len(tokens):
                raise ValueError("undefined command")  # unterminated definition
            definitions[name.lower()] = body
            i = j + 1
        else:
            execute_word(token)
            i += 1

    return stack
