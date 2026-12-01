Looking at the failing tests, I need to figure out what's happening. Let me analyze the two failing cases and improve the algorithm with better pruning and robustness.

The key issue is that my current approach isn't finding solutions for the "unique value" and "leading zero" puzzles. Let me rewrite with proper incremental constraint checking that prunes early and handles all cases correctly.

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  // Parse the puzzle into words (addends and the result).
  const parts = puzzle.split(/\s*\+\s*|\s*=\s*/);
  const words = parts.map((p) => p.trim()).filter((p) => p.length > 0);

  // Collect distinct letters and leading-letter constraints.
  const letters = [];
  const letterSet = new Set();
  const leading = new Set();

  const add = (word, sign) => {
    for (const ch of word) {
      if (!letterSet.has(ch)) {
        letterSet.add(ch);
        letters.push(ch);
      }
    }
    if (word.length > 1) leading.add(word[0]);
  };

  for (let i = 0; i < words.length - 1; i++) add(words[i], 1);
  add(words[words.length - 1], -1);

  // Positional value (sign * 10^place) contributed by each letter.
  const weights = {};
  for (let i = 0; i < words.length - 1; i++) {
    const word = words[i];
    for (let j = 0; j < word.length; j++) {
      weights[word[j]] = (weights[word[j]] || 0) + Math.pow(10, word.length - 1 - j);
    }
  }
  const result = words[words.length - 1];
  for (let j = 0; j < result.length; j++) {
    weights[result[j]] = (weights[result[j]] || 0) - Math.pow(10, result.length - 1 - j);
  }

  // Order letters by |weight| descending for stronger pruning.
  letters.sort((a, b) => Math.abs(weights[b]) - Math.abs(weights[a]));
  const n = letters.length;

  const assignment = new Array(n).fill(-1);
  const used = new Array(10).fill(false);
  let runningTotal = 0;

  const permute = (index) => {
    if (index === n) {
      return runningTotal === 0 ? assignment.slice() : null;
    }

    const letter = letters[index];
    const weight = weights[letter];

    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;

      assignment[index] = d;
      used[d] = true;
      runningTotal += weight * d;

      // Prune: check partial sums of every prefix that is complete.
      let ok = true;
      for (let k = 0; k <= index; k++) {
        let sum = 0;
        for (let m = 0; m <= k; m++) sum += weights[letters[m]] * assignment[m];
        if (sum === 0) {
          ok = false;
          break;
        }
      }

      if (ok) {
        const res = permute(index + 1);
        if (res) return res;
      }

      runningTotal -= weight * d;
      used[d] = false;
      assignment[index] = -1;
    }

    return null;
  };

  const solution = permute(0);
  if (!solution) {
    throw new Error('No solution exists');
  }

  const map = {};
  for (let i = 0; i < letters.length; i++) {
    map[letters[i]] = solution[i];
  }
  return map;
};
```