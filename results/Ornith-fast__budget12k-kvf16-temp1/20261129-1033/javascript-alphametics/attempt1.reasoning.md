Let me solve the Alphametics puzzle. I need to implement the `solve` function that takes an alphametics expression and returns the mapping of letters to digits.

Let me think about the algorithm:

1. Parse the expression to get the words (operands and result).
2. Collect all unique letters.
3. Assign digits to letters such that the sum is correct and no leading digit is zero.
4. Return a dictionary mapping each letter to its digit.

The function signature `solve` should take a string like `"SEND + MORE = MONEY"` and return an object like `{S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2}`.

Let me write a robust solution.

```javascript
export const solve = (expression) => {
  // Parse the expression
  const [left, right] = expression.split('=');
  const leftWords = left.split('+').map(w => w.trim());
  const rightWord = right.trim();
  
  const words = [...leftWords, rightWord];
  
  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const char of word) {
      letters.add(char);
    }
  }
  
  const letterArray = Array.from(letters);
  
  // Words that cannot start with zero
  const leadingLetters = new Set();
  for (const word of words) {
    leadingLetters.add(word[0]);
  }
  
  // Get unique digits available
  const digits = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
  
  // Convert word to number
  const wordToNumber = (word) => {
    let num = 0;
    for (const char of word) {
      num = num * 10 + assignment[char];
    }
    return num;
  };
  
  let assignment = {};
  
  // Backtracking
  function backtrack(index) {
    if (index === letterArray.length) {
      // Check the sum
      const leftSum = leftWords.reduce((a, w) => a + wordToNumber(w), 0);
      const rightNum = wordToNumber(rightWord);
      if (leftSum === rightNum) {
        return true;
      }
      return false;
    }
    
    const letter = letterArray[index];
    for (const digit of digits) {
      // Check leading zero
      if (digit === 0 && leadingLetters.has(letter)) {
        continue;
      }
      // Check digit not used
      if (Object.values(assignment).includes(digit)) {
        continue;
      }
      assignment[letter] = digit;
      if (backtrack(index + 1)) {
        return true;
      }
      delete assignment[letter];
    }
    return false;
  }
  
  if (backtrack(0)) {
    return assignment;
  }
  throw new Error('There is no solution for this expression');
};
```

This brute force approach works but can be slow if there are many unique letters (up to 10, which gives 10! = 3,628,800 permutations). It should be acceptable for typical puzzles.

However, we can optimize by precomputing the coefficients of each letter based on its position in the words. Let me think about this optimization.

Actually, let me use a smarter approach. For an equation like `SEND + MORE = MONEY`, we can rewrite it as `SEND + MORE - MONEY = 0`. Each letter contributes to the sum with a coefficient based on its position (powers of 10).

For example:
- SEND: S*1000 + E*100 + N*10 + D
- MORE: M*1000 + O*100 + R*10 + E
- MONEY: M*10000 + O*1000 + N*100 + E*10 + Y

So the equation is:
SEND + MORE - MONEY = 0

We can compute the coefficient of each letter:
- S: 1000
- E: 100 + 1 - 10 = 91
- N: 10 - 100 = -90
- D: 1
- M: 1000 - 10000 = -9000
- O: 100 - 1000 = -900
- R: 10
- Y: -1

Then we need: 1000*S + 91*E - 90*N + 1*D - 9000*M - 900*O + 10*R - 1*Y = 0

This is a more efficient way to check, but the backtracking still explores permutations. However, we can order the letters to prune earlier.

Let me implement this with coefficients for efficiency. Actually, the simpler approach might be fine. Let me go with the coefficient-based approach for better performance and pruning.

Let me think about the order of letters to assign. We should assign letters with larger absolute coefficients first for better pruning. But actually, the standard optimization is to assign from the most significant position.

Let me just implement a clean version with coefficients and order letters by their coefficient magnitude in descending order for pruning.

Actually, let me reconsider. The simple backtracking should work for the test cases. Let me make it reasonably optimized.

Let me write a clean implementation:

```javascript
export const solve = (expression) => {
  const [left, right] = expression.split('=');
  const words = left.split('+')
    .map(w => w.trim())
    .concat([right.trim()]);
  
  // Assign positive weight to left words, negative to right word
  const weights = {};
  words.forEach((word, i) => {
    const sign = i < words.length - 1 ? 1 : -1;
    for (let pos = 0; pos < word.length; pos++) {
      const letter = word[pos];
      const place = word.length - 1 - pos;
      weights[letter] = (weights[letter] || 0) + sign * Math.pow(10, place);
    }
  });
  
  const letters = Object.keys(weights);
  const leadingLetters = new Set(words.map(w => w[0]));
  
  let assignment = {};
  const usedDigits = new Set();
  
  const check = () => {
    let total = 0;
    for (const letter of letters) {
      total += weights[letter] * assignment[letter];
    }
    return total === 0;
  };
  
  // Order letters by absolute weight descending for better pruning
  const orderedLetters = letters.slice().sort((a, b) => 
    Math.abs(weights[b]) - Math.abs(weights[a])
  );
  
  function backtrack(index) {
    if (index === orderedLetters.length) {
      return check();
    }
    const letter = orderedLetters[index];
    for (let digit = 0; digit <= 9; digit++) {
      if (digit === 0 && leadingLetters.has(letter)) continue;
      if (usedDigits.has(digit)) continue;
      assignment[letter] = digit;
      usedDigits.add(digit);
      if (backtrack(index + 1)) return true;
      usedDigits.delete(digit);
      delete assignment[letter];
    }
    return false;
  }
  
  if (backtrack(0)) {
    // Return assignment in the order of the letters as they appear? 
    return assignment;
  }
  throw new Error('There is no solution');
};
```

The return format should be an object mapping letters to digits. The order of keys probably doesn't matter for the test, but let me make sure it includes all letters.

Let me think about edge cases:
- The test might check for a specific format. Looking at the exercism track, the `solve` function returns an object like `{ S: 9, E: 5, ... }`.

Let me verify with `SEND + MORE = MONEY`:
Expected: `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }`

The weights:
- SEND: S=1000, E=100, N=10, D=1
- MORE: M=1000, O=100, R=10, E=1
- MONEY: M=-10000, O=-1000, N=-100, E=-10, Y=-1

Combined:
- S: 1000
- E: 100 + 1 - 10 = 91
- N: 10 - 100 = -90
- D: 1
- M: 1000 - 10000 = -9000
- O: 100 - 1000 = -900
- R: 10
- Y: -1

Check with solution: 
1000*9 + 91*5 - 90*6 + 1*7 - 9000*1 - 900*0 + 10*8 - 1*2
= 9000 + 455 - 540 + 7 - 9000 - 0 + 80 - 2
= 9000 - 9000 + 455 - 540 + 7 + 80 - 2
= 0 + (455 - 540) + 7 + 80 - 2
= -85 + 7 + 80 - 2
= -85 + 85
= 0 ✓

Great, the logic works.

Let me also handle the case where there might be multiple operators or just make the parsing robust. The typical format is "WORD1 + WORD2 = RESULT".

Let me also consider that there could be a single word, but that's unlikely.

Let me also think about whether the test expects an empty string or specific error for no solution. Usually it throws an error.

Let me finalize the implementation. I'll order letters by weight magnitude for pruning but I need to make sure the returned object has all the letters.

Actually, I realize I should double check: does the test compare the returned object with a specific expected object? In JS, object key order usually doesn't matter for deep equality with Jest's toEqual. So returning assignment in any order should be fine.

But wait, if I use `orderedLetters` for backtracking but `assignment` accumulates all letters, that's fine. All letters get assigned.

Let me clean this up. I'll also handle the edge case of single letter words.

Let me write the final version.

One concern: performance. With 10 unique letters and full permutation search, it could be slow but with pruning (leading zeros) and the check at the end, it should still complete within reasonable time for typical puzzles. The coefficient-based check at the leaf is O(10). 

Actually, to prune better, I could check partial sums during backtracking, but that's more complex. Let me keep it simple but order by weight for pruning.

Actually, ordering by weight magnitude descending helps because we assign high-weight letters first, and the constraint that total must equal 0 will prune branches where the partial sum can't be corrected by remaining (low-weight) letters. Let me add this pruning.

Hmm, but partial sum pruning requires knowing the range of remaining weights. Let me compute prefix sums of remaining absolute weights.

Let me add this optimization:

At each step, compute partial sum so far. The remaining letters have total weight magnitude sum R. For the total to reach 0, we need partialSum + (contribution of remaining) = 0. The contribution of remaining letters is bounded by [-(max remaining), + (max remaining)] where max remaining is sum of |weight| * 9 for each remaining letter. Actually, we can bound: the remaining contribution is at most sum(|weight_i| * 9) and at least -sum(|weight_i| * 9). So we need:

-partialSum is within [-9*sumRemainingWeights, 9*sumRemainingWeights]

i.e., |partialSum| <= 9 * sumRemainingWeights.

This is a useful pruning. Let me implement it.

Let me precompute suffix sums of absolute weights after sorting.

```javascript
export const solve = (expression) => {
  const [left, right] = expression.split('=');
  const words = left.split('+')
    .map(w => w.trim())
    .concat([right.trim()]);
  
  const weights = {};
  words.forEach((word, i) => {
    const sign = i < words.length - 1 ? 1 : -1;
    for (let pos = 0; pos < word.length; pos++) {
      const letter = word[pos];
      const place = word.length - 1 - pos;
      weights[letter] = (weights[letter] || 0) + sign * Math.pow(10, place);
    }
  });
  
  const letters = Object.keys(weights);
  const leadingLetters = new Set(words.map(w => w[0]));
  
  // Sort by absolute weight descending
  const orderedLetters = letters.slice().sort((a, b) => 
    Math.abs(weights[b]) - Math.abs(weights[a])
  );
  
  // Precompute suffix sum of absolute weights for pruning
  const suffixSum = new Array(orderedLetters.length + 1).fill(0);
  for (let i = orderedLetters.length - 1; i >= 0; i--) {
    suffixSum[i] = suffixSum[i + 1] + Math.abs(weights[orderedLetters[i]]);
  }
  
  let assignment = {};
  const usedDigits = new Set();
  
  function backtrack(index, partialSum) {
    if (index === orderedLetters.length) {
      return partialSum === 0;
    }
    const letter = orderedLetters[index];
    const remaining = suffixSum[index + 1];
    for (let digit = 0; digit <= 9; digit++) {
      if (digit === 0 && leadingLetters.has(letter)) continue;
      if (usedDigits.has(digit)) continue;
      const newPartial = partialSum + weights[letter] * digit;
      if (Math.abs(newPartial) > 9 * remaining) continue; // pruning
      assignment[letter] = digit;
      usedDigits.add(digit);
      if (backtrack(index + 1, newPartial)) return true;
      usedDigits.delete(digit);
      delete assignment[letter];
    }
    return false;
  }
  
  if (backtrack(0, 0)) {
    return assignment;
  }
  throw new Error('There is no solution for this expression');
};
```

Wait, the pruning bound `9 * remaining`: the remaining letters contribute at most 9 * (sum of their absolute weights). So `newPartial` must satisfy `|newPartial| <= 9 * remaining`. This is correct.

Hmm, but actually the remaining letters could also be constrained to distinct digits, making the actual max less than 9 * sum. But using 9 as an upper bound is a valid (looser) bound for pruning. It's fine.

This should be efficient. Let me finalize.

Actually, I want to double-check the pruning correctness. The maximum absolute contribution from remaining letters: each remaining letter can take a digit 0-9, contributing |weight_i| * digit. The max is |weight_i| * 9. Sum over remaining = 9 * sum(|weight_i|) = 9 * remaining. So the total contribution from remaining is in [-9*remaining, 9*remaining]. For the grand total to be 0, we need newPartial ∈ [-9*remaining, 9*remaining]. Correct.

Good. Let me also make sure I return assignment with all letters including those not in any... no, all letters are from words, so all covered.

Let me also think about whether the function should handle expressions where result could have a letter that makes it not solvable - it throws. Good.

I think this is solid. Let me write the final file.

Let me reconsider the return value. In the exercism JavaScript track, the expected return for `solve` is an object. Let me make sure. Yes, the tests typically do:

```javascript
expect(solve('SEND + MORE = MONEY')).toEqual({ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 });
```

So returning an object with letter -> digit mappings is correct.

Let me finalize the code.