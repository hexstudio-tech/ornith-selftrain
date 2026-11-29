class StackUnderflowError(Exception):
    """Exception raised when Stack is not full.
       message: explanation of the error.
    """
    def __init__(self, message):
        self.message = message


def _is_number(token):
    """A number is a sequence of one or more (ASCII) digits (optionally signed)."""
    return token.lstrip("-").isdigit()


class ForthEvaluator:
    def __init__(self):
        self.stack = []
        self.dictionary = {}

    def evaluate(self, input_data):
        for program in input_data:
            tokens = program.split()
            index = 0
            while index < len(tokens):
                token = tokens[index]
                upper = token.upper()
                if upper == ":":
                    index = self._define_word(tokens, index)
                else:
                    self._execute(token)
                    index += 1
        return self.stack

    def _define_word(self, tokens, index):
        # ':' at tokens[index]; word name at tokens[index + 1]
        name = tokens[index + 1]
        upper = name.upper()
        if _is_number(name):
            raise ValueError("cannot redefine numbers")

        try:
            terminator = tokens.index(";", index + 2)
        except ValueError:
            raise ValueError("missing semicolon in word definition")

        # Resolve references to other words NOW (static/lexical scoping) so that
        # a word captures the definitions in effect at its definition time.
        resolved = [self._resolve(word) for word in tokens[index + 2:terminator]]
        self.dictionary[upper] = resolved
        return terminator + 1

    def _resolve(self, word):
        """Resolve a single word to (kind, payload) using the definition in effect."""
        upper = word.upper()
        if upper in self.dictionary:
            return ("word", self.dictionary[upper])
        if _is_number(word):
            return ("number", int(word))
        return ("builtin", upper)

    def _execute(self, token):
        kind, payload = self._resolve(token)

        if kind == "number":
            self.stack.append(payload)
        elif kind == "builtin":
            handler = self._BUILTINS[payload]
            handler(self)
        else:  # kind == "word"
            for element in payload:
                self._execute_element(element)

    def _execute_element(self, element):
        kind, payload = element
        if kind == "number":
            self.stack.append(payload)
        elif kind == "builtin":
            self._BUILTINS[payload](self)
        else:  # kind == "word"
            for sub in payload:
                self._execute_element(sub)

    # --- built-in words -------------------------------------------------
    _BUILTINS = {
        "+": lambda self: _binary_op(self, lambda a, b: a + b, "+"),
        "-": lambda self: _binary_op(self, lambda a, b: a - b, "-"),
        "*": lambda self: _binary_op(self, lambda a, b: a * b, "*"),
        "/": lambda self: _binary_op(self, lambda a, b: a // b, "/"),
        "DUP": lambda self: _single_stack_op(self, _dup, "DUP"),
        "DROP": lambda self: _single_stack_op(self, _drop, "DROP"),
        "SWAP": lambda self: _binary_stack_op(self, _swap, "SWAP"),
        "OVER": lambda self: _binary_stack_op(self, _over, "OVER"),
    }


def _check(stack, required, op_name):
    if len(stack) < required:
        raise StackUnderflowError("Insufficient number of items in stack")
    return stack


def _single_stack_op(evaluator, fn, op_name):
    def op():
        return fn(evaluator.stack)
    return op()


def _binary_stack_op(evaluator, fn, op_name):
    def op():
        return fn(evaluator.stack)
    return op()


def _pop_two(stack):
    second = stack.pop()
    first = stack.pop()
    return first, second


def _binary_op(evaluator, operation, name):
    _check(evaluator.stack, 2, name)
    first, second = _pop_two(evaluator.stack)
    try:
        result = operation(first, second)
    except ZeroDivisionError:
        raise ZeroDivisionError("divide by zero")
    evaluator.stack.append(result)


def _dup(stack):
    _check(stack, 1, "DUP")
    stack.append(stack[-1])


def _drop(stack):
    _check(stack, 1, "DROP")
    stack.pop()


def _swap(stack):
    first, second = _pop_two(stack)
    stack.extend([second, first])


def _over(stack):
    _check(stack, 2, "OVER")
    stack.append(stack[-2])


def evaluate(input_data):
    return ForthEvaluator().evaluate(input_data)
