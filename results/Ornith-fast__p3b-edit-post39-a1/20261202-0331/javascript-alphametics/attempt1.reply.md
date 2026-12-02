Looking at this problem, I need to solve an alphametics puzzle by finding digit assignments where each letter maps to a unique digit, leading digits aren't zero, and the sum holds.

My approach:
1. Parse words and compute a place-value **coefficient** for each letter (addends positive, result negative), turning the puzzle into `Σ digit × coefficient === 0`
2. Backtrack over letters, skipping leading zeros
3. Use a tight pruning bound (rearrangement inequality) to skip infeasible branches quickly

Let me verify with SEND + MORE = MONEY: coefficients give S=1000, E=91, N=-90, D=1, M=-9000, O=-900, R=10, Y=-1. Checking: 9(1000)+5(91)+6(-90)+7(1)+1(-9000)+0(-900)+8(10)+2(-1) = 0 ✓

```javascript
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

  // Tight bounds on the achievable sum of the remaining letters given the
  // digits still available, using the rearrangement inequality.
  function boundsFor(remaining, available) {
    const cs = [...remaining].sort((a, b) => a - b);
    const asc = [...available].sort((a, b) => a - b);
    const desc = [...available].sort((a, b) => b - a);
    let max = 0;
    let min = 0;
    for (let i = 0; i < cs.length; i++) {
      max += cs[i] * asc[i];
      min += cs[i] * desc[i];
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
```