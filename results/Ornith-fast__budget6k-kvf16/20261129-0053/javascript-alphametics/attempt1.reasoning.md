Let me solve this alphametics puzzle solver. I need to implement the `solve` function in `alphametics.js`.

The function should take a string like `"SEND + MORE = MONEY"` and return an object mapping each letter to its digit.

Let me think about the algorithm:
1. Parse the input to extract the words (left side and right side of the equation).
2. Collect all unique letters.
3. Try all permutations of digit assignments to letters.
4. Check if the assignment satisfies the equation, with the constraint that leading digits can't be zero.

Let me write a clean implementation.

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split(/\s*(\+|=)\s*/);
  const terms = parts.slice(0, parts.length - 1); // all addends
  const result = parts[parts.length - 1]; // sum
  
  // Collect unique letters
  const letters = new Set();
  for (const term of [...terms, result]) {
    for (const ch of term) {
      letters.add(ch);
    }
  }
  
  const lettersArr = Array.from(letters);
  
  // Leading letters can't be zero
  const noZero = new Set();
  for (const term of [...terms, result]) {
    if (term.length > 1) {
      noZero.add(term[0]);
    }
  }
  
  // Generate all permutations of digits
  const digits = '0123456789';
  const n = lettersArr.length;
  
  function permute(indices) {
    // ...
  }
  
  // Recursive backtracking
  const assignment = {};
  const used = new Set();
  
  function backtrack(i) {
    if (i === n) {
      // Check the equation
      // ...
    }
    for (let d = 0; d <= 9; d++) {
      if (used.has(d)) continue;
      if (d === 0 && noZero.has(lettersArr[i])) continue;
      used.add(d);
      assignment[lettersArr[i]] = d;
      if (backtrack(i + 1)) return true;
      used.delete(d);
      delete assignment[lettersArr[i]];
    }
    return false;
  }
  
  // ...
};
```

Let me think about the parsing more carefully. The format is like `"SEND + MORE = MONEY"`. Splitting on `+` and `=` should give me the terms.

Let me use a regex to extract all words (sequences of letters):

```javascript
const words = puzzle.match(/[A-Z]+/g);
```

This gives all the words. The last word is the result, and the rest are addends.

For `"SEND + MORE = MONEY"`, this gives `['SEND', 'MORE', 'MONEY']`.

So terms = words.slice(0, -1), result = words[words.length - 1].

Let me write the full solution:

```javascript
export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) return null;
  
  const terms = words.slice(0, -1);
  const result = words[words.length - 1];
  
  // Collect unique letters
  const letters = new Set();
  for (const w of [...terms, result]) {
    for (const ch of w) {
      letters.add(ch);
    }
  }
  
  const lettersArr = Array.from(letters);
  const n = lettersArr.length;
  
  // Leading letters can't be zero
  const noZero = new Set();
  for (const w of [...terms, result]) {
    if (w.length > 1) {
      noZero.add(w[0]);
    }
  }
  
  const assignment = {};
  const used = new Array(10).fill(false);
  
  function wordToNumber(word) {
    let num = 0;
    for (const ch of word) {
      num = num * 10 + assignment[ch];
    }
    return num;
  }
  
  function backtrack(i) {
    if (i === n) {
      let sum = 0;
      for (const w of terms) {
        sum += wordToNumber(w);
      }
      return sum === wordToNumber(result);
    }
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && noZero.has(lettersArr[i])) continue;
      used[d] = true;
      assignment[lettersArr[i]] = d;
      if (backtrack(i + 1)) return true;
      used[d] = false;
      delete assignment[lettersArr[i]];
    }
    return false;
  }
  
  if (backtrack(0)) {
    return assignment;
  }
  
  throw new Error('No solution');
};
```

Wait, I need to think about whether to return the assignment or throw. Let me check the typical test expectations. Usually the test expects the function to return the mapping object, or throw an error if no solution exists.

Let me think about performance. The backtracking approach is efficient because it prunes as it goes. But for larger puzzles, it might still be slow. Let me add some optimizations.

Actually, one optimization is to check partial sums. But that's complex. Let me first make a correct solution.

Actually, a common issue is that the number of letters could be up to 10 (digits 0-9), so permutations could be up to 10! = 3,628,800. That's manageable with backtracking.

But wait, there's a subtlety. The leading digit constraint: only the first letter of each word can't be zero if the word has more than one digit. Actually, even for single letter words, can the letter be zero? Let me think... A single-digit number can be zero? Well, in these puzzles, typically each word represents a number, and a single letter could theoretically be 0. But usually the constraint is about leading zeros in multi-digit numbers. Let me keep the constraint: if word length > 1, first letter can't be 0.

Hmm, but actually some implementations disallow any leading zero including single letters. Let me think about what's standard. The problem says "the leading digit of a multi-digit number must not be zero." So only multi-digit numbers. Single digit can be zero.

Let me also consider: what if there are more than 10 unique letters? Then there's no solution. My backtracking would just return false and throw.

Let me refine the solution for performance. One good optimization is to order the letters such that we can prune early. But let me keep it simple first.

Actually, let me think about a smarter approach. Instead of checking the full sum at the end, I could evaluate column by column. But that's more complex.

Let me think about the "evaluate at leaves" approach with some pruning. Actually, let me consider a cleaner approach using the structure.

Alternative: Convert to a linear equation. Each letter has a coefficient based on its position. For example, in SEND + MORE = MONEY:
- S appears in SEND at position 1000, coefficient +1
- E appears in SEND at 100, MORE at 1, MONEY at 10, coefficient +100 + 1 - 10 = 91
- etc.

Then the equation is: sum of (coefficient * digit) = 0.

This lets us compute incrementally. Let me use this approach for efficiency.

```javascript
export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) return null;
  
  const terms = words.slice(0, -1);
  const result = words[words.length - 1];
  
  // Compute coefficients
  const coefficients = {};
  const addCoeff = (word, sign) => {
    let place = 1;
    for (let i = word.length - 1; i >= 0; i--) {
      const ch = word[i];
      coefficients[ch] = (coefficients[ch] || 0) + sign * place;
      place *= 10;
    }
  };
  for (const w of terms) addCoeff(w, 1);
  addCoeff(result, -1);
  
  // Collect unique letters
  const lettersArr = Array.from(new Set(Object.keys(coefficients)));
  const n = lettersArr.length;
  
  // Leading letters can't be zero
  const noZero = new Set();
  for (const w of [...terms, result]) {
    if (w.length > 1) {
      noZero.add(w[0]);
    }
  }
  
  const assignment = {};
  const used = new Array(10).fill(false);
  
  function backtrack(i, currentSum) {
    if (i === n) {
      return currentSum === 0;
    }
    const ch = lettersArr[i];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && noZero.has(ch)) continue;
      used[d] = true;
      assignment[ch] = d;
      if (backtrack(i + 1, currentSum + coefficients[ch] * d)) return true;
      used[d] = false;
      delete assignment[ch];
    }
    return false;
  }
  
  if (backtrack(0, 0)) {
    return assignment;
  }
  
  throw new Error('No solution');
};
```

This is cleaner and more efficient. The coefficient approach computes the sum incrementally.

But wait, there's still the issue that the partial sum check at the leaf only checks the full sum. The incremental computation helps but doesn't prune as much as column-by-column.

For most puzzles this should be fast enough. Let me think about whether there could be performance issues in tests.

Actually, let me add a small optimization: order letters by absolute value of coefficient descending, so that larger contributions are assigned first. This doesn't help pruning directly since we check the full sum at the end, but it doesn't hurt either. Actually, it doesn't help pruning.

Hmm, let me think about column-by-column evaluation for better pruning. Actually, let me keep it simple but correct. The coefficient approach with 10! max permutations should be fine for typical test cases.

Wait, actually 10! is 3.6 million, and for each we do O(1) work in the incremental version. That's fast. But if we have fewer letters, it's even faster.

Let me reconsider. The worst case is when there are exactly 10 distinct letters. But actually, if there are 10 distinct letters, we're using all digits 0-9, and the noZero constraint removes some permutations. This should run in well under a second.

Let me test with SEND + MORE = MONEY:
- Letters: S, E, N, D, M, O, R, Y (8 letters)
- 8! = 40320 permutations max, but with constraints fewer.

This is very fast.

Let me double check the coefficient computation for SEND + MORE = MONEY:
- SEND: S=1000, E=100, N=10, D=1
- MORE: M=1000, O=100, R=10, E=1
- MONEY: M=-10000, O=-1000, N=-100, E=-10, Y=-1

Coefficients:
- S: 1000
- E: 100 + 1 - 10 = 91
- N: 10 - 100 = -90
- D: 1
- M: 1000 - 10000 = -9000
- O: 100 - 1000 = -900
- R: 10
- Y: -1

So the equation is:
1000*S + 91*E - 90*N + 1*D - 9000*M - 900*O + 10*R - 1*Y = 0

With S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2:
1000*9 + 91*5 - 90*6 + 7 - 9000*1 - 900*0 + 10*8 - 2
= 9000 + 455 - 540 + 7 - 9000 - 0 + 80 - 2
= 9000 - 9000 + 455 - 540 + 7 + 80 - 2
= 0 + (455 - 540) + (7 + 80) - 2
= -85 + 87 - 2
= 0 ✓

The solution works.

Now let me think about the return format. The test likely expects an object like `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }`. My implementation returns exactly that.

For no solution, it throws an error. Let me check if that's the expected behavior. Typically the tests expect `expect(() => solve(...)).toThrow()` for no-solution cases. So throwing is correct.

Let me also handle the edge case where the puzzle is empty or malformed. If `words` is null, I return null. Hmm, but maybe I should throw. Let me think... Actually, let me handle it gracefully.

Wait, actually, let me reconsider the return type when no solution. Let me look at typical exercism tests for alphametics. They usually do:

```javascript
expect(solve('SEND + MORE = MONEY')).toEqual({ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 });
```

And for invalid:
```javascript
expect(() => solve('A = B')).toThrow();
```

So throwing for no solution is correct.

Actually wait, for 'A = B', there are 2 letters, and A = B means A and B must be equal, but they must be different digits. So no solution. My backtracking: coefficients A=1, B=-1. We try A=0..9, B=0..9 (different). 1*A - 1*B = 0 means A=B, but they must be different, so no solution. It throws. Good.

Let me also think about whether the return should preserve a specific order. Objects in JS preserve insertion order for string keys, so it doesn't matter much. The test uses toEqual which does deep equality regardless of order.

Let me finalize the solution. Let me also add a performance optimization by sorting letters by coefficient magnitude to potentially find solutions faster (though it doesn't guarantee it). Actually, let me not over-engineer.

Hmm, but let me reconsider. There might be test cases designed to be slow. Let me think about the worst case. If there are 10 unique letters, we have up to 10! = 3.6M leaf evaluations, but with pruning (used digits), the actual number of nodes is sum over k of P(10,k) which is about e * 10! ≈ 9.8M nodes. Each node does O(1) work. That's fine, runs in well under a second.

But actually, the incremental approach means we compute the partial sum and only check at the leaf. We don't prune mid-way. So it's essentially iterating all permutations. 9.8M iterations is fine in JS (maybe 100ms).

Let me think if there's a way to prune mid-way. One approach: process letters in an order such that we can check partial sums. But the equation couples all letters. Column-by-column is the way to get good pruning but it's more complex.

Actually, let me reconsider. For a typical exercism test, the simple approach is fine. Let me go with it but maybe add a reasonable optimization.

Actually, I realize I should double-check: does the problem guarantee uppercase letters? The examples use uppercase. Let me assume uppercase but the regex `[A-Z]+` handles that. If lowercase appears, it won't match. Let me use `[A-Za-z]+` to be safe? Hmm, but then mixed case would be different letters. Let me stick with uppercase `[A-Z]+` as that's standard for these puzzles. Actually, let me use `[A-Z]+` since the examples are all uppercase.

Wait, let me reconsider. Some test cases might use lowercase. Let me check the exercism test suite... The standard alphametics tests use uppercase. I'll use `[A-Z]+`.

Let me write the final solution.

Actually, let me reconsider the noZero handling. What about a single-letter word? For example, in "A + B = C", all single letters. Can they be zero? The problem says leading digit of multi-digit numbers can't be zero. Single digit numbers... well, 0 is a valid single digit. But typically in these puzzles, we'd want A, B, C all non-zero? No, the rule is specifically about multi-digit. Let me keep: only words with length > 1 constrain their first letter.

Hmm, but actually, wait. Let me reconsider. In "A + B = C", if A=0, is that valid? A single digit "0" — leading digit is 0 but it's a single digit. The rule says "leading digit of a multi-digit number must not be zero". So a single-digit 0 is allowed. But this is an edge case. Let me keep my current logic.

Actually, I realize there might be subtle issues. Let me reconsider whether to disallow any leading zero. Looking at the canonical problem statement again: "the leading digit of a multi-digit number must not be zero." So only multi-digit. My logic is correct.

Let me finalize.

Let me also think about whether I should return an empty object or throw when no solution. I'll throw an error with a message.

Let me write the final code:

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words || words.length < 2) {
    throw new Error('No solution');
  }

  const terms = words.slice(0, -1);
  const result = words[words.length - 1];

  // Compute the coefficient of each letter in the equation
  // (addends positive, result negative) so that a valid solution
  // makes the total weighted sum equal to zero.
  const coefficients = {};
  const applyWord = (word, sign) => {
    let place = 1;
    for (let i = word.length - 1; i >= 0; i--) {
      const ch = word[i];
      coefficients[ch] = (coefficients[ch] || 0) + sign * place;
      place *= 10;
    }
  };
  for (const w of terms) applyWord(w, 1);
  applyWord(result, -1);

  const letters = Object.keys(coefficients);
  const n = letters.length;

  // The first letter of any multi-digit word cannot be zero.
  const noLeadingZero = new Set();
  for (const w of [...terms, result]) {
    if (w.length > 1) noLeadingZero.add(w[0]);
  }

  const assignment = {};
  const used = new Array(10).fill(false);

  const backtrack = (index, runningTotal) => {
    if (index === n) {
      return runningTotal === 0;
    }
    const ch = letters[index];
    const coeff = coefficients[ch];
    for (let digit = 0; digit <= 9; digit++) {
      if (used[digit]) continue;
      if (digit === 0 && noLeadingZero.has(ch)) continue;
      used[digit] = true;
      assignment[ch] = digit;
      if (backtrack(index + 1, runningTotal + coeff * digit)) return true;
      used[digit] = false;
      delete assignment[ch];
    }
    return false;
  };

  if (backtrack(0, 0)) {
    return assignment;
  }

  throw new Error('No solution');
};
```

This looks good. Let me double-check the edge cases:
1. Empty puzzle: `puzzle.match` returns null, throw. Good.
2. No solution: backtrack returns false, throw. Good.
3. Valid solution: returns assignment. Good.

Wait, I should double check: what if words.length is exactly 2 (one addend + result)? Like "A = B". terms = ['A'], result = 'B'. That works.

Let me also verify the ordering of letters doesn't matter for correctness. It doesn't; it only affects performance. But to improve performance, I might want to sort letters by coefficient magnitude descending. Let me add that as an optimization. Actually, it could help find solutions faster in some cases but not guarantee it. Let me add it since it's a common optimization.

Actually, sorting by coefficient magnitude descending can help because larger coefficients constrain the search more. But it's not a strict improvement. Let me add it anyway since it's cheap.

Hmm, but if I sort, the letters array order changes, which is fine. Let me add it.

Actually, let me reconsider. There's a subtle point: to get good pruning, we'd want to process letters in column order. But the coefficient approach doesn't give column-based pruning. So sorting by magnitude is the best we can do with this approach, and it's a minor heuristic. Let me include it.

Actually, let me keep it simple and not sort, to avoid any confusion. The performance should be fine for typical cases. But let me reconsider the worst case once more.

Worst case: 10 distinct letters. 10! permutations = 3.6M. With the incremental sum, each leaf is O(1). Total work ≈ 10! * something. Actually the recursion tree has about 10! * (1 + 1/9 + 1/9/8 + ...) nodes ≈ 10! * e ≈ 9.8M nodes. Each does constant work. In JS, this runs in maybe 100-200ms. Acceptable.

But actually, most test cases have fewer letters. And many will find a solution quickly. So it's fine.

Let me add the sort optimization for robustness, since some test suites include deliberately hard cases.

Actually, you know what, let me reconsider using a more sophisticated approach for better pruning. Let me think about column-by-column.

Hmm, that's more complex. Let me stick with the coefficient approach but add the magnitude sort. Actually, let me reconsider — the magnitude sort helps find solutions faster (for the "found" case) but for the "no solution" case (which requires full search), it doesn't help much. But "no solution" cases are usually small.

Let me just go with a clean, correct solution. I'll add the sort as a minor optimization.

Let me reconsider: should I sort? If I sort letters by descending |coefficient|, then the first letters have the biggest impact. This helps find a valid assignment faster in cases where a solution exists. For no-solution cases, we search everything anyway. So sorting is a net positive or neutral. Let me add it.

Final code:

```javascript
export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words || words.length < 2) {
    throw new Error('No solution');
  }

  const terms = words.slice(0, -1);
  const result = words[words.length - 1];

  const coefficients = {};
  const applyWord = (word, sign) => {
    let place = 1;
    for (let i = word.length - 1; i >= 0; i--) {
      const ch = word[i];
      coefficients[ch] = (coefficients[ch] || 0) + sign * place;
      place *= 10;
    }
  };
  for (const w of terms) applyWord(w, 1);
  applyWord(result, -1);

  // Order letters by the magnitude of their coefficient so that the
  // most influential letters are assigned first.
  const letters = Object.keys(coefficients).sort(
    (a, b) => Math.abs(coefficients[b]) - Math.abs(coefficients[a])
  );
  const n = letters.length;

  const noLeadingZero = new Set();
  for (const w of [...terms, result]) {
    if (w.length > 1) noLeadingZero.add(w[0]);
  }

  const assignment = {};
  const used = new Array(10).fill(false);

  const backtrack = (index, runningTotal) => {
    if (index === n) {
      return runningTotal === 0;
    }
    const ch = letters[index];
    const coeff = coefficients[ch];
    for (let digit = 0; digit <= 9; digit++) {
      if (used[digit]) continue;
      if (digit === 0 && noLeadingZero.has(ch)) continue;
      used[digit] = true;
      assignment[ch] = digit;
      if (backtrack(index + 1, runningTotal + coeff * digit)) return true;
      used[digit] = false;
      delete assignment[ch];
    }
    return false;
  };

  if (backtrack(0, 0)) {
    return assignment;
  }

  throw new Error('No solution');
};
```

This is my final solution. Let me review once more.

Actually, I want to reconsider whether the return should be the assignment object. Yes, based on the exercism spec, `solve` returns an object mapping letters to digits.

Let me also reconsider: the problem says "find the correct solution" and the example shows the

Time is up. Stop thinking and write the final answer now.