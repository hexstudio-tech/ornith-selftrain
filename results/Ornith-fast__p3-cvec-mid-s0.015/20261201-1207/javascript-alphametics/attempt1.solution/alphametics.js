//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) return undefined;

  // Compute the place-value weight of each letter.
  // Addend letters add, result letters subtract, so a valid solution
  // makes the total weighted sum equal to zero.
  const weights = {};
  const addends = words.slice(0, -1);
  for (const word of addends) {
    for (let i = 0; i < word.length; i++) {
      const ch = word[i];
      const place = word.length - 1 - i;
      weights[ch] = (weights[ch] || 0) + Math.pow(10, place);
    }
  }
  const result = words[words.length - 1];
  for (let i = 0; i < result.length; i++) {
    const ch = result[i];
    const place = result.length - 1 - i;
    weights[ch] = (weights[ch] || 0) - Math.pow(10, place);
  }

  const letters = Object.keys(weights);
  const leading = new Set(words.map((w) => w[0]));
  const n = letters.length;

  const used = new Array(10).fill(false);
  const assignment = {};

  function backtrack(index, currentSum) {
    if (index === n) {
      return currentSum === 0 ? { ...assignment } : null;
    }

    const letter = letters[index];
    const weight = weights[letter];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;
      used[d] = true;
      assignment[letter] = d;
      const solution = backtrack(index + 1, currentSum + d * weight);
      if (solution) return solution;
      used[d] = false;
      delete assignment[letter];
    }
    return null;
  }

  return backtrack(0, 0);
};
