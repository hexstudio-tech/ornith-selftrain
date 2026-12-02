Looking at this task, I need to implement an alphametics solver that:
1. Parses the puzzle into addends and a result
2. Extracts unique letters
3. Tries digit assignments (permutations) ensuring unique digits and no leading zeros
4. Returns the solution mapping or `null`

Here's my implementation:

path/alphametics.js
```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  if (!puzzle) return null;

  // Split equation into left (addends) and right (result) sides
  const parts = String(puzzle).split('=');
  if (parts.length !== 2) return null;

  const leftWords = parts[0].match(/[A-Za-z]+/g) || [];
  const rightWords = parts[1].match(/[A-Za-z]+/g) || [];

  if (leftWords.length === 0 || rightWords.length === 0) return null;

  // The last word on the right is the sum
  const resultWord = rightWords[rightWords.length - 1];

  // Collect all unique letters
  const letterSet = new Set();
  for (const word of [...leftWords, resultWord]) {
    for (const char of word) {
      letterSet.add(char);
    }
  }
  const allLetters = [...letterSet];

  // More than 10 unique letters can't be mapped to distinct digits
  if (allLetters.length > 10) return null;

  // Leading digits of multi-digit numbers cannot be zero
  const leadingLetters = new Set();
  for (const word of [...leftWords, resultWord]) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  const toNumber = (word, mapping) => {
    let num = 0;
    for (const char of word) {
      num = num * 10 + mapping[char];
    }
    return num;
  };

  const assignment = {};

  // Backtracking over digit assignments
  const permute = (index, used) => {
    if (index === allLetters.length) {
      let sum = 0;
      for (const word of leftWords) {
        sum += toNumber(word, assignment);
      }
      return sum === toNumber(resultWord, assignment);
    }

    const letter = allLetters[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leadingLetters.has(letter)) continue;

      assignment[letter] = d;
      used[d] = true;

      if (permute(index + 1, used)) return true;

      delete assignment[letter];
      used[d] = false;
    }
    return false;
  };

  const used = new Array(10).fill(false);
  if (permute(0, used)) {
    return assignment;
  }
  return null;
};
```