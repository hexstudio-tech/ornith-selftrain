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
        a, b = self.pop_n(2)
        self.stack.append(a + b)

    def subtract(self):
        a, b = self.pop_n(2)
        self.stack.append(a - b)

    def multiply(self):
        a, b = self.pop_n(2)
        self.stack.append(a * b)

    def divide(self):
        a, b = self.pop_n(2)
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

    # ---- helpers ----
    def pop_n(self, n):
        if len(self.stack) < n:
            raise StackUnderflowError("Insufficient number of items in stack")
        values = [self.stack.pop() for _ in range(n)]
        values.reverse()
        return values

    @staticmethod
    def is_number(token):
        if token and token[0] in '+-':
            return len(token) > 1 and token[1:].isdigit()
        return bool(token) and token.isdigit()

    def compile_token(self, token):
        upper = token.upper()
        if self.is_number(token):
            return int(token)
        if upper in self.dictionary:
            # early binding: capture the current definition
            return self.dictionary[upper]
        if upper in self.builtins:
            return self.builtins[upper]
        raise ValueError("undefined operation")

    def compile_definition(self, tokens, start):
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
                if self.is_number(token):
                    raise ValueError("cannot redefine numbers")
                name = upper
            else:
                body.append(self.compile_token(token))
            i += 1
        raise ValueError("unbalanced semicolon")

    def execute_instruction(self, instr):
        if isinstance(instr, int):
            self.stack.append(instr)
        elif callable(instr):
            instr()
        else:
            # a compiled definition (list of instructions)
            for item in instr:
                self.execute_instruction(item)

    def run(self, tokens):
        i = 0
        while i < len(tokens):
            token = tokens[i]
            upper = token.upper()
            if upper == ':':
                i = self.compile_definition(tokens, i + 1)
            else:
                self.execute_instruction(self.compile_token(token))
                i += 1


def evaluate(input_data):
    forth = Forth()
    if isinstance(input_data, str):
        input_data = [input_data]
    tokens = []
    for line in input_data:
        for word in line.split():
            tokens.append(word)
    forth.run(tokens)
    return forth.stack
