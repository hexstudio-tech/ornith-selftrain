Looking at this Alphametics puzzle, I need to:
1. Parse the expression into words and result
2. Extract unique letters and identify leading letters (can't be zero)
3. Use backtracking to try digit assignments
4. Verify the sum is valid

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  // Parse the puzzle into addends and the result
  const parts = puzzle.split(/\s*\+\s*|\s*=\s*/);
  const words = parts.slice(0, -1);
  const result = parts[parts.length - 1];

  // Collect all unique letters, preserving order
  const letters = [...new Set(puzzle.replace(/[^a-zA-Z]/g, ''))];

  // Letters that cannot be zero (leading digit of each word)
  const leading = new Set([...words, result].map((w) => w[0]));

  const evaluate = (word, assignment) => {
    let num = 0;
    for (const ch of word) {
      num = num * 10 + assignment[ch];
    }
    return num;
  };

  const isValid = (assignment) => {
    const sum = words.reduce((acc, w) => acc + evaluate(w, assignment), 0);
    return sum === evaluate(result, assignment);
  };

  const used = new Set();
  const assignment = {};

  const backtrack = (index) => {
    if (index === letters.length) {
      return isValid(assignment) ? { ...assignment } : null;
    }

    const letter = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (used.has(d)) continue;
      if (d === 0 && leading.has(letter)) continue;

      used.add(d);
      assignment[letter] = d;

      const result = backtrack(index + 1);
      if (result) return result;

      used.delete(d);
      delete assignment[letter];
    }

    return null;
  };

  const solution = backtrack(0);

  if (!solution) {
    throw new Error('No solution exists');
  }

  return solution;
};
```

**How it works:**

- **Parsing:** The regex splits on `+` and `=` to separate addends from the result word.
- **Letter collection:** All alphabetic characters are gathered as unique letters.
- **Leading constraint:** The first letter of every word is tracked so it's never assigned `0`.
- **Backtracking:** For each letter, it tries digits `0–9` (skipping used digits and zero for leading letters), recursing until all letters are assigned, then checks whether the sum of the addends equals the result.
- **Result:** Returns the first valid mapping `{ letter: digit }`, or throws if no solution exists.

For `SEND + MORE = MONEY`, it produces:
```
{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }
```
verifying `9567 + 1085 = 10652`.