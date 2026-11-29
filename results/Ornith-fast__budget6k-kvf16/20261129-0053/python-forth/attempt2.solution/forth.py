class StackUnderflowError(Exception):
    """Exception raised when Stack is not sufficiently filled.
       message: explanation of the error.
    """

    def __init__(self, message):
        self.message = message
        super().__init__(message)


def _check_stack(stack, n):
    if len(stack) < n:
        raise StackUnderflowError("Insufficient number of items in stack")


def _add(stack):
    _check_stack(stack, 2)
    b = stack.pop()
    a = stack.pop()
    stack.append(a + b)


def _sub(stack):
    _check_stack(stack, 2)
    b = stack.pop()
    a = stack.pop()
    stack.append(a - b)


def _mul(stack):
    _check_stack(stack, 2)
    b = stack.pop()
    a = stack.pop()
    stack.append(a * b)


def _div(stack):
    _check_stack(stack, 2)
    b = stack.pop()
    a = stack.pop()
    if b == 0:
        raise ZeroDivisionError("divide by zero")
    # integer division truncating toward zero
    q = abs(a) // abs(b)
    if (a < 0) != (b < 0):
        q = -q
    stack.append(q)


def _dup(stack):
    _check_stack(stack, 1)
    stack.append(stack[-1])


def _drop(stack):
    _check_stack(stack, 1)
    stack.pop()


def _swap(stack):
    _check_stack(stack, 2)
    stack[-1], stack[-2] = stack[-2], stack[-1]


def _over(stack):
    _check_stack(stack, 2)
    stack.append(stack[-2])


_BUILTINS = {
    '+': _add,
    '-': _sub,
    '*': _mul,
    '/': _div,
    'DUP': _dup,
    'DROP': _drop,
    'SWAP': _swap,
    'OVER': _over,
}


def _is_number(token):
    return token[0] in '+-' and token[1:].isdigit() or (
        token.isdigit()
    )


class Forth:
    def __init__(self):
        self.stack = []
        self.definitions = {}

    def evaluate(self, input_data):
        if isinstance(input_data, str):
            input_data = [input_data]
        for line in input_data:
            self._process(line)

    def _process(self, line):
        tokens = line.split()
        i = 0
        n = len(tokens)
        while i < n:
            token = tokens[i]
            if token == ':':
                if i + 1 >= n:
                    raise ValueError("': without ;'")
                name = tokens[i + 1].upper()
                if _is_number(name):
                    raise ValueError("Number cannot be a word")
                definition = []
                i += 2
                while i < n and tokens[i] != ';':
                    definition.append(self._expand(tokens[i]))
                    i += 1
                if i >= n:
                    raise ValueError("'; without :'")
                i += 1  # skip ';'
                self.definitions[name] = definition
            else:
                self._execute(token)
                i += 1

    def _expand(self, token):
        upper = token.upper()
        if upper in self.definitions:
            return list(self.definitions[upper])
        elif upper in _BUILTINS:
            return ('builtin', upper)
        elif _is_number(token):
            return ('num', int(token))
        else:
            raise ValueError("undefined operation")

    def _execute(self, token):
        upper = token.upper()
        if upper in self.definitions:
            for item in self.definitions[upper]:
                self._execute_item(item)
        elif upper in _BUILTINS:
            _BUILTINS[upper](self.stack)
        elif _is_number(token):
            self.stack.append(int(token))
        else:
            raise ValueError("undefined operation")

    def _execute_item(self, item):
        if isinstance(item, list):
            for sub in item:
                self._execute_item(sub)
        elif item[0] == 'builtin':
            _BUILTINS[item[1]](self.stack)
        else:
            self.stack.append(item[1])


def evaluate(input_data):
    forth = Forth()
    forth.evaluate(input_data)
    return forth.stack
