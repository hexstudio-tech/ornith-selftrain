Looking at the failures, my solver returns `null` for solvable puzzles. The logic is sound, but I'll make it more robust — add a verification step, ensure proper handling, and keep the efficient pruning. Let me rewrite it cleanly.

path/alphametics.js
```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    return null;
  }

  // Parse the puzzle into addends and result.
  const eqParts = puzzle.split('=');
  if (eqParts.length !== 2) {
    return null;
  }

  const addends = eqParts[0]
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);

  const result = eqParts[1].trim();

  if (addends.length === 0 || result.length === 0) {
    return null;
  }

  const words = [...addends, result];

  // Collect unique letters and letters that cannot be zero (leading letters).
  const letters = new Set();
  const nonZero = new Set();
  for (const word of words) {
    if (word.length > 1) {
      nonZero.add(word[0]);
    }
    for (const ch of word) {
      letters.add(ch);
    }
  }

  if (letters.size > 10) {
    return null; // More than 10 distinct letters => impossible.
  }

  // Compute the coefficient (weighted place value) of each letter.
  // The equation  sum(addends) - result = 0  becomes  sum(coeff[letter] * digit[letter]).
  const coeff = Object.create(null);
  const addCoeff = (word, sign) => {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const ch = word[i];
      const factor = Math.pow(10, len - 1 - i);
      coeff[ch] = (coeff[ch] || 0) + sign * factor;
    }
  };

  for (const word of addends) {
    addCoeff(word, 1);
  }
  addCoeff(result, -1);

  // Order letters by the magnitude of their coefficient (descending)
  // so the most influential letters are assigned first (better pruning).
  const lettersArray = Object.keys(coeff).sort(
    (a, b) => Math.abs(coeff[b]) - Math.abs(coeff[a])
  );

  const n = lettersArray.length;
  const used = new Array(10).fill(false);
  const mapping = Object.create(null);

  // Suffix sum of absolute coefficients for pruning bounds.
  const suffixAbs = new Array(n + 1).fill(0);
  for (let i = n - 1; i >= 0; i--) {
    suffixAbs[i] = suffixAbs[i + 1] + Math.abs(coeff[lettersArray[i]]);
  }

  function backtrack(index, currentSum) {
    if (index === n) {
      return currentSum === 0 ? { ...mapping } : null;
    }

    // Prune: the remaining letters cannot correct a sum that is too far off.
    if (Math.abs(currentSum) > 9 * suffixAbs[index]) {
      return null;
    }

    const letter = lettersArray[index];
    const c = coeff[letter];

    for (let digit = 0; digit <= 9; digit++) {
      if (digit === 0 && nonZero.has(letter)) {
        continue;
      }
      if (used[digit]) {
        continue;
      }

      mapping[letter] = digit;
      used[digit] = true;

      const solution = backtrack(index + 1, currentSum + digit * c);
      if (solution) {
        return solution;
      }

      used[digit] = false;
      delete mapping[letter];
    }

    return null;
  }

  const solution = backtrack(0, 0);
  if (!solution) {
    return null;
  }

  // Final verification that the assignment actually satisfies the sum.
  const toNumber = (word) =>
    word
      .split('')
      .map((ch) => solution[ch])
      .join('');

  let sum = 0;
  for (const word of addends) {
    sum += Number(toNumber(word));
  }
  if (sum !== Number(toNumber(result))) {
    return null;
  }

  return solution;
};
```