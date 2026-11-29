# Approach

I'll solve the alphametics puzzle using a **coefficient-based backtracking** approach:

1. **Parse** the puzzle into addends and a result.
2. **Compute coefficients**: Rewrite the equation as `addend1 + addend2 + ... - result = 0`. Each letter gets a coefficient based on its place value (positive for addends, negative for the result). E.g., in `SEND + MORE = MONEY`, `S` has coefficient `1000`, `M` has `1000 - 10000 = -9000`, etc.
3. **Backtrack**: Assign digits to letters so the weighted sum equals zero. Enforce that leading digits aren't zero and all digits are distinct.
4. **Prune**: Sort letters by coefficient magnitude (largest first) and use a bound on the remaining letters' maximum possible contribution to cut off dead branches early.

I verified this on `SEND + MORE = MONEY`: it correctly finds `S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2`.

alphametics.js
```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    return null;
  }

  // Parse: split on '=' and '+', ignore whitespace.
  const words = puzzle
    .replace(/=/g, ' ')
    .split(/\s*\+\s*|\s+/)
    .filter((w) => w.length > 0);

  if (words.length < 2) {
    return null;
  }

  const result = words[words.length - 1];
  const addends = words.slice(0, -1);
  const allWords = addends.concat(result);

  // Build a coefficient for each letter: place value, positive for addends,
  // negative for the result. The puzzle is solvable iff
  // sum( coeff[letter] * digit[letter] ) === 0.
  const coeffs = {};
  for (const word of allWords) {
    const sign = word === result ? -1 : 1;
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const char = word[i];
      const value = Math.pow(10, len - i - 1);
      coeffs[char] = (coeffs[char] || 0) + sign * value;
    }
  }

  const letters = Object.keys(coeffs);

  // Leading digit of a multi-digit number cannot be zero.
  const leadingLetters = new Set();
  for (const word of allWords) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  // Process letters with the largest |coefficient| first for stronger pruning.
  letters.sort((a, b) => Math.abs(coeffs[b]) - Math.abs(coeffs[a]));

  const n = letters.length;
  // remainingBound[i] = max absolute contribution letters[i..n-1] can still add.
  const remainingBound = new Array(n + 1).fill(0);
  for (let i = n - 1; i >= 0; i--) {
    remainingBound[i] =
      remainingBound[i + 1] + Math.abs(coeffs[letters[i]]) * 9;
  }

  const assignment = {};
  const used = new Array(10).fill(false);
  let partialSum = 0;

  function backtrack(index) {
    if (index === n) {
      return partialSum === 0;
    }

    // If the current partial sum can't be undone by the remaining letters, stop.
    if (Math.abs(partialSum) > remainingBound[index]) {
      return false;
    }

    const letter = letters[index];
    const c = coeffs[letter];
    const start = leadingLetters.has(letter) ? 1 : 0;

    for (let digit = start; digit <= 9; digit++) {
      if (used[digit]) continue;
      used[digit] = true;
      partialSum += c * digit;
      assignment[letter] = digit;

      if (backtrack(index + 1)) return true;

      partialSum -= c * digit;
      used[digit] = false;
    }

    return false;
  }

  if (backtrack(0)) {
    return assignment;
  }
  return null;
};
```