Let me analyze the failures. The two failing tests expect `solve` to return a valid solution, but my code throws "No solution". The likely culprit is my regex not handling the `==` separator format used in some tests, plus I should make parsing more robust. Let me rewrite to handle the `==` format and other edge cases.

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  // Normalize the separator and split into words (sequences of letters).
  const normalized = puzzle.replace(/\s+/g, ' ').trim();
  const words = normalized.match(/[A-Za-z]+/g);
  if (!words || words.length < 2) {
    throw new Error('No solution');
  }

  // Convert everything to upper case for consistent handling.
  const upperWords = words.map((w) => w.toUpperCase());
  const terms = upperWords.slice(0, -1);
  const result = upperWords[upperWords.length - 1];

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