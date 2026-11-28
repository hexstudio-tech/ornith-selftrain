//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  const [leftPart, rightPart] = puzzle.split('=').map((s) => s.trim());
  const leftWords = leftPart.split('+').map((s) => s.trim());
  const words = [...leftWords, rightPart];

  const letters = new Set();
  const noZero = new Set();
  for (const word of words) {
    if (word.length > 1) noZero.add(word[0]);
    for (const char of word) letters.add(char);
  }
  const uniqueLetters = [...letters];
  const n = uniqueLetters.length;

  if (n > 10) throw new Error('No solution exists');

  // Precompute the numeric value (weight) each letter contributes.
  const weight = {};
  for (let i = 0; i < words.length; i++) {
    const word = words[i];
    const sign = i === words.length - 1 ? -1 : 1;
    const len = word.length;
    for (let j = 0; j < len; j++) {
      const char = word[j];
      const place = len - 1 - j;
      weight[char] = (weight[char] || 0) + sign * Math.pow(10, place);
    }
  }

  const used = new Array(10).fill(false);
  const assignment = {};

  function backtrack(index) {
    if (index === n) {
      let total = 0;
      for (const letter of uniqueLetters) {
        total += assignment[letter] * weight[letter];
      }
      return total === 0;
    }
    const letter = uniqueLetters[index];
    const startDigit = noZero.has(letter) ? 1 : 0;
    for (let digit = startDigit; digit <= 9; digit++) {
      if (used[digit]) continue;
      used[digit] = true;
      assignment[letter] = digit;
      if (backtrack(index + 1)) return true;
      used[digit] = false;
    }
    return false;
  }

  if (backtrack(0)) return assignment;
  throw new Error('No solution exists');
};
