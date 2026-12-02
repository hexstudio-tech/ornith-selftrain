# Solution

I'll implement the `solve` function using a backtracking approach. The key optimization is computing each letter's coefficient in the equation (based on its digit position) so that the sum can be checked incrementally rather than reconstructing numbers each time.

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

## How it works

1. **Parsing**: Split the equation on `=` to separate addends from the result. Split the left side on `+` to get individual words.

2. **Coefficients**: Each letter's contribution to the total is determined by its position. For `SEND + MORE = MONEY`, letter `S` contributes `+1000` (thousands place in an addend), while `M` in `MONEY` contributes `-10000` (ten-thousands in the result). The equation `SEND + MORE = MONEY` becomes `Σ coefficient[letter] × digit[letter] == 0`.

3. **Leading zeros**: Any letter that starts a multi-digit word cannot be `0`.

4. **Backtracking**: Try every digit assignment (pruning used digits and leading-zero violations). The partial sum is carried through the recursion, so each complete assignment is validated in O(1) by checking whether `currentSum === 0`.

5. **Return**: An object mapping each letter to its digit (numbers), or `undefined` if no solution exists.