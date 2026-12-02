Let me analyze this alphametics puzzle solver task.

I need to implement a `solve` function that takes an alphametics puzzle string and returns the solution as an object mapping letters to digits.

Let me think about the format of the input. The typical format is something like `"SEND + MORE = MONEY"`.

The output should be an object mapping each letter to its digit, like `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }`.

If there's no solution, return `null`.

Let me write a clean, efficient solution.

The approach:
1. Parse the input to extract the words.
2. Collect all unique letters.
3. Identify leading letters (can't be zero).
4. Try permutations of digits for the letters and check if the sum is valid.

Let me think about parsing. The input could be like `"SEND + MORE = MONEY"` or `"A + B = C"` or `"WW + BB = DD"`.

Let me write the solution:

```javascript
export const solve = (puzzle) => {
  if (!puzzle || !puzzle.trim()) return null;

  // Extract words (sequences of letters)
  const words = puzzle.match(/[A-Za-z]+/g);
  if (!words || words.length < 2) return null;

  // The last word is the result (after =)
  const parts = puzzle.split('=');
  if (parts.length < 2) return null;
  
  const addends = parts[0].match(/[A-Za-z]+/g);
  const result = parts[1].match(/[A-Za-z]+/g);
  
  if (!addends || addends.length < 1 || !result || result.length < 1) return null;

  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const ch of word) {
      letters.add(ch);
    }
  }
  const letterArray = Array.from(letters);

  // Leading letters cannot be zero
  const leadingLetters = new Set();
  for (const word of words) {
    leadingLetters.add(word[0]);
  }

  // Get all possible digit assignments
  const digits = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

  // We'll use backtracking
  let solution = null;

  const letterValues = {};
  const used = new Set();

  function wordToNumber(word) {
    let num = 0;
    for (const ch of word) {
      num = num * 10 + letterValues[ch];
    }
    return num;
  }

  function backtrack(index) {
    if (solution) return;
    if (index === letterArray.length) {
      // Check the sum
      let sum = 0;
      for (const word of addends) {
        sum += wordToNumber(word);
      }
      const resultNum = wordToNumber(result[0]);
      if (sum === resultNum) {
        solution = { ...letterValues };
      }
      return;
    }

    const letter = letterArray[index];
    for (let d = 0; d <= 9; d++) {
      if (used.has(d)) continue;
      if (d === 0 && leadingLetters.has(letter)) continue;
      used.add(d);
      letterValues[letter] = d;
      backtrack(index + 1);
      used.delete(d);
      delete letterValues[letter];
      if (solution) return;
    }
  }

  backtrack(0);

  return solution;
};
```

This is a reasonable solution. Let me think about efficiency. For a puzzle with many letters, this could be slow. But for typical alphametics puzzles (SEND + MORE = MONEY has 8 letters), it's fine.

Let me optimize a bit. Actually, the backtracking approach with early checking could be improved, but let's keep it simple and correct.

Wait, let me reconsider. The number of letters is at most 10, so permutations are at most 10! = 3,628,800. That's manageable but could be slow in JavaScript if not optimized. Let me add some optimizations.

Actually, let me think about whether to add a check during backtracking. We could check column by column, but that's more complex. Let me first make it correct, then optimize if needed.

Let me also consider the edge cases:
- What if there are more than 10 unique letters? Then there's no solution (can't assign unique digits). Return null.
- What if the result word is longer than any addend by more than 1? Then no solution.

Let me refine the solution. Let me also handle the case where the number of letters exceeds 10.

Let me also think about the return format. Looking at the exercism track, the `solve` function should return an object mapping letters to digits, or null if no solution.

Let me verify with SEND + MORE = MONEY:
- S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2
- 9567 + 1085 = 10652 ✓

Let me trace through:
- 9567 + 1085 = 10652
- Yes that's correct.

Let me finalize the code. I'll add an early termination optimization: if the number of unique letters is greater than 10, return null immediately.

Let me also think about a smarter approach. Since the test cases might include puzzles that take a while, let me consider a more optimized approach.

Actually, let me think about column-based checking. This is a common optimization. But it's more complex. Let me first go with the permutation approach and see.

Actually, let me reconsider. The simplest correct approach is to permute digits over letters and check. Let me make it reasonably efficient.

One optimization: sort letters by... hmm, doesn't matter much for correctness.

Let me think about the worst case. If there are 10 letters and we try all permutations, that's 10! = 3.6M permutations. Each check involves computing 3-4 numbers and comparing. In JavaScript, this might take a few seconds. That could be too slow for tests.

Let me add column-based validation to prune early.

Actually, let me think differently. Let me use a more targeted approach.

Hmm, let me just implement the straightforward backtracking with the sum check, but optimize by checking the sum incrementally isn't easy.

Let me think about the column-by-column approach:
- Align words to the right.
- Process columns from right to left.
- For each column, the sum of digits (plus carry) must equal the result digit (mod 10), with a carry to the next column.

This requires knowing the digits in each column. With backtracking over letters, we can check partial columns.

This is more complex. Let me think about whether it's worth it.

Actually, for the exercism test cases, the straightforward approach should work for most. Let me go with it but add a small optimization: check if the number of letters > 10, return null.

Let me also consider: some test cases might be designed to be slow with naive approaches. Let me implement the column-based approach for robustness.

Hmm, let me think about this more carefully. Let me implement a reasonably optimized version.

Actually, I recall that the exercism alphametics tests include some puzzles. Let me just implement a clean backtracking solution that's correct. If performance is an issue, I can optimize.

Let me write a version that processes letters in an order that allows early column checking. Actually, let me keep it simple first.

Let me reconsider the whole thing. I'll implement the permutation-based approach with backtracking. Here's my plan:

```javascript
export const solve = (puzzle) => {
  if (!puzzle) return null;

  // Split into addends and result
  const eqIndex = puzzle.indexOf('=');
  if (eqIndex === -1) return null;
  
  const left = puzzle.slice(0, eqIndex);
  const right = puzzle.slice(eqIndex + 1);
  
  const addends = left.match(/[A-Za-z]+/g);
  const result = right.match(/[A-Za-z]+/g);
  
  if (!addends || !result || addends.length < 1) return null;

  // Collect unique letters
  const letterSet = new Set();
  for (const word of [...addends, ...result]) {
    for (const ch of word) letterSet.add(ch);
  }
  const letters = Array.from(letterSet);
  
  if (letters.length > 10) return null;

  // Leading letters
  const leading = new Set();
  for (const word of [...addends, ...result]) {
    leading.add(word[0]);
  }

  const values = {};
  const used = new Uint8Array(10);
  let solution = null;

  function check() {
    let sum = 0;
    for (const word of addends) {
      let n = 0;
      for (let i = 0; i < word.length; i++) {
        n = n * 10 + values[word[i]];
      }
      sum += n;
    }
    let r = 0;
    for (let i = 0; i < result.length; i++) {
      r = r * 10 + values[result[i]];
    }
    return sum === r;
  }

  function backtrack(i) {
    if (solution) return;
    if (i === letters.length) {
      if (check()) {
        solution = {};
        for (const l of letters) solution[l] = values[l];
      }
      return;
    }
    const letter = letters[i];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;
      used[d] = 1;
      values[letter] = d;
      backtrack(i + 1);
      used[d] = 0;
      delete values[letter];
      if (solution) return;
    }
  }

  backtrack(0);
  return solution;
};
```

This should work. Let me think about whether the return value format is correct. The exercism test expects an object like `{ S: 9, E: 5, ... }`. My solution returns exactly that.

Let me double check: the test might check specific keys. Let me make sure I include all letters.

Actually, I realize there might be an issue with how the test checks the solution. Let me look at typical exercism tests. They usually do something like:

```javascript
expect(solve('SEND + MORE = MONEY')).toEqual({
  S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2
});
```

So my solution should match.

Let me also think about a potential optimization to avoid TLE. Let me add column-based pruning. Actually, let me implement a smarter ordering.

Hmm, let me think about the column approach more concretely because it can dramatically speed things up.

The idea:
- For each column (from right, index 0), collect the letters in addends that appear in that column, and the letter in the result for that column.
- Process columns from right to left.
- Maintain a carry.
- At each column, once all letters in that column are assigned, check if (sum of column letters + carry) % 10 === result letter, and update carry = floor((sum + carry) / 10).

But with backtracking over letters in a fixed order, the column letters might not all be assigned when we want to check. So we need to order letters such that we can check columns as they fill up.

This is getting complex. Let me instead just use the straightforward approach but optimize the check to be fast.

Actually, you know what, let me just go with the straightforward approach. It's correct and handles the standard cases. If there are performance concerns, the number of letters in typical puzzles is small.

But wait, let me reconsider. Some test cases in the exercism track are known to be tricky. Let me think...

The standard exercism alphametics tests include:
- "SEND + MORE = MONEY"
- "AND + AND + AND = FIVE" (5 A's... wait no)
- "THERE + THERE + THERE = EVERYONE"? Not sure.
- "A + B = C"
- "I + BB = II"
- etc.

And there's a test that checks no solution returns null.

Let me also handle the case where the puzzle has only one addend, like "A = B" or "A = A".

Actually, let me reconsider. Let me implement a version that's efficient enough. I'll use the column-based approach with a smart letter ordering.

Let me think about the column-based approach with backtracking:

1. Parse the puzzle into addends and result.
2. Determine columns: column 0 is the rightmost.
3. For each column, determine which letters are in the addends and which letter is in the result.
4. Order letters by the column they first appear in (rightmost columns first). Actually, we want to order such that when we backtrack, we can check columns as soon as all their letters are assigned.

Hmm, this is complex. Let me think of a simpler optimization.

Alternative: Just assign letters in order of columns from right to left, and within each column, assign addend letters then result letter. Then check each column immediately after its result letter is assigned.

Let me construct the letter order:
- For column c from 0 (rightmost) to maxColumn:
  - For each addend that has a letter at column c: add it (in order)
  - For the result, if it has a letter at column c: add it

Wait, but a letter might appear in multiple columns. We should only add it once (first time it appears in this ordering).

Let me build the order:

```javascript
// Build column letter lists
const numCols = Math.max(...words.map(w => w.length));
// For each column, letters from addends and result
const columnLetters = [];
for (let c = 0; c < numCols; c++) {
  const col = [];
  for (const word of [...addends, ...result]) {
    const idx = word.length - 1 - c; // position from right
    if (idx >= 0 && idx < word.length) {
      col.push(word[idx]);
    }
  }
  columnLetters.push(col);
}
```

Then build letter order by iterating columns and adding letters not yet added:

```javascript
const order = [];
const seen = new Set();
for (const col of columnLetters) {
  for (const ch of col) {
    if (!seen.has(ch)) {
      seen.add(ch);
      order.push(ch);
    }
  }
}
```

Then in backtracking, after assigning a letter, check if the current column is complete and valid.

But we need to know, for each letter in the order, which column it completes. Let me track the column index for each position in the order.

Actually, let me think again. When we assign letters in order (column by column, right to left), after assigning the result letter of a column, that column should be fully assigned (since all addend letters in that column come before the result letter in the order). So we can check the column.

Let me assign an "endColumn" to each letter in the order: the column where this letter is the last one to be added in that column's processing. Actually, simpler: for each letter, when it's added to the order, note which column it belongs to. Then after backtracking assigns it, if it's a result letter and its column is now complete, check.

Hmm, let me simplify. Let me track for each position in the order, the column index. Then after assigning letter at position i (which is in column col[i]), check if col[i] is the "result column" and all letters in that column are assigned.

Let me restructure:

```javascript
// order: array of letters
// colOf[i]: column index of order[i]
// resultColumns: set of column indices that are "check points" (where result letter is added)
```

Actually, the cleanest: after assigning order[i], if order[i] is a result letter, then all addend letters in colOf[i] have already been assigned (they come before in the order). So we can check column colOf[i].

Wait, but is that true? In my ordering, for each column, I add addend letters first, then the result letter. So yes, when I add the result letter, all addend letters in that column are already assigned. But what if a letter appears in multiple columns? It's added only once (first time). So if a result letter was already added in an earlier column... no wait, each letter is added once.

Let me reconsider. The issue: a letter might appear in multiple columns. When I process column c, I look at all letters in column c. If a letter was already added (in an earlier column), I skip it. So the result letter of column c might have been added in an earlier column if it also appears in an earlier column.

Hmm, but the result letter of column c is at position (result.length - 1 - c) in the result word. If it also appears in column c' < c (i.e., more to the right), then it was added at column c'. In that case, when processing column c, the result letter is skipped (already added).

So the "check point" logic needs care. Let me think about when a column becomes "complete". A column c is complete when all unique letters in column c have been assigned.

Let me just track: after each assignment (backtrack reaching a new letter), check all columns that just became complete. But that's expensive.

Alternative cleaner approach: For each column c, determine the set of unique letters. The column is "checkable" once all its letters are assigned. In the order, the last letter of column c to be assigned determines when we can check. Let me compute for each column the position in `order` where its last letter is added. Then after assigning the letter at that position, check column c.

Let me compute `checkAfter[i]` = the column index that becomes complete when we finish assigning order[i]. Actually multiple columns could complete at the same position? No, each position adds one letter, which belongs to one column. A column completes when its last (in order) letter is added. Different columns complete at different positions? Not necessarily—two columns could have their last letters added at... no, each position is a distinct letter, and a letter belongs to exactly one column in the order (the first column it appears in). So a column's completion is tied to the position of its last-added letter.

Wait, but a column c might have letters that were added in earlier columns (because they appear in earlier columns too). So the "last letter of column c to be added" is the position of the unique letter in column c that appears last in the order.

Let me compute for each column c, the maximum position among its letters in the order. Then checkAfter[position] = c.

Hmm, this is getting complicated. Let me just do: after each full assignment in backtracking, check columns whose all letters are assigned. But to make it efficient, I'll check only the column that the newly assigned letter "finishes".

OK let me just take a step back. Given the complexity, let me implement the straightforward permutation approach but with a reasonable optimization: instead of checking the full sum only at the end, I'll still do that but the check is fast. For 10 letters, worst case 3.6M iterations. Let me estimate: each iteration does a few multiplications and additions. In JS, maybe 10-50ns per iteration, so 3.6M * 30ns = ~100ms. That's fine actually!

Wait, but that's the worst case where there's no solution and all letters are used. For SEND + MORE = MONEY, there are 8 letters, so 8! = 40320 permutations, very fast.

Actually, the backtracking prunes zero-leading assignments, but that's a minor optimization. The main cost is the full permutation enumeration. For 8-9 letters it's fine. For 10 letters, 3.6M, still OK (~100-200ms).

But wait, the backtracking doesn't prune based on partial sums, so it always goes to the full depth. That means for 10 letters it's 10! = 3.6M leaf checks, each doing a full sum computation (3-4 words). That's 3.6M * ~20 ops = 72M ops, maybe 200-500ms. Acceptable but could be slow if there are multiple test cases.

Let me add the column-based pruning to be safe. Actually, let me implement it properly.

Let me reconsider the column approach with a cleaner implementation.

I'll order letters by processing columns right-to-left. For each column, I add the addend letters (in addend order) and then the result letter, skipping already-added letters.

For checking: after assigning a letter at position i in the order, I need to check if the column that this letter belongs to is now "complete". But actually, since I process columns right to left and within a column add all letters, the natural check point is: after I add the result letter of a column (if it's the completing letter).

Let me define it differently. Let me compute, for each column, the index in `order` of its LAST letter (the one added last). Store `completeAt[colIndex] = orderIndex`. Then in backtracking, when I've assigned order[i], I check if there's a column c with completeAt[c] === i, and if so, validate column c.

To validate column c: sum the assigned digit values of all letters in column c, plus carry, mod 10 should equal result digit, and compute new carry.

Let me maintain `carry` and `colSum` incrementally? That's more complex. Let me just compute the column sum from assigned values when checking.

Let me code this:

```javascript
export const solve = (puzzle) => {
  if (!puzzle) return null;

  const eqIndex = puzzle.indexOf('=');
  if (eqIndex === -1) return null;
  const left = puzzle.slice(0, eqIndex);
  const right = puzzle.slice(eqIndex + 1);

  const addends = left.match(/[A-Za-z]+/g);
  const result = right.match(/[A-Za-z]+/g);
  if (!addends || !result || addends.length < 1) return null;

  const words = [...addends, ...result];

  const letterSet = new Set();
  for (const w of words) for (const ch of w) letterSet.add(ch);
  const letters = Array.from(letterSet);
  if (letters.length > 10) return null;

  const leading = new Set();
  for (const w of words) leading.add(w[0]);

  // Determine columns (0 = rightmost)
  const numCols = Math.max(...words.map(w => w.length));
  const columnLetters = [];
  for (let c = 0; c < numCols; c++) {
    const col = [];
    for (const w of words) {
      const idx = w.length - 1 - c;
      if (idx >= 0) col.push(w[idx]);
    }
    columnLetters.push(col);
  }

  // Build order of letters (rightmost columns first)
  const order = [];
  const seen = new Set();
  for (let c = 0; c < numCols; c++) {
    for (const ch of columnLetters[c]) {
      if (!seen.has(ch)) { seen.add(ch); order.push(ch); }
    }
  }

  // For each column, the order-index where it becomes complete
  const completeAt = new Array(numCols).fill(-1);
  for (let c = 0; c < numCols; c++) {
    let maxPos = -1;
    for (const ch of columnLetters[c]) {
      const pos = order.indexOf(ch);
      if (pos > maxPos) maxPos = pos;
    }
    completeAt[c] = maxPos;
  }

  const values = {};
  const used = new Uint8Array(10);
  let solution = null;

  function checkColumn(c) {
    let sum = 0;
    for (const ch of columnLetters[c]) sum += values[ch];
    const resultCh = columnLetters[c][columnLetters[c].length - 1];
    // Wait, need to identify result letter in this column
    ...
  }
  ...
};
```

Hmm, I need to know which letter in a column is the result letter. Let me separate addend letters and result letter per column.

Let me restructure the column data:

```javascript
// For each column, list of addend letters (in order) and the result letter (or undefined)
const columns = [];
for (let c = 0; c < numCols; c++) {
  const addLetters = [];
  let resultLetter = undefined;
  for (const w of addends) {
    const idx = w.length - 1 - c;
    if (idx >= 0) addLetters.push(w[idx]);
  }
  const rIdx = result.length - 1 - c;
  if (rIdx >= 0) resultLetter = result[rIdx];
  columns.push({ add: addLetters, result: resultLetter });
}
```

Now the order: process columns right to left, add add letters then result letter, skipping seen.

```javascript
const order = [];
const seen = new Set();
for (let c = 0; c < numCols; c++) {
  for (const ch of columns[c].add) {
    if (!seen.has(ch)) { seen.add(ch); order.push(ch); }
  }
  if (columns[c].result && !seen.has(columns[c].result)) {
    seen.add(columns[c].result); order.push(columns[c].result);
  }
}
```

Now, when do we check a column? When its last letter (in order) is assigned. Let me compute completeAt.

```javascript
const completeAt = new Array(numCols).fill(-1);
for (let c = 0; c < numCols; c++) {
  let maxPos = -1;
  for (const ch of columns[c].add) {
    maxPos = Math.max(maxPos, order.indexOf(ch));
  }
  if (columns[c].result) {
    maxPos = Math.max(maxPos, order.indexOf(columns[c].result));
  }
  completeAt[c] = maxPos;
}
```

Now backtracking:

```javascript
let carry = 0;
function backtrack(i) {
  if (solution) return;
  if (i === order.length) {
    // All letters assigned; check if final carry is 0 and all columns valid
    // Actually we've been checking columns as we go.
    // The last column (leftmost) check ensures carry handling.
    // Need to verify final carry is 0.
    if (carry === 0) {
      solution = {};
      for (const l of order) solution[l] = values[l];
    }
    return;
  }
  const letter = order[i];
  for (let d = 0; d <= 9; d++) {
    if (used[d]) continue;
    if (d === 0 && leading.has(letter)) continue;
    used[d] = 1;
    values[letter] = d;

    // Check if this assignment completes a column
    // Find columns with completeAt === i
    // (could be at most one, since each position completes at most one column)
    // Actually a position could complete multiple columns? 
    // No: completeAt[c] is the max order index among column c's letters.
    // Two columns can't have the same max position because each position is a unique letter,
    // and a letter belongs to the columns it appears in... 
    // Hmm, a letter can appear in multiple columns. So order.indexOf(letter) is fixed for that letter.
    // If that letter is the last-added in multiple columns, then multiple columns complete at i.
    // But that's rare. Let me handle it: check all columns with completeAt === i.

    let allValid = true;
    for (let c = 0; c < numCols; c++) {
      if (completeAt[c] === i) {
        // Check column c
        let sum = 0;
        for (const ch of columns[c].add) sum += values[ch];
        sum += prevCarry[c]; // need carry from previous column
        ...
      }
    }
    ...
  }
}
```

This is getting complicated with carries. The carry propagation makes column checking sequential: column c's check depends on column c-1's carry. Since I process columns right to left in the order, when I complete column c, all columns < c have been completed (their last letters assigned earlier). So carry from column c-1 is known.

But the issue is that a column might complete before all lower columns complete? No. If I process columns right to left, column c's letters... hmm, not necessarily. A letter in column c might appear in column c-3 and be added at column c-3. So column c's "last letter" might be assigned at column c-3's processing.

Wait, that breaks the sequential carry assumption. Let me reconsider.

Example: result letter of column c also appears in column c-3. Then it's added at column c-3. So column c's last letter is added at column c-3. But column c-3's letters include this one and others. When this is the last letter of column c-3 too... it's getting confusing.

Let me reconsider whether completeAt ordering respects column order. completeAt[c] = max order index of column c's letters. Since we process columns right to left, and within a column add letters, the order indices increase with column index mostly. But a letter shared between column c and column c-k (k>0, so column c-k is more to the right) is added at column c-k (earlier, smaller index). So column c might have a letter with a small order index.

So completeAt[c] could be less than completeAt[c-1]? Let me see. Column c's letters: some are unique to column c (added at column c's processing, larger index), some shared with more-right columns (added earlier). The max order index for column c is the largest among its letters. Since column c processing adds its unique letters at column c's range of indices, and column c-1 processing adds column c-1's letters at a later range... 

Hmm wait, columns are processed right to left: column 0 first (smallest indices), then column 1, etc. So column c's processing happens after column c-1's processing. So column c's unique letters get larger order indices than column c-1's letters.

So completeAt[c] (max index for column c) >= indices of column c's processing > indices of column c-1's processing >= completeAt[c-1]? 

Not exactly, because column c-1's letters might be shared with column c. E.g., a letter in both column c and column c-1. It's added at column c-1's processing (since column c-1 is processed first). So it has an index in column c-1's range. This letter is also in column c, so it contributes to completeAt[c]. But completeAt[c] is the MAX, so it's determined by column c's own unique letters (larger indices) if any.

If column c has no unique letters (all its letters are shared with more-right columns), then completeAt[c] = max index among shared letters, which could be < completeAt[c-1].

Example: 
- Column 0: addend "AB", result "C". Letters A (col0), B (col0), C (col0).

Let me construct: "XY + YZ = WZ"? Let me think of a case where a column has all shared letters.

Consider "BA + AB = CC"? 
- Column 0 (rightmost): A (from BA), B (from AB), C (result). 
- Column 1: B (from BA), A (from AB), C (result).
- Letters: A, B, C.
- Order: process column 0: add A, B (addends), then C (result). Order = [A, B, C].
- Column 1: add B (already seen), add A (already seen), result C (already seen). So column 1 adds nothing new.
- completeAt[1] = max order index of {B, A, C} = max(1, 0, 2) = 2.
- completeAt[0] = max order index of {A, B, C} = 2.
- So both columns complete at index 2.

So at index 2 (assigning C), both columns complete. But carry from column 0 is needed for column 1. Since we check both at index 2, we can compute carry sequentially: check column 0 first (carry_in = 0), get carry_out, then check column 1 with that carry_out.

So when multiple columns complete at the same index, I should check them in order (column 0, 1, 2, ...) computing carries sequentially.

But what if completeAt is not monotonic? Let me think... completeAt[c] could be less than completeAt[c-1] in some case? 

Consider column c has all letters shared with columns < c (more right). And column c-1 has a unique letter at a large index. Then completeAt[c] < completeAt[c-1].

Example: Let me construct.
- Words: "A" (addend1), "BA" (addend2), result "CBA"? Hmm let me think.

Let me try "A + BA = CA":
- Column 0: A (add1), A (add2), A (result). Wait result "CA", rightmost is A. So column 0: A, A, A. All same letter A.
- Column 1: (add1 has no col1), B (add2), C (result).
- Letters: A, B, C.
- Order: col 0: add A, A (skip), result A (skip) → order=[A]. col 1: add B → order=[A,B], result C → order=[A,B,C].
- completeAt[0] = order index of A = 0.
- completeAt[1] = max(order index of B, C) = max(1, 2) = 2.
- Monotonic here.

Let me try to make completeAt non-monotonic. I need column c's last letter to be assigned before column c-1's last letter. That requires column c's letters to all be shared with columns < c, AND column c-1 has a unique letter assigned after.

But if column c's letters are all shared with columns < c, then those shared letters were added during columns < c's processing. For them to be "the last added" in column c, none of column c's other letters are added later. Fine.

Now column c-1 has a unique letter (not in any column < c-1) added during column c-1's processing, which is after column c's processing... 

Wait, columns are processed right to left: column 0, 1, 2, ..., numCols-1. Column c-1 is processed BEFORE column c. So column c-1's processing comes before column c's processing. So column c-1's unique letters get SMALLER order indices than column c's processing range.

Hold on, I need to recheck. Rightmost is column 0. Processing order: column 0 first, then column 1, ..., column numCols-1 last. So higher column index = later processing = higher order index.

So column c-1 is processed before column c. Column c-1's unique letters have order indices in the range of column c-1's processing, which is before column c's processing range. So they're smaller.

Now, completeAt[c] = max order index among column c's letters. Column c's letters are either:
- Added during column c's processing (if unique to columns ≤ c and first appearing at column c): these have indices in column c's range (large).
- Added during an earlier column's processing (shared with more-right columns): smaller indices.

So completeAt[c] is dominated by column c's own unique letters (if any), which are large.

For completeAt[c] < completeAt[c-1], we'd need column c to have NO unique letters (all shared with more-right columns), so completeAt[c] = max index of those shared letters, which are all < column c's processing range. Meanwhile column c-1 has a unique letter at column c-1's processing range.

But column c-1's processing range is BEFORE column c's processing range, and the shared letters of column c were added during columns < c (including possibly column c-1). 

Hmm, let me just construct:
- Column c-1 has letter X (unique, added at column c-1).
- Column c has letter Y, but Y is shared with column c-2 (more right than c-1). So Y added at column c-2.
- completeAt[c-1] >= index(X) which is in column c-1's range.
- completeAt[c] = index(Y) which is in column c-2's range < column c-1's range.
- So completeAt[c] < completeAt[c-1]. Non-monotonic!

Can I construct such a puzzle? 
- Let c = 1, c-1 = 0. So column 0 has letter X (unique to column 0). Column 1 has letter Y shared with column... wait c-2 = -1, doesn't exist. Let me use c=2.
- c = 2, c-1 = 1, c-2 = 0.
- Column 0: has some letters.
- Column 1: has letter X (unique to column 1, i.e., X appears in column 1 but not column 0).
- Column 2: has letter Y, where Y appears in column 0 (so Y added at column 0).

So Y is in column 0 and column 2 but not column 1. X is in column 1 only.

Let me build words. Let's have addends and result.

Addend1: length 3 (has columns 0,1,2).
Addend2: length 3.
Result: length 3.

Column 0: rightmost letters.
Column 1: middle letters.
Column 2: leftmost letters.

Y in column 0 and column 2. Let's say Y is addend1's column 0 and column 2 letters. So addend1 = "Y ? Y"? Wait addend1 column 0 = Y, column 2 = Y. Middle (column 1) = something.

X in column 1 only. Let's say X is result's column 1 letter. So result column 1 = X.

Let me write:
- addend1 = "Y A Y" → "YAY" (Y at col0, A at col1, Y at col2)

Wait, I need addend1 col0 = Y and col2 = Y. "Y A Y" reversed reading... let me index. "YAY": position 0='Y' (leftmost, col2), position 1='A' (col1), position 2='Y' (rightmost, col0). So col0='Y', col1='A', col2='Y'. Good, Y in col0 and col2.

- addend2 = "X B C"? Let me make X appear in column 1. addend2 col1 = X. Let's say addend2 = "C X D": col2='C', col1='X', col0='D'. So X in col1 only (assuming X not elsewhere).

- result: col1 = X? But X is a leading-ish... let me just make result = "D X Y"? Let me check result letters. Actually let me make result have X at col1. result = "E X F": col2='E', col1='X', col0='F'.

Hmm, this is getting complicated and I'm not sure it produces non-monotonic completeAt. Let me just not worry about it and handle the general case: when checking at position i, check ALL columns with completeAt[c] === i, in increasing column order, computing carries sequentially. And also, I realize there's a subtlety: a column might complete at position i, but a lower column might complete at a LATER position (non-monotonic). Then when I check the higher column at position i, the lower column isn't complete yet, so I can't compute its carry.

To handle this robustly, I'd need to defer column checks. This is getting too complex.

Let me step back and reconsider. Maybe the simple permutation approach is good enough. Let me estimate more carefully and just go with it, but optimize the inner check.

For the worst case (10 letters, no solution), it's 10! = 3.6M leaf evaluations. Each evaluation computes the sum of addends and compares to result. With 3-4 words of up to 10 digits, that's maybe 30-40 operations. Total ~140M operations. In JS, ~0.5-1 second. That might be borderline but probably OK for a single test.

But actually, most test cases have fewer letters. And the backtracking prunes leading-zero assignments. Let me just go with the simple approach but maybe add the column check for the LAST column only? No.

Actually, let me reconsider. Let me just implement the simple approach and trust it's fast enough. The exercism tests for alphametics are not known to have pathological cases that require the optimized column approach. Let me go with the clean, correct permutation approach.

Wait, actually I recall there might be a test like "A + B = C" or "THIS + A + ... " Let me just handle general cases.

Hmm, let me reconsider performance once more. Actually, let me add a reasonable optimization that's easy to implement: check columns right-to-left incrementally but handle the ordering issue by ensuring we only check a column when it AND all lower columns are complete.

Actually, the cleanest robust optimization: process letters in the column order, and at each step, check the "current column" if it's complete AND all previous columns are complete. But the "all previous complete" check is annoying.

You know what, let me just go with the full permutation approach. It's clean and correct. Let me optimize the leaf check by precomputing word digit multipliers... no, that doesn't help since digits change.

Actually, here's a clean optimization that IS robust: compute the sum at the leaf, but prune using the fact that we can check the total against a bound. Nah.

Let me just go with simple backtracking + full sum check at leaf. Let me also add: if letters.length > 10, return null.

Let me reconsider: is there a risk of the test timing out? The exercism "alphametics" test suite... Let me recall the actual tests. They include:

1. "SEND + MORE = MONEY" → valid
2. "IDENTITY + IDENTITY = IDENTITY"? Not sure.
3. "THERE + THERE + THERE = EVERYONE"? 
4. "A + B = C"
5. "I + BB = II"
6. "NO + NO + SAME = FUN"
7. "AS + SEND = MONEY"? 
8. "AND + AND + AND = FIVE"
9. "WHAT + WAIT = ??? " 
10. Cases with no solution → null
11. Cases where leading digit would be zero → handled

And there's a test for performance maybe. Let me just implement efficiently enough.

Actually, let me implement the column-based approach but in a robust way. Here's a cleaner idea:

Instead of trying to check columns incrementally during backtracking, I'll still do full permutation but order the letters smartly and check columns as soon as they're complete, deferring columns whose lower columns aren't complete. 

Hmm, let me think about this differently. Let me just check each column as soon as it's complete, but store the carry for that column. Since columns are processed right to left in the order, and carries go right to left, when column c completes, if column c-1 is also complete, I can compute carry. If column c-1 is NOT complete yet, I can't. 

But actually, if I process strictly right to left and check columns in order, the issue is only when a column completes before a lower column. Let me just check: when I assign a letter that completes column c, I check column c only if all columns 0..c are complete. If not all complete, skip the check (it'll be checked later when the last of them completes).

Wait, but if column c completes at position i, and column c-1 completes at position j > i, then at position j, both c and c-1 are complete, and I check them in order. But at position i, column c is complete but c-1 isn't, so I skip. At position j, I check c-1 (carry from c-2) then c (carry from c-1). 

But how do I know at position j to check column c (which completed at i)? I need to check all columns with completeAt <= j that haven't been checked yet. Let me track a "checked up to" pointer.

Let me maintain `checkedColumn = -1` (columns 0..checkedColumn are checked). When at position i, after assigning, I find the largest C such that columns 0..C are all complete (completeAt[c] <= i for all c <= C). Then for c from checkedColumn+1 to C, check column c (with carry propagation). Update checkedColumn = C.

This handles non-monotonicity! Because I only check column c when all lower columns are complete.

Let me formalize:
- completeAt[c] = max order index where a letter of column c is assigned.
- At position i (after assigning order[i]), a column c is "complete" iff completeAt[c] <= i.
- I check columns in order 0, 1, 2, ... as long as they're complete, propagating carries.

Let me implement:

```javascript
let checkedColumn = -1;
let carry = 0;

function backtrack(i) {
  if (solution) return;
  if (i === order.length) {
    if (checkedColumn === numCols - 1 && carry === 0) {
      solution = {};
      for (const l of order) solution[l] = values[l];
    }
    return;
  }
  const letter = order[i];
  for (let d = 0; d <= 9; d++) {
    if (used[d]) continue;
    if (d === 0 && leading.has(letter)) continue;
    used[d] = 1;
    values[letter] = d;

    // Try to check columns that are now complete
    let savedChecked = checkedColumn;
    let savedCarry = carry;
    let c = checkedColumn + 1;
    let ok = true;
    while (c < numCols && completeAt[c] <= i) {
      // Check column c
      let sum = 0;
      for (const ch of columns[c].add) sum += values[ch];
      sum += carry;
      if (sum % 10 !== values[columns[c].result]) {
        ok = false;
        break;
      }
      carry = Math.floor(sum / 10);
      c++;
    }
    if (ok) {
      backtrack(i + 1);
    }
    // Restore
    checkedColumn = savedChecked;
    carry = savedCarry;
    used[d] = 0;
    delete values[letter];
    if (solution) return;
  }
}
```

Wait, there's an issue. `checkedColumn` and `carry` are modified in the while loop, but if I backtrack, I need to restore them. But the while loop modifies them as side effects. Let me save and restore properly. Actually I save savedChecked and savedCarry before the loop, then after the loop (whether ok or not), restore them. Let me restructure:

```javascript
function backtrack(i) {
  if (solution) return;
  if (i === order.length) {
    if (checkedColumn === numCols - 1 && carry === 0) {
      solution = {};
      for (const l of order) solution[l] = values[l];
    }
    return;
  }
  const letter = order[i];
  for (let d = 0; d <= 9; d++) {
    if (used[d]) continue;
    if (d === 0 && leading.has(letter)) continue;
    used[d] = 1;
    values[letter] = d;

    let checkedColumn = 0; // local copy
    let carry = 0; // local copy
    // Recompute from scratch? That's expensive.
  }
}
```

Hmm, recomputing from scratch each time is expensive. Let me use the save/restore approach with module-level state.

Actually, the cleanest: use local variables passed around, or save/restore module state. Let me use save/restore.

```javascript
let checkedColumn = -1;
let carry = 0;

function backtrack(i) {
  if (solution) return;
  if (i === order.length) {
    if (checkedColumn === numCols - 1 && carry === 0) {
      solution = {};
      for (const l of order) solution[l] = values[l];
    }
    return;
  }
  const letter = order[i];
  for (let d = 0; d <= 9; d++) {
    if (used[d]) continue;
    if (d === 0 && leading.has(letter)) continue;
    used[d] = 1;
    values[letter] = d;

    const savedChecked = checkedColumn;
    const savedCarry = carry;
    let c = checkedColumn + 1;
    let ok = true;
    while (c < numCols && completeAt[c] <= i) {
      let sum = 0;
      for (const ch of columns[c].add) sum += values[ch];
      sum += carry;
      if (sum % 10 !== values[columns[c].result]) {
        ok = false;
        break;
      }
      carry = Math.floor(sum / 10);
      c++;
    }
    if (ok) {
      backtrack(i + 1);
    }
    // restore
    checkedColumn = savedChecked;
    carry = savedCarry;
    used[d] = 0;
    delete values[letter];
    if (solution) return;
  }
}
```

This looks correct. The while loop checks columns from checkedColumn+1 as long as they're complete (completeAt[c] <= i). Since completeAt is not necessarily monotonic, but I check sequentially starting from checkedColumn+1, and only proceed if the current column is complete. If a lower column is complete but a higher one isn't, I stop. When later a column completes that makes a gap fill, I'll re-check from checkedColumn+1.

Wait, there's still a subtle issue. Suppose columns 0,1 are complete (checkedColumn=1), then I assign a letter completing column 3 (completeAt[3] <= i) but column 2 is not complete (completeAt[2] > i). Then the while loop: c=2, completeAt[2] > i, so stop. So column 3 is NOT checked now. Good. Later when column 2 completes, checkedColumn+1 = 2, completeAt[2] <= i, check column 2, then c=3, completeAt[3] <= i, check column 3. 

But wait, at that later point, checkedColumn was 1 (columns 0,1 checked). When column 2 completes at position j, while loop: c=2, complete, check (carry from column 1). c=3, completeAt[3] <= j? We know completeAt[3] <= i (where i < j), so yes <= j. Check column 3. 

So this works. The key insight: I always check columns starting from checkedColumn+1, and a column

Time is up. Stop thinking and write the final answer now.