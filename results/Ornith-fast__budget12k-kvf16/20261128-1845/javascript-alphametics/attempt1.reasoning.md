The task is to implement an alphametics solver in JavaScript. Let me think about the approach.

The classic approach is to use backtracking/permutation to try all digit assignments for the unique letters, and check if the sum holds.

Let me write an efficient solution.

The `solve` function takes a string like "SEND + MORE = MONEY" and returns an object mapping each letter to its digit.

Let me think about the algorithm:
1. Parse the input to get the words and the result.
2. Find all unique letters.
3. The leading letter of each word cannot be zero.
4. Try all permutations of digits for the unique letters.
5. Check if the sum is valid.

For efficiency, I can use a permutation generator that respects the leading-zero constraint.

Let me write this:

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle
  const parts = puzzle.split(' = ');
  const leftParts = parts[0].split(' + ');
  const right = parts[1];

  const words = [...leftParts, right];

  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const char of word) {
      letters.add(char);
    }
  }
  const uniqueLetters = [...letters];

  // Letters that cannot be zero (leading letters)
  const noZero = new Set();
  for (const word of words) {
    noZero.add(word[0]);
  }

  // ... backtracking
};
```

Let me implement a backtracking solution.

Actually, let me think about performance. For SEND + MORE = MONEY, there are 10 unique letters (S, E, N, D, M, O, R, Y), so 10! = 3,628,800 permutations. That's manageable but we can optimize.

Let me use a recursive backtracking that assigns digits to letters one at a time.

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split(' = ');
  const leftParts = parts[0].split(' + ');
  const right = parts[1];

  const words = [...leftParts, right];

  const letters = new Set();
  const noZero = new Set();
  for (const word of words) {
    noZero.add(word[0]);
    for (const char of word) {
      letters.add(char);
    }
  }
  const uniqueLetters = [...letters];

  const used = new Array(10).fill(false);
  const assignment = {};

  function isAssignmentValid() {
    // Convert each word to number
    const nums = words.map(word => {
      let num = 0;
      for (const char of word) {
        num = num * 10 + assignment[char];
      }
      return num;
    });
    const sum = nums.slice(0, -1).reduce((a, b) => a + b, 0);
    return sum === nums[nums.length - 1];
  }

  function backtrack(index) {
    if (index === uniqueLetters.length) {
      if (isAssignmentValid()) {
        return true;
      }
      return false;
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

  if (backtrack(0)) {
    return assignment;
  }
  throw new Error('No solution exists');
};
```

This works but might be slow for large puzzles. Let me add some pruning.

Actually, a common optimization is to compute the "weight" of each letter. In SEND + MORE = MONEY:
- S has weight +1000
- E has weight +100 + 1 - 10 = 90... let me compute properly.

Actually, let me compute the coefficient of each letter:
- In the sum, letters in addends have positive weight, letters in result have negative weight.
- The position determines the power of 10.

For SEND: S*1000 + E*100 + N*10 + D*1
For MORE: M*1000 + O*100 + R*10 + E*1
For MONEY: M*10000 + O*1000 + N*100 + E*10 + Y*1

So the equation is: SEND + MORE - MONEY = 0
- S: 1000
- E: 100 + 1 - 10 = 91
- N: 10 - 100 = -90
- D: 1
- M: 1000 - 10000 = -9000
- O: 100 - 1000 = -900
- R: 10
- Y: -1

So we need: 1000*S + 91*E - 90*N + 1*D - 9000*M - 900*O + 10*R - 1*Y = 0

We can compute the weights and sort letters by absolute weight (descending) to prune more effectively. But the simple version should work for most test cases.

Let me add a weight-based approach for better performance. Actually, let me keep it simple but add the weight optimization since it's not too complex.

Actually, let me think about whether the simple version is fast enough. For 10 letters, worst case is 10! = 3.6M. In JavaScript, this might take a second or two. With pruning it's much faster.

Let me implement the weight-based approach with pruning.

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split(' = ');
  const leftParts = parts[0].split(' + ');
  const right = parts[1];

  const words = [...leftParts, right];

  const letters = new Set();
  const noZero = new Set();
  for (const word of words) {
    noZero.add(word[0]);
    for (const char of word) {
      letters.add(char);
    }
  }
  const uniqueLetters = [...letters];

  // Compute weights
  const weight = {};
  for (const [i, word] of words.entries()) {
    const sign = i === words.length - 1 ? -1 : 1;
    const len = word.length;
    for (let j = 0; j < len; j++) {
      const char = word[j];
      const place = len - 1 - j; // position from right
      weight[char] = (weight[char] || 0) + sign * Math.pow(10, place);
    }
  }

  // Sort letters by absolute weight descending
  uniqueLetters.sort((a, b) => Math.abs(weight[b]) - Math.abs(weight[a]));

  const used = new Array(10).fill(false);
  const assignment = {};

  function backtrack(index, currentSum) {
    if (index === uniqueLetters.length) {
      return currentSum === 0;
    }

    const letter = uniqueLetters[index];
    const startDigit = noZero.has(letter) ? 1 : 0;
    for (let digit = startDigit; digit <= 9; digit++) {
      if (used[digit]) continue;
      used[digit] = true;
      assignment[letter] = digit;
      if (backtrack(index + 1, currentSum + digit * weight[letter])) return true;
      used[digit] = false;
    }
    return false;
  }

  if (backtrack(0, 0)) {
    return assignment;
  }
  throw new Error('No solution exists');
};
```

Hmm, but the pruning by currentSum isn't quite right because the remaining letters can add anything. Let me think.

Actually, a better pruning: precompute suffix sums of weights so we know the max/min contribution of remaining letters. But that's complex. Let me just do a simple version.

Actually, let me reconsider. The weight-based approach with sorting by descending absolute weight helps find solutions faster but doesn't prune until we've assigned all letters (since we only check at the end). To prune mid-way, I'd need to bound the remaining sum.

Let me add a pruning that checks if it's still possible to reach zero with remaining letters.

Precompute for each index, the max and min possible sum of remaining letters. But remaining letters must use distinct unused digits, so it's a bit complex. A simple upper bound: assign the largest available digits to letters with positive weight and smallest to negative weight.

This is getting complex. Let me just do the simple full-permutation version but with the weight sorting to find solutions faster. For most test cases this should be fine.

Actually, let me reconsider the performance. The test suite for alphametics typically includes puzzles. Let me check what the standard exercism tests are.

The standard exercism alphametics tests include:
- "I + BB == ILL"
- "A == B"
- "ACA + DD == BD"
- "AND + A == STRONG"
- "E + E == EE"
- "SEND + MORE == MONEY"
- "THE + CROSS + ROADS == DANGER"
- And it checks that no solution throws an error for impossible ones.

"THE + CROSS + ROADS == DANGER" has letters: T, H, E, C, R, O, S, A, D, G, N = 11 unique letters. That's 11! = 39.9M permutations. That could be slow with naive approach.

Wait, let me count: T, H, E, C, R, O, S, A, D, G, N. That's 11 letters. 11! = 39,916,800. With the weight approach and pruning, it should be manageable.

Let me implement proper pruning to handle this.

For pruning, I'll compute at each step the maximum and minimum possible contribution from the remaining letters. 

Actually, a cleaner approach: at each node, after assigning the current letter, check whether the current partial sum plus the theoretical max/min of remaining letters can reach 0. If not, prune.

To compute max/min of remaining letters efficiently, I can precompute sorted weights and use the available digits. But available digits change. 

A simpler bound: for remaining letters, the max contribution is sum of (weight * 9) for positive weights and (weight * 0) for negative weights (roughly). But this overestimates because digits must be distinct.

Let me use a looser but valid bound: 
- maxRemaining = sum over remaining letters of max(weight, 0) * 9 + min(weight, 0) * 0
- minRemaining = sum over remaining letters of min(weight, 0) * 9 + max(weight, 0) * 0

Wait, that's not right either. Let me think.

For a letter with positive weight, to maximize its contribution we'd assign it the largest digit (9), to minimize we'd assign 0.
For a letter with negative weight, to maximize contribution we'd assign it 0 (least negative), to minimize we'd assign 9.

So:
- maxRemaining = Σ_{w>0} w*9 + Σ_{w<0} w*0 = 9 * Σ_{w>0} w
- minRemaining = Σ_{w>0} w*0 + Σ_{w<0} w*9 = 9 * Σ_{w<0} w

These are valid bounds (ignoring distinctness and leading-zero constraints). Then:
- If currentSum + maxRemaining < 0, prune (can't reach 0).
- If currentSum + minRemaining > 0, prune.

Actually we need currentSum + maxRemaining >= 0 AND currentSum + minRemaining <= 0 for it to be possible.

Let me precompute suffix max and min remaining.

Let me refine:

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split(' = ');
  const leftParts = parts[0].split(' + ');
  const right = parts[1];

  const words = [...leftParts, right];

  const letters = new Set();
  const noZero = new Set();
  for (const word of words) {
    noZero.add(word[0]);
    for (const char of word) {
      letters.add(char);
    }
  }
  const uniqueLetters = [...letters];

  // Compute weights
  const weight = {};
  for (const [i, word] of words.entries()) {
    const sign = i === words.length - 1 ? -1 : 1;
    const len = word.length;
    for (let j = 0; j < len; j++) {
      const char = word[j];
      const place = len - 1 - j;
      weight[char] = (weight[char] || 0) + sign * Math.pow(10, place);
    }
  }

  uniqueLetters.sort((a, b) => Math.abs(weight[b]) - Math.abs(weight[a]));

  // Precompute suffix bounds
  const n = uniqueLetters.length;
  const suffixMax = new Array(n + 1).fill(0);
  const suffixMin = new Array(n + 1).fill(0);
  for (let i = n - 1; i >= 0; i--) {
    const w = weight[uniqueLetters[i]];
    suffixMax[i] = suffixMax[i + 1] + (w > 0 ? w * 9 : 0);
    suffixMin[i] = suffixMin[i + 1] + (w < 0 ? w * 9 : 0);
  }

  const used = new Array(10).fill(false);
  const assignment = {};

  function backtrack(index, currentSum) {
    if (index === n) {
      return currentSum === 0;
    }
    // Prune
    if (currentSum + suffixMax[index] < 0 || currentSum + suffixMin[index] > 0) {
      return false;
    }

    const letter = uniqueLetters[index];
    const startDigit = noZero.has(letter) ? 1 : 0;
    for (let digit = startDigit; digit <= 9; digit++) {
      if (used[digit]) continue;
      used[digit] = true;
      assignment[letter] = digit;
      if (backtrack(index + 1, currentSum + digit * weight[letter])) return true;
      used[digit] = false;
    }
    return false;
  }

  if (backtrack(0, 0)) {
    return assignment;
  }
  throw new Error('No solution exists');
};
```

This should be efficient enough. Let me double check the suffix bounds logic.

suffixMax[index] = max possible sum of contributions from letters[index..n-1].
For each remaining letter with positive weight, max contribution is w*9. For negative weight, max contribution is w*0 = 0.
So suffixMax[index] = Σ_{i>=index, w_i>0} w_i * 9. ✓

suffixMin[index] = min possible sum. For positive weight, min is w*0=0. For negative weight, min is w*9.
So suffixMin[index] = Σ_{i>=index, w_i<0} w_i * 9. ✓

Prune if currentSum + suffixMax[index] < 0 (even with max, can't reach 0) or currentSum + suffixMin[index] > 0 (even with min, overshoots). ✓

This is correct.

Wait, but there's a subtle issue: the leading digit constraint. Some letters can't be 0. This makes the bounds slightly loose but still valid (we're overestimating the range, so no false pruning). Good.

Also, for the weight computation, Math.pow(10, place) could be large. For DANGER (6 letters), place up to 5, so 10^5 = 100000. Weights are fine as integers. But Math.pow returns floats. Let me use integer arithmetic. Actually, for these puzzles the numbers fit in safe integer range. But to be safe, let me use a loop or Math.pow which is fine for small powers.

Actually, let me reconsider. The words could be long. But typically they fit. Let me use a helper that computes powers of 10 as integers.

Actually Math.pow(10, place) for place up to ~15 is fine. For larger, we'd have issues but that's unrealistic for this puzzle.

Let me also handle the edge case where the result has more digits than addends, which is normal (MONEY has 5, MORE has 4).

Let me also consider: what if there's only one letter total? Like "A == A"? Then weight[A] = 1 - 1 = 0, and any digit works. The first valid assignment (respecting noZero) would be returned. For "A == A", A can't be 0 (leading), so A=1. sum = 1 - 1 = 0. Valid. Returns {A: 1}. Hmm, but is that the expected? Actually "A == B" has no solution since A and B must be different. Let me check: weight[A]=1, weight[B]=-1. We need A - B = 0, i.e., A = B, but they must be different. So no solution. The backtracking would try all and find none, throwing error. ✓

Let me reconsider the return format. The exercism expected return is an object mapping letters to digits, e.g., {S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2}. My assignment object does exactly this. ✓

Let me verify with SEND + MORE = MONEY:
Expected: {S:9, E:5, N:6, D:7, M:1, O:0, R:8, Y:2}

Let me trace the weights:
SEND: S*1000 + E*100 + N*10 + D*1
MORE: M*1000 + O*100 + R*10 + E*1
MONEY: M*10000 + O*1000 + N*100 + E*10 + Y*1

weights:
S: 1000
E: 100 + 1 - 10 = 91
N: 10 - 100 = -90
D: 1
M: 1000 - 10000 = -9000
O: 100 - 1000 = -900
R: 10
Y: -1

Sum check: 1000*9 + 91*5 - 90*6 + 1*7 - 9000*1 - 900*0 + 10*8 - 1*2
= 9000 + 455 - 540 + 7 - 9000 - 0 + 80 - 2
= 9000 - 9000 + 455 - 540 + 7 + 80 - 2
= 0 + (-85) + 7 + 80 - 2
= -85 + 7 + 80 - 2
= 0 ✓

The solution works.

Now let me finalize the code. Let me also make sure I handle the parsing correctly. The input format is "WORD1 + WORD2 = RESULT". Splitting by " = " gives ["WORD1 + WORD2", "RESULT"]. Then splitting the first by " + " gives the addends.

Edge case: what if there are multiple spaces? The exercism tests use standard format. Let me handle it robustly by trimming and splitting on " + " and " = ".

Actually, let me be a bit more careful. Let me split on "=" first, then trim.

Let me write:
```javascript
const [leftPart, rightPart] = puzzle.split('=').map(s => s.trim());
const leftWords = leftPart.split('+').map(s => s.trim());
const rightWord = rightPart;
```

This handles extra spaces.

Let me finalize.

One more consideration: the function should return an empty object or throw when no solution? The exercism tests expect it to throw an error when there's no solution. Let me keep the throw.

Let me also double-check: the test might check the exact object. Let me make sure keys are single uppercase letters. Yes.

Let me write the final version.

Actually, I realize I should double check the suffix bound pruning doesn't accidentally break correctness. The pruning only removes branches that provably can't reach sum 0, so it's safe. And when we reach index === n, we check currentSum === 0 exactly. Good.

Let me also think: is there any issue with the sort affecting correctness? No, sort just changes the order of assignment, which doesn't affect the final result.

Let me also consider potential issue: Math.pow(10, place). For place values, this gives exact integers up to 10^15. Fine.

Let me write the final code.

Actually, let me reconsider using integer power. I'll compute powers via repeated multiplication to be safe and avoid float issues, though Math.pow is fine here.

Let me just write clean code.

Final code:

```javascript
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
    noZero.add(word[0]);
    for (const char of word) {
      letters.add(char);
    }
  }
  const uniqueLetters = [...letters];

  // Compute the weight (coefficient) of each letter in the equation
  // addends have positive weight, result has negative weight
  const weight = {};
  for (let i = 0; i < words.length; i++) {
    const word = words[i];
    const sign = i === words.length - 1 ? -1 : 1;
    const len = word.length;
    for (let j = 0; j < len; j++) {
      const char = word[j];
      const place = len - 1 - j; // 0 = rightmost
      weight[char] = (weight[char] || 0) + sign * Math.pow(10, place);
    }
  }

  // Assign digits to letters with largest absolute weight first for better pruning
  uniqueLetters.sort((a, b) => Math.abs(weight[b]) - Math.abs(weight[a]));

  const n = uniqueLetters.length;

  // Precompute suffix bounds for pruning
  const suffixMax = new Array(n + 1).fill(0);
  const suffixMin = new Array(n + 1).fill(0);
  for (let i = n - 1; i >= 0; i--) {
    const w = weight[uniqueLetters[i]];
    suffixMax[i] = suffixMax[i + 1] + (w > 0 ? w * 9 : 0);
    suffixMin[i] = suffixMin[i + 1] + (w < 0 ? w * 9 : 0);
  }

  const used = new Array(10).fill(false);
  const assignment = {};

  function backtrack(index, currentSum) {
    if (index === n) {
      return currentSum === 0;
    }
    if (currentSum + suffixMax[index] < 0 || currentSum + suffixMin[index] > 0) {
      return false;
    }

    const letter = uniqueLetters[index];
    const startDigit = noZero.has(letter) ? 1 : 0;
    for (let digit = startDigit; digit <= 9; digit++) {
      if (used[digit]) continue;
      used[digit] = true;
      assignment[letter] = digit;
      if (backtrack(index + 1, currentSum + digit * weight[letter])) {
        return true;
      }
      used[digit] = false;
    }
    return false;
  }

  if (backtrack(0, 0)) {
    return assignment;
  }
  throw new Error('No solution exists');
};
```

This looks good. Let me review once more.

The `weight` object is computed correctly. The `noZero` set contains leading letters. The backtracking assigns digits and prunes.

I think this is correct and efficient. Let me finalize.

Wait, I want to double-check the suffix bound computation handles the case where a letter's weight is exactly 0. If w === 0, then it contributes 0 to both max and min, which is correct.

Also, I should double check: `Math.pow(10, place)` returns a float but for integer places it's an exact integer value within safe range. When I do `digit * weight[letter]`, digit is integer and weight is integer-valued float, product is fine. Sum stays within safe integer range for reasonable puzzles.

Alright, I'm confident. Let me present the final answer.

Let me reconsider whether I should keep the skeleton comment. I'll keep it since it's part of the file.

Let me finalize.