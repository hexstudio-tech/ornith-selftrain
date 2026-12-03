# Approach

I'll implement an efficient column-wise backtracking solver. Instead of brute-forcing all permutations of digits (which is slow), I process the addition column by column from right to left, assigning digits to letters and pruning branches as soon as a column's constraint is violated.

Key ideas:
- Parse the puzzle into addends and a result.
- Build "columns" aligning letters by their rightmost position.
- For each column: `(sum of addend digits) + carry` must equal `result digit + 10 × new_carry`.
- Enforce that leading letters of multi-digit words never get `0`.
- At the final column, require the leftover carry to be `0`.

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  const parts = puzzle.split('=');
  if (parts.length !== 2) return undefined;

  const addends = parts[0]
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const result = parts[1].trim();
  if (!result) return undefined;

  const words = [...addends, result];

  const letters = [...new Set(words.join(''))];
  if (letters.length > 10) return undefined;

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
    const col = columns[colIndex];

    if (pos === col.addends.length) {
      if (col.result === null) {
        return backtrack(colIndex + 1, 0, carry);
      }
      const sum =
        col.addends.reduce((a, l) => a + (assignment[l] ?? 0), 0) + carry;
      const lastDigit = sum % 10;
      const newCarry = Math.floor(sum / 10);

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
  return undefined;
};
```