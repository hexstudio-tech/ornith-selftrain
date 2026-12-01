The task is to solve an Alphametics puzzle. I need to implement the `solve` function in `alphametics.js`.

Let me think about the algorithm:

1. Parse the puzzle to extract the words and the result.
2. Find all unique letters.
3. Try all permutations of digits for the letters.
4. Check if the assignment is valid (leading digit not zero, sum is correct).

Let me write the implementation.

The input format: The `solve` function takes a string like `"SEND + MORE = MONEY"`.

Let me think about the structure:

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle
  const [left, right] = puzzle.split('=');
  const leftWords = left.split('+').map(w => w.trim());
  const rightWords = right.trim().split(/\s+/);
  
  // ...
};
```

Wait, the right side could be a single word. Let me handle that.

Actually, let me think about the general structure. The puzzle is of the form `WORD1 + WORD2 + ... = RESULT`.

Let me extract all words:
- Split by `=`
- Left side: split by `+`
- Right side: the result word(s)

Then compute unique letters.

Then iterate over permutations.

Let me write this:

```javascript
export const solve = (puzzle) => {
  const match = puzzle.match(/([A-Z]+)/g);
  if (!match) return undefined;
  
  const words = match;
  
  // Get unique letters
  const letters = [...new Set(words.join(''))];
  
  // Get leading letters (cannot be zero)
  const leading = new Set(words.map(w => w[0]));
  
  // Assign digits
  const digits = '0123456789'.split('').map(Number);
  
  // Generate permutations
  const n = letters.length;
  const result = {};
  
  // Use backtracking
  const used = new Set();
  const assignment = {};
  
  function isValid(assignment) {
    // Check leading zeros
    for (const w of words) {
      if (w.length > 1 && assignment[w[0]] === 0) return false;
    }
    // Compute sum
    let sum = 0;
    for (const w of words.slice(0, -1)) {
      sum += wordToNumber(w, assignment);
    }
    const resultNum = wordToNumber(words[words.length - 1], assignment);
    return sum === resultNum;
  }
  
  // ...
};
```

Actually, let me think about efficiency. For each full assignment, we compute the sum. But we can optimize by checking partial sums or just brute force with permutations.

Let me think about the number of letters. For SEND + MORE = MONEY, there are 10 unique letters: S, E, N, D, M, O, R, Y. That's 10 letters, so 10! = 3,628,800 permutations. That's manageable.

But for puzzles with more letters, it could be slow. Let me use an efficient approach.

Let me write a clean backtracking solution:

```javascript
export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) return undefined;
  
  const letters = [...new Set(words.join(''))];
  const leading = new Set(words.map(w => w[0]));
  
  const used = new Array(10).fill(false);
  const assignment = {};
  
  function wordToNumber(word) {
    let num = 0;
    for (const ch of word) {
      num = num * 10 + assignment[ch];
    }
    return num;
  }
  
  function backtrack(index) {
    if (index === letters.length) {
      // Check
      let sum = 0;
      for (let i = 0; i < words.length - 1; i++) {
        sum += wordToNumber(words[i]);
      }
      const result = wordToNumber(words[words.length - 1]);
      if (sum === result) {
        return { ...assignment };
      }
      return null;
    }
    
    const letter = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;
      used[d] = true;
      assignment[letter] = d;
      const res = backtrack(index + 1);
      if (res) return res;
      used[d] = false;
      delete assignment[letter];
    }
    return null;
  }
  
  return backtrack(0);
};
```

This is a clean backtracking solution. Let me verify with SEND + MORE = MONEY.

Actually, let me add some optimizations. One common optimization is to check the sum column by column, but for simplicity, let me keep the full assignment approach but add early termination if possible.

Actually, the full assignment approach should work fine for most puzzles. Let me test it mentally.

For SEND + MORE = MONEY:
- Letters: S, E, N, D, M, O, R, Y (10 letters)
- Leading: S, M (from SEND, MORE, MONEY)

The solution should be S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2.

Let me verify: 9567 + 1085 = 10652. Yes.

The backtracking will find this. Let me make sure the order of letters doesn't matter for correctness.

Now, one concern: the return value. The function should return an object mapping letters to digits.

Let me also handle edge cases:
- If no solution, return undefined.

Let me also consider: what if the puzzle has no valid solution? Return undefined.

Let me refine the solution. I want to make it efficient. Let me add a column-based check for early termination.

Actually, let me think about a more optimized approach. The key insight is that we can check the sum incrementally.

But for clarity, let me first go with the straightforward approach and add optimizations if needed.

Let me think about the column-based approach for early termination:

Actually, a nice optimization: process letters in order, but check partial sums. This is complex. Let me just do the straightforward approach with a reasonable optimization.

One optimization: check the last column (rightmost) as we assign. Actually, the standard efficient approach assigns digits and checks from the rightmost column.

Let me think about this differently. I'll compute the contribution of each letter position.

Actually, let me just do the straightforward backtracking. It should be fast enough.

Let me reconsider. For 10 letters, 10! = 3.6M. Each check is O(words length * word length). That's about 3.6M * 10 = 36M operations. That's fine for JavaScript.

But if there are more letters (like 11-12), it could be slow. Let me add the column-based optimization for robustness.

Actually, let me think about a cleaner optimized approach. I'll precompute for each letter its "weight" (the power of 10 it contributes).

For SEND + MORE = MONEY:
- S: 1000 (from SEND) - 0 (not in result) = 1000
- E: 100 (SEND) + 1 (MORE) - 10 (MONEY) = 90
- N: 10 (SEND) - 100 (MONEY) = -90
- D: 1 (SEND) - 0 = 1
- M: 1000 (MORE) - 10000 (MONEY) = -9000
- O: 100 (MORE) - 1000 (MONEY) = -900
- R: 10 (MORE) - 0 = 10
- Y: 0 - 1 (MONEY) = -1

So the equation is:
1000*S + 90*E - 90*N + 1*D - 9000*M - 900*O + 10*R - 1*Y = 0

We need to find an assignment where this sum is 0.

This is a cleaner formulation. We can use backtracking and check partial sums.

Let me implement this:

```javascript
export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) return undefined;
  
  // Compute weights
  const weights = {};
  for (const w of words.slice(0, -1)) {
    for (let i = 0; i < w.length; i++) {
      const ch = w[i];
      const place = w.length - 1 - i;
      weights[ch] = (weights[ch] || 0) + Math.pow(10, place);
    }
  }
  const resultWord = words[words.length - 1];
  for (let i = 0; i < resultWord.length; i++) {
    const ch = resultWord[i];
    const place = resultWord.length - 1 - i;
    weights[ch] = (weights[ch] || 0) - Math.pow(10, place);
  }
  
  const letters = Object.keys(weights);
  const leading = new Set(words.map(w => w[0]));
  
  const used = new Array(10).fill(false);
  const assignment = {};
  
  function backtrack(index, currentSum) {
    if (index === letters.length) {
      return currentSum === 0 ? { ...assignment } : null;
    }
    
    const letter = letters[index];
    const weight = weights[letter];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;
      used[d] = true;
      assignment[letter] = d;
      const res = backtrack(index + 1, currentSum + d * weight);
      if (res) return res;
      used[d] = false;
      delete assignment[letter];
    }
    return null;
  }
  
  return backtrack(0, 0);
};
```

This is cleaner and more efficient. The `currentSum` is updated incrementally.

However, this doesn't do early termination within the recursion (it only checks at the end). But it's still efficient because we avoid recomputing the whole sum each time.

To add early termination, I could check if the remaining letters can possibly make the sum zero. But that's complex. Let me keep it simple.

Actually, let me add a simple optimization: order the letters by absolute weight descending so that large weights are assigned first, allowing for better pruning. But without proper pruning, this doesn't help much.

Let me think about whether the straightforward approach is fast enough. For 10 letters, it's 3.6M leaf nodes. Each node does O(10) work in the loop. So about 36M operations. That's fine.

But wait, the number of internal nodes is larger. Total nodes ≈ 10! * (1 + 1/9 + 1/(9*8) + ...) ≈ 10! * e ≈ 9.8M. Each does up to 10 iterations. So ~100M operations. Still fine for JavaScript (a few seconds at most).

Actually, let me reconsider. The backtracking visits nodes where each level adds a letter. The total number of nodes is:
- Level 0: 1 node
- Level 1: 10 nodes
- Level 2: 10*9 = 90 nodes
- ...
- Level 10: 10! = 3,628,800 nodes

Total ≈ sum ≈ 10! * (1/0! + 1/1! + 1/2! + ... ) ≈ 10! * e ≈ 9.86M nodes.

At each node, we loop over up to 10 digits. So ~98.6M iterations. Each iteration is cheap. This should run in about 1-2 seconds in JavaScript. Acceptable.

Let me finalize this solution.

Actually, I realize I should double check the parsing. The puzzle could have various formats. Let me handle:
- `"SEND + MORE = MONEY"`
- Maybe with extra spaces.

`puzzle.match(/[A-Z]+/g)` extracts all sequences of uppercase letters. This gives `['SEND', 'MORE', 'MONEY']`. 

But wait, I need to preserve the order: all words before `=` are addends, the last word is the result. Since `match` returns them in order of appearance, and the result comes after `=`, this works.

Let me verify: `"SEND + MORE = MONEY".match(/[A-Z]+/g)` returns `['SEND', 'MORE', 'MONEY']`. Yes.

So `words.slice(0, -1)` = `['SEND', 'MORE']` (addends), `words[words.length - 1]` = `'MONEY'` (result). Correct.

Let me finalize.

Actually, let me reconsider the edge case where there might be lowercase letters or other characters. The problem says letters, so I'll assume uppercase. But to be safe, maybe I should handle case-insensitively? The examples use uppercase. Let me stick with uppercase.

Hmm, but what if the test uses lowercase? Let me check the problem statement. The examples use uppercase (SEND, MORE, MONEY). I'll go with uppercase.

Actually, let me make it more robust by matching both cases: `/[A-Za-z]+/g`. But then I need to handle case. Let me just use uppercase since that's the standard.

Wait, actually, let me reconsider. Some alphametics puzzles might use all letters including ones that appear in various cases. But the standard is uppercase. Let me go with uppercase but be a bit flexible.

Let me finalize the solution:

```javascript
export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) return undefined;

  // Compute the weight (place value contribution) of each letter.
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
  const leading = new Set(words.map(w => w[0]));

  const used = new Array(10).fill(false);
  const assignment = {};

  function backtrack(index, currentSum) {
    if (index === letters.length) {
      return currentSum === 0 ? { ...assignment } : null;
    }

    const letter = letters[index];
    const weight = weights[letter];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;
      used[d] = true;
      assignment[letter] = d;
      const res = backtrack(index + 1, currentSum + d * weight);
      if (res) return res;
      used[d] = false;
      delete assignment[letter];
    }
    return null;
  }

  return backtrack(0, 0);
};
```

This looks good. Let me test it mentally with SEND + MORE = MONEY.

Letters (order depends on Object.keys insertion order):
- From SEND: S(1000), E(100), N(10), D(1)
- From MORE: M(1000), O(100), R(10), E(1) → E becomes 100+1=101
- From MONEY (subtract): M(10000)→M=1000-10000=-9000, O(1000)→O=100-1000=-900, N(100)→N=10-100=-90, E(10)→E=101-10=91, Y(1)→Y=-1

So:
- S: 1000
- E: 91
- N: -90
- D: 1
- M: -9000
- O: -900
- R: 10
- Y: -1

The solution S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2:
- 1000*9 = 9000
- 91*5 = 455
- -90*6 = -540
- 1*7 = 7
- -9000*1 = -9000
- -900*0 = 0
- 10*8 = 80
- -1*2 = -2

Sum: 9000 + 455 - 540 + 7 - 9000 + 0 + 80 - 2 = 
9000 - 9000 = 0
455 - 540 = -85
-85 + 7 = -78
-78 + 80 = 2
2 - 2 = 0. ✓

The solution is correct.

Let me also make sure the leading zero check works. S and M are leading. In the solution, S=9, M=1, both non-zero. Good.

Now let me also think about whether the function should return undefined or throw when no solution. The problem doesn't specify, but typically returning undefined is fine. Let me return undefined.

Actually, let me reconsider. Some test suites expect the function to return the mapping object. Let me make sure I return the right format.

The expected output format is a mapping like `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }`. My solution returns `{ ...assignment }` which is exactly this format.

Let me finalize.

Wait, I should double-check: what about the case where the puzzle might not have any words? The `if (!words) return undefined;` handles that.

Also, what if there's only one word (no `=`)? Then `words.slice(0, -1)` is empty and `words[words.length - 1]` is the single word. The weights would all be negative. The sum would be 0 only if all digits are 0, which isn't possible with distinct digits. So it returns undefined. That's fine.

Let me also think about performance for larger puzzles. If there are 12 letters, 12! = 479M, which is too slow. But most alphametics puzzles have ≤ 10 unique letters. Let me add a small optimization to handle larger cases.

Actually, let me add early termination based on remaining weights. Hmm, this is complex. Let me think.

A common optimization: at each step, compute the maximum and minimum possible contribution of the remaining letters, and if currentSum + max < 0 or currentSum + min > 0, prune. But this requires knowing the remaining weights.

Let me add this optimization:

```javascript
export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) return undefined;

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
  const leading = new Set(words.map(w => w[0]));
  const n = letters.length;

  // Precompute suffix max/min sums for pruning.
  // suffixMax[i] = max possible sum from letters[i..n-1] using distinct digits
  // suffixMin[i] = min possible sum from letters[i..n-1] using distinct digits
  // This is complex; let me use a simpler approach.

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
      const res = backtrack(index + 1, currentSum + d * weight);
      if (res) return res;
      used[d] = false;
      delete assignment[letter];
    }
    return null;
  }

  return backtrack(0, 0);
};
```

I'll keep it simple without the complex pruning. The straightforward approach should work for typical puzzles.

Actually, let me add a reasonable pruning optimization that's not too complex. I'll sort letters by absolute weight in descending order and add a simple bound check.

Hmm, but the bound check with used digits is complex. Let me just keep the simple version. It's clean and correct.

Actually, let me reconsider. The simple version with incremental sum should be efficient enough. Let me finalize it.

Let me also reconsider whether I need to handle the case where the same letter appears multiple times in a word (which it does, and my weight computation handles it correctly since I add for each occurrence).

Let me finalize the solution.

One more consideration: the return type. Let me make sure I return an object, not something else.

Final solution:

```javascript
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
      const result = backtrack(index + 1, currentSum + d * weight);
      if (result) return result;
      used[d] = false;
      delete assignment[letter];
    }
    return null;
  }

  return backtrack(0, 0);
};
```

This is my final solution. Let me review it once more.

- Parse words: correct.
- Compute weights: correct.
- Backtracking with incremental sum: correct.
- Leading zero check: correct.
- Return mapping: correct.

I'm confident in this solution.

Let me double-check the `Math.pow(10, place)` - for place up to ~18 (if words are very long), Math.pow returns a float. For very long numbers, this could lose precision. But typical puzzles have short words. To be safe, I could use a BigInt or integer multiplication. Let me use integer multiplication to avoid precision issues.

Actually, let me use a running product approach for computing place values. Or I could compute 10^place as an integer. For place up to 18, 10^18 is within the safe integer range (2^53 ≈ 9 * 10^15). So 10^16 is fine, 10^17 and 10^18 might lose precision. Let me use a safer approach.

Actually, for typical alphametics puzzles, words are short (≤ 10 chars). 10^9 is fine. Let me not worry about extreme cases but still use integer arithmetic.

Let me compute place values with a loop or Math.pow. Math.pow(10, place) returns a number. For place ≤ 15, it's exact. Good enough.

Actually, to be safe and clean, let me compute the number for each word directly and store the weight as an integer.

Hmm, let me just keep Math.pow. It's fine for typical cases.

Let me finalize.

Actually, I realize there might be an issue with how I handle the leading zero check combined with the weight approach. Let me re-verify: the leading check is `if (d === 0 && leading.has(letter)) continue;`. This correctly prevents leading letters from being 0. Good.

Final answer.