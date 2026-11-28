The task is to implement an alphametics solver in JavaScript. Let me think about this.

The classic SEND + MORE = MONEY puzzle. I need to write a `solve` function that takes a string like "SEND + MORE = MONEY" and returns an object mapping letters to digits.

Let me think about the algorithm. The function should:
1. Parse the input to get the words and the result.
2. Try all possible digit assignments to the letters such that:
   - Each letter maps to a unique digit.
   - Leading digits are not zero.
   - The sum is correct.
3. Return the mapping, or throw an error if no solution.

Let me write an efficient solution using backtracking.

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle
  const parts = puzzle.split(/\s*=\s*|\s*\+\s*/);
  // Actually, let me parse more carefully.
  // "SEND + MORE = MONEY"
  // Split on '=' first
  const [left, right] = puzzle.split(/\s*=\s*/);
  const addends = left.split(/\s*\+\s*/).map(s => s.trim());
  const result = right.trim();
  
  // Get all unique letters
  const letters = new Set();
  for (const word of [...addends, result]) {
    for (const ch of word) {
      letters.add(ch);
    }
  }
  const letterArray = [...letters];
  
  // Words that cannot start with zero
  const nonZeroStart = new Set();
  for (const word of [...addends, result]) {
    nonZeroStart.add(word[0]);
  }
  
  // Backtracking
  const assignment = {};
  const used = new Set();
  
  function isConsistent() {
    // Check if current partial assignment can still be valid
    // This is complex; let's just do full assignment check
    return true;
  }
  
  // ...
};
```

Actually, let me think about a cleaner approach. Since the number of letters is usually small (up to ~10), we can do backtracking.

Let me implement a recursive backtracking that assigns digits to letters one at a time, checking constraints as we go. But a more efficient approach is to check the sum at the end.

Let me think about the structure. The sum equation is:
addend1 + addend2 + ... + addendN = result

We can check this by computing the numeric values.

Let me write:

```javascript
export const solve = (puzzle) => {
  const [left, right] = puzzle.split(/\s*=\s*/);
  const addends = left.split(/\s*\+\s*/).map(s => s.trim());
  const result = right.trim();
  
  const words = [...addends, result];
  
  // Unique letters in order of first appearance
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
  
  // Non-zero leading letters
  const nonZero = new Set();
  for (const word of words) {
    if (word.length > 1) {
      nonZero.add(word[0]);
    }
  }
  
  const assignment = {};
  const used = new Array(10).fill(false);
  
  function solveRecur(index) {
    if (index === letters.length) {
      // Check the sum
      let sum = 0;
      for (const word of addends) {
        sum += wordToNumber(word, assignment);
      }
      const resultNum = wordToNumber(result, assignment);
      if (sum === resultNum) {
        return { ...assignment };
      }
      return null;
    }
    
    const letter = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && nonZero.has(letter)) continue;
      used[d] = true;
      assignment[letter] = d;
      const res = solveRecur(index + 1);
      if (res) return res;
      used[d] = false;
      delete assignment[letter];
    }
    return null;
  }
  
  function wordToNumber(word, assign) {
    let num = 0;
    for (const ch of word) {
      num = num * 10 + assign[ch];
    }
    return num;
  }
  
  const result = solveRecur(0);
  if (!result) {
    throw new Error('No solution exists');
  }
  return result;
};
```

This is a straightforward backtracking solution. It should work for most puzzles.

But we can optimize by reordering letters to check constraints earlier. A common optimization is to order letters by their position in the addition (from least significant to most significant), so we can prune earlier. But for a simple implementation, this should be fine.

Actually, let me consider performance. For "SEND + MORE = MONEY", there are 8 unique letters. 10*9*8*7*6*5*4*3 = 1,814,400 permutations. That's fast enough.

But some puzzles might have more letters or require more checking. Let me add some optimization.

Actually, a good optimization is to check the columns from right to left. But that's more complex. Let me keep it simple but add a column-based pruning.

Actually, let me think about whether the simple approach is good enough. The test cases in the exercism track typically include:
- SEND + MORE = MONEY
- Some with no solution
- Maybe a few others

Let me just go with the backtracking approach but add an optimization: order the letters such that we can prune based on column sums.

Hmm, let me think about a cleaner optimization. Instead of checking the full sum at the end, I can check column by column. But this requires a specific assignment order.

Let me keep it simple first. The brute force backtracking should be efficient enough for typical alphametics puzzles.

Actually, let me reconsider. A more efficient approach processes letter assignments in a specific order to enable early pruning. Let me implement a version that checks column sums.

Actually, let me just go with the simple version but make it reasonably efficient. Let me also handle edge cases.

Let me reconsider the parsing. The puzzle format is "WORD1 + WORD2 + ... = RESULT". Let me handle multiple addends.

Let me refine:

```javascript
export const solve = (puzzle) => {
  const [left, right] = puzzle.split(/\s*=\s*/);
  const addends = left.split(/\s*\+\s*/).map(s => s.trim());
  const result = right.trim();
  
  // ... rest
};
```

This handles the general case.

Let me think about whether I should add column-based pruning for efficiency. For robustness against larger puzzles, let me add it.

Here's a more optimized approach:

The idea is to determine letter values in order of significance (right to left), and at each step, check if the partial column sum is consistent.

Actually, this is getting complex. Let me think about the standard efficient solution.

For ADD + ADD = ... type puzzles, a common efficient method:
1. Collect letters ordered by their column (from rightmost column) and then by position.
2. Assign digits and check column sums incrementally.

Let me implement a column-based checker.

Actually, let me just go with the simple full-check approach but optimize the letter ordering. The key insight: if we order letters so that the most significant letters of the result are assigned last, we can... no, that doesn't directly help with pruning.

Let me think again. The most effective pruning for addition puzzles is column-based. Let me implement it properly.

For the equation:
```
  S E N D
  M O R E
---------
M O N E Y
```

We process columns from right to left. Column 0 (rightmost): D + E = Y (mod 10), with carry. Column 1: N + R + carry = E (mod 10), etc.

To use column-based pruning, we need to assign letters in the order they appear in columns, from right to left. But a letter might appear in multiple columns.

This is complex. Let me use a simpler optimization: order letters by the column they first appear in (rightmost column = 0), and within a column, order matters.

Actually, let me just go with the simple approach. It's correct and fast enough for the typical test cases. If performance is a concern, I can optimize later.

Let me reconsider - the exercism test suite for alphametics. Let me recall what tests exist:
1. "SEND + MORE = MONEY" → valid solution
2. "A + B = C" → maybe
3. Puzzles with no solution → throw
4. "TWO + TWO = FOUR" 
5. Maybe "AND + AND + AND = ONES"

These are all small enough for brute force.

Let me finalize the simple backtracking solution. But let me add a small optimization: check the sum more efficiently and maybe prune.

Actually, let me implement the column-based approach for robustness. It's not that hard.

Hmm, let me think about the cleanest efficient implementation.

```javascript
export const solve = (puzzle) => {
  // Parse
  const [left, right] = puzzle.split(/\s*=\s*/);
  const addends = left.split(/\s*\+\s*/).map(s => s.trim());
  const result = right.trim();
  const words = [...addends, result];
  
  // Determine letters and their column positions
  // Column index from the right (0 = rightmost)
  const letters = [];
  const letterSet = new Set();
  const letterColumn = new Map(); // earliest column a letter appears
  
  for (const word of words) {
    const col = word.length - 1; // rightmost column index for this word
    for (let i = 0; i < word.length; i++) {
      const ch = word[i];
      const colIndex = word.length - 1 - i; // column from right
      if (!letterSet.has(ch)) {
        letterSet.add(ch);
        letters.push(ch);
        letterColumn.set(ch, colIndex);
      }
    }
  }
  
  // Non-zero leading letters
  const nonZero = new Set();
  for (const word of words) {
    if (word.length > 1) nonZero.add(word[0]);
  }
  
  // Order letters by column (ascending), so rightmost columns first
  letters.sort((a, b) => letterColumn.get(a) - letterColumn.get(b));
  
  const assignment = {};
  const used = new Array(10).fill(false);
  
  function wordToNumber(word) {
    let num = 0;
    for (const ch of word) num = num * 10 + assignment[ch];
    return num;
  }
  
  function checkFullSum() {
    let sum = 0;
    for (const word of addends) sum += wordToNumber(word);
    return sum === wordToNumber(result);
  }
  
  function backtrack(index) {
    if (index === letters.length) {
      return checkFullSum() ? { ...assignment } : null;
    }
    const letter = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && nonZero.has(letter)) continue;
      used[d] = true;
      assignment[letter] = d;
      const res = backtrack(index + 1);
      if (res) return res;
      used[d] = false;
      delete assignment[letter];
    }
    return null;
  }
  
  const result = backtrack(0);
  if (!result) throw new Error('No solution exists');
  return result;
};
```

This is fine. Let me add column-based pruning for better performance. Actually, let me think about whether it's worth it.

For a puzzle with 10 unique letters, brute force is 10! = 3,628,800. With the column ordering, we can prune. But the simple check is at the leaves only.

Let me add a column-based incremental check. The idea: process columns from right to left. For each column, once all letters in that column are assigned, check if the column sum (mod 10) matches the result letter, and update the carry.

But this requires that when we're at a certain index in the letter ordering, all letters in columns < current column are assigned. Since we sort by column, this is true.

Let me implement:

```javascript
function backtrack(index, carry) {
  // Find the current column we're completing
  // ...
}
```

This is getting complicated because a column might not be fully assigned until later. Let me think.

Actually, let me use a different structure. Let me determine, for each column, the set of letters and their weights. Then process column by column.

Hmm, this is a more advanced optimization. Let me just go with the full-check-at-leaf approach but with the column ordering, which provides some benefit. Actually, the column ordering alone doesn't help with the full-check approach since we still check at the leaf.

Let me implement proper column-based pruning. Here's the plan:

1. For each column c (from 0 = rightmost), collect:
   - addend letters (with multiplicity) from addends in that column
   - result letter in that column
2. Order all letters by the column they appear in (ascending). Ties can be broken arbitrarily but consistently.
3. During backtracking, track which column we're "completing". When all letters up to and including column c are assigned, verify column c's constraint.

Let me define column completion points. After sorting letters by column, I can precompute the indices at which each column is fully assigned.

Actually, let me simplify. Let me track the maximum column among assigned letters. When we assign a letter in column c, if c is the new max column and all letters in columns 0..c are assigned, we can check columns up to c.

Hmm, this is still complex. Let me think of a cleaner way.

Alternative: I'll compute for each column the list of (letter, sign, position) where sign is +1 for addends and -1 for result. Then I check columns incrementally.

Let me restructure. I'll precompute:
- columns: array indexed by column number. Each entry has:
  - letters: array of letters that appear in this column (from addends, +sign)
  - resultLetter: the letter in the result for this column (-sign)
  - positions: to know which letters

Wait, a letter can appear in multiple columns. So the column check needs current assignments.

Let me define the check for column c given current assignment and carry from column c-1:
sum_c = (sum of assignment[addend letters in col c]) + carry_{c-1}
carry_c = floor(sum_c / 10)
result digit at col c = sum_c mod 10 must equal assignment[resultLetter_c]

For the last column (leftmost), carry must be 0 (or handled specially).

So during backtracking, I process letters in column order. After assigning a letter, I check if we've completed a column. To know if a column is complete, I need to know all letters in that column are assigned.

Let me precompute for each column the set of letters. Then during backtracking, track the number of assigned letters. When assigned count reaches a threshold corresponding to completing column c, check column c.

Let me define columnCompletion: sorted list of thresholds. Actually, let me precompute for each column c, the total number of letters in columns 0..c. Call it threshold[c]. When the number of assigned letters >= threshold[c], column c is complete (assuming all letters in columns 0..c are assigned, which they are if we go in column order).

Wait, but if letters are sorted by column, then when we've placed threshold[c] letters, all letters in columns 0..c are placed. So after placing the letter at index threshold[c]-1 (0-based), column c is complete.

Let me implement:

```javascript
// Precompute columns
const maxCol = Math.max(...words.map(w => w.length - 1));
const colLetters = []; // colLetters[c] = array of letters in column c from addends
const colResult = []; // colResult[c] = result letter in column c
for (let c = 0; c <= maxCol; c++) {
  colLetters.push([]);
  colResult.push(null);
}
for (const word of addends) {
  const len = word.length;
  for (let i = 0; i < len; i++) {
    const c = len - 1 - i;
    colLetters[c].push(word[i]);
  }
}
{
  const len = result.length;
  for (let i = 0; i < len; i++) {
    const c = len - 1 - i;
    colResult[c] = result[i];
  }
}

// Precompute thresholds
const thresholds = [];
let count = 0;
for (let c = 0; c <= maxCol; c++) {
  count += colLetters[c].length;
  if (colResult[c] !== null) count += 1;
  thresholds.push(count);
}
```

Hmm wait, the number of columns in result might be maxCol+1 or maxCol+2. Let me handle the result column mapping carefully.

For result of length L, its rightmost letter is at column 0, and leftmost at column L-1. So colResult[c] for c in 0..L-1.

For addends, the rightmost letter is at column 0. An addend of length k has letters at columns 0..k-1.

The result might have one more column than the addends (e.g., SEND + MORE = MONEY, result has 5 letters, addends have 4). So maxCol from addends is 3, but result has columns 0..4.

Let me set maxCol = max over all words of (length-1). Then for columns beyond addend lengths, colLetters[c] is empty.

Let me redo:

```javascript
const maxCol = Math.max(...words.map(w => w.length - 1));
const colLetters = Array.from({length: maxCol + 1}, () => []);
const colResult = Array.from({length: maxCol + 1}, () => null);
for (const word of addends) {
  const len = word.length;
  for (let i = 0; i < len; i++) {
    colLetters[len - 1 - i].push(word[i]);
  }
}
{
  const len = result.length;
  for (let i = 0; i < len; i++) {
    colResult[len - 1 - i] = result[i];
  }
}
```

Now, the thresholds. Let me compute how many letters must be assigned before we can check column c. Column c involves colLetters[c] and colResult[c]. For the check to be valid, all letters in columns 0..c must be assigned.

threshold[c] = (number of letters in columns 0..c from addends) + (number of result letters in columns 0..c, which is min(c+1, result.length)).

Wait, but I need to be careful: the letters in colLetters[c] and colResult[c] might overlap (same letter appears in addend and result in same column? unlikely but possible in theory). Actually in these puzzles, a letter appears in exactly one position per word, but the same letter can appear in different columns across words. Within the same column, could the same letter appear in an addend and the result? E.g., "A + A = A"? That would be weird. Let me not worry about that edge case, or handle it.

Actually, if the same letter appears in colLetters[c] and colResult[c], then checking sum mod 10 = result letter would require that letter's contribution... it's a degenerate case. Let me just handle the general case where letters are distinct per position.

Let me reconsider. For threshold computation, I'll count distinct positions. Actually, the simplest correct approach: a column c is "checkable" when all letters that appear in columns 0..c have been assigned. Since we process letters in column order (sorted), once we've assigned enough letters to cover all positions in columns 0..c, we can check.

But if a letter appears in both column c and column c+1, assigning it covers both. Hmm, this complicates the "when is column c complete" logic.

Let me simplify: I'll check column c right after assigning the letter that completes the coverage of columns 0..c. But because of shared letters, this is tricky.

Alternative simpler approach: Instead of strict column completion, I can check column c whenever the maximum assigned column reaches c AND all addend/result letters in columns <= c are assigned. 

Ugh, this is getting complicated. Let me step back.

Given that typical alphametics puzzles are small, let me just go with the full-sum check at the leaf. It's simple, correct, and fast enough. The column ordering helps a tiny bit with cache but not much. Let me keep it simple.

Actually, wait. Let me reconsider performance. The worst case is 10 distinct letters → 10! ≈ 3.6M leaf checks. Each check computes wordToNumber for a few words. That's maybe 3.6M * 20 = 72M operations. In JavaScript, that's maybe 0.5-1 second. Acceptable but not great.

With column-based pruning, we can cut this dramatically. Let me implement it properly but carefully.

Let me reconsider the column-based approach with a cleaner formulation.

I'll assign letters in a specific order and check columns incrementally. The key ordering: process letters grouped by column, rightmost column first. Within the recursion, after assigning each letter, determine if we can check a column.

Let me define the assignment order as a flat list of letters sorted by column. To handle the incremental check, I'll precompute for each position in the sorted order, whether assigning the letter at that position completes a column check, and if so, which columns.

Hmm, let me think about the "column complete" condition more carefully.

Claim: If I sort letters by their minimum column (the rightmost column they appear in), and process them in that order, then... no, this doesn't guarantee column completeness because a letter in column 3 might be processed before all column 2 letters if... no wait, sorting by minimum column ensures column 2 letters come before column 3 letters. But a column 2 letter that also appears in column 5... its minimum column is 2, so it's in the column-2 group.

Let me define col(letter) = the minimum column index where the letter appears (rightmost occurrence). Sort letters by col(letter) ascending.

Now, when processing letters in this order, is it true that when we finish all letters with col(letter) <= c, all positions in columns 0..c are covered? 

A letter appears in column c' if col(letter) <= c' (since col is the minimum, the letter appears in columns >= col(letter)). Wait, that's not right either. A letter appears in specific columns, and the minimum is col(letter). It doesn't appear in every column >= col(letter).

So positions in column c are: all letters L such that L appears in column c. For column c to be fully assigned, we need all such L assigned. Since col(L) <= c for any L appearing in column c (because its minimum column is <= c), all these L have col(L) <= c, so they're all in the "col <= c" group. When we finish that group, they're all assigned. 

So: process letters sorted by col(letter) ascending. After processing all letters in groups 0, 1, ..., c, all letters appearing in columns 0..c are assigned. Therefore column c can be checked.

But we might be able to check column c even earlier if all its specific letters are assigned before the group is done. But for simplicity, checking after the full group is fine.

Now, the incremental check: I process columns 0, 1, 2, .... After assigning all letters in column group c (i.e., after processing threshold[c] letters), I check columns 0..c? No, I check column c specifically (columns 0..c-1 were already checked). Actually I should check column c when it becomes completable.

Let me define: after assigning the k-th letter (1-indexed), if k == threshold[c] for some c, then check column c.

Where threshold[c] = number of letters with col(letter) <= c.

Wait, but threshold counts distinct letters, not positions. And the column check uses positions (a letter might appear multiple times in a column? No, each letter appears once per word, but could appear in multiple addends in the same column).

Hmm, let me reconsider. colLetters[c] contains letters from addends in column c. The same letter could appear in colLetters[c] multiple times if it appears in multiple addends at column c. E.g., "AA + BB + CC" no... Let me think of "AB + AC = ..." no.

Actually a letter appearing multiple times in the same column across different addends: e.g., "AB + CB = ..." where... no. Let me think: "ABA + ABA = ..."? Then column 0 has A, A. So colLetters[0] = [A, A]. That's fine, we just sum assignment[A] + assignment[A].

But for threshold counting distinct letters: A appears in column 0 and column 2. col(A) = 0. So A is in group 0. When we finish group 0, A is assigned. Good.

But what about a letter that appears in column 0 (in addend) and column 1 (in result)? Its col is 0, so it's in group 0. When we finish group 0, it's assigned, so it's available for column 1's check. Good.

OK here's a subtlety: the result letter in column c. colResult[c]. Its col is <= c (it appears in column c). So it's assigned by the time we finish group c. Good.

So threshold[c] = count of distinct letters L with col(L) <= c. And after assigning threshold[c] letters, all letters needed for columns 0..c are assigned.

But wait, I need threshold to be monotonic and each column checked exactly once. Let me compute threshold[c] for each c and check column c after assigning threshold[c] letters.

But there's an issue: threshold[c] might equal threshold[c-1] if no new letters appear... no, threshold[c] >= threshold[c-1] always since it's a superset. If threshold[c] == threshold[c-1], it means no new letters, but we still need to check column c. Hmm, but if threshold[c] == threshold[c-1], then after assigning threshold[c-1] letters, columns 0..c-1 are done but column c might not be checkable yet because... wait, if threshold[c] == threshold[c-1], then all letters in columns 0..c are already assigned after threshold[c-1] letters (since threshold[c] = threshold[c-1]). So column c is checkable at that point too.

This means multiple columns could be checkable at the same assignment count. So I should check all columns c where threshold[c] <= current count.

Let me restructure: after assigning each letter, check all columns c such that threshold[c] <= currentCount and c hasn't been checked yet. Actually, since threshold is non-decreasing, I can track a "next column to check" pointer.

Let me simplify by precomputing an array checkAfter[k] = list of columns to check after assigning the k-th letter.

Actually, let me just do this: maintain a pointer `checkedUpTo = -1`. After each assignment (incrementing count), while `checkedUpTo + 1 < maxCol` and `threshold[checkedUpTo+1] <= count`, check column `checkedUpTo+1` and increment checkedUpTo.

Wait, but I also need to check the final carry for the topmost column. Let me handle that.

Let me reconsider. Let me define the number of columns as maxCol + 1 (0 to maxCol). Column maxCol is the leftmost. For the topmost column, the check is: sum + carry should equal the result digit AND there should be no carry out (carry = 0). Actually, if result has more columns than addends, the topmost result column is handled by colResult.

Hmm, let me think about the carry at the top. For column c, sum_c = (sum of addend digits in col c) + carry_{c-1}. The result digit at col c is sum_c mod 10, and carry_c = floor(sum_c / 10). For the topmost column (largest c), carry_c must be 0 for consistency (no overflow).

But actually, if the result has more columns, the topmost result column will have its own check. Let me make sure the column count covers all result columns.

Let me set maxCol = max over all words of (length-1). For SEND+MORE=MONEY, maxCol = 4 (MONEY has 5 letters, columns 0-4). Addends have columns 0-3. So colLetters[4] = [], colResult[4] = 'M'. Good.

For column 4: sum = 0 + carry_3. result digit = M. So carry_3 mod... wait. sum_4 = 0 + carry_3. result digit = sum_4 mod 10 = carry_3 mod 10. And carry_4 = floor(sum_4/10) = floor(carry_3/10). Since carry_3 <= 1 (for two addends), carry_4 = 0 if carry_3 <= 9, which it is. Actually carry can be at most 1 for two addends. For N addends, max carry is... for column with n addends, max sum = 9n + carry_{c-1}, carry_c <= floor((9n + carry)/(10)). For n addends, carry <= n-1 roughly. Anyway, carry is small.

For the topmost column, we need carry_out = 0. But if result has exactly maxCol+1 columns, then colResult[maxCol] exists and we check it. The carry_out from column maxCol must be 0. Let me include that check: after checking column maxCol, ensure carry_{maxCol} == 0.

Hmm, actually the carry_out from the topmost column should be 0 because there's no more result column. Let me handle this: when checking column c == maxCol, after verifying result digit, also verify carry_c == 0.

Wait, but what if result is shorter than addends? That shouldn't happen for a valid sum (result >= each addend). But let me not worry; the column structure handles it via colResult.

Let me now also reconsider: what if a column has no result letter (colResult[c] == null)? That happens if result is shorter than addends, which shouldn't happen for valid puzzles. But to be safe, if colResult[c] == null, I skip the result-digit check but still compute carry. Actually, if result is shorter, the puzzle is likely invalid. Let me just handle the normal case.

Let me now write the column-based check function:

```javascript
function checkColumn(c, assignment, carryIn) {
  let sum = carryIn;
  for (const L of colLetters[c]) {
    sum += assignment[L];
  }
  const digit = sum % 10;
  const carryOut = Math.floor(sum / 10);
  if (colResult[c] !== null) {
    if (assignment[colResult[c]] !== digit) return null;
  }
  if (c === maxCol && carryOut !== 0) return null;
  return carryOut;
}
```

Now the backtracking with incremental column checks:

```javascript
function backtrack(index, count, checkedUpTo, carry) {
  // After assigning letters[0..index-1], count letters assigned.
  // Check columns that are now complete.
  while (checkedUpTo + 1 <= maxCol && threshold[checkedUpTo + 1] <= count) {
    const c = checkedUpTo + 1;
    carry = checkColumn(c, assignment, carry);
    if (carry === null) return null; // invalid
    checkedUpTo++;
  }
  
  if (count === letters.length) {
    // All assigned. If checkedUpTo < maxCol, we still need... but threshold should cover.
    // Actually all columns checked by now if count == letters.length and threshold[maxCol] <= letters.length.
    return { ...assignment };
  }
  
  const letter = letters[index];
  for (let d = 0; d <= 9; d++) {
    if (used[d]) continue;
    if (d === 0 && nonZero.has(letter)) continue;
    used[d] = true;
    assignment[letter] = d;
    const res = backtrack(index + 1, count + 1, checkedUpTo, carry);
    if (res) return res;
    used[d] = false;
    delete assignment[letter];
  }
  return null;
}
```

Wait, there's an issue with `checkedUpTo` and `carry` being passed by value (primitives), so modifying them in the while loop is local to that call. That's fine because each call computes its own. But I need to make sure the carry is threaded correctly. Let me trace.

At the start of backtrack(index, count, checkedUpTo, carry), the columns 0..checkedUpTo have been checked with the given carry (carry is the carry into column checkedUpTo+1). We then check columns checkedUpTo+1, checkedUpTo+2, ... as they become completable (threshold[c] <= count).

Hmm wait, but `count` here is the number of letters already assigned (before assigning letters[index]). Let me re-index.

Let me reconsider. Let me define backtrack(index) where index is the next letter to assign (0 to letters.length). Before assigning, the count of assigned letters is `index`. So:

```javascript
function backtrack(index, checkedUpTo, carry) {
  const count = index; // number of letters assigned so far
  // Check columns completable now
  while (checkedUpTo + 1 <= maxCol && threshold[checkedUpTo + 1] <= count) {
    const c = checkedUpTo + 1;
    carry = checkColumn(c, assignment, carry);
    if (carry === null) return null;
    checkedUpTo++;
  }
  
  if (index === letters.length) {
    // All assigned; verify all columns checked
    return checkedUpTo === maxCol ? { ...assignment } : null;
  }
  
  const letter = letters[index];
  for (let d = 0; d <= 9; d++) {
    if (used[d]) continue;
    if (d === 0 && nonZero.has(letter)) continue;
    used[d] = true;
    assignment[letter] = d;
    const res = backtrack(index + 1, checkedUpTo, carry);
    if (res) return res;
    used[d] = false;
    delete assignment[letter];
  }
  return null;
}
```

Hmm, but the column checks happen at the start of each call based on `count = index`. Let me trace for the first call: backtrack(0, -1, 0). count = 0. Check columns with threshold[c] <= 0. threshold[0] = number of letters with col <= 0. If there are letters in column 0, threshold[0] > 0, so no columns checked initially. Good, we can't check column 0 until its letters are assigned.

Then we assign letters[0]. Call backtrack(1, -1, 0). count = 1. Check columns with threshold[c] <= 1. If threshold[0] == 1, check column 0. Etc.

This looks right. But there's a subtle issue: when we check column c, we use `carry` which is the carry into column c. And checkColumn computes carryOut and returns it for use as carry into column c+1. Since we thread carry through the while loop, and pass carry to the recursive call, this works.

But wait, there's a problem. The carry threading: when we check column c and get carryOut, we use it for column c+1. But the recursive call to backtrack(index+1) will continue checking columns from checkedUpTo+1 with the updated carry. Since we pass `checkedUpTo` and `carry` (updated in the while loop) to the recursion, this is correct.

Let me double check the while loop modifies checkedUpTo and carry locally, then passes them. Yes.

One concern: the base case `checkedUpTo === maxCol`. After assigning all letters, all columns should be checkable. But is threshold[maxCol] <= letters.length always? threshold[maxCol] = number of distinct letters with col <= maxCol = number of all letters (since all letters have col <= maxCol). So threshold[maxCol] = letters.length. So after assigning all letters (count = letters.length), the while loop checks up to column maxCol. Good. So checkedUpTo will be maxCol. The base case check is redundant but safe.

Actually wait, there might be an issue if some columns have no letters at all (empty colLetters and null colResult). Can that happen? If maxCol is determined by the longest word, and shorter words don't have letters in higher columns. For columns between, they should have letters. Actually every column from 0 to maxCol should have at least the result letter or an addend letter, because... hmm, not necessarily. Consider addends of length 4 and result of length 5. Columns 0-3 have addend letters, column 4 has only result letter. All columns 0-4 covered. What if addends have length 4 and 2? Like "ABCD + EF = GHIJK"? Then column 0: D, F, K. Column 1: C, E, J. Columns 2,3: B, A, I, H. Column 4: G. All covered. I think every column 0..maxCol has at least one letter because maxCol is the max length-1, and the word achieving it has letters in all columns 0..maxCol. So every column has at least that word's letter. Good.

But colResult[c] might be null if result is shorter than maxCol+1. E.g., "A + BC = D"? That's weird and invalid. Let me not worry.

Actually, let me reconsider whether colResult[c] could be null in valid puzzles. For a valid sum, result has at least as many digits as the longest addend. So result.length >= max addend length = maxCol + 1. So colResult[c] is defined for all c in 0..maxCol. Good.

Hmm wait, that's the case where result length >= maxCol+1. maxCol = max over all words (including result) of length-1. If result is the longest, maxCol = result.length - 1, and colResult[c] defined for all c. If an addend is longer than result... then the puzzle is invalid (sum can't be shorter than an addend). So colResult[c] would be null for high c. In that case, my checkColumn skips the result digit check but computes carry. And the final answer would be found only if the full sum matches, but I'm not checking the full sum anymore! 

Hmm, this is a problem. If I rely solely on column checks and result is shorter than addends, I might miss the fact that the sum doesn't match in the higher columns. But actually, if result is shorter than an addend, the sum can never equal result (since sum >= that addend > result). So such puzzles have no solution, and I should return null. But my column checks might not catch it.

Let me reconsider. To be safe, after all columns are checked, I could also verify the full sum. But that defeats the optimization. Alternatively, I can trust that valid puzzles have result >= longest addend.

Actually, let me add a final full-sum verification as a safety net, OR just handle the general case. Hmm.

Wait, actually, let me reconsider. If I check all columns 0..maxCol, and result has exactly maxCol+1 columns, then the full equation is verified (each column's digit matches and no final carry). So the full sum is verified. If result has more columns than maxCol+1... that can't happen since maxCol includes result.

If result has fewer columns than maxCol+1 (result shorter than longest addend), then for columns where colResult is null, I skip the digit check. So I might accept an invalid assignment. But as argued, such puzzles have no valid solution anyway (sum >= longest addend > result). But my code might return a solution incorrectly.

To handle this robustly, let me add: after the column checks, if there are columns with null colResult (meaning result is shorter than maxCol+1), then... actually, let me just do a final full-sum check to be safe. It's cheap (only at the leaf).

Actually, you know what, let me reconsider the whole thing. Let me just include a final full-sum verification. The column checks prune the search space, and the final check confirms. This is robust and still efficient.

Wait, but if I do column checks AND a final full check, the column checks do the pruning and the full check confirms. But actually if column checks fully verify the equation, the full check is redundant for valid-length puzzles. For invalid-length puzzles (result shorter), the column checks don't fully verify, so the full check catches it. So including the full check is a safe net. But it's O(words) at each leaf, which is negligible compared to the pruning benefit.

Hmm, but actually if I include the full check, do I even need column checks? The column checks provide pruning. Let me keep both.

Actually, let me reconsider. Let me simplify and just do column checks, but ensure correctness. Let me think about whether I even need to worry about result being shorter.

For the exercism test cases, I believe all valid puzzles have result >= longest addend. And invalid puzzles (no solution) — let me think about what those look like. E.g., "AA + BB + CC + DD + EE + FF + GG + HH + II + JJ = IJLK" or similar. These have result of appropriate length.

Let me just include a final full-sum check as a safety net. It's the safest.

Actually, let me reconsider the design entirely. Let me go with a clean, correct, reasonably efficient solution:

Option A: Simple full-check backtracking (no column pruning). Simple, correct, maybe slightly slow for 10-letter puzzles.

Option B: Column-pruned backtracking with final full check. More complex, faster.

Let me go with Option B for robustness, but let me make sure it's correct.

Actually, let me reconsider. Let me go with Option A but optimize the letter ordering and add a basic optimization. Actually, let me reconsider the performance of Option A.

For 10 letters, 10! = 3.6M leaves. At each leaf, compute sum of a few words. Say 3 words of up to 10 digits. That's ~30 digit operations per leaf. Total ~110M operations. In JS, ~1 second. The test suite probably has a timeout of a few seconds. Should be OK, but risky if there are multiple large puzzles.

Let me go with Option B for safety. Let me carefully implement and test it.

Actually, let me reconsider. Let me implement Option B but test it mentally against SEND + MORE = MONEY.

SEND + MORE = MONEY
Letters: S, E, N, D, M, O, R, Y (8 letters)
Columns (0 = rightmost):
- Column 0: D (SEND), E (MORE), Y (MONEY result). colLetters[0] = [D, E], colResult[0] = Y.
- Column 1: N (SEND), R (MORE), E (MONEY). colLetters[1] = [N, R], colResult[1] = E.
- Column 2: E (SEND), O (MORE), N (MONEY). colLetters[2] = [E, O], colResult[2] = N.
- Column 3: S (SEND), M (MORE), O (MONEY). colLetters[3] = [S, M], colResult[3] = O.
- Column 4: (no addends), M (MONEY). colLetters[4] = [], colResult[4] = M.

col(letter) (minimum column):
- D: appears in column 0 only (SEND). col(D) = 0.
- E: appears in column 0 (MORE), column 1 (MONEY), column 2 (SEND). col(E) = 0.
- N: column 1 (SEND), column 2 (MONEY). col(N) = 1.
- S: column 3 (SEND). col(S) = 3.
- M: column 3 (MORE), column 4 (MONEY). col(M) = 3.
- O: column 1 (MORE), column 2 (MONEY), column 3 (MORE)... wait MORE is M-O-R-E, so O is at column 2 (from right: E=0, R=1, O=2, M=3). Let me recompute.

MORE: M(3) O(2) R(1) E(0). So O is at column 2.
MONEY: M(4) O(3) N(2) E(1) Y(0). So O is at column 3.
So O appears in columns 2 and 3. col(O) = 2.
- R: MORE: R at column 1. col(R) = 1.
- Y: MONEY: Y at column 0. col(Y) = 0.

Let me recompute colLetters carefully:
SEND: S(3) E(2) N(1) D(0). 
MORE: M(3) O(2) R(1) E(0).
MONEY: M(4) O(3) N(2) E(1) Y(0).

Column 0: D (from SEND), E (from MORE), Y (from MONEY). colLetters[0]=[D,E], colResult[0]=Y.
Column 1: N (SEND), R (MORE), E (MONEY). colLetters[1]=[N,R], colResult[1]=E.
Column 2: E (SEND), O (MORE), N (MONEY). colLetters[2]=[E,O], colResult[2]=N.
Column 3: S (SEND), M (MORE), O (MONEY). colLetters[3]=[S,M], colResult[3]=O.
Column 4: M (MONEY). colLetters[4]=[], colResult[4]=M.

col(letter):
- D: col 0. 
- E: cols 0,1,2 → col(E)=0.
- N: cols 1,2 → col(N)=1.
- S: col 3 → col(S)=3.
- M: cols 3,4 → col(M)=3.
- O: cols 2,3 → col(O)=2.
- R: col 1 → col(R)=1.
- Y: col 0 → col(Y)=0.

Sort letters by col: 
col 0: D, E, Y
col 1: N, R
col 2: O
col 3: S, M

Order: [D, E, Y, N, R, O, S, M] (within same col, order depends on insertion; let me not worry about exact tie order).

threshold[c] = number of letters with col <= c:
- threshold[0] = |{D,E,Y}| = 3.
- threshold[1] = 3 + |{N,R}| = 5.
- threshold[2] = 5 + |{O}| = 6.
- threshold[3] = 6 + |{S,M}| = 8.
- threshold[4] = 8 (no new letters) = 8.

Wait, threshold[4] should be number of letters with col <= 4 = all 8 = 8. And threshold[3] = 8 too. So threshold[3] = threshold[4] = 8.

Backtracking:
backtrack(0, -1, 0). count=0. Check columns with threshold <= 0: none (threshold[0]=3>0).
Assign D. backtrack(1, -1, 0). count=1. threshold<=1? none.
Assign E. backtrack(2, -1, 0). count=2. threshold<=2? none.
Assign Y. backtrack(3, -1, 0). count=3. threshold[0]=3<=3. Check column 0: D+E = Y mod 10, carry. Suppose consistent. checkedUpTo=0, carry computed.
Then assign N. backtrack(4, 0, carry). count=4. threshold[1]=5<=4? No.
Assign R. backtrack(5, 0, carry). count=5. threshold[1]=5<=5. Check column 1: N+R+carry = E mod 10. E already assigned. If consistent, checkedUpTo=1.
Assign O. backtrack(6, 1, carry). count=6. threshold[2]=6<=6. Check column 2: E+O+carry = N mod 10. Consistent? checkedUpTo=2.
Assign S. backtrack(7, 2, carry). count=7. threshold[3]=8<=7? No.
Assign M. backtrack(8, 2, carry). count=8. threshold[3]=8<=8. Check column 3: S+M+carry = O mod 10. threshold[4]=8<=8. Check column 4: (empty) + carry = M mod 10, and carry_out must be 0. checkedUpTo=4.
count=8=letters.length. checkedUpTo=4=maxCol. Return assignment.

Great, this works. Let me verify the final solution S=9,E=5,N=6,D=7,M=1,O=0,R=8,Y=2.

Column 0: D+E = 7+5 = 12. Y should be 2, carry 1. Y=2. ✓. carry=1.
Column 1: N+R+carry = 6+8+1 = 15. E should be 5, carry 1. E=5. ✓. carry=1.
Column 2: E+O+carry = 5+0+1 = 6. N should be 6, carry 0. N=6. ✓. carry=0.
Column 3: S+M+carry = 9+1+0 = 10. O should be 0, carry 1. O=0. ✓. carry=1.
Column 4: (empty)+carry = 0+1 = 1. M should be 1, carry_out 0. M=1. ✓. carry_out=0. ✓.

The solution is found. 

Now let me make sure the column check for column 4: sum = 0 (no addends) + carry(1) = 1. digit = 1 % 10 = 1. colResult[4]=M=1. ✓. c==maxCol(4), carryOut = floor(1/10) = 0. ✓.

The algorithm correctly finds the solution.

Now let me also handle the edge case where multiple addends. The colLetters just has more entries. Fine.

Let me also handle single-word puzzles? Like "A = A"? Probably not in tests. But let me make it robust.

Let me also consider: what if there are no letters? Edge case, ignore.

Let me also consider the possibility that the puzzle has lowercase letters. The problem uses uppercase, but let me handle case-insensitively? The examples use uppercase. Let me preserve case but treat letters case-sensitively. Actually, to be safe, I'll just use the characters as-is.

Let me also think about the return format. The function should return an object mapping each letter to its digit. E.g., {S:9, E:5, ...}. Let me check the exercism test expectations. Typically, the test does something like:

```javascript
const expected = { S: 9, E: 5, N: 6, D: 7, M:

Time is up. Stop thinking and write the final answer now.