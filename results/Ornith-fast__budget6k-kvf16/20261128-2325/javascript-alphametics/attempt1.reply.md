Looking at this task, I need to implement an alphametics solver that finds digit assignments for letters such that the equation holds, with constraints that each letter maps to a unique digit and no leading zeros.

My approach:
1. Parse the equation into addends and result
2. Collect unique letters and identify leading (non-zero) letters
3. Use backtracking to try all valid digit assignments
4. Verify the sum matches

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (equation) => {
  // Parse the equation into left and right sides
  let left, right;
  if (equation.includes(' == ')) {
    [left, right] = equation.split(' == ');
  } else {
    [left, right] = equation.split(' = ');
  }

  const leftParts = left.split(' + ');
  const rightParts = right.split(' + ');
  const allWords = [...leftParts, ...rightParts];

  // Collect all unique letters
  const letters = new Set();
  for (const word of allWords) {
    for (const char of word) {
      if (char !== ' ') {
        letters.add(char);
      }
    }
  }

  const letterArray = Array.from(letters);

  // Letters that cannot be zero (leading digit of multi-digit words)
  const leadingLetters = new Set();
  for (const word of allWords) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  const assignment = {};
  const used = new Array(10).fill(false);

  // Convert a word to its numeric value using the current assignment
  const wordToNumber = (word) => {
    let num = 0;
    for (const char of word) {
      num = num * 10 + assignment[char];
    }
    return num;
  };

  // Backtracking search over all letter assignments
  const backtrack = (index) => {
    if (index === letterArray.length) {
      let sum = 0;
      for (const word of leftParts) {
        sum += wordToNumber(word);
      }
      let result = 0;
      for (const word of rightParts) {
        result += wordToNumber(word);
      }
      if (sum === result) {
        return { ...assignment };
      }
      return null;
    }

    const letter = letterArray[index];
    for (let d = 0; d < 10; d++) {
      if (used[d]) continue; // digit already taken
      if (d === 0 && leadingLetters.has(letter)) continue; // no leading zero

      used[d] = true;
      assignment[letter] = d;

      const found = backtrack(index + 1);
      if (found) return found;

      used[d] = false;
      delete assignment[letter];
    }
    return null;
  };

  return backtrack(0);
};
```