# Alphametics Solution

I'll implement a backtracking solver that tries digit assignments for each unique letter while respecting the constraints (unique digits, no leading zeros) and validates the arithmetic.

path/alphametics.js
```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  // Parse the equation into individual words (operands + result).
  const words = puzzle.split(/[\s+=]+/).filter((w) => w.length > 0);
  if (words.length === 0) return undefined;

  const operands = words.slice(0, -1);
  const result = words[words.length - 1];

  // Collect unique letters in order of first appearance.
  const letters = [];
  const seen = new Set();
  for (const word of words) {
    for (const ch of word) {
      if (!seen.has(ch)) {
        seen.add(ch);
        letters.push(ch);
      }
    }
  }

  // More than 10 unique letters cannot be mapped to distinct digits.
  if (letters.length > 10) return undefined;

  // Leading letters of any word cannot be zero.
  const leading = new Set();
  for (const word of words) {
    leading.add(word[0]);
  }

  const assignment = {};
  const used = new Array(10).fill(false);

  const wordToNumber = (word) => {
    let num = 0;
    for (const ch of word) {
      num = num * 10 + assignment[ch];
    }
    return num;
  };

  // Backtrack over letter assignments.
  const backtrack = (index) => {
    if (index === letters.length) {
      let sum = 0;
      for (const word of operands) {
        sum += wordToNumber(word);
      }
      return sum === wordToNumber(result);
    }

    const letter = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;

      assignment[letter] = d;
      used[d] = true;

      if (backtrack(index + 1)) return true;

      used[d] = false;
    }
    return false;
  };

  if (backtrack(0)) {
    const out = {};
    for (const letter of letters) {
      out[letter] = assignment[letter];
    }
    return out;
  }

  return undefined;
};
```