The task is to solve an alphametics puzzle. I need to implement the `solve` function in `alphametics.js`.

Let me think about the algorithm:

1. Parse the puzzle into words and the result.
2. Extract all unique letters.
3. Assign digits to letters such that:
   - Each letter gets a different digit.
   - Leading digits are not zero.
   - The sum is valid.

Let me write an efficient solution.

The input format is typically a string like `"SEND + MORE = MONEY"`.

Let me think about the structure:
- Split by `=` to get the left side and right side.
- Split the left side by `+` to get the addends.
- Trim whitespace.

Then I need to:
- Get all unique letters.
- Get the set of letters that can't be zero (first letters of each word).

For efficiency, I'll use backtracking.

Let me write the code:

```javascript
export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    return null;
  }

  // Parse the puzzle
  const [left, right] = puzzle.split('=');
  const addends = left.split('+').map(w => w.trim()).filter(w => w.length > 0);
  const result = right.trim();

  const words = [...addends, result];

  // Get unique letters
  const letters = new Set();
  for (const word of words) {
    for (const ch of word) {
      if (/[A-Z]/.test(ch)) {
        letters.add(ch);
      }
    }
  }

  // Letters that can't be zero (first letter of each word)
  const nonZero = new Set();
  for (const word of words) {
    nonZero.add(word[0]);
  }

  const lettersArray = Array.from(letters);

  // Check feasibility: if more than 10 unique letters, impossible
  if (lettersArray.length > 10) {
    return null;
  }

  // Backtracking solution
  const mapping = {};
  const used = new Set();

  // Precompute for efficiency
  // For each letter, compute its coefficient (power of 10 position)
  // Actually, let's just do straightforward backtracking

  // Sort letters by frequency (most frequent first) for efficiency
  // But simpler approach: backtracking over letter assignments

  function isAssignmentValid() {
    // Check the sum
    let sum = 0;
    for (const word of addends) {
      let num = 0;
      for (const ch of word) {
        num = num * 10 + mapping[ch];
      }
      sum += num;
    }
    let resultNum = 0;
    for (const ch of result) {
      resultNum = resultNum * 10 + mapping[ch];
    }
    return sum === resultNum;
  }

  // Backtracking
  function backtrack(index) {
    if (index === lettersArray.length) {
      // Check validity
      if (isAssignmentValid()) {
        return { ...mapping };
      }
      return null;
    }

    const letter = lettersArray[index];
    for (let digit = 0; digit <= 9; digit++) {
      if (digit === 0 && nonZero.has(letter)) {
        continue;
      }
      if (used.has(digit)) {
        continue;
      }
      mapping[letter] = digit;
      used.add(digit);
      const result = backtrack(index + 1);
      if (result) {
        return result;
      }
      used.delete(digit);
      delete mapping[letter];
    }
    return null;
  }

  return backtrack(0);
};
```

Wait, the straightforward backtracking might be too slow for some puzzles. Let me think about optimizing.

A better approach is to compute the coefficients of each letter and check incrementally. But let me first consider whether the simple approach works.

For `SEND + MORE = MONEY`, there are 10 unique letters (S, E, N, D, M, O, R, Y). That's exactly 10 digits, so the backtracking will explore permutations.

Actually, with 10 letters and 10 digits, the number of permutations is 10! = 3,628,800. But with pruning (leading non-zero), it's less. The simple backtracking might be okay but could be slow.

Let me optimize by computing coefficients.

Each letter contributes `digit * coefficient` to the sum. The coefficient is the sum of powers of 10 for positive words (addends) and negative for the result.

For `SEND + MORE = MONEY`:
- S: 1000 (from SEND) → coeff 1000
- E: 100 (SEND) + 1 (MORE) - 10 (MONEY) = 100 + 1 - 10 = 91
- N: 10 (SEND) - 100 (MONEY) = -90
- D: 1 (SEND) → 1
- M: 1000 (MORE) - 10000 (MONEY) = -9000
- O: 100 (MORE) - 1000 (MONEY) = -900
- R: 10 (MORE) → 10
- E: already counted
- Y: -1 (MONEY)

So the equation is:
1000*S + 91*E - 90*N + 1*D - 9000*M - 900*O + 10*R - 1*Y = 0

This is a linear equation. We can backtrack over the letters and check if the partial sum can reach 0.

Let me implement this optimization.

```javascript
export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    return null;
  }

  // Parse the puzzle
  const [left, right] = puzzle.split('=');
  const addends = left.split('+').map(w => w.trim()).filter(w => w.length > 0);
  const result = right.trim();

  const words = [...addends, result];

  // Get unique letters
  const letters = new Set();
  for (const word of words) {
    for (const ch of word) {
      if (/[A-Za-z]/.test(ch)) {
        letters.add(ch);
      }
    }
  }

  // Letters that can't be zero (first letter of each word)
  const nonZero = new Set();
  for (const word of words) {
    nonZero.add(word[0]);
  }

  const lettersArray = Array.from(letters);

  // Check feasibility
  if (lettersArray.length > 10) {
    return null;
  }

  // Compute coefficients
  const coeff = {};
  const computeCoeff = (word, sign) => {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const ch = word[i];
      const power = len - 1 - i;
      const factor = Math.pow(10, power);
      coeff[ch] = (coeff[ch] || 0) + sign * factor;
    }
  };

  for (const word of addends) {
    computeCoeff(word, 1);
  }
  computeCoeff(result, -1);

  const mapping = {};
  const used = new Set();

  function backtrack(index, currentSum) {
    if (index === lettersArray.length) {
      if (currentSum === 0) {
        return { ...mapping };
      }
      return null;
    }

    const letter = lettersArray[index];
    const c = coeff[letter];
    for (let digit = 0; digit <= 9; digit++) {
      if (digit === 0 && nonZero.has(letter)) {
        continue;
      }
      if (used.has(digit)) {
        continue;
      }
      mapping[letter] = digit;
      used.add(digit);
      const result = backtrack(index + 1, currentSum + digit * c);
      if (result) {
        return result;
      }
      used.delete(digit);
      delete mapping[letter];
    }
    return null;
  }

  return backtrack(0, 0);
};
```

This is better. But I can add more pruning. Let me think about the pruning condition.

At each step, I have remaining letters with coefficients. The minimum and maximum possible contribution from remaining letters can be computed to prune.

Actually, let me sort letters by absolute coefficient descending so that the most significant letters are assigned first, which helps pruning.

Let me add a more sophisticated pruning:

```javascript
function backtrack(index, currentSum) {
  if (index === lettersArray.length) {
    return currentSum === 0 ? { ...mapping } : null;
  }

  const letter = lettersArray[index];
  const c = coeff[letter];

  // Pruning: check if it's possible to reach 0 with remaining letters
  // Compute min and max possible for remaining
  ...
}
```

Actually, let me keep it reasonably efficient but not overly complex. The coefficient approach with sorting should be fast enough.

Let me add pruning based on remaining coefficients. I'll precompute the remaining min/max.

Actually, a simpler effective pruning: after assigning all letters, check if sum is 0. With coefficient approach and good ordering, this should be fast.

Let me think about the pruning more carefully. 

For the remaining letters (from index to end), each can take a digit 0-9 not yet used. The max contribution is sum of positive coefficients * 9 (using largest available digits), and min is sum of negative coefficients * 0... hmm, this is getting complex because digits must be distinct.

Let me do a simpler bound: for remaining letters, the maximum absolute contribution is sum(|coeff|) * 9. If |currentSum| > sum of remaining |coeff| * 9, prune. But this is loose.

Actually, let me just use the coefficient approach with sorting and see. For the test cases, it should be fast enough.

Let me refine:

```javascript
export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    return null;
  }

  const [left, right] = puzzle.split('=');
  const addends = left.split('+').map(w => w.trim()).filter(w => w.length > 0);
  const result = right.trim();

  const words = [...addends, result];

  const letters = new Set();
  const nonZero = new Set();
  for (const word of words) {
    nonZero.add(word[0]);
    for (const ch of word) {
      letters.add(ch);
    }
  }

  const lettersArray = Array.from(letters);

  if (lettersArray.length > 10) {
    return null;
  }

  const coeff = {};
  const computeCoeff = (word, sign) => {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const ch = word[i];
      const factor = Math.pow(10, len - 1 - i);
      coeff[ch] = (coeff[ch] || 0) + sign * factor;
    }
  };

  for (const word of addends) {
    computeCoeff(word, 1);
  }
  computeCoeff(result, -1);

  // Sort letters by absolute coefficient descending
  lettersArray.sort((a, b) => Math.abs(coeff[b]) - Math.abs(coeff[a]));

  const mapping = {};
  const used = new Array(10).fill(false);

  // Precompute suffix sums of |coeff| for pruning
  const n = lettersArray.length;
  const suffixAbs = new Array(n + 1).fill(0);
  for (let i = n - 1; i >= 0; i--) {
    suffixAbs[i] = suffixAbs[i + 1] + Math.abs(coeff[lettersArray[i]]);
  }

  function backtrack(index, currentSum) {
    if (index === n) {
      return currentSum === 0 ? { ...mapping } : null;
    }

    // Pruning
    if (Math.abs(currentSum) > suffixAbs[index]) {
      return null;
    }

    const letter = lettersArray[index];
    const c = coeff[letter];

    for (let digit = 0; digit <= 9; digit++) {
      if (digit === 0 && nonZero.has(letter)) {
        continue;
      }
      if (used[digit]) {
        continue;
      }
      mapping[letter] = digit;
      used[digit] = true;
      const result = backtrack(index + 1, currentSum + digit * c);
      if (result) {
        return result;
      }
      used[digit] = false;
      delete mapping[letter];
    }
    return null;
  }

  return backtrack(0, 0);
};
```

This should be efficient enough.

Wait, I need to double check the pruning. `suffixAbs[index]` is the sum of absolute coefficients of letters from index to end. The maximum change in currentSum achievable is when each remaining letter takes the extreme value. Since |digit * c| <= 9 * |c|, the max total change is 9 * sum(|c|). So the pruning condition should be `Math.abs(currentSum) > 9 * suffixAbs[index]`.

Let me fix that:

```javascript
if (Math.abs(currentSum) > 9 * suffixAbs[index]) {
  return null;
}
```

Hmm, but actually the pruning with `9 * suffixAbs` is looser. Let me think again.

currentSum + sum(remaining digit_i * c_i) = 0
sum(remaining digit_i * c_i) = -currentSum

The maximum absolute value of sum(remaining digit_i * c_i) is at most sum(9 * |c_i|) = 9 * suffixAbs[index].

So if |currentSum| > 9 * suffixAbs[index], no solution. Correct.

Let me use this.

Actually, I realize I should double-check the input format handling. The puzzle could have various formats. Let me handle whitespace properly.

Let me also consider: what if the puzzle has no solution? Return null.

Let me also think about whether the function should return an object mapping letters to digits. Based on the example, yes.

Let me test with SEND + MORE = MONEY:
Expected: {S:9, E:5, N:6, D:7, M:1, O:0, R:8, Y:2}

Let me verify my coefficient computation:
- SEND: S=1000, E=100, N=10, D=1
- MORE: M=1000, O=100, R=10, E=1
- MONEY: M=-10000, O=-1000, N=-100, E=-10, Y=-1

Coeffs:
- S: 1000
- E: 100 + 1 - 10 = 91
- N: 10 - 100 = -90
- D: 1
- M: 1000 - 10000 = -9000
- O: 100 - 1000 = -900
- R: 10
- Y: -1

Equation: 1000*S + 91*E - 90*N + 1*D - 9000*M - 900*O + 10*R - 1*Y = 0

With S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2:
1000*9 = 9000
91*5 = 455
-90*6 = -540
1*7 = 7
-9000*1 = -9000
-900*0 = 0
10*8 = 80
-1*2 = -2

Sum: 9000 + 455 - 540 + 7 - 9000 + 0 + 80 - 2 = 
9000 - 9000 = 0
455 - 540 = -85
-85 + 7 = -78
-78 + 80 = 2
2 - 2 = 0 ✓

The solution works.

Now let me finalize the code. I'll also handle edge cases like empty input.

Let me also make sure the regex for letters handles only uppercase letters. Some puzzles might have lowercase, but typically uppercase. Let me use `/[A-Za-z]/`.

Actually, let me reconsider - the test might use only uppercase. But being safe with both is fine.

Let me write the final version.

Actually, I want to reconsider the pruning bound. Let me use a tighter bound. Actually the loose bound `9 * suffixAbs` is fine for correctness; it just might not prune as aggressively. For the test cases, it should be fast enough.

Let me also consider sorting by absolute coefficient to get the most constrained (highest coefficient) letters first. This helps the pruning kick in earlier.

Let me finalize.

One more consideration: the function should probably return the mapping object. Let me make sure I return `{ ...mapping }` which is a copy.

Let me write the final code.

Actually, I realize there might be an issue with how I filter empty strings. If the puzzle is like "A + B = C", splitting "+" gives ["A", " B"], trimming gives ["A", "B"]. Good.

Let me also handle the case where there might be extra whitespace around the whole string.

Final code:

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    return null;
  }

  // Parse the puzzle into addends and result.
  const eqParts = puzzle.split('=');
  if (eqParts.length !== 2) {
    return null;
  }

  const addends = eqParts[0]
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);

  const result = eqParts[1].trim();

  if (addends.length === 0 || result.length === 0) {
    return null;
  }

  const words = [...addends, result];

  // Collect unique letters and letters that cannot be zero (leading letters).
  const letters = new Set();
  const nonZero = new Set();
  for (const word of words) {
    nonZero.add(word[0]);
    for (const ch of word) {
      letters.add(ch);
    }
  }

  if (letters.size > 10) {
    return null; // More than 10 distinct letters => impossible.
  }

  // Compute the coefficient (weighted place value) of each letter.
  const coeff = Object.create(null);
  const addCoeff = (word, sign) => {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const ch = word[i];
      const factor = Math.pow(10, len - 1 - i);
      coeff[ch] = (coeff[ch] || 0) + sign * factor;
    }
  };

  for (const word of addends) {
    addCoeff(word, 1);
  }
  addCoeff(result, -1);

  // Order letters by the magnitude of their coefficient (descending)
  // so that the most influential letters are assigned first (better pruning).
  const lettersArray = Object.keys(coeff).sort(
    (a, b) => Math.abs(coeff[b]) - Math.abs(coeff[a])
  );

  const n = lettersArray.length;
  const used = new Array(10).fill(false);
  const mapping = Object.create(null);

  // Suffix sum of absolute coefficients for pruning bounds.
  const suffixAbs = new Array(n + 1).fill(0);
  for (let i = n - 1; i >= 0; i--) {
    suffixAbs[i] = suffixAbs[i + 1] + Math.abs(coeff[lettersArray[i]]);
  }

  function backtrack(index, currentSum) {
    if (index === n) {
      return currentSum === 0 ? { ...mapping } : null;
    }

    // Prune: the remaining letters cannot correct a sum that is too far off.
    if (Math.abs(currentSum) > 9 * suffixAbs[index]) {
      return null;
    }

    const letter = lettersArray[index];
    const c = coeff[letter];

    for (let digit = 0; digit <= 9; digit++) {
      if (digit === 0 && nonZero.has(letter)) {
        continue;
      }
      if (used[digit]) {
        continue;
      }

      mapping[letter] = digit;
      used[digit] = true;

      const solution = backtrack(index + 1, currentSum + digit * c);
      if (solution) {
        return solution;
      }

      used[digit] = false;
      delete mapping[letter];
    }

    return null;
  }

  return backtrack(0, 0);
};
```

This looks good. Let me double-check the pruning once more.

`suffixAbs[index]` = sum of |coeff| for letters from index to n-1.
Max possible |contribution from remaining| = sum over remaining of |digit * coeff| ≤ 9 * sum |coeff| = 9 * suffixAbs[index].

If |currentSum| > 9 * suffixAbs[index], then currentSum + remaining can't be 0. Correct.

Looks good. Let me also verify that when there are no letters (empty), it returns null. If lettersArray is empty, n=0, backtrack(0,0) returns index===n===0, currentSum===0, returns {...mapping} = {}. Hmm, that would return an empty object. But that's an edge case that probably won't happen with valid puzzles.

Actually, if there are no letters at all, the puzzle is degenerate. Let me not worry about it.

Let me reconsider - should I return null when no solution found? Yes, backtrack returns null in that case.

I think this is a solid solution. Let me finalize.

Actually, let me reconsider whether I should handle the case where `puzzle` might not have `=`. I already handle that with the length check.

I'm confident in this solution. Let me write it out.