# Analysis

The failures reveal two core issues:

1. **Scoping**: My execution-time resolution causes infinite recursion and wrong results. The tests require **definition-time (lexical) resolution** — a word refers to the definition active when it was *defined*, not when it's *called*.
   - `: foo 10 ; : foo foo 1 + ; foo` → inner `foo` = old `foo` (push 10), then `1 +` → `[11]`
   - `: foo 5 ; : bar foo ; : foo 6 ; bar foo` → `bar` captured `foo`=push 5, then `foo`=push 6 → `[5, 6]`

2. **Error message**: Redefining a number name must raise `ValueError("illegal operation")`, not `"undefined command"`.

**Fix**: When defining a word, expand its body fully into primitives (numbers + builtins) at definition time. This makes stored bodies recursion-free and gives lexical scoping.

forth.py
```python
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

    def resolve(token):
        """Expand a single token into a list of primitive tokens.

        User-defined words expand to their (already fully resolved) body,
        giving lexical scoping: a word refers to the definition that was in
        effect when it was defined.
        """
        lower = token.lower()
        if lower in definitions:
            return definitions[lower]
        return [token]

    def need(n):
        if len(stack) < n:
            raise StackUnderflowError("Insufficient number of items in stack")

    def execute_word(token):
        lower = token.lower()
        if lower in definitions:
            # Body is already fully expanded into primitives, so this cannot
            # recurse into user-word resolution.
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
            if i + 1 >= len(tokens) or is_number(tokens[i + 1]):
                raise ValueError("illegal operation")
            name = tokens[i + 1]
            j = i + 2
            body_tokens = []
            while j < len(tokens) and tokens[j].lower() != ';':
                body_tokens.append(tokens[j])
                j += 1
            if j >= len(tokens):
                raise ValueError("illegal operation")  # unterminated definition
            # Expand each token in the body at definition time.
            body = []
            for word in body_tokens:
                body.extend(resolve(word))
            definitions[name.lower()] = body
            i = j + 1
        else:
            execute_word(token)
            i += 1

    return stack
```