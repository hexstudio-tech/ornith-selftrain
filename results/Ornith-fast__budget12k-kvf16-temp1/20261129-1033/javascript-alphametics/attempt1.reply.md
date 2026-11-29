# Solution

I'll implement an alphametics solver using backtracking with a coefficient-based approach and pruning for efficiency.

The key ideas:
1. **Parse** the expression into operands and a result.
2. **Convert** the equation `A + B = C` into `A + B - C = 0` and compute a numeric weight (power of 10 position) for each letter.
3. **Backtrack**, assigning digits to letters, pruning branches where the partial sum can never reach zero, and forbidding leading zeros.

path/alphametics.js
```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (expression) => {
  // Split into the left-hand sum and the right-hand result.
  const [left, right] = expression.split('=');
  const words = left.split('+')
    .map((w) => w.trim())
    .concat([right.trim()]);

  // Compute the weight of each letter: positive for addends, negative for the result.
  // A letter's weight is (position value) * sign, e.g. the 'S' in SEND contributes 1000.
  const weights = {};
  words.forEach((word, i) => {
    const sign = i < words.length - 1 ? 1 : -1;
    for (let pos = 0; pos < word.length; pos++) {
      const letter = word[pos];
      const place = word.length - 1 - pos;
      weights[letter] = (weights[letter] || 0) + sign * Math.pow(10, place);
    }
  });

  const letters = Object.keys(weights);
  const leadingLetters = new Set(words.map((w) => w[0]));

  // Order letters by the magnitude of their weight so high-impact letters are
  // assigned first, which lets the partial-sum pruning kick in sooner.
  const orderedLetters = letters.slice().sort(
    (a, b) => Math.abs(weights[b]) - Math.abs(weights[a]),
  );

  // Precompute suffix sums of absolute weights to bound how much the remaining
  // letters can still change the running total (max = 9 * sum of remaining weights).
  const suffixSum = new Array(orderedLetters.length + 1).fill(0);
  for (let i = orderedLetters.length - 1; i >= 0; i--) {
    suffixSum[i] = suffixSum[i + 1] + Math.abs(weights[orderedLetters[i]]);
  }

  let assignment = {};
  const usedDigits = new Set();

  function backtrack(index, partialSum) {
    if (index === orderedLetters.length) {
      return partialSum === 0;
    }

    const letter = orderedLetters[index];
    const remaining = suffixSum[index + 1];

    for (let digit = 0; digit <= 9; digit++) {
      if (digit === 0 && leadingLetters.has(letter)) continue;
      if (usedDigits.has(digit)) continue;

      const newPartial = partialSum + weights[letter] * digit;
      // If the remaining letters cannot possibly bring the total back to 0, bail.
      if (Math.abs(newPartial) > 9 * remaining) continue;

      assignment[letter] = digit;
      usedDigits.add(digit);

      if (backtrack(index + 1, newPartial)) return true;

      usedDigits.delete(digit);
      delete assignment[letter];
    }

    return false;
  }

  if (backtrack(0, 0)) {
    return assignment;
  }

  throw new Error('There is no solution for this expression');
};
```