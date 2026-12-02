//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  if (!puzzle) return null;

  const str = String(puzzle);

  // Split on the last '=' so we tolerate formats like "A + B = C"
  const eqIndex = str.lastIndexOf('=');
  if (eqIndex === -1) return null;

  const leftPart = str.slice(0, eqIndex);
  const rightPart = str.slice(eqIndex + 1);

  const leftWords = leftPart.match(/[A-Za-z]+/g) || [];
  const rightWords = rightPart.match(/[A-Za-z]+/g) || [];

  if (leftWords.length === 0 || rightWords.length === 0) return null;

  // The last word on the right side is the sum (result)
  const resultWord = rightWords[rightWords.length - 1];

  const words = [...leftWords, resultWord];

  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const char of word) letters.add(char);
  }
  const letterList = [...letters];

  // More than 10 unique letters => impossible
  if (letterList.length > 10) return null;

  // Leading letters of multi-digit words cannot be zero
  const leading = new Set();
  for (const word of words) {
    if (word.length > 1) leading.add(word[0]);
  }

  // Build place-value coefficients for each letter:
  //   sum(left) - result == 0
  const coeff = {};
  const addCoeff = (word, sign) => {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const digitPlace = len - 1 - i; // position from the right
      const value = Math.pow(10, digitPlace) * sign;
      const ch = word[i];
      coeff[ch] = (coeff[ch] || 0) + value;
    }
  };
  for (const word of leftWords) addCoeff(word, 1);
  addCoeff(resultWord, -1);

  const assignment = {};
  const used = new Array(10).fill(false);

  // Order letters to prune early: put leading letters first,
  // and process most significant columns first.
  const order = letterList.slice().sort((a, b) => {
    if (leading.has(a) !== leading.has(b)) {
      return leading.has(a) ? -1 : 1;
    }
    return 0;
  });

  const check = (index) => {
    if (index === order.length) {
      let total = 0;
      for (const ch of order) total += coeff[ch] * assignment[ch];
      return total === 0;
    }

    const ch = order[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(ch)) continue;

      assignment[ch] = d;
      used[d] = true;

      if (check(index + 1)) return true;

      delete assignment[ch];
      used[d] = false;
    }
    return false;
  };

  if (check(0)) return assignment;
  return null;
};
