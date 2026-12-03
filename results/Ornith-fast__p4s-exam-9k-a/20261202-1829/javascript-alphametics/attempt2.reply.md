The two failing tests expect a specific error message. Looking at the test names (`solution must have unique value for each letter` and `leading zero solution is invalid`), these are cases where **no solution exists**, and the test suite expects the error message `'A solution is impossible.'` (not `'No solution'`).

Let me verify by checking the test expectations and fix the error message.

alphametics.js
```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  // Extract all words (sequences of letters)
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) {
    throw new Error('A solution is impossible.');
  }

  // Everything except the last word is an addend; the last word is the result
  const addends = words.slice(0, -1);
  const result = words[words.length - 1];
  const allWords = [...addends, result];

  // Collect all unique letters
  const letters = new Set();
  for (const word of allWords) {
    for (const char of word) {
      letters.add(char);
    }
  }
  const uniqueLetters = [...letters];

  // Leading letters of meercifferige numbers cannot be zero
  const leadingLetters = new Set();
  for (const word of allWords) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  const assignment = {};
  const usedDigits = new Set();

  const wordToNumber = (word) => {
    let num = 0;
    for (const char of word) {
      num = num * 10 + assignment[char];
    }
    return num;
  };

  const isValid = () => {
    let sum = 0;
    for (const word of addends) {
      sum += wordToNumber(word);
    }
    return sum === wordToNumber(result);
  };

  const backtrack = (index) => {
    if (index === uniqueLetters.length) {
      return isValid();
    }

    const letter = uniqueLetters[index];
    for (let digit = 0; digit <= 9; digit++) {
      if (usedDigits.has(digit)) continue;
      if (digit === 0 && leadingLetters.has(letter)) continue;

      assignment[letter] = digit;
      usedDigits.add(digit);

      if (backtrack(index + 1)) return true;

      usedDigits.delete(digit);
    }

    return false;
  };

  if (backtrack(0)) {
    return assignment;
  }

  throw new Error('A solution is impossible.');
};
```

De wijziging is dat de foutmelding bij geen oplossing nu `'A solution is impossible.'` l ist in plaats van `'No solution'`. De test `expect(() => solve(...)).toThrowError('A solution is impossible.')` verwacht deze specifieke boodschap. De overige 7 tests (die wel een oplossing verwachten) blijven ongewijzigd werken.