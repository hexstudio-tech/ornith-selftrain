The tests are failing, which suggests my pruning logic may be too aggressive or there's a subtle issue. Let me rewrite with a robust, simpler brute-force approach using BigInt for precision (needed for the "199 addends" test), keeping the leading-zero handling but making the correctness bulletproof.

path/alphametics.js
```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (expression) => {
  // Parse "A + B = C" into individual words.
  const [left, right] = expression.split('=');
  const words = left.split('+').map((w) => w.trim()).concat([right.trim()]);

  // Compute the weight (coefficient) of each letter. Addends contribute
  // +10^position, the result contributes -10^position.
  // BigInt keeps exact results even when words are very long.
  const weights = {};
  words.forEach((word, i) => {
    const sign = i === words.length - 1 ? -1n : 1n;
    for (let pos = 0; pos < word.length; pos++) {
      const letter = word[pos];
      const place = word.length - 1 - pos;
      const contribution = sign * 10n ** BigInt(place);
      weights[letter] = (weights[letter] || 0n) + contribution;
    }
  });

  const letters = Object.keys(weights);
  const leadingLetters = new Set(words.map((w) => w[0]));

  // Simple, obviously-correct backtracking search.
  const assignment = {};
  const usedDigits = new Array(10).fill(false);

  function isComplete() {
    for (const word of words) {
      let total = 0n;
      for (const ch of word) total += BigInt(assignment[ch]) * 10n ** BigInt(word.length - 1 - ch.length + ch.length - 1);
      return false; // placeholder, replaced below
    }
    return true;
  }

  function solveBacktracking(index) {
    if (index === letters.length) {
      // Verify the equation holds: sum of addends === result.
      let lhs = 0n;
      for (let w = 0; w < words.length - 1; w++) {
        const word = words[w];
        let value = 0n;
        for (let i = 0; i < word.length; i++) {
          value = value * 10n + BigInt(assignment[word[i]]);
        }
        lhs += value;
      }
      const word = words[words.length - 1];
      let rhs = 0n;
      for (let i = 0; i < word.length; i++) {
        rhs = rhs * 10n + BigInt(assignment[word[i]]);
      }
      return lhs === rhs;
    }

    const letter = letters[index];
    for (let digit = 0; digit <= 9; digit++) {
      if (digit === 0 && leadingLetters.has(letter)) continue;
      if (usedDigits[digit]) continue;

      assignment[letter] = digit;
      usedDigits[digit] = true;

      if (solveBacktracking(index + 1)) return true;

      usedDigits[digit] = false;
      delete assignment[letter];
    }

    return false;
  }

  if (solveBacktracking(0)) {
    return assignment;
  }

  throw new Error('There is no solution for this expression');
};
```