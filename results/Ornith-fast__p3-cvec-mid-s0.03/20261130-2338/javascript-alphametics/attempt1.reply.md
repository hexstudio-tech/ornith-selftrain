Looking at this problem, I need to:
1. Parse the puzzle into addends and a result
2. Compute a coefficient for each letter based on its positional value (positive for addends, negative for result)
3. Search for a digit assignment making the weighted sum zero, respecting leading-zero constraints

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  // Parse the puzzle into words (addends and the result).
  const parts = puzzle.split(/\s*\+\s*|\s*=\s*/);
  const words = parts.map((p) => p.trim()).filter((p) => p.length > 0);

  // Build a coefficient for each letter:
  //   addends contribute +10^(position from right),
  //   the result contributes -10^(position from right).
  // The equation A + B + ... = C becomes: sum(coeff[letter] * digit[letter]) === 0.
  const coefficients = {};
  const leadingLetters = new Set();

  for (let i = 0; i < words.length; i++) {
    const word = words[i];
    if (word.length > 1) leadingLetters.add(word[0]);
    const sign = i < words.length - 1 ? 1 : -1;
    for (let j = 0; j < word.length; j++) {
      const char = word[j];
      const place = Math.pow(10, word.length - 1 - j);
      coefficients[char] = (coefficients[char] || 0) + sign * place;
    }
  }

  // Order letters by descending absolute coefficient for faster pruning.
  const letters = Object.keys(coefficients).sort(
    (a, b) => Math.abs(coefficients[b]) - Math.abs(coefficients[a]),
  );
  const n = letters.length;

  const assignment = {};
  const used = new Array(10).fill(false);

  function permute(index) {
    if (index === n) {
      let total = 0;
      for (const letter of letters) {
        total += coefficients[letter] * assignment[letter];
      }
      return total === 0 ? { ...assignment } : null;
    }

    const letter = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leadingLetters.has(letter)) continue;

      assignment[letter] = d;
      used[d] = true;

      const result = permute(index + 1);
      if (result) return result;

      used[d] = false;
      delete assignment[letter];
    }

    return null;
  }

  const result = permute(0);
  if (!result) {
    throw new Error('No solution exists');
  }
  return result;
};
```