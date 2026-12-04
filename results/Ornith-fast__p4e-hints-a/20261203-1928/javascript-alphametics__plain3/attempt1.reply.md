Looking at the failures, I see two issues:

1. **`==` separator**: The tests use `==` (e.g., `'A == B'`), but my code split on single `=`, producing 3 parts and returning early.
2. **`null` vs `undefined`**: Tests use `toBeNull()`, so I must return `null` (not `undefined`) when there's no solution.

I also fixed a bug where columns with a `null` result letter (result shorter than an addend) ignored the addend contributions to the carry.

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  // Support both "==" (as used by the tests) and "=" as the separator.
  const eq = puzzle.includes('==') ? '==' : '=';
  const parts = puzzle.split(eq);
  if (parts.length !== 2) return null;

  const addends = parts[0]
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const result = parts[1].trim();
  if (!result) return null;

  const words = [...addends, result];
  const letters = [...new Set(words.join(''))];
  if (letters.length > 10) return null;

  const leading = new Set(
    words.filter((w) => w.length > 1).map((w) => w[0])
  );

  const maxLen = Math.max(...words.map((w) => w.length));
  const columns = [];
  for (let c = 0; c < maxLen; c++) {
    const addendLetters = [];
    for (const word of addends) {
      const idx = word.length - 1 - c;
      if (idx >= 0) addendLetters.push(word[idx]);
    }
    const resultIdx = result.length - 1 - c;
    const resultLetter = resultIdx >= 0 ? result[resultIdx] : null;
    columns.push({ addends: addendLetters, result: resultLetter });
  }

  const assignment = {};
  const used = new Array(10).fill(false);

  function backtrack(colIndex, pos, carry) {
    // All columns processed: the puzzle is valid only if no carry remains.
    if (colIndex >= columns.length) {
      return carry === 0;
    }

    const col = columns[colIndex];

    if (pos === col.addends.length) {
      const sum =
        col.addends.reduce((a, l) => a + (assignment[l] ?? 0), 0) + carry;
      const newCarry = Math.floor(sum / 10);
      const lastDigit = sum % 10;

      if (col.result === null) {
        // No result digit in this column: the column total must be a
        // multiple of 10 so it only contributes a carry to the next column.
        return lastDigit === 0
          ? backtrack(colIndex + 1, 0, newCarry)
          : false;
      }

      if (assignment[col.result] !== undefined) {
        return assignment[col.result] === lastDigit
          ? backtrack(colIndex + 1, 0, newCarry)
          : false;
      }
      if (used[lastDigit] || (lastDigit === 0 && leading.has(col.result))) {
        return false;
      }
      used[lastDigit] = true;
      assignment[col.result] = lastDigit;
      if (backtrack(colIndex + 1, 0, newCarry)) return true;
      used[lastDigit] = false;
      delete assignment[col.result];
      return false;
    }

    const letter = col.addends[pos];
    if (assignment[letter] !== undefined) {
      return backtrack(colIndex, pos + 1, carry);
    }
    for (let d = 0; d < 10; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;
      used[d] = true;
      assignment[letter] = d;
      if (backtrack(colIndex, pos + 1, carry)) return true;
      used[d] = false;
      delete assignment[letter];
    }
    return false;
  }

  if (backtrack(0, 0, 0)) {
    return assignment;
  }
  return null;
};
```