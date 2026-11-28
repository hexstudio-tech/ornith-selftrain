Looking at the failures, I've identified the key issues:

1. **The `A == B` test reveals the format**: puzzles can use `==` as separator, and `solve` must return `null` (not throw) when no solution exists.
2. **Critical bug**: When backtracking, I removed digits from `used` but never cleared `assignment[letter]`. This left stale values, causing false matches (e.g., `{A:9, B:9}`) and missed valid solutions.
3. **Return `null`** instead of throwing when no solution is found.

Let me rewrite the solver cleanly:

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    throw new Error('Invalid puzzle');
  }

  // Extract all words (sequences of letters). The last word is always the result.
  const words = puzzle.match(/[A-Za-z]+/g);
  if (!words || words.length < 2) {
    return null;
  }

  // The last word is the result; the rest are summands.
  const summands = words.slice(0, -1);
  const resultWord = words[words.length - 1];
  const allWords = [...summands, resultWord];

  // Reverse each word so index 0 is the rightmost (least significant) digit.
  const reversed = allWords.map((w) => w.split('').reverse());
  const maxLength = Math.max(...reversed.map((w) => w.length));

  // Build columns: for each position, gather summand letters and the result letter.
  const columns = [];
  for (let i = 0; i < maxLength; i++) {
    const summandLetters = [];
    for (let w = 0; w < summands.length; w++) {
      if (reversed[w][i]) {
        summandLetters.push(reversed[w][i]);
      }
    }
    const resultLetter = reversed[summands.length][i] ?? null;
    columns.push({ summands: summandLetters, result: resultLetter });
  }

  // Leading digits of multi-digit numbers cannot be zero.
  const leadingLetters = new Set();
  for (const word of allWords) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  const assignment = {};
  const used = new Set();
  let result = null;

  // Solve column by column from least significant to most significant.
  function solveColumn(colIndex, carry) {
    if (result !== null) return;

    if (colIndex === columns.length) {
      // All columns processed; a valid solution requires no leftover carry.
      if (carry === 0) {
        result = { ...assignment };
      }
      return;
    }

    const col = columns[colIndex];
    const columnLetters = [...col.summands, col.result].filter(Boolean);

    // Find the first unassigned letter in this column.
    let firstUnassigned = -1;
    for (let k = 0; k < columnLetters.length; k++) {
      if (assignment[columnLetters[k]] === undefined) {
        firstUnassigned = k;
        break;
      }
    }

    if (firstUnassigned === -1) {
      // Every letter in this column is assigned; verify the column sum.
      const sum =
        col.summands.reduce((acc, letter) => acc + assignment[letter], 0) + carry;
      if (col.result !== null && sum % 10 === assignment[col.result]) {
        solveColumn(colIndex + 1, Math.floor(sum / 10));
      }
      return;
    }

    const letter = columnLetters[firstUnassigned];
    for (let digit = 0; digit <= 9; digit++) {
      if (used.has(digit)) continue;
      if (digit === 0 && leadingLetters.has(letter)) continue;

      assignment[letter] = digit;
      used.add(digit);
      solveColumn(colIndex, carry); // continue filling the same column
      used.delete(digit);
      delete assignment[letter];   // FIX: restore on backtrack
    }
  }

  solveColumn(0, 0);

  return result;
};
```

**Key changes:**

1. **`delete assignment[letter]` after backtracking** — This was the core bug. Without clearing it, the "first unassigned letter" scan would treat already-explored letters as assigned (using stale digit values), producing invalid duplicate-digit solutions like `{A:9, B:9}` and preventing discovery of valid ones.

2. **Return `null` instead of throwing** when no solution exists, matching the test expectation `expect(solve('A == B')).toBeNull()`.

3. **Word extraction via regex** correctly handles both `=` and `==` separators, always treating the last word as the result.