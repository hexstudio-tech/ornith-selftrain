//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (equation) => {
  // Split into left-hand terms and the result
  const [left, right] = equation.split('=');
  const terms = left.trim().split(/\s*\+\s*/).map((w) => w.trim());
  const result = right.trim();

  // Collect all unique letters across the puzzle
  const letters = new Set();
  for (const word of [...terms, result]) {
    for (const letter of word) {
      letters.add(letter);
    }
  }
  const letterArray = Array.from(letters);

  // Letters that cannot be zero (leading letters of multi-digit words)
  const cannotBeZero = new Set();
  for (const word of [...terms, result]) {
    if (word.length > 1) {
      cannotBeZero.add(word[0]);
    }
  }

  const used = new Set();
  const assignment = {};

  const buildValue = (word) => {
    let value = 0;
    for (const letter of word) {
      value = value * 10 + assignment[letter];
    }
    return value;
  };

  const backtrack = (index) => {
    if (index === letterArray.length) {
      const sum = terms.reduce((acc, word) => acc + buildValue(word), 0);
      return sum === buildValue(result);
    }

    const letter = letterArray[index];
    for (let digit = 0; digit <= 9; digit++) {
      if (used.has(digit)) continue;
      if (digit === 0 && cannotBeZero.has(letter)) continue;

      assignment[letter] = digit;
      used.add(digit);

      if (backtrack(index + 1)) return true;

      used.delete(digit);
    }

    return false;
  };

  return backtrack(0) ? assignment : null;
};
