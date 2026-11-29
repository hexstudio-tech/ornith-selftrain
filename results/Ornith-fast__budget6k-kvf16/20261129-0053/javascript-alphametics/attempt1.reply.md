Looking at this problem, I need to:
1. Parse the puzzle into terms (addends) and result
2. Use a coefficient-based approach: each letter's contribution is its digit times a place-value-based coefficient (addends positive, result negative)
3. Use backtracking to find a digit assignment where the total weighted sum is zero
4. Enforce the leading-digit constraint (no zero for multi-digit words)

Let me verify with `SEND + MORE = MONEY`: coefficients give `1000S + 91E - 90N + D - 9000M - 900O + 10R - Y = 0`, which holds for the known solution.

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words || words.length < 2) {
    throw new Error('No solution');
  }

  const terms = words.slice(0, -1);
  const result = words[words.length - 1];

  // Compute each letter's coefficient in the equation.
  // Addends contribute positively, the result negatively, so a valid
  // assignment makes the total weighted sum equal to zero.
  const coefficients = {};
  const applyWord = (word, sign) => {
    let place = 1;
    for (let i = word.length - 1; i >= 0; i--) {
      const ch = word[i];
      coefficients[ch] = (coefficients[ch] || 0) + sign * place;
      place *= 10;
    }
  };
  for (const w of terms) applyWord(w, 1);
  applyWord(result, -1);

  // Assign the most influential letters first for faster search.
  const letters = Object.keys(coefficients).sort(
    (a, b) => Math.abs(coefficients[b]) - Math.abs(coefficients[a])
  );
  const n = letters.length;

  // The first letter of any multi-digit word cannot be zero.
  const noLeadingZero = new Set();
  for (const w of [...terms, result]) {
    if (w.length > 1) noLeadingZero.add(w[0]);
  }

  const assignment = {};
  const used = new Array(10).fill(false);

  const backtrack = (index, runningTotal) => {
    if (index === n) {
      return runningTotal === 0;
    }
    const ch = letters[index];
    const coeff = coefficients[ch];
    for (let digit = 0; digit <= 9; digit++) {
      if (used[digit]) continue;
      if (digit === 0 && noLeadingZero.has(ch)) continue;
      used[digit] = true;
      assignment[ch] = digit;
      if (backtrack(index + 1, runningTotal + coeff * digit)) return true;
      used[digit] = false;
      delete assignment[ch];
    }
    return false;
  };

  if (backtrack(0, 0)) {
    return assignment;
  }

  throw new Error('No solution');
};
```