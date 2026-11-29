Looking at this task, I need to implement an Alphametics solver. My approach:

1. Parse the equation to extract addends and result
2. Compute a numeric "weight" for each letter (place value in addends minus result) so the equation becomes `sum(weight × digit) == 0`
3. Use backtracking with digit assignment, enforcing distinct digits and no leading zeros
4. Add suffix-bound pruning for performance

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  // Extract every word (run of letters). This handles both "=" and "==".
  const words = puzzle.match(/[A-Za-z]+/g);
  if (!words || words.length < 2) {
    return undefined;
  }

  const terms = words.slice(0, -1);
  const result = words[words.length - 1];

  // Collect the unique letters in first-seen order.
  const letters = [];
  const seen = new Set();
  const addLetters = (word) => {
    for (const char of word) {
      if (!seen.has(char)) {
        seen.add(char);
        letters.push(char);
      }
    }
  };
  for (const term of terms) addLetters(term);
  addLetters(result);

  // More than 10 distinct letters can never be assigned distinct digits.
  if (letters.length > 10) {
    return undefined;
  }

  // Turn  sum(terms) == result  into  sum(weight[c] * digit[c]) == 0.
  const weight = Object.create(null);
  const addWord = (word, sign) => {
    for (let i = 0; i < word.length; i++) {
      const char = word[i];
      const place = 10 ** (word.length - 1 - i);
      weight[char] = (weight[char] || 0) + sign * place;
    }
  };
  for (const term of terms) addWord(term, 1);
  addWord(result, -1);

  // The leading letter of any multi-digit word may not be zero.
  const noZero = new Set();
  for (const word of terms.concat(result)) {
    if (word.length > 1) {
      noZero.add(word[0]);
    }
  }

  // For each suffix of letters compute the smallest/largest total those
  // letters could still contribute, so we can prune impossible branches.
  const n = letters.length;
  const suffixMin = new Array(n + 1).fill(0);
  const suffixMax = new Array(n + 1).fill(0);
  for (let i = n - 1; i >= 0; i--) {
    const w = weight[letters[i]];
    const low = noZero.has(letters[i]) ? 1 : 0;
    const high = 9;
    const min = w >= 0 ? w * low : w * high;
    const max = w >= 0 ? w * high : w * low;
    suffixMin[i] = suffixMin[i + 1] + min;
    suffixMax[i] = suffixMax[i + 1] + max;
  }

  const used = new Array(10).fill(false);
  const assignment = Object.create(null);
  let solution = null;

  const backtrack = (index, total) => {
    if (solution) return true;

    if (index === n) {
      if (total === 0) {
        solution = { ...assignment };
        return true;
      }
      return false;
    }

    // If zero is unreachable with the still-unassigned letters, stop early.
    if (total + suffixMin[index] > 0 || total + suffixMax[index] < 0) {
      return false;
    }

    const letter = letters[index];
    const w = weight[letter];
    const start = noZero.has(letter) ? 1 : 0;
    for (let digit = start; digit <= 9; digit++) {
      if (used[digit]) continue;
      used[digit] = true;
      assignment[letter] = digit;
      if (backtrack(index + 1, total + w * digit)) return true;
      used[digit] = false;
      delete assignment[letter];
    }
    return false;
  };

  backtrack(0, 0);
  return solution || undefined;
};
```