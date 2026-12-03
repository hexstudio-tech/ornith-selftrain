//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) return undefined;

  // Collect the distinct letters used across all words
  const letters = [...new Set(words.join(''))];
  if (letters.length > 10) return undefined; // can't assign distinct digits

  // Leading digit of any multi-digit word may not be zero
  const leading = new Set();
  for (const w of words) {
    if (w.length > 1) leading.add(w[0]);
  }

  const digits = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
  const assignment = {};
  const used = new Set();
  const n = letters.length;

  function wordToNumber(word) {
    let num = 0;
    for (const c of word) {
      num = num * 10 + assignment[c];
    }
    return num;
  }

  function recurse(index) {
    if (index === n) {
      let sum = 0;
      for (let i = 0; i < words.length - 1; i++) {
        sum += wordToNumber(words[i]);
      }
      return sum === wordToNumber(words[words.length - 1]) ? { ...assignment } : null;
    }

    const letter = letters[index];
    for (const d of digits) {
      if (used.has(d)) continue;
      if (d === 0 && leading.has(letter)) continue; // prune leading-zero
      used.add(d);
      assignment[letter] = d;
      const result = recurse(index + 1);
      if (result) return result;
      used.delete(d);
    }
    return null;
  }

  return recurse(0);
};
