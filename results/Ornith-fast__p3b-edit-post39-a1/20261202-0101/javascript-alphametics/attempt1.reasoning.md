The task is to implement an alphametics solver. Let me write a solution in JavaScript.

The classic approach is to use permutations of digits assigned to letters and check if the sum holds.

Let me think about the algorithm:
1. Extract all unique letters from the puzzle
2. Identify leading letters (first letter of each word) that cannot be zero
3. Try all permutations of digits for the letters
4. Check if the sum is valid

Let me write an efficient solution.

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split(' == ');
  const addends = parts[0].split(' + ');
  const result = parts[1];

  const letters = [...new Set(parts.join('').replace(/[^A-Za-z]/g, ''))];
  // Actually let me collect letters from all words
  
  // Leading letters
  const leading = addends.map(w => w[0]).concat(result[0]);
  
  // Try permutations
  ...
};
```

Let me be careful. The letters should be collected from all words. Let me build a regex to extract letters.

Let me write a clean solution:

```javascript
export const solve = (puzzle) => {
  const match = puzzle.match(/^([A-Z]+)\s*\+\s*([A-Z]+)\s*==\s*([A-Z]+)$/);
  // This only handles 2 addends. Let me handle general case.
};
```

Actually, let me handle the general case with multiple addends.

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split(' == ');
  const addends = parts[0].split(' + ');
  const result = parts[1];
  
  const words = [...addends, result];
  
  // Collect unique letters
  const letters = [];
  const letterSet = new Set();
  for (const word of words) {
    for (const ch of word) {
      if (!letterSet.has(ch)) {
        letterSet.add(ch);
        letters.push(ch);
      }
    }
  }
  
  if (letters.length > 10) return undefined;
  
  const leading = new Set(words.map(w => w[0]));
  
  // Generate permutations
  const digits = '0123456789'.split('');
  const assignment = {};
  const used = new Set();
  
  function wordValue(word) {
    let val = 0;
    for (const ch of word) {
      val = val * 10 + assignment[ch];
    }
    return val;
  }
  
  function backtrack(index) {
    if (index === letters.length) {
      const sum = addends.reduce((a, w) => a + wordValue(w), 0);
      if (sum === wordValue(result)) {
        return { ...assignment };
      }
      return undefined;
    }
    
    const letter = letters[index];
    for (let d = 0; d < 10; d++) {
      const digit = d.toString();
      if (used.has(digit)) continue;
      if (d === 0 && leading.has(letter)) continue;
      
      used.add(digit);
      assignment[letter] = d;
      
      const result = backtrack(index + 1);
      if (result) return result;
      
      used.delete(digit);
      delete assignment[letter];
    }
    
    return undefined;
  }
  
  return backtrack(0);
};
```

This is a reasonable solution but might be slow for some puzzles. Let me optimize a bit.

Actually, the backtracking approach with the check at the leaf level is O(10!) worst case which is about 3.6 million. That should be fine for most cases.

But we can optimize by checking partial sums. Let me think about a more optimized approach.

Actually, let me add a pruning optimization. We can check column by column.

Let me think about the column-based approach. Actually, the leaf check is fine for typical test cases. Let me keep it simple but add some optimizations.

One optimization: check the last column (units) incrementally, then tens, etc. But this complicates the code.

Let me think about whether the simple approach passes. For SEND + MORE = MONEY, there are 8 unique letters, so 10*9*8*7*6*5*4*3 = 1,814,400 permutations. That's fast.

Let me make the solution more robust with a column-based check to speed things up.

Actually, let me implement a smarter approach that validates columns incrementally. This is the standard optimization for alphametics.

Let me think... The approach:
- Process from rightmost column to leftmost
- At each step, we've assigned digits to some letters
- We can check if the column sum is consistent with what we know

This is more complex. Let me just go with the leaf check but with a good ordering. Actually, let me add the incremental column check because it makes a significant difference.

Hmm, let me think about the complexity. The simplest correct solution should be acceptable. Let me go with the backtracking + leaf check, but I'll optimize the letter ordering to check constraints faster.

Actually, let me implement the column-based incremental validation which is both fast and elegant.

Let me define:
- We have positions. Let's reverse each word so index 0 is the units digit.
- For each column c, the sum of digits in that column (from addends) plus carry equals result digit plus 10*new carry.

The incremental approach:
- Assign digits to letters
- Maintain column sums
- When a column is complete (all letters in that column assigned), check if (colSum + carry) % 10 == resultDigit and update carry

This requires knowing which letters are in each column. Let me implement it.

Actually, this gets complicated with the carry propagation. Let me just do the straightforward leaf check but make it reasonably efficient. For the test cases in this exercise, it should be fine.

Let me reconsider - I want a solution that's both correct and efficient enough. Let me go with the backtracking with leaf check but add early termination based on leading zeros (already handled) and maybe a small optimization.

Let me write the final solution:

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split(' == ');
  const addends = parts[0].split(' + ');
  const result = parts[1];

  const words = [...addends, result];

  // Collect unique letters preserving order
  const letters = [];
  const letterSet = new Set();
  for (const word of words) {
    for (const ch of word) {
      if (!letterSet.has(ch)) {
        letterSet.add(ch);
        letters.push(ch);
      }
    }
  }

  if (letters.length > 10) return undefined;

  const leading = new Set(words.map(w => w[0]));

  const assignment = {};
  const used = new Array(10).fill(false);

  function wordValue(word) {
    let val = 0;
    for (const ch of word) {
      val = val * 10 + assignment[ch];
    }
    return val;
  }

  function backtrack(index) {
    if (index === letters.length) {
      let sum = 0;
      for (const w of addends) sum += wordValue(w);
      return sum === wordValue(result) ? { ...assignment } : undefined;
    }

    const letter = letters[index];
    for (let d = 0; d < 10; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;

      used[d] = true;
      assignment[letter] = d;

      const res = backtrack(index + 1);
      if (res) return res;

      used[d] = false;
      delete assignment[letter];
    }

    return undefined;
  }

  return backtrack(0);
};
```

This should work. But let me optimize with column-based pruning to be safe for larger puzzles.

Let me implement the column-based approach properly. I'll precompute the columns.

Actually, let me think about a cleaner optimization. I'll reorder letters to maximize early pruning, and add column validation.

Let me implement the column-wise validation:

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split(' == ');
  const addends = parts[0].split(' + ');
  const result = parts[1];

  const words = [...addends, result];

  // Build columns (from least significant to most significant)
  // For each column, list of {word, letterIndex} 
  const maxLen = Math.max(...words.map(w => w.length));
  
  // columns[c] = array of letters in column c, with sign (+ for addends, - for result)
  // Actually let's store positions
  
  // Let me store for each column a list of letters and whether they're addends or result
  const columns = [];
  for (let c = 0; c < maxLen; c++) {
    columns.push([]);
  }
  for (let wi = 0; wi < addends.length; wi++) {
    const word = addends[wi];
    for (let i = 0; i < word.length; i++) {
      const c = word.length - 1 - i; // column from right
      columns[c].push({ letter: word[i], sign: 1 });
    }
  }
  const word = result;
  for (let i = 0; i < word.length; i++) {
    const c = word.length - 1 - i;
    columns[c].push({ letter: word[i], sign: -1 });
  }
  
  // ...
};
```

This is getting complex. The incremental column check with carry is:
- carry starts at 0
- For column c: sum = sum of (sign * digit) for letters in column. Actually sum of addend digits minus result digit = carry_in * 10 - carry_out... 

Let me think. The relationship: (sum of addend digits in column c) + carry_in = result_digit + 10 * carry_out.

So (sum of addend digits in column c) + carry_in - result_digit = 10 * carry_out, which must be divisible by 10 and >= 0.

In incremental checking, when all letters in column c are assigned, we can verify: (colSum + carry_in) % 10 === result_digit, and set carry_out = floor((colSum + carry_in) / 10).

But the tricky part is that carry_in for column c depends on column c-1 being fully processed. Since we process columns left to right (0 = units), and within a column we assign letters, we can only validate column c once all its letters are assigned AND column c-1 was validated.

The standard approach: order letters so that we fill columns left to right, and validate a column when it's complete.

This is doable but the ordering must ensure column c letters come before column c+1's letters in the assignment order... no wait, that's not right either because a letter might appear in multiple columns.

Let me just go with the simpler leaf-check approach but optimize it. Actually, let me reconsider the performance.

For the worst case with 10 letters, 10! = 3,628,800 iterations. Each iteration does a sum of word values. That's maybe a few million operations, which in JavaScript runs in well under a second. Actually, the backtracking prunes leading zeros, so it's less.

But wait, for 10 unique letters it's really 10! = 3.6M leaf checks, but the tree has more nodes. Still, it should run in maybe 1-2 seconds. Most puzzles have fewer than 10 letters.

Let me go with the leaf-check approach but add a modest optimization: check the sum incrementally isn't easy. 

Actually, let me implement the column-based incremental validation because it's the "proper" efficient solution and handles edge cases well. Let me do it carefully.

Here's a cleaner way to think about it:

I'll build a list of "letter positions" ordered by column (rightmost first), and within processing, validate columns as they complete.

Let me define the order of letters to assign. I'll assign letters grouped by column: first all letters in column 0, then column 1, etc. But a letter in column 0 might also be in column 1...

Hmm, actually the cleanest incremental approach:

Process letter by letter in a specific order. Maintain:
- current column index being built
- current partial column sum
- carry

When we finish a column (all letters in that column assigned), validate.

Let me define an ordering. The key insight: we can validate column c when the number of assigned letters that belong to columns <= c equals the total letters in columns <= c.

Let me precompute for each letter, which columns it appears in. Then assign letters in order such that we complete columns left to right.

Actually, simplest: assign letters in order of their highest column? No...

Let me think differently. Let me just assign letters one column at a time, but handle the fact that letters repeat.

Alternative clean approach used by many solutions:

```
Let letters be ordered such that we go column by column.
For column c (from 0 to maxLen-1):
  collect all unique letters that appear in columns 0..c
  But we assign them...
```

This is getting complicated. Let me just use the straightforward approach with a reasonable optimization: evaluate column sums incrementally within the leaf check is not needed.

You know what, let me just go with the simple backtracking + leaf check. It's correct and handles typical cases. Let me also add the optimization of checking only the necessary columns by computing the actual numbers.

Actually, I realize there might be test cases that are adversarial (like puzzles with many letters). Let me implement the column-based pruning to be safe. Let me do it properly.

Here's my plan for column-based incremental validation:

1. Parse words.
2. Build columns: columns[c] is a list of {letter, sign} where sign is +1 for addends, -1 for result.
3. Build the assignment order: We want to assign letters such that we can validate column 0 first, then column 1, etc. 

The order: collect all letters sorted by... Let me think. We assign letters column by column from right. But a letter appearing in multiple columns needs to be assigned once. 

The trick: assign letters in order of their rightmost occurrence? No.

Let me reconsider. In column-based addition:
- Column 0 (units): addend digits sum = result digit + 10*c1
- Column 1: addend digits sum + c1 = result digit + 10*c2
- etc.

To validate column 0, we need all letters in column 0 assigned. To validate column 1, we need all letters in column 0 and column 1 assigned (for the carry).

So the assignment order should be: all unique letters in column 0, then all new unique letters in column 1, then all new unique letters in column 2, etc.

Wait, but that's exactly grouping by column and adding new letters as we go. Let me define:

```
assignedOrder = []
seen = new Set()
for c in 0..maxLen-1:
  for each {letter} in columns[c]:
    if letter not in seen:
      seen.add(letter)
      assignedOrder.push(letter)
```

Then during backtracking, we track which column we're "in". After assigning a letter, if the number of assigned letters covers all of column c's letters, validate column c.

To track this: maintain a counter of how many letters are assigned. We know the cumulative count needed for column c. Let me precompute cumulative counts.

Let me define:
- `columnLetterCount[c]` = number of unique letters in columns 0..c (cumulative unique)

Hmm, but this counts unique letters cumulatively. When we've assigned `assignedOrder.length` letters and that count reaches `columnLetterCount[c]`, we can validate column c.

Wait, but the letters in column c that we need for validation might not all be in the "new" set for column c. Let me reconsider.

Actually since we assign in cumulative order, when we've assigned the first N letters where N = (total unique letters in columns 0..c), all letters in columns 0..c are assigned. So we can validate column c.

But there's a subtlety: when validating column c, we use carry from column c-1. So we validate column c only after column c-1 was validated. Since we process in order, this holds.

Let me track:
- `col`: current column index we're trying to complete
- `colSum`: running sum for current column (sum of sign*digit for letters assigned in this column so far)
- `carry`: carry from previous column

When we assign a letter that belongs to column `col`, we add sign*digit to colSum. Then check if all letters in column `col` are assigned. If so, validate: (colSum + carry) must equal result_digit + 10*newCarry, i.e., (colSum + carry) % 10 === resultDigit and colSum+carry >= 0.

Hmm wait, colSum already includes the -1 * resultDigit. Let me re-examine.

columns[c] includes addends with sign +1 and result with sign -1. So colSum = (sum of addend digits) - (result digit). Then colSum + carry_in should be divisible by 10 and equal to 10 * carry_out. And carry_out = (colSum + carry_in) / 10.

Wait: (sum addend) + carry_in = result_digit + 10*carry_out. So (sum addend) - result_digit + carry_in = 10*carry_out. So colSum + carry_in = 10*carry_out. So (colSum + carry_in) must be divisible by 10 and >= 0. And carry_out = (colSum + carry_in)/10.

But carry_out should be >= 0 and we need colSum + carry_in >= 0. Since carry_in >= 0, and colSum could be negative (if result digit is large). Let me just check (colSum + carry_in) % 10 === 0 and (colSum + carry_in) >= 0.

Also carry_out must be small (at most... well for base 10 with multiple addends, carry can be up to (number of addends - 1)). Let me not over-constrain.

Let me implement:

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split(' == ');
  const addends = parts[0].split(' + ');
  const result = parts[1];

  const words = [...addends, result];

  const letters = [];
  const letterSet = new Set();
  for (const word of words) {
    for (const ch of word) {
      if (!letterSet.has(ch)) { letterSet.add(ch); letters.push(ch); }
    }
  }

  if (letters.length > 10) return undefined;

  const leading = new Set(words.map(w => w[0]));

  const maxLen = Math.max(...words.map(w => w.length));

  // Build columns
  const columns = [];
  for (let c = 0; c < maxLen; c++) columns.push([]);
  for (const word of addends) {
    for (let i = 0; i < word.length; i++) {
      const c = word.length - 1 - i;
      columns[c].push({ letter: word[i], sign: 1 });
    }
  }
  for (let i = 0; i < result.length; i++) {
    const c = result.length - 1 - i;
    columns[c].push({ letter: result[i], sign: -1 });
  }

  // Assignment order: unique letters grouped by cumulative columns
  const assignedOrder = [];
  const seen = new Set();
  for (let c = 0; c < maxLen; c++) {
    for (const { letter } of columns[c]) {
      if (!seen.has(letter)) { seen.add(letter); assignedOrder.push(letter); }
    }
  }
  // assignedOrder should contain all letters

  // Precompute for each position in assignedOrder, the column it completes
  // Actually, let's precompute for each column, how many letters in assignedOrder until it's complete
  
  const assignment = {};
  const used = new Array(10).fill(false);

  // For validation, precompute the expected digit in result for each column
  // result digit at column c = result[result.length - 1 - c]
  
  // We'll do backtracking over assignedOrder with column tracking.
  
  // Let me precompute, for each letter in assignedOrder, which columns it appears in (for adding to colSum).
  // Actually, when we assign a letter, we need to update colSum for the column it's currently being processed.
  // But a letter might appear in multiple columns. Hmm.
```

This is getting complicated because a single letter can appear in multiple columns, and when we assign it, it contributes to multiple columns' sums.

Let me reconsider. The incremental column approach requires that when we assign a letter, we know which column(s) it affects. If a letter appears in column 2 and column 5, assigning it affects both. But column 2 might not be complete yet (we're still assigning column 3 letters)... 

Wait, no. By our ordering, we assign all letters in column 0 first, then new letters in column 1, etc. A letter assigned in column 0's group — does it appear in later columns? Yes, possibly. But when we assign it during column 0's group, we add its contribution to column 0. Later when we're processing column 5, this letter is already assigned, so it's already counted in column 5's sum... but we add to colSum when we assign, not when we process the column.

The issue: if letter X is in column 0 and column 5, we assign X during column 0's group and add X to colSum0. But colSum5 hasn't started accumulating yet (we're processing column 0). When we get to column 5's group, X is already assigned, so we won't re-add it. So colSum5 would miss X's contribution!

So the incremental approach with a single colSum doesn't work directly when letters span multiple columns.

Solution: maintain a separate colSum for each column, and add each letter's contribution to ALL columns it appears in, at assignment time.

So when assigning letter L with digit d:
- For each column c where L appears: colSum[c] += sign * d

Then when column c completes, validate using colSum[c] and carry.

This works! Let me precompute for each letter, the list of {column, sign} it appears in.

Let me refine:

```javascript
// For each letter, its contributions
const letterContrib = {}; // letter -> array of {col, sign}
for (let c = 0; c < maxLen; c++) {
  for (const { letter, sign } of columns[c]) {
    if (!letterContrib[letter]) letterContrib[letter] = [];
    letterContrib[letter].push({ col: c, sign });
  }
}
```

Now, the validation logic. Let me track:
- `currentColumn`: the column we're currently filling (0, 1, 2, ...)
- `colSum[c]`: running sum for column c
- `carry`: carry from the previous completed column

When we assign a letter at index `i` in assignedOrder:
1. Add its contributions to colSum.
2. Determine which column we should now be validating.

Hmm, let me think about how to know when a column is complete. Let me precompute `columnCompleteAt[c]` = the number of assignedOrder entries that must be assigned for column c to be complete. This equals the count of unique letters in columns 0..c.

Since assignedOrder is built by adding unique letters per cumulative column, `columnCompleteAt[c]` = index in assignedOrder of the last unique letter added during column c's group.

Let me compute:
```javascript
const columnCompleteAt = [];
let lastCount = 0;
for (let c = 0; c < maxLen; c++) {
  const before = seen.size; // number of unique letters seen before this column
  for (const { letter } of columns[c]) {
    if (!seen.has(letter)) seen.add(letter);
  }
  columnCompleteAt[c] = seen.size; // after processing column c
}
```

Wait, but this counts unique letters cumulatively, which is what we want. When assignedOrder has `seen.size` entries (i.e., we've assigned `columnCompleteAt[c]` letters), column c is complete.

But actually, assignedOrder and seen.size are the same thing. Let me just track the count of assigned letters and compare.

Let me restructure the backtracking:

```javascript
function backtrack(index, currentColumn, carry) {
  if (index === assignedOrder.length) {
    // All letters assigned; also need last column complete and carry == 0
    return currentColumn === maxLen && carry === 0 ? { ...assignment } : undefined;
  }

  const letter = assignedOrder[index];
  const contribs = letterContrib[letter];
  
  // Which columns does this letter belong to?
  // We process letters in order; currentColumn tracks the next column to complete.
  
  for (let d = 0; d < 10; d++) {
    if (used[d]) continue;
    if (d === 0 && leading.has(letter)) continue;
    
    // Apply this letter's contributions
    let ok = true;
    for (const { col, sign } of contribs) {
      colSum[col] += sign * d;
    }
    
    used[d] = true;
    assignment[letter] = d;
    
    // Check if we've completed currentColumn
    // We complete currentColumn when the number of assigned letters reaches columnCompleteAt[currentColumn]
    // But we need to handle the case where this assignment completes the column
    
    ...
  }
}
```

This is getting complicated with the column completion tracking. Let me simplify.

Alternative: Instead of tracking currentColumn incrementally, I can validate lazily. When I assign a letter, I check if the current column is now complete (all its letters assigned). 

Let me track `assignedCount` = index+1. Column c completes when assignedCount == columnCompleteAt[c]. But multiple columns could theoretically complete at the same assignment? No, because each assignment adds exactly one letter, and columnCompleteAt is strictly increasing... Actually columnCompleteAt could stay the same if a column adds no new unique letters (all its letters were already seen in previous columns). E.g., if column 1's letters are all in column 0.

So columnCompleteAt is non-decreasing. When assignedCount reaches columnCompleteAt[currentColumn], we validate column currentColumn and move to currentColumn+1. But if columnCompleteAt[currentColumn+1] == columnCompleteAt[currentColumn] (column currentColumn+1 has no new letters), then after validating currentColumn, we should immediately validate currentColumn+1 too, etc.

This cascading is a bit annoying. Let me handle it with a loop.

Actually, let me reconsider whether this optimization is worth the complexity. 

Given typical alphametics puzzles have at most 8-9 letters and the test suite isn't usually adversarial, the simple leaf-check approach should pass. But to be safe and show good engineering, let me implement the column-based approach carefully.

Let me restructure with a cleaner state. I'll track:
- `colSum[]` array
- `carry`
- `currentColumn` (next column to validate)

When assigning letter at index:
- Add contributions to colSum.
- Loop: while currentColumn < maxLen and assignedCount >= columnCompleteAt[currentColumn]:
  - Validate column currentColumn: check (colSum[currentColumn] + carry) % 10 === 0 and >= 0, and compute new carry.
  - Wait, but I need to be careful: colSum[currentColumn] includes the -result digit. Let me re-derive.

colSum[c] = sum over addends of digit - result digit = (sum of addend digits) - (result digit).
We need (sum of addend digits) + carry_in = result digit + 10 * carry_out.
=> colSum[c] + carry_in = 10 * carry_out.
=> (colSum[c] + carry_in) must be divisible by 10 and >= 0.
=> carry_out = (colSum[c] + carry_in) / 10.

So validation: let total = colSum[c] + carry; if total >= 0 and total % 10 === 0, then newCarry = total / 10, valid. Else invalid for this d.

Also, carry_out should be < number of addends (since max sum in a column is 9*numAddends + previousCarry, and carry_out <= (9*numAddends + prevCarry)/10). Actually carry can grow but for practical purposes with few addends it's small. Let me not over-constrain; just require total % 10 === 0 and total >= 0.

But wait, there's an issue: when currentColumn reaches the last column (maxLen-1), the result digit is the most significant. After validating the last column, carry must be 0 (no overflow beyond the result's length). Actually, if there's a carry after the last column, it means the sum is too big, which shouldn't happen since result has enough digits. Let me handle: after processing all columns, carry should be 0.

Hmm, but actually if result has the same length as the longest addend, and there's a carry out of the last column, that's invalid. Let me require that after the last column validation, carry == 0.

Let me restructure the backtracking cleanly:

```javascript
let colSum = new Array(maxLen).fill(0);
const assignment = {};
const used = new Array(10).fill(false);

function backtrack(index, currentColumn, carry) {
  // Validate any completed columns
  while (currentColumn < maxLen && index >= columnCompleteAt[currentColumn]) {
    const total = colSum[currentColumn] + carry;
    if (total < 0 || total % 10 !== 0) return undefined;
    carry = total / 10;
    currentColumn++;
  }
  
  if (index === assignedOrder.length) {
    // All assigned; need all columns validated and final carry 0
    if (currentColumn === maxLen && carry === 0) {
      return { ...assignment };
    }
    return undefined;
  }
  
  const letter = assignedOrder[index];
  const contribs = letterContrib[letter];
  
  for (let d = 0; d < 10; d++) {
    if (used[d]) continue;
    if (d === 0 && leading.has(letter)) continue;
    
    for (const { col, sign } of contribs) {
      colSum[col] += sign * d;
    }
    used[d] = true;
    assignment[letter] = d;
    
    const res = backtrack(index + 1, currentColumn, carry);
    if (res) return res;
    
    used[d] = false;
    delete assignment[letter];
    for (const { col, sign } of contribs) {
      colSum[col] -= sign * d;
    }
  }
  
  return undefined;
}

return backtrack(0, 0, 0);
```

Wait, there's a subtle bug. The `while` loop validates columns based on `index` (number of assigned letters). But when we call backtrack(index+1, currentColumn, carry), the while loop inside will validate columns that are complete with index+1 letters. But we pass currentColumn and carry from the parent. The parent's while loop already validated up to currentColumn-1. So the child's while loop continues from currentColumn. That's correct.

But there's an issue: the while loop uses `index >= columnCompleteAt[currentColumn]`. When we're about to assign letter at `index`, we've assigned `index` letters (indices 0..index-1). So checking `index >= columnCompleteAt[currentColumn]` checks if column currentColumn is complete with the `index` already-assigned letters. 

At the start (index=0), no letters assigned, currentColumn=0, columnCompleteAt[0] >= 1 > 0, so no validation. Good.

After assigning letter 0 (call backtrack(1, ...)), index=1. If columnCompleteAt[0] == 1 (column 0 has 1 unique letter), then validate column 0. Good.

This seems right. Let me double check the cascading: if columnCompleteAt[0] = 1 and columnCompleteAt[1] = 1 (column 1 has no new letters), then after validating column 0 (currentColumn becomes 1), the while loop checks index >= columnCompleteAt[1] = 1, yes, so validate column 1 too. Good, cascading works.

But wait, there's a problem: if column 1 has no new letters, then columnCompleteAt[1] = columnCompleteAt[0] = 1. But the letters in column 1 were all assigned during column 0's processing. Their contributions to colSum[1] were added when assigned. So colSum[1] is fully populated. Good.

Hmm, but actually there's still a subtle issue. Let me reconsider: columnCompleteAt[c] is the cumulative count of unique letters up to and including column c. But a letter in column c might have been assigned during an earlier column's group. Its contribution to colSum[c] was added at assignment time. So by the time assignedCount reaches columnCompleteAt[c], all letters in columns 0..c are assigned, hence colSum[c] is complete. 

Wait, is colSum[c] complete? colSum[c] accumulates contributions from all letters in column c. A letter in column c is in the set of unique letters in columns 0..c. When is it assigned? It's assigned when we reach it in assignedOrder. Since assignedOrder lists unique letters in cumulative column order, all letters in columns 0..c are among the first columnCompleteAt[c] letters. So when assignedCount = columnCompleteAt[c], all letters in column c are assigned, colSum[c] is complete. 

Now, one concern: the `while` loop condition. After we validate column currentColumn and increment currentColumn, we check the next. But what if currentColumn jumps beyond? No, it increments by 1 each time. Fine.

Let me also double-check: the final check `currentColumn === maxLen && carry === 0`. After the last column (maxLen-1) is validated, currentColumn becomes maxLen and carry is the carry out of the last column. For a valid solution, this carry must be 0 (result fits exactly). Good.

But wait, what if maxLen is determined by the result being longer than addends? E.g., SEND + MORE = MONEY: maxLen = 5 (MONEY). The addends are 4 digits. Column 4 (ten-thousands) only has M (from MONEY, sign -1). So colSum[4] = -M. For validation: total = -M + carry. This must be 0 (divisible by 10, >= 0). So carry = M. And M = 1 (leading). So carry from column 3 must be 1. Let me check: SEND + MORE max is 9xxx + 8xxx ≈ 17xxx, so carry into column 4 is 1, and M=1. total = -1 + 1 = 0. Valid. 

Now let me verify the digit extraction. result digit at column c corresponds to result[result.length - 1 - c]. But I built columns with sign -1 for result, so the result digit is naturally included in colSum with sign -1. So I don't need to separately extract result digits. Good, the formula colSum[c] + carry = 10*carry_out handles it.

Let me trace SEND + MORE = MONEY to make sure columns are built right.
- SEND: S E N D, length 4.
  - i=0 (S), c = 4-1-0 = 3
  - i=1 (E), c = 2
  - i=2 (N), c = 1
  - i=3 (D), c = 0
- MORE: M O R E, length 4.
  - i=0 (M), c = 3
  - i=1 (O), c = 2
  - i=2 (R), c = 1
  - i=3 (E), c = 0
- MONEY: M O N E Y, length 5.
  - i=0 (M), c = 4
  - i=1 (O), c = 3
  - i=2 (N), c = 2
  - i=3 (E), c = 1
  - i=4 (Y), c = 0

Columns:
- c=0: D(+), E(+), Y(-)
- c=1: N(+), R(+), E(-)
- c=2: E(+), O(+), N(-)
- c=3: S(+), M(+), O(-)
- c=4: M(-)

assignedOrder: 
- c=0: D, E, Y (all new) → [D, E, Y]
- c=1: N (new), R (new), E (seen) → add N, R → [D, E, Y, N, R]
- c=2: E (seen), O (new), N (seen) → add O → [D, E, Y, N, R, O]
- c=3: S (new), M (new), O (seen) → add S, M → [D, E, Y, N, R, O, S, M]
- c=4: M (seen) → nothing

assignedOrder = [D, E, Y, N, R, O, S, M], 8 letters. Good (SENDMOREMONEY has S,E,N,D,M,O,R,Y = 8 unique).

columnCompleteAt:
- c=0: seen.size after = 3
- c=1: seen.size after = 5
- c=2: seen.size after = 6
- c=3: seen.size after = 8
- c=4: seen.size after = 8

letterContrib:
- D: [{col:0, sign:1}]
- E: c=0 (+), c=1 (-), c=2 (+) → [{0,+},{1,-},{2,+}]
- Y: [{0,-}]
- N: c=1 (+), c=2 (-) → [{1,+},{2,-}]
- R: [{1,+}]
- O: c=2 (+), c=3 (-) → [{2,+},{3,-}]
- S: [{3,+}]
- M: c=3 (+), c=4 (-) → [{3,+},{4,-}]

Let me trace the solution S=9,E=5,N=6,D=7,M=1,O=0,R=8,Y=2.

Processing in order D,E,Y,N,R,O,S,M:
- Assign D=7: colSum[0] += 7 → colSum[0]=7. index becomes 1. While: currentColumn=0, index=1 >= columnCompleteAt[0]=3? No. So no validation.
- Assign E=5: colSum[0]+=5 (E col0 +), colSum[1]-=5 (E col1 -), colSum[2]+=5 (E col2 +). colSum=[12,-5,5,0,0]. index=2. While: index=2>=3? No.
- Assign Y=2: colSum[0]-=2 (Y col0 -). colSum=[10,-5,5,0,0]. index=3. While: currentColumn=0, index=3>=3? Yes. total = colSum[0]+carry = 10+0=10. 10>=0, 10%10==0. carry=1, currentColumn=1. Now currentColumn=1, index=3>=columnCompleteAt[1]=5? No. Stop.
- Assign N=6: colSum[1]+=6 (N col1 +), colSum[2]-=6 (N col2 -). colSum=[10,1,-1,0,0]. index=4. While: currentColumn=1, index=4>=5? No.
- Assign R=8: colSum[1]+=8 (R col1 +). colSum=[10,9,-1,0,0]. index=5. While: currentColumn=1, index=5>=5? Yes. total=colSum[1]+carry=9+1=10. 10%10==0, >=0. carry=1, currentColumn=2. index=5>=columnCompleteAt[2]=6? No.
- Assign O=0: colSum[2]+=0 (O col2 +), colSum[3]-=0 (O col3 -). colSum=[10,9,-1,0,0]. index=6. While: currentColumn=2, index=6>=6? Yes. total=colSum[2]+carry=-1+1=0. 0%10==0,>=0. carry=0, currentColumn=3. index=6>=columnCompleteAt[3]=8? No.
- Assign S=9: colSum[3]+=9 (S col3 +). colSum=[10,9,-1,9,0]. index=7. While: currentColumn=3, index=7>=8? No.
- Assign M=1: colSum[3]+=1 (M col3 +), colSum[4]-=1 (M col4 -). colSum=[10,9,-1,10,-1]. index=8. While: currentColumn=3, index=8>=8? Yes. total=colSum[3]+carry=10+0=10. 10%10==0. carry=1, currentColumn=4. index=8>=columnCompleteAt[4]=8? Yes. total=colSum[4]+carry=-1+1=0. 0%10==0. carry=0, currentColumn=5. index=8>=columnCompleteAt[5]? currentColumn=5 >= maxLen=5, stop.
- index=8 === assignedOrder.length=8. currentColumn=5===maxLen, carry=0. Return assignment!

The algorithm works.

Now, there's a concern about the leading zero check. Leading letters: S (SEND), M (MORE), M (MONEY). So {S, M}. D=7 ok, E=5 ok, Y=2 ok, N=6 ok, R=8 ok, O=0 — O is not leading, ok. S=9 ok, M=1 ok. Good, no leading zeros violated.

Great, the algorithm is correct.

Now let me also handle edge cases:
- No solution: return undefined. The tests probably expect `undefined` or maybe a specific value. Let me return undefined.
- Puzzle format: "WORD1 + WORD2 == WORD3". Let me parse robustly.

Let me make the parsing more robust to handle multiple addends and varying whitespace:

```javascript
const parts = puzzle.split(' == ');
if (parts.length !== 2) return undefined;
const addends = parts[0].split(' + ');
const result = parts[1].trim();
```

Actually, let me handle potential whitespace variations. Let me trim each part.

Let me also consider: what if there are fewer than 2 words? Then no valid sum. Return undefined.

Let me also handle the case where letters.length > 10 → impossible, return undefined.

Let me also consider: the result might have leading zero issue — result[0] is in leading set. Good.

Now, let me also think about whether the function should return an object mapping letter→digit. Yes, that's the standard. E.g., {S:9, E:5, N:6, D:7, M:1, O:0, R:8, Y:2}.

Let me finalize the code. Let me also add the leaf-check as a fallback? No, the column approach is complete. But let me double-check the column approach handles the trivial case where a word has length 1.

Actually, let me reconsider one thing: the `while` loop at the start of backtrack. When we first call backtrack(0,0,0), index=0, no columns complete. Then we loop over digits for letter 0. For each, we apply contributions and recurse. In the recursion, index=1, we check columns. This is fine.

But there's a subtle issue: the while loop validates columns, but we validate column currentColumn using carry from currentColumn-1. The carry is passed correctly. But when we validate column currentColumn and get a new carry, we pass that to children. Good.

However, there's a concern: the while loop runs at the start of EVERY backtrack call, including the first. At the first call (index=0), it does nothing. Fine.

Wait, actually there's a potential issue with the while loop validating columns prematurely. Let me reconsider. The while loop validates column currentColumn if `index >= columnCompleteAt[currentColumn]`. This means: if we've assigned enough letters (by count) that all letters in columns 0..currentColumn are assigned. This is a valid condition because assignedOrder assigns in cumulative column order.

But hold on — is it possible that `index >= columnCompleteAt[currentColumn]` but not all letters in column currentColumn are actually assigned? Let me think. columnCompleteAt[currentColumn] = number of unique letters in columns 0..currentColumn. assignedOrder contains unique letters in cumulative column order. So the first columnCompleteAt[currentColumn] letters in assignedOrder are exactly the unique letters in columns 0..currentColumn. So if index >= columnCompleteAt[currentColumn], we've assigned at least that many letters, all of which are in columns 0..currentColumn, and there are exactly columnCompleteAt[currentColumn] such unique letters. So all are assigned. colSum[currentColumn] is complete. 

But wait, we need ALL letters in column currentColumn assigned, and colSum[currentColumn] should include all of them. Since all letters in columns 0..currentColumn are assigned (they're the first columnCompleteAt[currentColumn] in assignedOrder), and column currentColumn's letters are a subset, they're all assigned. And each contributes to colSum[currentColumn] at assignment time. So colSum[currentColumn] is complete. 

Now let me reconsider: is it possible that a letter in column currentColumn was assigned BEFORE column currentColumn's group but we didn't count it? Yes! That's the whole point of "unique letters in cumulative columns". If letter X is in column 2 and also column 0, it's assigned during column 0's group, and its contribution to colSum[2] is added then. When we validate column 2 later, colSum[2] already has X's contribution. Good.

OK the algorithm is correct. Let me also make sure colSum is properly reset between branches (it is, via += and -=).

Let me also reconsider the carry bound. For safety, I could limit carry to be less than addends.length, but it's not strictly necessary for correctness. Actually, if carry gets too large, the validation total%10 check might still pass incorrectly? No, the math is exact. Let me not add bounds.

Hmm, wait. Actually there might be an issue with very large carries if there are many addends, but the divisibility check handles it correctly regardless. Let me leave it.

Let me also think about performance. With column-based pruning, this is much faster than brute force. For SEND+MORE=MONEY it'll find the answer quickly.

Let me also add: if the result has more digits than the longest addend by more than 1, it's impossible... but the algorithm handles it via the carry check. Actually if result is longer, the extra columns have only result letters (sign -1), so colSum would be negative unless carry compensates. The algorithm handles it.

Now let me write the final clean code.

Actually, let me reconsider the parsing to be robust. The standard format is "WORD + WORD == WORD". Let me split on ' == ' and ' + '.

```javascript
export const solve = (puzzle) => {
  const match = puzzle.match(/^([A-Z]+(?:\s*\+\s*[A-Z]+)*)\s*==\s*([A-Z]+)$/);
  if (!match) return undefined;
  const addends = match[1].split(/\s*\+\s*/);
  const result = match[2];
  ...
};
```

This regex handles whitespace. Let me use this.

Actually, let me keep it simpler and just split, then trim. But the regex is more robust. Let me use a combination.

Let me write:

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split(' == ');
  if (parts.length !== 2) return undefined;
  const addends = parts[0].split(' + ').map(s => s.trim());
  const result = parts[1].trim();

  if (addends.length < 1 || result.length < 1) return undefined;

  const words = [...addends, result];

  // Collect unique letters
  const letters = [];
  const letterSet = new Set();
  for (const word of words) {
    for (const ch of word) {
      if (!letterSet.has(ch)) { letterSet.add(ch); letters.push(ch); }
    }
  }

  if (letters.length > 10) return undefined;

  const leading = new Set(words.map(w => w[0]));

  const maxLen = Math.max(...words.map(w => w.length));

  // Build columns (index 0 = least significant / units)
  const columns = [];
  for (let c = 0; c < maxLen; c++) columns.push([]);
  for (const word of addends) {
    for (let i = 0; i < word.length; i++) {
      columns[word.length - 1 - i].push({ letter: word[i], sign: 1 });
    }
  }
  for (let i = 0; i < result.length; i++) {
    columns[result.length - 1 - i].push({ letter: result[i], sign: -1 });
  }

  // Contribution per letter (which columns it appears in)
  const letterContrib = {};
  for (let c = 0; c < maxLen; c++) {
    for (const { letter, sign } of columns[c]) {
      (letterContrib[letter] || (letterContrib[letter] = [])).push({ col: c, sign });
    }
  }

  // Assignment order: unique letters in cumulative column order
  const assignedOrder = [];
  const seen = new Set();
  const columnCompleteAt = new Array(maxLen);
  for (let c = 0; c < maxLen; c++) {
    for (const { letter } of columns[c]) {
      if (!seen.has(letter)) { seen.add(letter); assignedOrder.push(letter); }
    }
    columnCompleteAt[c] = seen.size;
  }

  const colSum = new Array(maxLen).fill(0);
  const assignment = {};
  const used = new Array(10).fill(false);

  function backtrack(index, currentColumn, carry) {
    // Validate any columns that are now complete
    while (currentColumn < maxLen && index >= columnCompleteAt[currentColumn]) {
      const total = colSum[currentColumn] + carry;
      if (total < 0 || total % 10 !== 0) return undefined;
      carry = total / 10;
      currentColumn++;
    }

    if (index === assignedOrder.length) {
      return currentColumn === maxLen && carry === 0 ? { ...assignment } : undefined;
    }

    const letter = assignedOrder[index];
    const contribs = letterContrib[letter];

    for (let d = 0; d < 10; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;

      for (const { col, sign } of contribs) colSum[col] += sign * d;
      used[d] = true;
      assignment[letter] = d;

      const res = backtrack(index + 1

Time is up. Stop thinking and write the final answer now.