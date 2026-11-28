## Approach

I'll solve the alphametics puzzle using backtracking with two key optimizations:

1. **Weight computation**: Convert each word into a linear equation where each letter has a coefficient (positive for addends, negative for the result, based on digit position). The puzzle becomes: `Σ letter × weight == 0`.

2. **Pruning**: Sort letters by absolute weight (largest first) and precompute suffix bounds so we can prune branches that can never reach a sum of zero.

This handles even large puzzles like `THE + CROSS + ROADS == DANGER` efficiently.

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  const [leftPart, rightPart] = puzzle.split('=').map((s) => s.trim());
  const leftWords = leftPart.split('+').map((s) => s.trim());
  const words = [...leftWords, rightPart];

  const letters = new Set();
  const noZero = new Set();
  for (const word of words) {
    noZero.add(word[0]); // leading digit cannot be zero
    for (const char of word) {
      letters.add(char);
    }
  }
  const uniqueLetters = [...letters];

  // Compute the weight (coefficient) of each letter in the equation.
  // Addends contribute positively, the result contributes negatively,
  // scaled by the letter's place value.
  const weight = {};
  for (let i = 0; i < words.length; i++) {
    const word = words[i];
    const sign = i === words.length - 1 ? -1 : 1;
    const len = word.length;
    for (let j = 0; j < len; j++) {
      const char = word[j];
      const place = len - 1 - j; // 0 = rightmost digit
      weight[char] = (weight[char] || 0) + sign * Math.pow(10, place);
    }
  }

  // Assign digits to letters with the largest absolute weight first,
  // which makes pruning more effective.
  uniqueLetters.sort((a, b) => Math.abs(weight[b]) - Math.abs(weight[a]));

  const n = uniqueLetters.length;

  // Precompute the maximum/minimum possible contribution of the remaining
  // letters so we can prune branches that can't possibly sum to zero.
  const suffixMax = new Array(n + 1).fill(0);
  const suffixMin = new Array(n + 1).fill(0);
  for (let i = n - 1; i >= 0; i--) {
    const w = weight[uniqueLetters[i]];
    suffixMax[i] = suffixMax[i + 1] + (w > 0 ? w * 9 : 0);
    suffixMin[i] = suffixMin[i + 1] + (w < 0 ? w * 9 : 0);
  }

  const used = new Array(10).fill(false);
  const assignment = {};

  function backtrack(index, currentSum) {
    if (index === n) {
      return currentSum === 0;
    }
    if (currentSum + suffixMax[index] < 0 || currentSum + suffixMin[index] > 0) {
      return false;
    }

    const letter = uniqueLetters[index];
    const startDigit = noZero.has(letter) ? 1 : 0;
    for (let digit = startDigit; digit <= 9; digit++) {
      if (used[digit]) continue;
      used[digit] = true;
      assignment[letter] = digit;
      if (backtrack(index + 1, currentSum + digit * weight[letter])) {
        return true;
      }
      used[digit] = false;
    }
    return false;
  }

  if (backtrack(0, 0)) {
    return assignment;
  }
  throw new Error('No solution exists');
};
```