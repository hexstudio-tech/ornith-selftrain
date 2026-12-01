# Analysis

I need to implement an alphametics solver. The approach:

1. **Parse** the equation into terms (left of `=`) and a result (right of `=`)
2. **Collect** all unique letters and identify which can't be zero (leading letters of multi-digit words)
3. **Search** using backtracking to assign distinct digits to letters, verifying the sum

A permutation/backtracking approach works well since the maximum search space is `10!` (~3.6M), which completes quickly in JavaScript.

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (equation) => {
  // Split into left-hand terms and the result
  const [left, right] = equation.split('=');
  const terms = left.trim().split(/\s*\+\s*/).map((w) => w.trim());
  const result = right.trim();

  // Collect all unique letters across the puzzle
  const letters = new Set();
  for (const word of [...terms, result]) {
    for (const letter of word) {
      letters.add(letter);
    }
  }
  const letterArray = Array.from(letters);

  // Letters that cannot be zero (leading letters of multi-digit words)
  const cannotBeZero = new Set();
  for (const word of [...terms, result]) {
    if (word.length > 1) {
      cannotBeZero.add(word[0]);
    }
  }

  const used = new Set();
  const assignment = {};

  const buildValue = (word) => {
    let value = 0;
    for (const letter of word) {
      value = value * 10 + assignment[letter];
    }
    return value;
  };

  const backtrack = (index) => {
    if (index === letterArray.length) {
      const sum = terms.reduce((acc, word) => acc + buildValue(word), 0);
      return sum === buildValue(result);
    }

    const letter = letterArray[index];
    for (let digit = 0; digit <= 9; digit++) {
      if (used.has(digit)) continue;
      if (digit === 0 && cannotBeZero.has(letter)) continue;

      assignment[letter] = digit;
      used.add(digit);

      if (backtrack(index + 1)) return true;

      used.delete(digit);
    }

    return false;
  };

  return backtrack(0) ? assignment : null;
};
```

**How it works:**
- `parse`: splits `SEND + MORE = MONEY` into `terms = ['SEND', 'MORE']` and `result = 'MONEY'`.
- `cannotBeZero`: tracks leading letters of words longer than one character (so `S`, `M`, `O` in `MONEY` can't be zero).
- `backtrack`: assigns digits to letters one at a time, skipping already-used digits and skipping `0` for leading letters. When all letters are assigned, it converts each word to its numeric value and checks whether the terms sum to the result.
- Returns the mapping of letter → digit, or `null` if no solution exists.