# Solution

I'll implement an alphametics solver using backtracking with a weighted-sum approach and pruning for efficiency.

The key insight: instead of converting each word to a number and checking the sum, I assign each letter a **positional weight** (positive for operands, negative for the result). A valid assignment makes the total weighted sum equal to zero. I process letters with the largest weights first and prune branches that can no longer reach zero.

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    throw new Error('Invalid puzzle');
  }

  // Parse the puzzle: "A + B = C"
  const parts = puzzle.split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid puzzle format');
  }

  const [left, right] = parts.map(part => part.trim());
  const words = left
    .split('+')
    .map(word => word.trim())
    .filter(word => word.length > 0);
  words.push(right);

  // Compute positional weight for each letter.
  // Operands contribute positively, the result negatively, so a valid
  // assignment makes the total weighted sum equal to zero.
  const letterWeights = new Map();
  const addWord = (word, sign) => {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const char = word[i];
      const place = len - i - 1; // 0 = rightmost (units) digit
      const weight = sign * Math.pow(10, place);
      letterWeights.set(char, (letterWeights.get(char) || 0) + weight);
    }
  };

  for (let i = 0; i < words.length - 1; i++) {
    addWord(words[i], 1);
  }
  addWord(words[words.length - 1], -1);

  // Order letters by the magnitude of their weight (largest first) so that
  // the backtracking can prune branches as early as possible.
  const ordered = Array.from(letterWeights.entries())
    .map(([letter, weight]) => ({ letter, weight }))
    .sort((a, b) => Math.abs(b.weight) - Math.abs(a.weight));

  const letterArray = ordered.map(p => p.letter);
  const weights = ordered.map(p => p.weight);

  if (letterArray.length > 10) {
    throw new Error('Too many unique letters to assign digits');
  }

  // The leading letter of any multi-digit number may not be zero.
  const leadingLetters = new Set();
  for (const word of words) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  // Precompute the maximum absolute contribution of the remaining letters so
  // we can prune branches whose partial sum can no longer reach zero.
  const suffixMaxAbs = new Array(weights.length + 1).fill(0);
  for (let i = weights.length - 1; i >= 0; i--) {
    suffixMaxAbs[i] = suffixMaxAbs[i + 1] + Math.abs(weights[i]);
  }

  const used = new Array(10).fill(false);
  const assignment = {};

  const backtrack = (index, partialSum) => {
    if (index === letterArray.length) {
      if (partialSum === 0) {
        return { ...assignment };
      }
      return null;
    }

    // Prune: even assigning the largest remaining digits cannot fix the sum.
    if (Math.abs(partialSum) > suffixMaxAbs[index] * 9) {
      return null;
    }

    const letter = letterArray[index];
    const weight = weights[index];

    for (let digit = 0; digit <= 9; digit++) {
      if (used[digit]) continue;
      if (digit === 0 && leadingLetters.has(letter)) continue;

      used[digit] = true;
      assignment[letter] = digit;

      const result = backtrack(index + 1, partialSum + digit * weight);
      if (result) return result;

      used[digit] = false;
      delete assignment[letter];
    }

    return null;
  };

  const solution = backtrack(0, 0);

  if (!solution) {
    throw new Error('No solution exists');
  }

  return solution;
};
```

**How it works:**

1. **Parse** the puzzle into operand words and the result word.
2. **Weight each letter** by its column position — each occurrence adds `±10^position` (positive for addends, negative for the sum). A correct assignment yields a total of `0`.
3. **Sort letters** by weight magnitude so the most constrained digits are placed first, enabling aggressive pruning.
4. **Backtrack**, assigning distinct digits while forbidding `0` for leading letters, pruning any branch where the partial sum can't be driven back to zero.
5. **Return** the `{ letter: digit }` map, or throw if no solution exists.