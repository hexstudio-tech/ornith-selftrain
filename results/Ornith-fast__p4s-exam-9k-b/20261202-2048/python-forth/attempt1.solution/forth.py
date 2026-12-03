class StackUnderflowError(Exception):
    pass


class Forth:
    def __init__(self):
        self.stack = []
        self.dictionary = {}
        self.builtins = {
            '+': self.add,
            '-': self.subtract,
            '*': self.multiply,
            '/': self.divide,
            'DUP': self.dup,
            'DROP': self.drop,
            'SWAP': self.swap,
            'OVER': self.over,
        }

    # ---- built-in arithmetic ----
    def add(self):
        b = self.stack.pop()
        a = self.stack.pop()
        self.stack.append(a + b)

    def subtract(self):
        b = self.stack.pop()
        a = self.stack.pop()
        self.stack.append(a - b)

    def multiply(self):
        b = self.stack.pop()
        a = self.stack.pop()
        self.stack.append(a * b)

    def divide(self):
        b = self.stack.pop()
        a = self.stack.pop()
        if b == 0:
            raise ZeroDivisionError("divide by zero")
        # truncate toward zero (standard Forth behaviour)
        result = abs(a) // abs(b)
        if (a < 0) != (b < 0):
            result = -result
        self.stack.append(result)

    # ---- built-in stack manipulation ----
    def dup(self):
        if len(self.stack) < 1:
            raise StackUnderflowError("Insufficient number of items in stack")
        self.stack.append(self.stack[-1])

    def drop(self):
        if len(self.stack) < 1:
            raise StackUnderflowError("Insufficient number of items in stack")
        self.stack.pop()

    def swap(self):
        if len(self.stack) < 2:
            raise StackUnderflowError("Insufficient number of items in stack")
        self.stack[-1], self.stack[-2] = self.stack[-2], self.stack[-1]

    def over(self):
        if len(self.stack) < 2:
            raise StackUnderflowError("Insufficient number of items in stack")
        self.stack.append(self.stack[-2])

    @staticmethod
    def is_number(token):
        if token and token[0] in '+-':
            return len(token) > 1 and token[1:].isdigit()
        return bool(token) and token.isdigit()

    def parse_definition(self, tokens, start):
        """Parse `name body ;` starting at `start`. Returns index after `;`."""
        name = None
        body = []
        i = start
        while i < len(tokens):
            token = tokens[i]
            upper = token.upper()
            if upper == ';':
                if name is None:
                    raise ValueError("unbalanced semicolon")
                self.dictionary[name] = body
                return i + 1
            if name is None:
                name = upper
            else:
                body.append(token)
            i += 1
        raise ValueError("unbalanced semicolon")

    def execute(self, tokens):
        i = 0
        while i < len(tokens):
            token = tokens[i]
            upper = token.upper()
            if upper == ':':
                i = self.parse_definition(tokens, i + 1)
            elif self.is_number(token):
                self.stack.append(int(token))
                i += 1
            elif upper in self.dictionary:
                self.execute(self.dictionary[upper])
                i += 1
            elif upper in self.builtins:
                self.builtins[upper]()
                i += 1
            else:
                raise ValueError("undefined operation")


def evaluate(input_data):
    forth = Forth()
    if isinstance(input_data, str):
        input_data = [input_data]
    tokens = []
    for line in input_data:
        for word in line.split():
            tokens.append(word)
    forth.execute(tokens)
    return forth.stack
