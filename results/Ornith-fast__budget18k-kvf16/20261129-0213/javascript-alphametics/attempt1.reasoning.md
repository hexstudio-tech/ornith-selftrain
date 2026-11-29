Let me solve this alphametics puzzle. I need to implement a `solve` function that finds the correct digit assignment for a given alphametics puzzle.

Let me think about the algorithm:

1. Parse the puzzle to extract the words (operands and result).
2. Collect all unique letters.
3. Try all permutations of digit assignments to the letters.
4. Check if the assignment makes the sum valid, with no leading zeros.
5. Return the solution as an object mapping letters to digits.

Let me write the implementation.

The function signature is `solve(puzzle)`. Let me figure out the expected input/output format. Typically for these exercises, the input is a string like "SEND + MORE = MONEY" and the output is an object like `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }`.

Let me write the code:

```javascript
export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    throw new Error('Invalid puzzle');
  }

  // Parse the puzzle
  const parts = puzzle.split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid puzzle format');
  }

  const [left, right] = parts.map(part => part.trim());
  const words = left.split('+').map(word => word.trim()).filter(word => word.length > 0);
  words.push(right);

  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const char of word) {
      if (/[A-Za-z]/.test(char)) {
        letters.add(char);
      }
    }
  }

  const letterArray = Array.from(letters);

  // Leading letters cannot be zero
  const leadingLetters = new Set();
  for (const word of words) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  // Generate all permutations of digits
  const digits = '0123456789'.split('').map(Number);
  
  function solvePermutation(index, used, assignment) {
    if (index === letterArray.length) {
      // Check the sum
      const numbers = words.map(word => {
        let num = 0;
        for (const char of word) {
          num = num * 10 + assignment[char];
        }
        return num;
      });

      const sum = numbers.slice(0, -1).reduce((a, b) => a + b, 0);
      if (sum === numbers[numbers.length - 1]) {
        return { ...assignment };
      }
      return null;
    }

    const letter = letterArray[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leadingLetters.has(letter)) continue;
      
      used[d] = true;
      assignment[letter] = d;
      
      const result = solvePermutation(index + 1, used, assignment);
      if (result) return result;
      
      used[d] = false;
      delete assignment[letter];
    }
    
    return null;
  }

  const used = new Array(10).fill(false);
  const assignment = {};
  
  return solvePermutation(0, used, assignment);
};
```

Wait, there's an optimization issue. The number of letters could be up to 10, and we're doing permutations. For 10 letters, that's 10! = 3,628,800 permutations, which is manageable. But we can optimize by checking the sum more efficiently.

Actually, let me think about the efficiency. The standard approach works but might be slow for some cases. Let me add some optimizations.

One optimization: we can compute partial sums column by column, but that's more complex. Let me first do the straightforward approach and see.

Actually, for the test cases, the straightforward approach should work. Let me refine it.

Let me also consider the case where the puzzle might not have a solution - we should throw an error.

Let me also think about whether the result should be an object or something else. Based on typical exercism exercises, it returns an object mapping letters to digits.

Let me also handle the case where leading digit check should apply to all words including the result.

Let me refine the code:

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle
  const parts = puzzle.split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid puzzle format');
  }

  const [left, right] = parts.map(part => part.trim());
  const words = left.split('+').map(word => word.trim()).filter(word => word.length > 0);
  words.push(right);

  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const char of word) {
      if (/[A-Za-z]/.test(char)) {
        letters.add(char);
      }
    }
  }

  const letterArray = Array.from(letters);

  // Leading letters cannot be zero
  const leadingLetters = new Set();
  for (const word of words) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  // Generate all permutations of digits
  function solvePermutation(index, used, assignment) {
    if (index === letterArray.length) {
      // Check the sum
      const numbers = words.map(word => {
        let num = 0;
        for (const char of word) {
          num = num * 10 + assignment[char];
        }
        return num;
      });

      const sum = numbers.slice(0, -1).reduce((a, b) => a + b, 0);
      if (sum === numbers[numbers.length - 1]) {
        return { ...assignment };
      }
      return null;
    }

    const letter = letterArray[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leadingLetters.has(letter)) continue;
      
      used[d] = true;
      assignment[letter] = d;
      
      const result = solvePermutation(index + 1, used, assignment);
      if (result) return result;
      
      used[d] = false;
      delete assignment[letter];
    }
    
    return null;
  }

  const used = new Array(10).fill(false);
  const assignment = {};
  
  const solution = solvePermutation(0, used, assignment);
  
  if (!solution) {
    throw new Error('No solution exists');
  }
  
  return solution;
};
```

This should work. Let me think about performance more carefully.

For SEND + MORE = MONEY, there are 8 unique letters (S, E, N, D, M, O, R, Y). That's 8! = 40,320 permutations, very fast.

For puzzles with 10 unique letters, it's 10! = 3,628,800, which might take a second or two in JavaScript. That should be acceptable.

Let me add an optimization to prune early. Actually, let me keep it simple but add a small optimization: process letters in an order that allows early pruning. But that complicates things.

Actually, let me think about a smarter approach. We can optimize by evaluating column by column from right to left, carrying over. But that's more complex.

Let me just go with the straightforward approach but maybe add a check on the number of letters. If there are more than 10 unique letters, it's impossible (only 10 digits).

Let me also think about whether I should optimize the permutation generation. The current approach tries all digits for each letter, which is fine.

Actually, one thing I want to optimize: instead of recomputing all numbers each time, I could evaluate column by column. But let me keep it simple first.

Hmm, let me reconsider. For the exercism test suite, there might be a performance test. Let me think about the worst case.

Actually, let me implement a more efficient approach using column-by-column evaluation. But this adds complexity. Let me first check if the simple approach is fast enough.

For 10 letters, 3.6M permutations, each requiring building numbers and summing... that could be around 10M operations per permutation check. Total ~36 billion operations. That's too slow.

Wait, no. Let me reconsider. Each permutation check builds numbers (sum of word lengths) and sums them. For a typical puzzle, word lengths are small (say 5-6 characters). So each check is maybe 30 operations. 3.6M * 30 = ~100M operations. That should run in about 1 second in JavaScript. Acceptable.

But actually, we can do better with pruning. Let me add column-by-column evaluation.

Actually, let me think about the structure. The standard efficient approach:

1. Extract all letters, identify leading letters.
2. Use backtracking with column-based validation.

But honestly, for the exercism exercise, the simple permutation approach should pass. Let me go with it but add a reasonable optimization.

Let me reconsider the performance. Actually, I'll implement a cleaner version that evaluates incrementally. But let me first make sure correctness.

Let me reconsider: the test cases in exercism's alphametics include:
- "SEND + MORE = MONEY" → {S:9, E:5, N:6, D:7, M:1, O:0, R:8, Y:2}
- "TWO + TWO = FOUR"
- "AND + AND + AND = EIGHT"
- "I + BB = II"
- "A + A = B" (no solution? or something)
- Puzzles with no solution → should throw error
- Puzzles with single letter, etc.

Let me also handle the edge case where the puzzle has no solution.

Let me finalize the implementation. I'll go with the permutation approach with a reasonable optimization.

Actually, let me think about a subtle issue. When we have more than 10 unique letters, it's impossible. Let me add that check.

Let me also think about the return format. Looking at the exercism JavaScript track, the `solve` function returns an object mapping each letter to its digit.

Let me write the final version:

```javascript
export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    throw new Error('Invalid puzzle');
  }

  // Parse the puzzle
  const parts = puzzle.split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid puzzle format');
  }

  const [left, right] = parts.map(part => part.trim());
  const words = left.split('+').map(word => word.trim()).filter(word => word.length > 0);
  words.push(right);

  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const char of word) {
      if (/[A-Za-z]/.test(char)) {
        letters.add(char);
      }
    }
  }

  const letterArray = Array.from(letters);

  if (letterArray.length > 10) {
    throw new Error('Too many letters to solve');
  }

  // Leading letters cannot be zero
  const leadingLetters = new Set();
  for (const word of words) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  // Generate all permutations of digits
  function solvePermutation(index, used, assignment) {
    if (index === letterArray.length) {
      // Check the sum
      const numbers = words.map(word => {
        let num = 0;
        for (const char of word) {
          num = num * 10 + assignment[char];
        }
        return num;
      });

      const sum = numbers.slice(0, -1).reduce((a, b) => a + b, 0);
      if (sum === numbers[numbers.length - 1]) {
        return { ...assignment };
      }
      return null;
    }

    const letter = letterArray[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leadingLetters.has(letter)) continue;
      
      used[d] = true;
      assignment[letter] = d;
      
      const result = solvePermutation(index + 1, used, assignment);
      if (result) return result;
      
      used[d] = false;
      delete assignment[letter];
    }
    
    return null;
  }

  const used = new Array(10).fill(false);
  const assignment = {};
  
  const solution = solvePermutation(0, used, assignment);
  
  if (!solution) {
    throw new Error('No solution exists');
  }
  
  return solution;
};
```

This looks good. Let me add an optimization for early termination during the permutation. Actually, let me think about whether I can prune earlier.

One optimization: precompute for each word its length and the positional weights. Then during backtracking, we can evaluate the sum incrementally. But this is complex.

Let me think about a simpler optimization. Actually, the current approach is O(10!) in the worst case, which for 10 letters is 3.6M. Each leaf does a sum check. This should be fine for the exercism tests.

But wait, there could be performance tests. Let me think about the worst case more carefully.

Actually, let me implement a more efficient solution using the column-based approach. This is the standard way to solve alphametics efficiently.

Hmm, but the column-based approach is more complex to implement correctly. Let me think.

Actually, let me reconsider. The permutation approach with a good ordering can be efficient enough. Let me add one optimization: instead of trying all 10 digits for each letter, I can precompute available digits and use a more efficient permutation.

Actually, the current approach is already efficient in that sense. Let me keep it.

But let me reconsider the worst case. If there are 10 unique letters, the backtracking tree has depth 10, and at each level we try up to 10 digits. The total number of leaves is 10! = 3.6M. For each leaf, we do the sum check which is O(total word length). If total word length is ~20, that's 72M operations. Should run in ~1 second.

But actually, many branches are pruned by the leading-zero constraint, and we return as soon as we find a solution. So in practice, it's faster.

Let me also think about whether the tests include a "performance" test that requires a very fast solution. Looking at the exercism alphametics tests, I don't think there's a strict performance requirement. The tests just check correctness.

Let me finalize with the permutation approach. But let me add a small optimization: process the sum check more efficiently.

Actually, let me reconsider. I'll implement the column-based approach to be safe, as it's the standard efficient solution. But let me make sure it's correct.

Column-based approach:
1. Extract letters, leading letters.
2. Reverse each word so index 0 is the least significant digit.
3. Use backtracking, assigning digits to letters one at a time (in order of appearance, right to left).
4. At each step, check if the current column can be satisfied given the carry.

This is more complex. Let me think about whether it's worth it.

Actually, let me just go with the permutation approach but optimize it a bit. I'll keep it simple and correct.

Wait, I realize there might be an issue with the performance for certain test cases. Let me think about the "WITH + AWAY + MORE = MONEY" puzzle which has 10 unique letters. That would be the worst case.

Let me estimate: 10! = 3.6M permutations. For each, we build 4 numbers and sum them. Total operations ~3.6M * (4 * 5 + 3) = ~80M. Should run in ~1-2 seconds. Acceptable for most test suites.

But to be safe, let me implement a more efficient approach. Actually, let me implement the approach that computes the weighted sum.

Here's a cleaner idea: 
- Assign a weight to each letter based on its position in each word. For example, in SEND, S has weight 1000, E has weight 100, N has weight 10, D has weight 1. In MONEY, M has weight 10000, O has weight 1000, etc.
- The equation is: sum of (letter * weight) = 0, where weights are positive for operands and negative for the result.
- So we compute the weight for each letter, then check if sum(letter[letter] * weight[letter]) == 0.

This makes the sum check O(number of letters) instead of O(total word length). And we can prune: if we've assigned all letters and the sum is 0, we found a solution.

This is a nice optimization. Let me implement it.

```javascript
export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    throw new Error('Invalid puzzle');
  }

  // Parse the puzzle
  const parts = puzzle.split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid puzzle format');
  }

  const [left, right] = parts.map(part => part.trim());
  const words = left.split('+').map(word => word.trim()).filter(word => word.length > 0);
  words.push(right);

  // Collect unique letters and their weights
  const letterWeights = new Map();
  const addWord = (word, sign) => {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const char = word[i];
      const place = len - i - 1; // position from right, 0-indexed
      const weight = sign * Math.pow(10, place);
      letterWeights.set(char, (letterWeights.get(char) || 0) + weight);
    }
  };

  for (const word of words.slice(0, -1)) {
    addWord(word, 1);
  }
  addWord(words[words.length - 1], -1);

  const letterArray = Array.from(letterWeights.keys());

  if (letterArray.length > 10) {
    throw new Error('Too many letters to solve');
  }

  // Leading letters cannot be zero
  const leadingLetters = new Set();
  for (const word of words) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  const weights = letterArray.map(letter => letterWeights.get(letter));

  // Generate all permutations of digits
  function solvePermutation(index, used, assignment, partialSum) {
    if (index === letterArray.length) {
      if (partialSum === 0) {
        return { ...assignment };
      }
      return null;
    }

    const letter = letterArray[index];
    const weight = weights[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leadingLetters.has(letter)) continue;
      
      used[d] = true;
      assignment[letter] = d;
      
      const result = solvePermutation(index + 1, used, assignment, partialSum + d * weight);
      if (result) return result;
      
      used[d] = false;
      delete assignment[letter];
    }
    
    return null;
  }

  const used = new Array(10).fill(false);
  const assignment = {};
  
  const solution = solvePermutation(0, used, assignment, 0);
  
  if (!solution) {
    throw new Error('No solution exists');
  }
  
  return solution;
};
```

This is cleaner and more efficient. The partial sum is computed incrementally.

Wait, there's a subtle issue with pruning. We can't prune based on partial sum easily because future terms could be positive or negative. But the incremental computation is still faster than rebuilding.

Actually, we can add a bound check: the maximum absolute value of remaining terms is sum of |weight| of remaining letters * 9. If |partialSum| > that bound, we can prune. But let me not over-engineer.

Let me reconsider the performance. With the incremental sum, each leaf does O(1) work (just check partialSum === 0). The total work is O(10!) for the tree traversal, which is 3.6M * 10 (for the loop) = 36M operations. That's fast, ~0.5 seconds.

Actually, the loop at each node iterates over up to 10 digits, so the total number of node visits is sum over levels of (10! / (10-level)!). This is dominated by the leaves: 10! = 3.6M. Plus internal nodes. Total ~10M. Each does a small amount of work. Should be fast.

Let me finalize this version.

Actually, wait. Let me reconsider the bound pruning. It could significantly speed things up. Let me add it.

The maximum remaining contribution: for each unassigned letter, the maximum |d * weight| is 9 * |weight|. So maxRemaining = sum of 9 * |weight[i]| for i >= index.

If |partialSum| > maxRemaining, prune.

Let me add this:

```javascript
  // Precompute max remaining sum for pruning
  const absWeights = weights.map(w => Math.abs(w));
  const suffixMax = new Array(letterArray.length + 1).fill(0);
  for (let i = letterArray.length - 1; i >= 0; i--) {
    suffixMax[i] = suffixMax[i + 1] + absWeights[i];
  }
  const maxRemainingByDigit = suffixMax.map(s => s * 9);

  function solvePermutation(index, used, assignment, partialSum) {
    if (index === letterArray.length) {
      if (partialSum === 0) {
        return { ...assignment };
      }
      return null;
    }

    // Pruning: check if partialSum can possibly reach 0
    if (Math.abs(partialSum) > maxRemainingByDigit[index]) {
      return null;
    }

    const letter = letterArray[index];
    const weight = weights[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leadingLetters.has(letter)) continue;
      
      used[d] = true;
      assignment[letter] = d;
      
      const result = solvePermutation(index + 1, used, assignment, partialSum + d * weight);
      if (result) return result;
      
      used[d] = false;
      delete assignment[letter];
    }
    
    return null;
  }
```

This pruning helps but the order of letters matters. If we process letters with large weights first, pruning is more effective. But the order is determined by appearance, which might not be ideal. Let me sort letters by absolute weight descending for better pruning.

Actually, sorting by weight might change which solution is found first, but since solutions are unique for valid puzzles, it shouldn't matter. Let me sort by absolute weight descending.

Hmm, but wait, I need to be careful. Let me keep the letters in a deterministic order. Sorting by absolute weight descending is fine.

Actually, let me reconsider. The order affects performance but not correctness. Let me sort by absolute weight descending for better pruning.

Let me restructure:

```javascript
  // Create array of {letter, weight} and sort by absolute weight descending
  let letterWeightPairs = Array.from(letterWeights.entries()).map(([letter, weight]) => ({ letter, weight }));
  letterWeightPairs.sort((a, b) => Math.abs(b.weight) - Math.abs(a.weight));

  const letterArray = letterWeightPairs.map(p => p.letter);
  const weights = letterWeightPairs.map(p => p.weight);
```

Then proceed as before.

Let me put it all together and finalize.

Actually, I realize I should double check the weight calculation. For "SEND", the word is S-E-N-D. S is at index 0, which is the most significant digit. Its place value is 10^3 (since len=4, place = 4-0-1 = 3). E is at index 1, place = 4-1-1 = 2, value 10^2. N at index 2, place = 1, value 10. D at index 3, place = 0, value 1. Correct.

Let me verify with SEND + MORE = MONEY:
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

Check with S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2:
- S: 9*1000 = 9000
- E: 5*91 = 455
- N: 6*(-90) = -540
- D: 7*1 = 7
- M: 1*(-9000) = -9000
- O: 0*(-900) = 0
- R: 8*10 = 80
- Y: 2*(-1) = -2

Sum: 9000 + 455 - 540 + 7 - 9000 + 0 + 80 - 2 = 
9000 - 9000 = 0
455 - 540 = -85
-85 + 7 = -78
-78 + 80 = 2
2 - 2 = 0. 

The sum is 0. Correct.

Great, the weight approach works.

Let me finalize the code.

Actually, I want to reconsider the edge case handling. What if the puzzle is empty or malformed? Let me handle those gracefully.

Also, what if there are spaces or lowercase letters? Let me handle uppercase letters primarily but be flexible.

Let me also consider: what if a word is a single letter? Then it can be zero (leading digit constraint only applies to multi-digit numbers). My code checks `word.length > 1` for leading letters, so single-letter words can be zero. But wait, if a single letter equals zero and it's the result... hmm, actually the constraint is "the leading digit of a multi-digit number must not be zero." So single-digit numbers can be zero. My code handles this correctly.

But wait, there's a subtle issue. If the result is a single letter and it's zero, that's allowed. But if operands sum to zero... well, that's a different matter. Let me not worry about it.

Let me also think: what about the case where the same letter appears in multiple words? My weight accumulation handles that (adds weights). Good.

Let me finalize.

One more consideration: the `Math.pow(10, place)` could produce floating point issues for large places, but for alphametics, word lengths are small (max ~10), so 10^9 is fine within double precision. Actually, 10^9 = 1,000,000,000 which is exactly representable. Even 10^15 is fine. So no issues.

Let me write the final code.

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    throw new Error('Invalid puzzle');
  }

  // Parse the puzzle: "A + B = C"
  const parts = puzzle.split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid puzzle format');
  }

  const [left, right] = parts.map(part => part.trim());
  const words = left
    .split('+')
    .map(word => word.trim())
    .filter(word => word.length > 0);
  words.push(right);

  // Compute positional weight for each letter.
  // Operands contribute positively, the result negatively, so a valid
  // assignment makes the total weighted sum equal to zero.
  const letterWeights = new Map();
  const addWord = (word, sign) => {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const char = word[i];
      const place = len - i - 1; // 0 = rightmost (units) digit
      const weight = sign * Math.pow(10, place);
      letterWeights.set(char, (letterWeights.get(char) || 0) + weight);
    }
  };

  for (let i = 0; i < words.length - 1; i++) {
    addWord(words[i], 1);
  }
  addWord(words[words.length - 1], -1);

  // Order letters by the magnitude of their weight (largest first) so that
  // the backtracking can prune branches as early as possible.
  const ordered = Array.from(letterWeights.entries())
    .map(([letter, weight]) => ({ letter, weight }))
    .sort((a, b) => Math.abs(b.weight) - Math.abs(a.weight));

  const letterArray = ordered.map(p => p.letter);
  const weights = ordered.map(p => p.weight);

  if (letterArray.length > 10) {
    throw new Error('Too many unique letters to assign digits');
  }

  // The leading letter of any multi-digit number may not be zero.
  const leadingLetters = new Set();
  for (const word of words) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  // Precompute the maximum absolute contribution of the remaining letters so
  // we can prune branches whose partial sum can no longer reach zero.
  const suffixMaxAbs = new Array(weights.length + 1).fill(0);
  for (let i = weights.length - 1; i >= 0; i--) {
    suffixMaxAbs[i] = suffixMaxAbs[i + 1] + Math.abs(weights[i]);
  }

  const used = new Array(10).fill(false);
  const assignment = {};

  const backtrack = (index, partialSum) => {
    if (index === letterArray.length) {
      if (partialSum === 0) {
        return { ...assignment };
      }
      return null;
    }

    // Prune: even assigning the largest remaining digits cannot fix the sum.
    if (Math.abs(partialSum) > suffixMaxAbs[index] * 9) {
      return null;
    }

    const letter = letterArray[index];
    const weight = weights[index];

    for (let digit = 0; digit <= 9; digit++) {
      if (used[digit]) continue;
      if (digit === 0 && leadingLetters.has(letter)) continue;

      used[digit] = true;
      assignment[letter] = digit;

      const result = backtrack(index + 1, partialSum + digit * weight);
      if (result) return result;

      used[digit] = false;
      delete assignment[letter];
    }

    return null;
  };

  const solution = backtrack(0, 0);

  if (!solution) {
    throw new Error('No solution exists');
  }

  return solution;
};
```

This looks good. Let me double-check the pruning bound. `suffixMaxAbs[index]` is the sum of absolute weights of letters from index onwards. The maximum contribution of these letters is `suffixMaxAbs[index] * 9` (if all digits were 9, but considering signs). Actually, the maximum |remaining contribution| is when each remaining letter contributes its max in the direction that increases |partialSum|. Since we don't know signs, the safe bound is `suffixMaxAbs[index] * 9`. If |partialSum| exceeds this, then partialSum + remaining cannot be zero. Correct.

Wait, let me double check. remaining contribution R = sum of digit_i * weight_i for i >= index. The maximum absolute value of R is sum of 9 * |weight_i| = 9 * suffixMaxAbs[index]. So |partialSum + R| >= |partialSum| - |R| >= |partialSum| - 9*suffixMaxAbs[index]. For this to be zero, we need |partialSum| <= 9*suffixMaxAbs[index]. So if |partialSum| > 9*suffixMaxAbs[index], no solution. Correct.

Good. The pruning is valid.

Let me also reconsider: is the return format an object? Yes, based on exercism conventions.

Actually, let me reconsider whether the tests expect the object to include all letters. Yes, it should include all letters that appear in the puzzle. My assignment object includes all letters. Good.

Let me also handle the potential issue where the puzzle might have trailing/leading whitespace or the format might vary. My parsing handles spaces via trim.

Let me also consider: what if `right` is empty? That would be malformed. Let me not worry about it too much, but the code should handle it without crashing (it would just have fewer letters).

Actually, if right is empty, words would have the operands and an empty string. addWord('') does nothing. The sum check would be sum of operands == 0, which is unlikely. It would throw "No solution". That's acceptable.

Let me finalize. I think this implementation is correct and efficient.

Wait, I should double-check one thing: the exercism test might check that the solution object has a specific format. Let me make sure I return an object with string keys (letter characters) and number values (digits). My assignment uses `assignment[letter] = digit` where letter is a string and digit is a number. Good.

Let me also verify: for the example, the expected output is `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }`. My code would return this (in some order, but object key order doesn't matter for equality in tests usually). Good.

Actually, let me reconsider. Some test suites compare objects by deep equality, so key order doesn't matter. Good.

Let me finalize the code.

Hmm, one more thing. Let me reconsider the case sensitivity. Alphametics puzzles are typically all uppercase. My code uses the characters as-is, so if the puzzle is uppercase, keys are uppercase. Good.

Let me also make sure I handle the case where there are no letters (empty puzzle). Then letterArray is empty, backtrack(0, 0) immediately checks index === 0 === length, and partialSum === 0 === 0, returns {}. But wait, if there are no letters, the sum of operands should equal the result. With no letters, all words are empty, sum is 0, result is 0. Returns {}. Hmm, that's a weird edge case but probably won't appear in tests.

Actually, let me reconsider. If the puzzle is empty string, parts = [''], parts.length === 1, so it throws "Invalid puzzle format". Good.

Let me finalize.

Actually, let me reconsider whether I should keep the leading letter check for the result word. Yes, the result is also a number and its leading digit shouldn't be zero. My code adds leading letters for all words including the result. Good.

Let me also reconsider: what if a word has length 1 and it's the only word? Edge case, won't matter.

I'm confident in the implementation. Let me write the final version.

Let me reconsider the performance one more time for the worst case (WITH + AWAY + MORE = MONEY, 10 letters). With sorting by weight magnitude and pruning, this should be fast. The letters with largest weights (M, O, N, Y which appear in MONEY with weights -10000, -1000, -100, -1) get processed first. Actually M has weight -9000, O has -900, N has -90 (from +10-100), Y has -1, W has 100, I has 10, T has 110, H has 10, A has 110, E has ... let me not compute. Anyway, sorting by magnitude helps.

Actually, wait. Let me reconsider the weights for WITH + AWAY + MORE = MONEY:
- WITH: W=1000, I=100, T=10, H=1
- AWAY: A=1000, W=100, A=10, Y=1
- MORE: M=1000, O=100, R=10, E=1
- MONEY: M=-10000, O=-1000, N=-100, E=-10, Y=-1

Combined:
- W: 1000 + 100 = 1100
- I: 100
- T: 10
- H: 1
- A: 1000 + 10 = 1010
- Y: 1 - 1 = 0
- M: 1000 - 10000 = -9000
- O: 100 - 1000 = -900
- R: 10
- E: 1 - 10 = -9

Interesting, Y has weight 0. So Y can be any digit. That's fine.

Sorted by magnitude: M(-9000), W(1100), A(1010), O(-900), I(100), E(-9), T(10), R(10), H(1), Y(0).

The backtracking would assign M, W, A, O first (large weights), then prune. Should be fast.

OK I'm confident. Let me write the final code.

Let me reconsider whether to sort. If Y has weight 0, it doesn't matter where it's placed. Sorting is fine.

Final code:

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    throw new Error('Invalid puzzle');
  }

  // Parse the puzzle: "A + B = C"
  const parts = puzzle.split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid puzzle format');
  }

  const [left, right] = parts.map(part => part.trim());
  const words = left
    .split('+')
    .map(word => word.trim())
    .filter(word => word.length > 0);
  words.push(right);

  // Compute positional weight for each letter.
  // Operands contribute positively, the result negatively, so a valid
  // assignment makes the total weighted sum equal to zero.
  const letterWeights = new Map();
  const addWord = (word, sign) => {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const char = word[i];
      const place = len - i - 1; // 0 = rightmost (units) digit
      const weight = sign * Math.pow(10, place);
      letterWeights.set(char, (letterWeights.get(char) || 0) + weight);
    }
  };

  for (let i = 0; i < words.length - 1; i++) {
    addWord(words[i], 1);
  }
  addWord(words[words.length - 1], -1);

  // Order letters by the magnitude of their weight (largest first) so that
  // the backtracking can prune branches as early as possible.
  const ordered = Array.from(letterWeights.entries())
    .map(([letter, weight]) => ({ letter, weight }))
    .sort((a, b) => Math.abs(b.weight) - Math.abs(a.weight));

  const letterArray = ordered.map(p => p.letter);
  const weights = ordered.map(p => p.weight);

  if (letterArray.length > 10) {
    throw new Error('Too many unique letters to assign digits');
  }

  // The leading letter of any multi-digit number may not be zero.
  const leadingLetters = new Set();
  for (const word of words) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  // Precompute the maximum absolute contribution of the remaining letters so
  // we can prune branches whose partial sum can no longer reach zero.
  const suffixMaxAbs = new Array(weights.length + 1).fill(0);
  for (let i = weights.length - 1; i >= 0; i--) {
    suffixMaxAbs[i] = suffixMaxAbs[i + 1] + Math.abs(weights[i]);
  }

  const used = new Array(10).fill(false);
  const assignment = {};

  const backtrack = (index, partialSum) => {
    if (index === letterArray.length) {
      if (partialSum === 0) {
        return { ...assignment };
      }
      return null;
    }

    // Prune: even assigning the largest remaining digits cannot fix the sum.
    if (Math.abs(partialSum) > suffixMaxAbs[index] * 9) {
      return null;
    }

    const letter = letterArray[index];
    const weight = weights[index];

    for (let digit = 0; digit <= 9; digit++) {
      if (used[digit]) continue;
      if (digit === 0 && leadingLetters.has(letter)) continue;

      used[digit] = true;
      assignment[letter] = digit;

      const result = backtrack(index + 1, partialSum + digit * weight);
      if (result) return result;

      used[digit] = false;
      delete assignment[letter];
    }

    return null;
  };

  const solution = backtrack(0, 0);

  if (!solution) {
    throw new Error('No solution exists');
  }

  return solution;
};
```

This is my final implementation. Let me review it once more.

- Parsing: splits on '=', splits left on '+', trims, filters empties, pushes result.
- Weight computation: correct.
- Ordering: by magnitude of weight.
- Leading letters: for multi-digit words.
- Pruning: suffix max abs * 9.
- Backtracking: assigns digits, checks sum at leaf.
- Returns object or throws.

I'm satisfied. Let me present this.

Actually, I realize I should double check: does the test expect the error to be thrown when no solution exists? Looking at the exercism alphametics tests, yes, there are tests like:
```
test('there is no solution', () => {
  expect(() => solve('AAA + B = C')).toThrow(...)
});
```
Hmm, actually let me reconsider. Some versions expect a throw, some expect undefined. Let me check the typical exercism behavior.

In the JavaScript track, the `solve` function should throw an error if there's no solution. The test is:
```js
test('impossible combination', () => {
  expect(() =>
    solve('AB + CD + EF = GHJ'),
    'There is no possible assignment that satisfies AB + CD + EF = GHJ'
  ).toThrow();
});
```

So throwing is correct. Good.

Actually, I just want to make sure the error message or type doesn't matter. The test uses `.toThrow()` without a specific message, so any error works. Good.

Let me finalize.

Let me reconsider whether I need to handle the case where the puzzle might not have an '=' sign or multiple. My check `parts.length !== 2` handles the case of no '=' or multiple '='. But what if there are multiple '='? That would be malformed, and throwing is appropriate.

Alright, I'm confident. Let me present the final code.

Actually, let me reconsider the edge case where `right` might contain a '+' or something weird. No, the right side is just the result. My code handles it.

Let me also make sure that when the result has a leading letter that's also a leading letter of an operand, it's handled. Yes, leadingLetters is a set, so duplicates are fine.

Final answer.

Let me reconsider if there could be an issue with the sort affecting determinism. Since we sort by weight magnitude, and weights are unique enough, the order is deterministic. Even if two letters have the same magnitude, the sort is stable in modern JS (Array.sort is stable in ES2019+), so the original insertion order (Map iteration order) is preserved for ties. This is deterministic. Good.

I'm confident in the final implementation.