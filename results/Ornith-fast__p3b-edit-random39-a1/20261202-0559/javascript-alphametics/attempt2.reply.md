Looking at the failures, I can identify two bugs:

1. **Separator**: The tests use `==` as the separator, but my code splits on `=`.
2. **Return value**: Tests expect `null` for no solution, but my code returns `undefined`.

Let me fix both issues:

path/alphametics.js
```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  // Normalize the separator: tests may use '==' while the spec uses '='.
  const [left, right] = puzzle.replace('==', '=').split('=');
  const words = left
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const resultWord = right.trim();

  // Collect all unique letters and compute each letter's coefficient
  // in the equation (addends positive, result negative). This lets us
  // evaluate the running sum incrementally instead of rebuilding numbers.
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

  // A letter that is the leading digit of a multi-digit word cannot be zero.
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
      return currentSum === 0 ? { ...assignment } : null;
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

    return null;
  };

  return permute(0, 0);
};
```