```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (input) => {
  if (!input) {
    throw new Error('Cannot solve empty input');
  }

  // Extract all words (sequences of uppercase letters)
  const match = input.match(/[A-Z]+/g);
  if (!match || match.length < 3) {
    throw new Error('Invalid input');
  }

  const words = match.slice(0, -1);
  const resultWord = match[match.length - 1];

  // Collect all unique letters
  const letters = new Set();
  for (const word of [resultWord, ...words]) {
    for (const char of word) {
      letters.add(char);
    }
  }

  const letterArray = Array.from(letters);

  if (letterArray.length > 10) {
    throw new Error('Too many unique letters to assign digits');
  }

  // Letters that cannot be zero (leading letters of multi-digit words)
  const noZero = new Set();
  for (const word of [resultWord, ...words]) {
    if (word.length > 1) {
      noZero.add(word[0]);
    }
  }

  let solution = null;

  const assignment = new Map();
  const used = new Set();

  function backtrack(index) {
    if (index === letterArray.length) {
      // Compute the numeric values and check the sum
      let sum = 0;
      for (const word of words) {
        sum += Number(Array.from(word).map((c) => assignment.get(c)).join(''));
      }
      const resultNum = Number(
        Array.from(resultWord).map((c) => assignment.get(c)).join('')
      );

      if (sum === resultNum) {
        solution = {};
        for (const [k, v] of assignment) {
          solution[k] = v;
        }
        return true;
      }
      return false;
    }

    const letter = letterArray[index];
    for (let d = 0; d <= 9; d++) {
      if (used.has(d)) continue;
      if (d === 0 && noZero.has(letter)) continue;
      assignment.set(letter, d);
      used.add(d);
      if (backtrack(index + 1)) return true;
      used.delete(d);
      assignment.delete(letter);
    }
    return false;
  }

  if (!backtrack(0)) {
    throw new Error('No solution found');
  }

  return solution;
};
```