//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Za-z]+/g);
  if (!words || words.length < 2) {
    return null;
  }

  const addends = words.slice(0, -1);
  const result = words[words.length - 1];

  const letterSet = new Set();
  for (const word of words) {
    for (const ch of word) {
      letterSet.add(ch);
    }
  }
  let letters = Array.from(letterSet);
  if (letters.length > 10) {
    return null;
  }

  // An equation `addend1 + addend2 + ... = result` is equivalent to
  // `sum(digit[c] * coeff[c]) === 0`, where each letter's coefficient is its
  // place value in the addends (positive) minus its place value in the result.
  const coeff = {};
  for (const word of addends) {
    for (let i = 0; i < word.length; i++) {
      const ch = word[i];
      coeff[ch] = (coeff[ch] || 0) + Math.pow(10, word.length - 1 - i);
    }
  }
  for (let i = 0; i < result.length; i++) {
    const ch = result[i];
    coeff[ch] = (coeff[ch] || 0) - Math.pow(10, result.length - 1 - i);
  }

  const leading = new Set();
  for (const word of words) {
    leading.add(word[0]);
  }

  // Assign the most significant letters first for stronger pruning.
  letters.sort((a, b) => Math.abs(coeff[b]) - Math.abs(coeff[a]));

  const n = letters.length;
  const assignment = new Array(n).fill(-1);
  const used = new Array(10).fill(false);

  // Compute tight bounds on the achievable sum of the remaining letters given
  // the digits still available. When fewer letters than digits remain we must
  // choose the best subset: positive coefficients should pair with the largest
  // digits and negative coefficients with the smallest ones (rearrangement
  // inequality).
  function boundsFor(remaining, available) {
    const cs = [...remaining].sort((a, b) => a - b);
    const avail = [...available].sort((a, b) => a - b);

    // Maximum: largest coefficients with largest digits, smallest coefficients
    // with smallest digits.
    let max = 0;
    let pi = avail.length - 1; // points to the largest available digit
    for (let i = cs.length - 1; i >= 0; i--) {
      max += cs[i] * avail[pi];
      pi--;
    }

    // Minimum: smallest coefficients with smallest digits, largest coefficients
    // with largest digits.
    let min = 0;
    let pj = 0; // points to the smallest available digit
    for (let i = 0; i < cs.length; i++) {
      min += cs[i] * avail[pj];
      pj++;
    }

    return [max, min];
  }

  function backtrack(index, currentSum) {
    if (index === n) {
      return currentSum === 0;
    }

    const remaining = letters.slice(index).map((ch) => coeff[ch]);
    const available = [];
    for (let d = 0; d <= 9; d++) {
      if (!used[d]) available.push(d);
    }
    const [maxR, minR] = boundsFor(remaining, available);
    if (currentSum + minR > 0 || currentSum + maxR < 0) {
      return false;
    }

    const ch = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (d === 0 && leading.has(ch)) continue;
      if (used[d]) continue;
      assignment[index] = d;
      used[d] = true;
      if (backtrack(index + 1, currentSum + d * coeff[ch])) {
        return true;
      }
      used[d] = false;
    }
    return false;
  }

  if (backtrack(0, 0)) {
    const solution = {};
    for (let i = 0; i < n; i++) {
      solution[letters[i]] = assignment[i];
    }
    return solution;
  }

  return null;
};
