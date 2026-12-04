Let me analyze the test failures.

1. `A == B` — the test expects `solve` to return `null` (or `toBeNull()`). My code returns `undefined`. The test uses `toBeNull()`, so I need to return `null` instead of `undefined`.

Wait, but also `A == B` has `==` as separator. My code splits on `=` which would give `['A ', '', ' B']` — three parts. Let me check: `'A == B'.split('=')` gives `['A ', '', ' B']`. So `parts.length` is 3, not 2. So my code returns `undefined`.

I need to handle `==` as the separator. Let me split on `==` first, or handle both `=` and `==`.

Actually, the puzzle uses `==` as the equals sign. So I should split on `==`.

Let me reconsider. `'A == B'.split('==')` gives `['A ', ' B']`. That's 2 parts. Good.

But what if the puzzle uses single `=`? The task description shows `SEND + MORE = MONEY` with single `=`. But the tests use `==`. Let me handle both by splitting on `==` first, and if that doesn't work, fall back to `=`.

Actually, let me just split on `==`. But to be safe, I could replace `==` with `=` then split. Hmm, but that could break if there's a single `=`. Let me think.

The safest approach: split on `==` if present, otherwise split on `=`.

Let me do:
```js
let eqIndex = puzzle.indexOf('==');
let parts;
if (eqIndex !== -1) {
  parts = [puzzle.slice(0, eqIndex), puzzle.slice(eqIndex + 2)];
} else {
  parts = puzzle.split('=');
}
```

Actually simpler: `puzzle.split('==')` — if the puzzle uses `==`, this gives 2 parts. If it uses single `=`, then `split('==')` gives 1 part (the whole string), which is wrong.

Let me handle it robustly:
```js
const eq = puzzle.includes('==') ? '==' : '=';
const parts = puzzle.split(eq);
```

2. The `toBeNull()` issue: I need to return `null` when there's no solution, not `undefined`. Let me change all `return undefined` to `return null`.

Wait, but for the valid solutions, the tests use `toEqual(expected)` where expected is an object like `{"A": 9, "M": 1, "O": 0, "S": 2}`. My code returns `assignment` which is an object. That should match. Good.

But wait, the tests expect specific orderings? No, `toEqual` does deep equality regardless of key order. So that's fine.

3. Let me look at the leading zero test: `'ACA + DD == BD'`. Expected `null`. Let me trace through.

Words: `ACA`, `DD`, `BD`. Leading letters: `A`, `D`, `B`. 

ACA + DD = BD. 
- ACA is 3 digits, DD is 2 digits, BD is 2 digits.
- For the sum of a 3-digit and 2-digit number to be a 2-digit number... max ACA is 987 + 99 = 1086, which is 4 digits. Min is 100 + 11 = 111, 3 digits. So the result can't be a 2-digit number. Hence no solution. Good, returns null.

Wait, but actually there's a subtlety. Let me re-examine my column logic.

Actually, let me reconsider the whole approach. Let me re-examine the column processing.

For `ACA + DD == BD`:
- maxLen = 3 (from ACA).
- Column 0 (rightmost): addend letters from position 0 (rightmost): A (from ACA), D (from DD). result letter: D (position 0 of BD).
- Column 1: addend letters: C (ACA), D (DD). result letter: B (position 1 of BD).
- Column 2: addend letters: A (ACA). result letter: null (position 2 of BD doesn't exist).

So column 2 has result null. When pos reaches addends.length (which is 1 for column 2), we call backtrack(colIndex+1, 0, carry). Column 3 doesn't exist, so columns[3] is undefined. Then `const col = columns[3]` is undefined, and `col.addends` throws error.

Hmm, that's a bug. When we go past the last column, we need to check that carry is 0.

Let me fix: when colIndex >= columns.length, check if carry === 0.

Actually, let me restructure. Let me handle the base case properly.

Let me reconsider the whole algorithm. Let me rewrite it more carefully.

```javascript
export const solve = (puzzle) => {
  // Split on == or =
  const eq = puzzle.includes('==') ? '==' : '=';
  const parts = puzzle.split(eq);
  if (parts.length !== 2) return null;

  const addends = parts[0]
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const result = parts[1].trim();
  if (!result) return null;

  const words = [...addends, result];
  const letters = [...new Set(words.join(''))];
  if (letters.length > 10) return null;

  const leading = new Set(
    words.filter((w) => w.length > 1).map((w) => w[0])
  );

  const maxLen = Math.max(...words.map((w) => w.length));
  const columns = [];
  for (let c = 0; c < maxLen; c++) {
    const addendLetters = [];
    for (const word of addends) {
      const idx = word.length - 1 - c;
      if (idx >= 0) addendLetters.push(word[idx]);
    }
    const resultIdx = result.length - 1 - c;
    const resultLetter = resultIdx >= 0 ? result[resultIdx] : null;
    columns.push({ addends: addendLetters, result: resultLetter });
  }

  const assignment = {};
  const used = new Array(10).fill(false);

  function backtrack(colIndex, pos, carry) {
    // Base case: all columns processed
    if (colIndex >= columns.length) {
      return carry === 0;
    }

    const col = columns[colIndex];

    if (pos === col.addends.length) {
      if (col.result === null) {
        return backtrack(colIndex + 1, 0, carry);
      }
      const sum =
        col.addends.reduce((a, l) => a + (assignment[l] ?? 0), 0) + carry;
      const lastDigit = sum % 10;
      const newCarry = Math.floor(sum / 10);

      if (assignment[col.result] !== undefined) {
        return assignment[col.result] === lastDigit
          ? backtrack(colIndex + 1, 0, newCarry)
          : false;
      }
      if (used[lastDigit] || (lastDigit === 0 && leading.has(col.result))) {
        return false;
      }
      used[lastDigit] = true;
      assignment[col.result] = lastDigit;
      if (backtrack(colIndex + 1, 0, newCarry)) return true;
      used[lastDigit] = false;
      delete assignment[col.result];
      return false;
    }

    const letter = col.addends[pos];
    if (assignment[letter] !== undefined) {
      return backtrack(colIndex, pos + 1, carry);
    }
    for (let d = 0; d < 10; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;
      used[d] = true;
      assignment[letter] = d;
      if (backtrack(colIndex, pos + 1, carry)) return true;
      used[d] = false;
      delete assignment[letter];
    }
    return false;
  }

  if (backtrack(0, 0, 0)) {
    return assignment;
  }
  return null;
};
```

Wait, there's still an issue. When col.result is null and we recurse to the next column, but what if the next column also has result null and eventually we reach colIndex >= columns.length with carry != 0? That's handled by the base case.

But there's another subtle issue. Consider the last column where result is null. We recurse to colIndex+1 with carry. If colIndex+1 >= columns.length, base case checks carry === 0. Good.

But wait, there's a case where the result is longer than all addends. E.g., SEND + MORE = MONEY. maxLen = 5 (MONEY). The addends are 4 digits. So column 4 (leftmost) has addend letters [] (empty), result letter M.

Let me trace column 4: pos === 0 === addends.length (0). col.result = M (not null). sum = 0 + carry. lastDigit = carry % 10. newCarry = floor(carry/10). Since carry from previous column... Let me think. Actually the carry into column 4 must produce M as the digit and 0 as the new carry.

Hmm wait, but there's an issue. When addends.length is 0 and result is not null, we compute sum = carry (0 addends). lastDigit = carry % 10. If carry is 0, lastDigit = 0, newCarry = 0. Then we assign M = 0. But M is a leading letter! So leading.has(M) is true, and lastDigit === 0, so we return false. Good, that prevents M = 0.

But actually, in SEND + MORE = MONEY, the carry into the last column should be such that M = carry. Let me think. The maximum sum of two 4-digit numbers is 9999 + 9999 = 19998, so the carry into the 5th column is at most 1. So M = 1 (carry), and lastDigit = 1, newCarry = 0. Then base case: colIndex=5 >= 5, carry=0, returns true. 

But wait, in my logic for column 4: sum = 0 + carry = carry (say 1). lastDigit = 1 % 10 = 1. newCarry = floor(1/10) = 0. assignment[M] is undefined. used[1]? maybe. lastDigit=1 != 0, so OK. Assign M=1. Recurse to colIndex=5, pos=0, carry=0. Base case: colIndex=5 >= 5, carry=0, return true. 

Now let me reconsider the issue with the base case and the `col.result === null` recursion.

Actually, let me reconsider. There might be an issue where multiple columns have null result. Let me handle it. If col.result is null, we recurse to colIndex+1. If that also has null result, we recurse again. Eventually we hit a column with a result or colIndex >= columns.length.

But there's a subtle bug: when col.result is null and we recurse, we don't check carry. That's fine because carry propagates.

Hmm, but actually there's a concern: what if the result is shorter than the addends? That can't produce a valid sum unless... well, actually it's possible for the result to be shorter? No. The sum of positive numbers is at least as large as the largest addend, so the result has at least as many digits as the largest addend. But my algorithm doesn't assume this; it just processes columns. If result is shorter, then the leftmost columns have result null, and we recurse. At the base case, we check carry === 0. 

Wait, but if result is shorter than addends, then in the leftmost columns, the addends have digits but result is null. Let me trace `ACA + DD == BD` again.

Columns:
- Column 0: addends [A, D], result D.
- Column 1: addends [C, D], result B.
- Column 2: addends [A], result null.

Processing:
- colIndex=0, pos=0, carry=0. letter=A. Assign A. pos=1.
- pos=1, letter=D. Assign D. pos=2.
- pos=2 === addends.length (2). col.result = D (not null). sum = A + D + 0. lastDigit = sum % 10. newCarry = floor(sum/10). Check if assignment[D] === lastDigit. D is assigned. So check if D === lastDigit. If yes, recurse colIndex=1, pos=0, carry=newCarry.

Hmm, this is getting complex. The point is the algorithm should correctly determine there's no valid assignment and return null. Since ACA + DD can't equal BD (2-digit), it should return null. Let me trust the algorithm.

Actually wait, let me reconsider. Is it possible for ACA + DD = BD to have a solution where the sum wraps around? No, because we require exact digit matching in each column with proper carry. The leftmost column (column 2) has addend A and result null. So sum = A + carry. Since result is null, we recurse to colIndex=3 with carry = floor((A+carry)/10)... 

Wait no. Let me re-read my code. When col.result is null and pos === addends.length, we do `return backtrack(colIndex + 1, 0, carry)`. But we don't compute anything from the addends! That's a bug.

Hold on. Let me re-read. In the `pos === col.addends.length` block:
```js
if (pos === col.addends.length) {
  if (col.result === null) {
    return backtrack(colIndex + 1, 0, carry);
  }
  ...
}
```

Wait, this is wrong. When pos === addends.length, ALL addends have been processed. But the sum should include carry. If result is null, we should compute the final carry and propagate. But actually, if result is null, it means there's no digit to match in this column. But we still have addends contributing to carry.

Hmm, wait. Let me reconsider. The issue is: when pos === addends.length, we've summed all addend digits for this column plus carry. The total sum determines the result digit and new carry. If result is null (no digit), then... the sum should be 0? No.

Actually, let me reconsider the structure. The problem is my `pos === addends.length` check happens AFTER processing all addends. At that point, `sum` includes all addend digits + carry. This sum produces lastDigit (result) and newCarry.

But if result is null, we can't produce a lastDigit. So what should happen? If result is null, it means this column has no result digit. But the addends still contribute. The only way this is valid is if the total contribution is 0, i.e., sum = 0, meaning newCarry = 0 and there's nothing to carry.

Wait, no. Let me think again about column structure.

Actually, the issue is more subtle. Let me reconsider. In a column, we have some addend digits and possibly one result digit. The sum of addend digits + incoming carry = result digit + 10 * outgoing carry.

If there's no result digit (result is null), then sum of addend digits + incoming carry must equal 10 * outgoing carry. But sum of addend digits + incoming carry where addend digits are... hmm.

Wait, but if result is null in a column where there ARE addend digits, that means those addend digits must sum (with carry) to a multiple of 10, producing only a carry. But that carry propagates to the next column.

But actually, can there be addend digits in a column with no result digit? Only if the result is shorter than the addends. But as I noted, the result must be at least as long as the longest addend. So this case shouldn't happen for valid puzzles. But the algorithm should still handle it gracefully.

Hmm, wait. Actually, let me reconsider. In `ACA + DD == BD`, column 2 has addend A and no result. So sum = A + carry. For this to be valid with no result digit, we need A + carry = 10 * newCarry. Since A is a single digit (1-9, can't be 0 as leading) and carry is small, A + carry could be, e.g., if A=9 and carry=1, sum=10, newCarry=1. Then we'd recurse to colIndex=3 with carry=1. Base case: colIndex=3 >= 3, carry=1 != 0, return false.

So the algorithm would correctly reject. But my current code has a bug: when result is null, it does `return backtrack(colIndex + 1, 0, carry)` WITHOUT processing the addends! It ignores the addend digits entirely.

Wait, that's definitely a bug. Let me reconsider.

Oh I see the issue. The `pos === col.addends.length` block is reached AFTER the loop assigns all addend digits. At that point, we've assigned all addend digits in `assignment`. So `sum` can be computed. But if result is null, I skip computing sum and just recurse with the OLD carry, ignoring the addend contributions.

That's wrong. Let me fix: when result is null, I should still compute the sum and propagate the carry. But there's no result digit to match. So:

```js
if (pos === col.addends.length) {
  const sum = col.addends.reduce((a, l) => a + (assignment[l] ?? 0), 0) + carry;
  const newCarry = Math.floor(sum / 10);
  if (col.result === null) {
    // No result digit; sum must be exactly 0 (no carry out) 
    // Actually sum must be 0 for validity? No...
    return backtrack(colIndex + 1, 0, newCarry);
  }
  ...
}
```

Hmm wait. If result is null, then there's no digit in this column. The sum of addends + carry must equal 10 * newCarry (i.e., the result digit is 0 but there's no position for it). Actually, if there's no result digit, the "result digit" for this column is implicitly 0. So sum % 10 must be 0, and newCarry = sum / 10.

So:
```js
if (col.result === null) {
  const sum = col.addends.reduce(...) + carry;
  if (sum % 10 !== 0) return false;
  return backtrack(colIndex + 1, 0, Math.floor(sum / 10));
}
```

But as I noted, this case (result shorter than addends) shouldn't happen for valid puzzles. But let me handle it correctly anyway.

Actually, wait. Let me reconsider whether this case can happen. For `ACA + DD == BD`, result BD is 2 digits, addends ACA (3) and DD (2). The result is SHORTER than the longest addend. This is an invalid puzzle (no solution), and the test expects null. So my algorithm needs to correctly determine no solution.

With my fix: column 2 has addend A, result null. sum = A + carry. If sum % 10 !== 0, return false. If sum % 10 === 0, newCarry = sum/10, recurse to colIndex=3. Base case: carry must be 0.

For there to be a solution, we'd need A + carry to be a multiple of 10 with the final carry being 0. But A is 1-9, so A + carry = 10 requires carry=... hmm. This is getting complicated. Let me just trust that the algorithm correctly returns null for this invalid puzzle.

Actually, let me reconsider. The real question is whether my algorithm is correct. Let me simplify and just make it robust.

Actually, let me reconsider the whole approach. Maybe a cleaner approach: process columns, and for the last column (leftmost), handle carry specially.

Let me reconsider. Actually, the cleanest is to think of it as: the result word might be one digit longer than the max addend. Let me handle the carry at the end.

Alternative cleaner approach: Let me just do a full permutation-based search but with good pruning. Actually, the column-wise approach is more efficient. Let me just fix the bugs.

Let me rewrite carefully:

```javascript
export const solve = (puzzle) => {
  const eq = puzzle.includes('==') ? '==' : '=';
  const parts = puzzle.split(eq);
  if (parts.length !== 2) return null;

  const addends = parts[0]
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const result = parts[1].trim();
  if (!result) return null;

  const words = [...addends, result];
  const letters = [...new Set(words.join(''))];
  if (letters.length > 10) return null;

  const leading = new Set(
    words.filter((w) => w.length > 1).map((w) => w[0])
  );

  const maxLen = Math.max(...words.map((w) => w.length));
  const columns = [];
  for (let c = 0; c < maxLen; c++) {
    const addendLetters = [];
    for (const word of addends) {
      const idx = word.length - 1 - c;
      if (idx >= 0) addendLetters.push(word[idx]);
    }
    const resultIdx = result.length - 1 - c;
    const resultLetter = resultIdx >= 0 ? result[resultIdx] : null;
    columns.push({ addends: addendLetters, result: resultLetter });
  }

  const assignment = {};
  const used = new Array(10).fill(false);

  function backtrack(colIndex, pos, carry) {
    if (colIndex >= columns.length) {
      return carry === 0;
    }

    const col = columns[colIndex];

    if (pos === col.addends.length) {
      const sum =
        col.addends.reduce((a, l) => a + (assignment[l] ?? 0), 0) + carry;
      const newCarry = Math.floor(sum / 10);
      const lastDigit = sum % 10;

      if (col.result === null) {
        // No result digit in this column; sum must be a multiple of 10
        return lastDigit === 0 ? backtrack(colIndex + 1, 0, newCarry) : false;
      }

      if (assignment[col.result] !== undefined) {
        return assignment[col.result] === lastDigit
          ? backtrack(colIndex + 1, 0, newCarry)
          : false;
      }
      if (used[lastDigit] || (lastDigit === 0 && leading.has(col.result))) {
        return false;
      }
      used[lastDigit] = true;
      assignment[col.result] = lastDigit;
      if (backtrack(colIndex + 1, 0, newCarry)) return true;
      used[lastDigit] = false;
      delete assignment[col.result];
      return false;
    }

    const letter = col.addends[pos];
    if (assignment[letter] !== undefined) {
      return backtrack(colIndex, pos + 1, carry);
    }
    for (let d = 0; d < 10; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;
      used[d] = true;
      assignment[letter] = d;
      if (backtrack(colIndex, pos + 1, carry)) return true;
      used[d] = false;
      delete assignment[letter];
    }
    return false;
  }

  if (backtrack(0, 0, 0)) {
    return assignment;
  }
  return null;
};
```

Wait, there's still an issue with the `col.result === null` case when there are addend digits. Let me reconsider.

Actually, hold on. Let me reconsider the case where result is null but there ARE addend digits. This happens when result is shorter than an addend. For valid puzzles this doesn't happen. But for the leading-zero test `ACA + DD == BD`, it does happen in column 2.

In column 2: addends [A], result null. When pos reaches 1 (addends.length), sum = A + carry. lastDigit = sum % 10. If lastDigit !== 0, return false. Else recurse with newCarry.

For a valid solution to exist, we'd need A + carry to be a multiple of 10. A is 1-9 (leading, non-zero). carry from column 1 is 0 or 1. So A + carry could be 10 only if A=9, carry=1 or A=... Let me see: A=9, carry=1 → sum=10, lastDigit=0, newCarry=1. Then recurse to colIndex=3, base case: carry=1 != 0, return false. So no solution. Good.

But wait, could there be a case where A + carry = 0? No, A >= 1. So lastDigit=0 requires sum=10 (or 20, impossible). And that gives newCarry=1, which fails base case. So no solution. 

Actually, hold on. Let me reconsider. Is it possible that the algorithm finds a "solution" for `ACA + DD == BD` that's actually invalid? Let me think about whether the algorithm could return a non-null result.

The algorithm requires each column to match. For column 2 (leftmost), result is null, so it requires sum % 10 === 0 and propagates carry. The base case then requires final carry = 0. Since the only way to get sum % 10 === 0 in column 2 is sum=10 (A=9,carry=1), giving newCarry=1, the base case fails. So no solution. Good.

But actually, wait. I realize there might be an issue. Let me reconsider column 2. When we reach colIndex=2, pos=0, we start assigning addend A. But A might already be assigned from column 0 (since A appears in column 0 too). Let me check: A appears in ACA at position 0 (rightmost, column 0) and position 2 (leftmost, column 2). So A is assigned in column 0. By the time we reach column 2, A is already assigned. So in column 2, pos=0, letter=A, assignment[A] is defined, so we skip to pos=1. Then pos=1 === addends.length (1). sum = A + carry. Etc.

OK this seems fine. Let me also double check: the leading set includes A (from ACA), D (from DD), B (from BD). So A, D, B can't be 0.

Alright, I think the algorithm is correct now. Let me also verify the `A == B` case.

`A == B`: eq = '=='. parts = ['A ', ' B']. addends = ['A']. result = 'B'. words = ['A', 'B']. letters = ['A', 'B']. leading: words with length > 1: none. So leading is empty. maxLen = 1. columns: column 0: addends [A], result B.

Process: colIndex=0, pos=0, carry=0. letter=A. Assign A (0-9). pos=1. pos=1 === addends.length (1). sum = A + 0 = A. newCarry = 0. lastDigit = A. col.result = B (not null). assignment[B] undefined. used[A]? If A=0, used[0]... let me think. We assign A=d for d in 0-9. Then sum=A=d. lastDigit=d. Check used[d] — but d was just marked used when we assigned A=d. So used[d] is true! So we return false for all d.

Wait, that's a problem. When we assign A=d, we set used[d]=true. Then in the pos===addends.length block, we check used[lastDigit] where lastDigit=d. Since used[d] is true, we return false. So no solution found. Returns null. 

But wait, is that correct? For `A == B`, A and B must be different digits (each letter unique value). A=B would require A and B to be the same digit, which violates uniqueness. So there's no valid solution. Returns null. Correct!

But hold on, let me reconsider. The check `used[lastDigit]` — when we're about to assign B=lastDigit, we check if lastDigit is already used. Since A=lastDigit (they're equal in this case), and A used lastDigit, it's correctly rejected. Good.

But what if A != B but the column sum matches? That can't happen here since there's only one addend and sum = A, so lastDigit = A, and B must = A. So always rejected. Good.

Hmm wait, but actually let me reconsider. What if the puzzle is `A + B == C` or something where it could have a solution. Let me not worry, the algorithm handles it.

Now, let me reconsider the uniqueness requirement more carefully. The test `A == B` expects null because A and B must have unique values. My algorithm correctly returns null. Good.

But wait, there's a subtle issue. What about a puzzle like `A == A`? That's not in the tests, but let me think. letters = ['A']. words = ['A', 'A']. leading empty. Column 0: addends [A], result A. Process: assign A=d. sum=d. lastDigit=d. assignment[A] is defined (=d). Check assignment[A] === lastDigit → d === d → true. Recurse colIndex=1, base case carry=0 → true. Returns {A: d}. 

But is `A == A` a valid solution? A=A trivially. But the puzzle says each letter must represent a different digit — there's only one letter, so that's fine. And A=A is arithmetically valid. So returning {A: 0} or whatever is... hmm, but which digit? The algorithm returns the first d that works, which is d=0 (A=0). But actually, is A=0 valid? A is a single-letter word, so it's not a leading digit of a multi-digit number. So A=0 is allowed. So {A: 0} would be a valid solution. But this puzzle isn't in the tests, so I won't worry.

Actually wait, the tests use `A == B` with different letters, so uniqueness matters. Fine.

Now let me reconsider the return value. The tests use `toBeNull()` for no-solution cases and `toEqual(expected)` for solution cases. My code returns `null` for no-solution and `assignment` (object) for solutions. Good.

But wait, there's a concern about the order of keys in the assignment object and `toEqual`. `toEqual` does deep equality, so key order doesn't matter. Good.

Let me also reconsider: the test expects specific digit assignments. Since the solution should be unique for these puzzles, the algorithm should find the unique solution. But my algorithm finds the FIRST solution in its search order. If the solution is unique, then it's fine. Let me trust that these puzzles have unique solutions.

Hmm, but actually, let me reconsider the search order. My algorithm assigns digits in order 0, 1, 2, ... for each letter (left to right, column by column). For a unique-solution puzzle, it'll find that solution. Good.

But wait, could there be an issue where the algorithm finds a solution that doesn't match the expected because the expected is a specific valid solution but there are multiple? The tests assume unique solutions, so this should be fine.

Let me now also reconsider performance. The test `puzzle with ten letters and 199 addends` has 199 addends. My column-wise approach processes column by column. With 199 addends, each column has up to 199 addend letters. The reduction over addends for each column... Let me think about complexity.

Actually, the column-wise approach with pruning should be efficient. But the reduction `col.addends.reduce(...)` is called each time pos reaches addends.length. That's once per column. Fine.

But the search space: 10 letters, up to 10! permutations = 3.6M. With pruning, much less. Should be fast enough.

Wait, but 199 addends with 10 letters — the columns have many addend letters but only 10 distinct letters. The pruning should handle it. Let me trust it.

Actually, let me reconsider. The main concern is whether the algorithm is correct and fast enough. Let me think about the 199 addends case. There are 10 letters, so at most 10! = 3,628,800 permutations. With column pruning, it should find the solution quickly. Each column has 199 addend letters, but many are the same letter. The reduction sums them up. That's fine.

Hmm, but actually, the recursion depth and branching... Let me think. The algorithm assigns letters one at a time across columns. For 10 letters, the tree has depth 10 (distinct letters). At each level, up to 10 choices. With pruning, it's fast.

Wait, but the recursion isn't strictly per-distinct-letter. It's per-position-in-column. But since repeated letters are skipped (assignment[letter] !== undefined), the effective branching is per-distinct-letter. So depth is at most 10. Good.

Let me reconsider: is there any issue with the order of processing? The algorithm processes column 0 (rightmost) first, assigning letters in the order they appear in column 0. Then column 1, etc. This is a valid order for the column-wise constraint propagation.

Actually, I realize there might be a subtle issue with the pruning efficiency. In the column-wise approach, we assign letters as we encounter them in each column. But a letter might appear in multiple columns. When we first assign it (in an earlier column), we fix its value. Later columns use the fixed value. This is correct.

But the pruning: in column c, once all addend letters are assigned, we check the result digit. If it doesn't match, we prune. This is correct because the result digit and carry are determined.

OK, I'm fairly confident the algorithm is correct. Let me also add a small optimization: process columns in order, and within a column, process addend letters in order. This is what I do.

Let me also reconsider the base case when colIndex >= columns.length. This handles the final carry check. Good.

Wait, one more issue. Let me reconsider the case where result is longer than max addend. E.g., SEND + MORE = MONEY. maxLen = 5. Columns 0-4. Column 4 (leftmost): addends [] (both addends are 4 digits, so position 4 is out of range), result M.

Process column 4: pos=0 === addends.length (0). sum = 0 + carry. newCarry = floor(carry/10). lastDigit = carry % 10. col.result = M. If assignment[M] defined, check match. Else, check used[lastDigit] and leading. M is leading, so lastDigit can't be 0. Assign M=lastDigit. Recurse colIndex=5, base case carry=newCarry. For this to be true, newCarry must be 0.

The carry into column 4 is at most 1 (from sum of two 4-digit numbers). So lastDigit = carry (0 or 1). If carry=0, lastDigit=0, but M is leading so can't be 0 → reject. If carry=1, lastDigit=1, newCarry=0. Assign M=1. Recurse colIndex=5, carry=0 → true. 

So M=1. Correct for SEND + MORE = MONEY.

Great, the algorithm handles this.

Now let me reconsider the leading-zero test once more: `ACA + DD == BD`. I traced it returns null. Good.

Let me also reconsider: what if a word is a single letter but appears as a result? Like `A == B`. Single letters, no leading constraint. Handled.

Let me finalize the code. Let me also double-check the split logic for `==`.

`'A == B'.split('==')` → `['A ', ' B']`. Good. parts.length = 2. addends = ['A']. result = 'B'. Good.

Wait, `'A == B'.split('==')`. Let me verify. The string is "A == B". Splitting on "==": the first occurrence of "==" is at index 2. So we get ["A ", " B"]. Yes, 2 parts. Good.

But what about `'SEND + MORE = MONEY'` with single `=`? `'SEND + MORE = MONEY'.split('==')` → the string doesn't contain "==", so split returns the whole string as one element: `['SEND + MORE = MONEY']`. parts.length = 1, not 2. So my code returns null. That's wrong!

Hmm. So I need to handle both `=` and `==`. Let me use:
```js
const eq = puzzle.includes('==') ? '==' : '=';
```

For `'SEND + MORE = MONEY'`, it doesn't include "==", so eq = '='. split on '=' → ['SEND + MORE ', ' MONEY']. Good.

For `'A == B'`, it includes "==", so eq = '=='. split → ['A ', ' B']. Good.

Let me use this approach.

Actually, wait. What if a puzzle has both? Unlikely. Let me just check for "==" first.

Let me finalize:

```javascript
export const solve = (puzzle) => {
  const eq = puzzle.includes('==') ? '==' : '=';
  const parts = puzzle.split(eq);
  if (parts.length !== 2) return null;

  const addends = parts[0]
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const result = parts[1].trim();
  if (!result) return null;

  const words = [...addends, result];
  const letters = [...new Set(words.join(''))];
  if (letters.length > 10) return null;

  const leading = new Set(
    words.filter((w) => w.length > 1).map((w) => w[0])
  );

  const maxLen = Math.max(...words.map((w) => w.length));
  const columns = [];
  for (let c = 0; c < maxLen; c++) {
    const addendLetters = [];
    for (const word of addends) {
      const idx = word.length - 1 - c;
      if (idx >= 0) add

Time is up. Stop thinking and write the final answer now.