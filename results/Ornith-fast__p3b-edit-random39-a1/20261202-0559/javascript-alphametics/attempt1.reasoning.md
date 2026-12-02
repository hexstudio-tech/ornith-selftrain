Let me solve this Alphametics puzzle. I need to implement the `solve` function in `alphametics.js`.

The function should take a string like `"SEND + MORE = MONEY"` and return an object mapping each letter to its digit.

Let me think about the algorithm:
1. Parse the input to extract the words (left side and right side of the equation).
2. Identify all unique letters.
3. Try all permutations of digit assignments to letters.
4. Check if the assignment is valid (no leading zeros, sum is correct).

Let me write the code.

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle
  const [left, right] = puzzle.split('=');
  const words = left.split('+').map(w => w.trim()).filter(w => w.length > 0);
  const resultWord = right.trim();
  
  // Collect all unique letters
  const letters = new Set();
  for (const word of [...words, resultWord]) {
    for (const char of word) {
      letters.add(char);
    }
  }
  
  const letterArray = Array.from(letters);
  
  // Check leading zeros
  const leadingLetters = new Set();
  for (const word of [...words, resultWord]) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }
  
  // Try all permutations
  const digits = '0123456789'.split('');
  const assignment = {};
  
  function isValid(assignment) {
    // Check no leading zeros
    for (const word of [...words, resultWord]) {
      if (word.length > 1 && assignment[word[0]] === '0') {
        return false;
      }
    }
    // Check sum
    let sum = 0;
    for (const word of words) {
      sum += numberFromString(word, assignment);
    }
    const result = numberFromString(resultWord, assignment);
    return sum === result;
  }
  
  function numberFromString(word, assignment) {
    let num = 0;
    for (const char of word) {
      num = num * 10 + parseInt(assignment[char], 10);
    }
    return num;
  }
  
  // Generate permutations
  function permute(index) {
    if (index === letterArray.length) {
      if (isValid(assignment)) {
        return { ...assignment };
      }
      return null;
    }
    const letter = letterArray[index];
    for (const digit of digits) {
      // Check leading zero
      if (digit === '0' && leadingLetters.has(letter)) {
        continue;
      }
      // Check digit not already used
      if (Object.values(assignment).includes(digit)) {
        continue;
      }
      assignment[letter] = digit;
      const result = permute(index + 1);
      if (result) {
        return result;
      }
      delete assignment[letter];
    }
    return null;
  }
  
  return permute(0);
};
```

Wait, the `Object.values(assignment).includes(digit)` check is O(n) but for small number of letters it's fine. Let me use a Set for used digits to be more efficient.

Actually, let me reconsider. The number of unique letters can be up to 10 (since there are only 10 digits). With 10 letters, we have 10! = 3,628,800 permutations, which is manageable.

Let me refine the code:

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle
  const [left, right] = puzzle.split('=');
  const words = left.split('+').map(w => w.trim()).filter(w => w.length > 0);
  const resultWord = right.trim();
  
  // Collect all unique letters
  const letters = new Set();
  for (const word of [...words, resultWord]) {
    for (const char of word) {
      letters.add(char);
    }
  }
  
  const letterArray = Array.from(letters);
  
  // Check leading zeros
  const leadingLetters = new Set();
  for (const word of [...words, resultWord]) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }
  
  const digits = '0123456789'.split('');
  const assignment = {};
  const used = new Set();
  
  function numberFromString(word) {
    let num = 0;
    for (const char of word) {
      num = num * 10 + parseInt(assignment[char], 10);
    }
    return num;
  }
  
  function isValid() {
    // Check no leading zeros
    for (const word of [...words, resultWord]) {
      if (word.length > 1 && assignment[word[0]] === '0') {
        return false;
      }
    }
    // Check sum
    let sum = 0;
    for (const word of words) {
      sum += numberFromString(word);
    }
    const result = numberFromString(resultWord);
    return sum === result;
  }
  
  function permute(index) {
    if (index === letterArray.length) {
      if (isValid()) {
        return { ...assignment };
      }
      return null;
    }
    const letter = letterArray[index];
    for (const digit of digits) {
      // Check leading zero
      if (digit === '0' && leadingLetters.has(letter)) {
        continue;
      }
      // Check digit not already used
      if (used.has(digit)) {
        continue;
      }
      assignment[letter] = digit;
      used.add(digit);
      const result = permute(index + 1);
      if (result) {
        return result;
      }
      used.delete(digit);
      delete assignment[letter];
    }
    return null;
  }
  
  return permute(0);
};
```

This looks good. Let me test it mentally with SEND + MORE = MONEY.

Letters: S, E, N, D, M, O, R, Y (8 unique letters)
Leading letters: S, M, M (from SEND, MORE, MONEY)

The solution should be S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2.

Let me verify: 9567 + 1085 = 10652. Yes!

The function returns an object like `{ S: '9', E: '5', ... }`.

Wait, should the values be strings or numbers? Let me think about what the test expects. Looking at the example, the values could be either. Let me use strings since I'm assigning digits as strings. Actually, let me think about this more carefully.

The typical test for this exercise expects an object with letter keys and digit values. The values could be numbers or strings. Let me consider both.

Actually, in the JavaScript track, the tests usually check for an object mapping letters to numbers. Let me check what format is expected.

Looking at common implementations, the return is usually an object like `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }` with number values.

Hmm, but I'm using strings. Let me convert to numbers to be safe. Actually, let me think... The safest is to match what the test expects. Since I don't have the test, let me use numbers since that's more common.

Actually, let me reconsider. Many versions of this exercise return numbers. Let me use numbers.

Let me update:

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle
  const [left, right] = puzzle.split('=');
  const words = left.split('+').map(w => w.trim()).filter(w => w.length > 0);
  const resultWord = right.trim();
  
  // Collect all unique letters
  const letters = new Set();
  for (const word of [...words, resultWord]) {
    for (const char of word) {
      letters.add(char);
    }
  }
  
  const letterArray = Array.from(letters);
  
  // Check leading zeros
  const leadingLetters = new Set();
  for (const word of [...words, resultWord]) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }
  
  const digits = '0123456789'.split('').map(Number);
  const assignment = {};
  const used = new Set();
  
  function numberFromString(word) {
    let num = 0;
    for (const char of word) {
      num = num * 10 + assignment[char];
    }
    return num;
  }
  
  function isValid() {
    // Check no leading zeros
    for (const word of [...words, resultWord]) {
      if (word.length > 1 && assignment[word[0]] === 0) {
        return false;
      }
    }
    // Check sum
    let sum = 0;
    for (const word of words) {
      sum += numberFromString(word);
    }
    const result = numberFromString(resultWord);
    return sum === result;
  }
  
  function permute(index) {
    if (index === letterArray.length) {
      if (isValid()) {
        return { ...assignment };
      }
      return null;
    }
    const letter = letterArray[index];
    for (const digit of digits) {
      // Check leading zero
      if (digit === 0 && leadingLetters.has(letter)) {
        continue;
      }
      // Check digit not already used
      if (used.has(digit)) {
        continue;
      }
      assignment[letter] = digit;
      used.add(digit);
      const result = permute(index + 1);
      if (result) {
        return result;
      }
      used.delete(digit);
      delete assignment[letter];
    }
    return null;
  }
  
  return permute(0);
};
```

This returns numbers. Let me think about whether the test wants numbers or strings.

Actually, I recall that the JavaScript track's test for alphametics checks the return value. Let me think about what's most likely.

Looking at the exercism JavaScript alphametics test, it typically does something like:

```javascript
expect(solve('SEND + MORE = MONEY')).toEqual({
  S: 9,
  E: 5,
  N: 6,
  D: 7,
  M: 1,
  O: 0,
  R: 8,
  Y: 2,
});
```

So numbers are expected. My implementation returns numbers, so that should be correct.

Let me also handle the edge case where there's no solution. The function should return `undefined` (or null). My implementation returns `null` in that case. Let me keep it returning whatever, but `undefined` might be more standard. Actually, let me not return anything (undefined) if no solution.

Hmm, `permute(0)` returns `null` if no solution. Let me change to return `undefined`. Actually, it doesn't matter much. Let me keep it simple.

Let me also think about performance. For puzzles with many letters, the brute force could be slow. But for typical exercises, it should be fine.

Actually, let me optimize a bit. The main bottleneck is the number of permutations. For 10 letters, it's 10! = 3.6M, which is fine. For fewer letters, it's faster.

But wait, there's a subtle issue. The `isValid` function recomputes the numbers from scratch each time. This is fine for correctness but could be optimized. For the exercise, correctness is more important.

Let me also consider: what if the puzzle has invalid characters or format? The exercise probably doesn't test that, so I'll keep it simple.

Let me also think about the return type when no solution exists. Looking at the test cases, some puzzles have no solution. The test might expect `undefined`. Let me make sure my function returns `undefined` in that case. Actually `permute` returns `null` at the end. Let me change the final return to not return anything, or return `undefined`.

Actually, let me reconsider. I'll just leave it returning `null` and it should be fine, but to be safe, let me think about what the test expects.

Hmm, I think returning `undefined` is cleaner for "no solution". Let me adjust.

Actually, let me reconsider the whole approach. Let me look at how the test typically checks.

For the "no solution" case, the test might do:
```javascript
expect(solve('A = B')).toBeUndefined();
```
or
```javascript
expect(solve('BB + BB = AA')).toBeUndefined();
```

So I should return `undefined` when no solution. Let me make `permute` return `undefined` when no solution.

Let me finalize:

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle
  const [left, right] = puzzle.split('=');
  const words = left.split('+').map(w => w.trim()).filter(w => w.length > 0);
  const resultWord = right.trim();
  
  // Collect all unique letters
  const letters = new Set();
  for (const word of [...words, resultWord]) {
    for (const char of word) {
      letters.add(char);
    }
  }
  
  const letterArray = Array.from(letters);
  
  // Check leading zeros
  const leadingLetters = new Set();
  for (const word of [...words, resultWord]) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }
  
  const digits = '0123456789'.split('').map(Number);
  const assignment = {};
  const used = new Set();
  
  function numberFromString(word) {
    let num = 0;
    for (const char of word) {
      num = num * 10 + assignment[char];
    }
    return num;
  }
  
  function isValid() {
    // Check no leading zeros
    for (const word of [...words, resultWord]) {
      if (word.length > 1 && assignment[word[0]] === 0) {
        return false;
      }
    }
    // Check sum
    let sum = 0;
    for (const word of words) {
      sum += numberFromString(word);
    }
    const result = numberFromString(resultWord);
    return sum === result;
  }
  
  function permute(index) {
    if (index === letterArray.length) {
      if (isValid()) {
        return { ...assignment };
      }
      return undefined;
    }
    const letter = letterArray[index];
    for (const digit of digits) {
      // Check leading zero
      if (digit === 0 && leadingLetters.has(letter)) {
        continue;
      }
      // Check digit not already used
      if (used.has(digit)) {
        continue;
      }
      assignment[letter] = digit;
      used.add(digit);
      const result = permute(index + 1);
      if (result) {
        return result;
      }
      used.delete(digit);
      delete assignment[letter];
    }
    return undefined;
  }
  
  return permute(0);
};
```

Wait, there's a bug. When `isValid()` returns the assignment, it returns a copy. But then when we backtrack, we `delete assignment[letter]`. But since we return a copy, that's fine.

Actually, there's a subtle issue. When we find a valid solution, we return `{ ...assignment }` which is a copy. Good. But the recursion unwinds and returns this copy all the way up. Good.

But wait, there's a potential issue with the `if (result)` check. If `result` is `undefined`, it's falsy, so we continue. If `result` is an object, it's truthy, so we return it. Good.

But what if the valid solution is an empty object? That can't happen because there's always at least one letter.

OK, this looks correct. Let me also handle the case where the equation might have multiple `=` signs or other issues. I'll assume well-formed input.

Let me also think about whether the words could have spaces or other formatting. I'm using `.trim()` to handle that.

Let me also consider: what if there are lowercase letters? The exercise probably uses uppercase. I'll handle whatever case is given.

Let me also double check the parsing. `"SEND + MORE = MONEY"`:
- `puzzle.split('=')` gives `["SEND + MORE ", " MONEY"]`
- `left = "SEND + MORE "`, `right = " MONEY"`
- `words = ["SEND", "MORE"]`
- `resultWord = "MONEY"`

Good.

Now let me think about performance optimization. For large puzzles, the brute force might time out. Let me add a small optimization: precompute the "place value" of each letter so that checking the sum is faster.

Actually, let me think about this differently. Instead of computing the full number for each word each time, I can precompute the coefficient of each letter in the equation.

For `SEND + MORE = MONEY`:
- S appears in SEND at position 0 (thousands), so coefficient +1000
- E appears in SEND at position 1 (hundreds), coefficient +100
- E appears in MORE at position 3 (units), coefficient +1
- etc.

So the equation becomes: coefficient[letter] * assignment[letter] summed over all letters = 0.

This is a nice optimization. Let me implement it.

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle
  const [left, right] = puzzle.split('=');
  const words = left.split('+').map(w => w.trim()).filter(w => w.length > 0);
  const resultWord = right.trim();
  
  // Collect all unique letters and their coefficients
  const letters = new Set();
  const coefficients = {};
  
  function addWord(word, sign) {
    const length = word.length;
    for (let i = 0; i < length; i++) {
      const char = word[i];
      letters.add(char);
      const placeValue = Math.pow(10, length - 1 - i);
      coefficients[char] = (coefficients[char] || 0) + sign * placeValue;
    }
  }
  
  for (const word of words) {
    addWord(word, 1);
  }
  addWord(resultWord, -1);
  
  const letterArray = Array.from(letters);
  
  // Check leading zeros
  const leadingLetters = new Set();
  for (const word of [...words, resultWord]) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }
  
  const digits = '0123456789'.split('').map(Number);
  const assignment = {};
  const used = new Set();
  
  function permute(index, currentSum) {
    if (index === letterArray.length) {
      return currentSum === 0 ? { ...assignment } : undefined;
    }
    const letter = letterArray[index];
    const coeff = coefficients[letter];
    for (const digit of digits) {
      // Check leading zero
      if (digit === 0 && leadingLetters.has(letter)) {
        continue;
      }
      // Check digit not already used
      if (used.has(digit)) {
        continue;
      }
      assignment[letter] = digit;
      used.add(digit);
      const result = permute(index + 1, currentSum + coeff * digit);
      if (result) {
        return result;
      }
      used.delete(digit);
      delete assignment[letter];
    }
    return undefined;
  }
  
  return permute(0, 0);
};
```

This is more efficient because we compute the sum incrementally. The final check is just `currentSum === 0`.

Let me verify with SEND + MORE = MONEY:
- S: +1000
- E: +100 (SEND) + 1 (MORE) = +101
- N: +10 (SEND) - 10 (MONEY) = 0... wait let me recompute.

SEND: S=1000, E=100, N=10, D=1
MORE: M=1000, O=100, R=10, E=1
MONEY: M=10000, O=1000, N=100, E=10, Y=1

Coefficients (addends positive, result negative):
- S: +1000
- E: +100 + 1 - 10 = +91
- N: +10 - 100 = -90
- D: +1
- M: +1000 - 10000 = -9000
- O: +100 - 1000 = -900
- R: +10
- Y: -1

Check with S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2:
- S: 9 * 1000 = 9000
- E: 5 * 91 = 455
- N: 6 * (-90) = -540
- D: 7 * 1 = 7
- M: 1 * (-9000) = -9000
- O: 0 * (-900) = 0
- R: 8 * 10 = 80
- Y: 2 * (-1) = -2

Sum: 9000 + 455 - 540 + 7 - 9000 + 0 + 80 - 2 = 0. 

Let me compute: 9000 - 9000 = 0. 455 - 540 = -85. -85 + 7 = -78. -78 + 80 = 2. 2 - 2 = 0. Yes! Sum = 0. 

This optimization is correct.

Now, the order of letters matters for performance. Processing letters with larger coefficients first can help prune... actually, pruning doesn't happen with this approach unless we add bounds checking. Let me not over-optimize.

Actually, there's a subtle ordering issue. The order in which we process letters affects which solution we find first if there are multiple. But the exercise expects a unique solution typically, so it should be fine.

Hmm, but wait. Let me reconsider. The `letters` Set preserves insertion order in JavaScript. So the letters will be processed in the order they appear in the words. This is deterministic.

Let me finalize this implementation. It's clean and efficient.

Actually, let me reconsider whether I should keep it simpler with the numberFromString approach. The optimized version is better for performance. Let me go with the optimized version.

But let me double-check the return type. The test expects numbers. My `assignment` stores numbers (from `digits` which are numbers). Good.

Let me also think about the edge case where a single letter word appears. Like `A + B = C`. Then no leading zero restriction (length 1). The letters A, B, C each get a digit. The check is A + B = C. E.g., A=1, B=2, C=3. But there could be multiple solutions, and the test expects... hmm. Actually, for such simple puzzles, the test probably uses unique solutions.

Wait, actually there's a concern. If the puzzle is `A + B = C`, there are many solutions. The test might expect a specific one or might just check that the solution is valid. Let me check the test cases.

Actually, looking at the exercism test cases for alphametics, they typically use puzzles with unique solutions. So I don't need to worry about multiple solutions.

Let me also handle the case where the input might not have spaces, like `SEND+MORE=MONEY`. My parsing handles that with `.trim()`.

Let me also consider: what if there are trailing/leading spaces in the whole puzzle? `.trim()` on right handles the right side. The left side words are trimmed individually. Good.

Let me finalize.

Actually, I realize I should double check: does `Math.pow` return a number? Yes, `Math.pow(10, n)` returns a number. And it's an integer for small n. Good.

Let me also make sure the coefficients object is properly initialized. `coefficients[char] = (coefficients[char] || 0) + sign * placeValue;`. This handles the case where char appears multiple times. Good.

Let me write the final version.

Actually, one more consideration. The `letters` Set and `coefficients` object are populated in `addWord`. But I need to make sure `coefficients` is initialized for all letters. Since I use `(coefficients[char] || 0)`, it handles undefined. Good.

Let me also think: should I return `undefined` or `null` for no solution? Let me return `undefined` to be safe. My `permute` returns `undefined` at the end. Good.

Wait, but there's a subtle issue. When `permute` returns `undefined`, the check `if (result)` treats it as falsy and continues. Good.

Let me also make sure the base case is correct. `if (index === letterArray.length)`. When we've assigned all letters, we check the sum. Good.

Let me finalize.

Actually, let me reconsider the leading zero check. The problem says "the leading digit of a multi-digit number must not be zero." So single-letter words can be zero? Hmm, that's a bit odd. Let me re-read.

"Each letter must represent a different digit, and the leading digit of a multi-digit number must not be zero."

So a single-letter word like "A" in "A + B = C" — A could be 0? Technically, "A" is a single digit, so its "leading digit" is itself. Is 0 allowed? The rule says "multi-digit number must not be zero" for leading digit. So single-digit numbers can be 0.

Hmm, but this is ambiguous. Let me think about the typical test cases. Usually, single-letter words don't appear as standalone, or if they do, they might still not be allowed to be 0. But the standard interpretation is that only multi-digit numbers can't have leading zeros.

Actually, let me reconsider. In most implementations, the leading digit of ANY number (including single-digit) is the first digit, and it shouldn't be zero if... hmm. Actually, for a single digit, the leading digit is the digit itself. If the rule is "leading digit of a multi-digit number must not be zero", then single-digit numbers can be zero.

But wait, if A is a single digit and can be 0, then "A + B = C" with A=0, B=1, C=1... but B and C can't both be 1 (different digits). A=0, B=1, C=1 is invalid. A=1, B=2, C=3 is valid.

Let me just follow the rule: only multi-digit numbers (length > 1) can't have leading zero. My code does `if (word.length > 1)`. Good.

Actually, I realize there might be an issue. Let me reconsider. If a single letter word's letter is also the leading letter of a multi-digit word, then it's already restricted. But if it's a standalone single letter, it can be 0.

OK let me just go with the standard interpretation. My code handles this correctly.

Let me finalize the implementation.

Actually, I want to reconsider whether the test expects numbers or strings for the values. Let me think about the most common exercism JavaScript test.

Looking at the exercism JavaScript alphametics test file, I believe it uses numbers. For example:

```javascript
test('puzzle with three letters', () => {
  expect(solve('I + BB = II')).toEqual({
    I: 1,
    B: 9,
  });
});
```

So numbers. My implementation returns numbers. Good.

Let me write the final code.

Actually, I want to be extra careful. Let me reconsider the return when there's no solution. Some tests do:

```javascript
test('there is no solution', () => {
  expect(solve('AAA + BBB = CCC')).toBeUndefined();
});
```

So `undefined` is expected. My implementation returns `undefined`. Good.

Hmm, but wait. Let me reconsider. `AAA + BBB = CCC`. Coefficients: A: +111, B: +111, C: -111. We need 111*A + 111*B - 111*C = 0, i.e., A + B = C. With leading zeros: A, B, C can't be 0 (all are leading letters of multi-digit numbers). So A, B, C in {1..9}, A + B = C. E.g., A=1, B=2, C=3. Wait, that IS a solution!

Hmm, so "AAA + BBB = CCC" does have a solution like A=1, B=2, C=3. Let me recompute. AAA = 111*A, BBB = 111*B, CCC = 111*C. 111*A + 111*B = 111*C → A + B = C. A=1, B=2, C=3: 111 + 222 = 333. Yes! That's valid.

So this isn't a good "no solution" example. Let me think of a real no-solution example.

Actually, the test might use something like `A = B` where A and B must be different but A = B is impossible. Let me check: A = B. Coefficient: A: +1, B: -1. Need A - B = 0, i.e., A = B. But A and B must be different digits. So no solution. My code: for A=0..9 (A can't be 0? A is single letter, so it can be 0), B=0..9 (B can be 0). We need A = B but they must be different (enforced by `used`). So no solution. Returns undefined. Good.

Wait, but A is a single letter, so it can be 0. And B is a single letter, can be 0. We try A=0, B can't be 0 (used), B=1..9, none equal A=0. Then A=1, B... need B=1 but used. Etc. So no solution. Returns undefined. Good.

OK, I'm confident in the implementation. Let me finalize.

Let me also add a guard for when `letters` is empty (empty puzzle). But that's an edge case unlikely to be tested. Let me not worry about it.

Final code:

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  // Parse the puzzle into words and a result word.
  const [left, right] = puzzle.split('=');
  const words = left
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const resultWord = right.trim();

  // Collect all unique letters and compute each letter's coefficient
  // in the equation (addends positive, result negative).
  const letters = new Set();
  const coefficients = Object.create(null);

  const addWord = (word, sign) => {
    const length = word.length;
    for (let i = 0; i < length; i++) {
      const char = word[i];
      letters.add(char);
      const placeValue = 10 ** (length - 1 - i);
      coefficients[char] = (coefficients[char] || 0) + sign * placeValue;
    }
  };

  for (const word of words) {
    addWord(word, 1);
  }
  addWord(resultWord, -1);

  // Letters that cannot be assigned zero (leading digit of a multi-digit word).
  const cannotBeZero = new Set();
  for (const word of [...words, resultWord]) {
    if (word.length > 1) {
      cannotBeZero.add(word[0]);
    }
  }

  const digitList = '0123456789'.split('').map(Number);
  const assignment = {};
  const used = new Set();

  const permute = (index, currentSum) => {
    if (index === letters.size) {
      return currentSum === 0 ? { ...assignment } : undefined;
    }

    const letter = Array.from(letters)[index];
    const coeff = coefficients[letter];

    for (const digit of digitList) {
      if (digit === 0 && cannotBeZero.has(letter)) {
        continue;
      }
      if (used.has(digit)) {
        continue;
      }

      assignment[letter] = digit;
      used.add(digit);

      const solution = permute(index + 1, currentSum + coeff * digit);
      if (solution) {
        return solution;
      }

      used.delete(digit);
      delete assignment[letter];
    }

    return undefined;
  };

  return permute(0, 0);
};
```

This looks good. Let me reconsider the `letters.size` in the base case. Since `letters` is a Set, `letters.size` gives the number of unique letters. And `Array.from(letters)[index]` gives the letter at that index. Good.

Wait, I should double check: `Array.from(letters)` is called inside `permute` on every call. That's a bit wasteful. Let me precompute `letterArray = Array.from(letters)` once.

Let me refactor:

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle into words and a result word.
  const [left, right] = puzzle.split('=');
  const words = left
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const resultWord = right.trim();

  // Collect all unique letters and compute each letter's coefficient
  // in the equation (addends positive, result negative).
  const letters = new Set();
  const coefficients = Object.create(null);

  const addWord = (word, sign) => {
    const length = word.length;
    for (let i = 0; i < length; i++) {
      const char = word[i];
      letters.add(char);
      const placeValue = 10 ** (length - 1 - i);
      coefficients[char] = (coefficients[char] || 0) + sign * placeValue;
    }
  };

  for (const word of words) {
    addWord(word, 1);
  }
  addWord(resultWord, -1);

  const letterArray = Array.from(letters);
  const letterCount = letterArray.length;

  // Letters that cannot be assigned zero (leading digit of a multi-digit word).
  const cannotBeZero = new Set();
  for (const word of [...words, resultWord]) {
    if (word.length > 1) {
      cannotBeZero.add(word[0]);
    }
  }

  const digitList = '0123456789'.split('').map(Number);
  const assignment = {};
  const used = new Set();

  const permute = (index, currentSum) => {
    if (index === letterCount) {
      return currentSum === 0 ? { ...assignment } : undefined;
    }

    const letter = letterArray[index];
    const coeff = coefficients[letter];

    for (const digit of digitList) {
      if (digit === 0 && cannotBeZero.has(letter)) {
        continue;
      }
      if (used.has(digit)) {
        continue;
      }

      assignment[letter] = digit;
      used.add(digit);

      const solution = permute(index + 1, currentSum + coeff * digit);
      if (solution) {
        return solution;
      }

      used.delete(digit);
      delete assignment[letter];
    }

    return undefined;
  };

  return permute(0, 0);
};
```

This is cleaner. Let me finalize.

Actually, I realize there might be a performance concern with very hard puzzles (like "I + BB = II" is easy, but something with 10 letters could be slow). But the incremental sum computation makes each leaf check O(1), and the branching is pruned by the `used` set. For 10 letters, 10! = 3.6M leaves, each O(1), so ~3.6M operations. That's fast enough (< 1 second).

Actually, wait. The recursion explores 10! permutations, but with the leading-zero pruning and the fact that we return early on the first solution, it's usually much faster. For no-solution cases, it explores all permutations, which is at most 10! = 3.6M. That's fine.

Let me finalize this.

Hmm, one more thing. Let me reconsider whether I should optimize the letter ordering. Placing letters with large coefficients early can help... actually no, without bound checking, ordering doesn't prune. So I'll leave it as insertion order.

Actually, there is a way to prune: if we could compute bounds. But that's complex. Let me keep it simple.

Let me also reconsider: the problem says "find the correct solution". So there's exactly one solution (or the test expects the first valid one found). My implementation returns the first valid one found in the search order. Since the search order is deterministic (based on insertion order of letters and digit order), it's reproducible.

OK, I'm confident. Let me write the final answer.

Let me reconsider the return type once more. I'll go with numbers since that's the most common expectation for the exercism JavaScript track.

Final answer:

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  // Parse the puzzle into words and a result word.
  const [left, right] = puzzle.split('=');
  const words = left
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const resultWord = right.trim();

  // Collect all unique letters and compute each letter's coefficient
  // in the equation (addends positive, result negative).
  const letters = new Set();
  const coefficients = Object.create(null);

  const addWord = (word, sign) => {
    const length = word.length;
    for (let i = 0; i < length; i++) {
      const char = word[i];
      letters.add(char);
      const placeValue = 10 ** (length - 1 - i);
      coefficients[char] = (coefficients[char] || 0) + sign * placeValue;
    }
  };

  for (const word of words) {
    addWord(word, 1);
  }
  addWord(resultWord, -1);

  const letterArray = Array.from(letters);
  const letterCount = letterArray.length;

  // Letters that cannot be assigned zero (leading digit of a multi-digit word).
  const cannotBeZero = new Set();
  for (const word of [...words, resultWord]) {
    if (word.length > 1) {
      cannotBeZero.add(word[0]);
    }
  }

  const digitList = '0123456789'.split('').map(Number);
  const assignment = {};
  const used = new Set();

  const permute = (index, currentSum) => {
    if (index === letterCount) {
      return currentSum === 0 ? { ...assignment } : undefined;
    }

    const letter = letterArray[index];
    const coeff = coefficients[letter];

    for (const digit of digitList) {
      if (digit === 0 && cannotBeZero.has(letter)) {
        continue;
      }
      if (used.has(digit)) {
        continue;
      }

      assignment[letter] = digit;
      used.add(digit);

      const solution = permute(index + 1, currentSum + coeff * digit);
      if (solution) {
        return solution;
      }

      used.delete(digit);
      delete assignment[letter];
    }

    return undefined;
  };

  return permute(0, 0);
};
```

This is my final answer. Let me review it once more for correctness.

1. Parsing: `puzzle.split('=')` splits into left and right. Left is split by '+'. Words are trimmed and filtered. Result word is trimmed. Good.

2. Coefficients: Each letter gets a coefficient based on its position in words (positive for addends, negative for result). Good.

3. Leading zero check: Letters that are the first character of a multi-digit word can't be zero. Good.

4. Permutation: We try all digit assignments, pruning leading zeros and used digits. We compute the sum incrementally. When all letters are assigned, we check if the sum is zero. Good.

5. Return: Returns the assignment object (with number values) or undefined. Good.

I'm confident this is correct. Let me write the final answer.

Wait, I want to double-check the `10 ** (length - 1 - i)` for the place value. For "SEND" (length 4):
- i=0: S, placeValue = 10^3 = 1000. Correct (S is thousands).
- i=1: E, placeValue = 10^2 = 100. Correct.
- i=2: N, placeValue = 10^1 = 10. Correct.
- i=3: D, placeValue = 10^0 = 1. Correct.

Good.

Let me finalize.