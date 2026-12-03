Let me analyze the failures.

1. `A == B` - the puzzle uses `==` instead of `=`. My code splits on `=` which would give `['A ', '', ' B']` - three parts. So `parts.length !== 2` returns undefined. But the test expects `toBeNull()`. So I need to handle `==`.

Wait, the test expects `toBeNull()`, but I return `undefined`. In Jest, `toBeNull()` checks for `null`, not `undefined`. So I need to return `null` instead of `undefined`.

Let me reconsider. The test `expect(solve(puzzle)).toBeNull()` requires the function to return `null`.

2. The puzzle format uses `==` for equality. Let me handle that.

Let me look at the test cases:
- `'A == B'` - expects null (solution must have unique value for each letter). Because A and B must be different, but A == B means A = B, which is impossible with unique values. So return null.
- `'ACA + DD == BD'` - expects null (leading zero solution is invalid).

So I need to:
1. Handle `==` as the separator.
2. Return `null` instead of `undefined` when no solution.

Let me fix the parsing. Split on `==` first, then handle.

Actually, let me split on `=`. With `==`, splitting gives `['A ', '', ' B']`. I can filter out empty strings, or better, replace `==` with `=` first.

Let me do: `const normalized = puzzle.replace('==', '=');` then split on `=`.

But wait, what if there's only `=`? Then it works fine. Let me just replace `==` with `=`.

Actually, more robust: split on `=` and filter empty. Let me think.

For `'A == B'`, split on `=` gives `['A ', '', ' B']`. Filter empty: `['A ', ' B']`. Good.

For `'SEND + MORE = MONEY'`, split on `=` gives `['SEND + MORE ', ' MONEY']`. Filter empty: same. Good.

So filtering empty strings works for both.

Now for the return value: return `null` instead of `undefined`.

Let me also double check the logic. Let me re-examine the test case:

`'ACA + DD == BD'` expects null. Let's see: ACA + DD = BD. 
- A, C, D, B are letters.
- Leading letters: A (ACA), D (DD), B (BD). These can't be zero.
- ACA is 3 digits, DD is 2 digits, BD is 2 digits. Max sum of two numbers where one is 3 digits... ACA + DD. For the result to be 2 digits (BD), we need ACA + DD < 100. But ACA is at least 100 (since A != 0). So ACA + DD >= 100, which is 3 digits. So BD can't be the result. Hence no valid solution → null. Good.

Now let me verify my algorithm handles this. Actually, the algorithm should correctly determine no solution exists and return null.

Let me re-examine the column logic more carefully.

Actually, let me reconsider the whole approach. Let me re-examine potential bugs.

The `backtrack` function processes column by column. For each column, it assigns digits to the addend letters (left to right), then when all addend letters are assigned, it computes the sum and checks the result letter.

Wait, there's a subtle issue. When processing a column, I assign addend letters one at a time. But the same letter might appear in multiple columns. Since I use a shared `assignment` object, once a letter is assigned, it stays assigned. Good.

But there's an ordering issue: I process columns left to right (colIndex 0 is the rightmost, since I built columns from c=0 which is the rightmost position). Wait let me check.

`for (let c = 0; c < maxLen; c++)` - c=0 is the rightmost position (units). `word.length - 1 - c` for c=0 gives the last character. Yes, col 0 is rightmost. Good.

So I process from rightmost column to leftmost. That's correct for addition with carry.

Let me trace through the final column handling. When `col.result === null` (the result word is shorter than this column), I recurse to next column with the same pos=0 and carry. This handles the case where there's an extra column in addends beyond the result.

Hmm wait, but if `col.result === null`, I recurse `backtrack(colIndex + 1, 0, carry)`. But what if there are more columns after? Eventually we reach a column where result is not null, or we run out of columns.

Actually, let me think about when we run out of columns. `columns` has `maxLen` entries. The last column (colIndex = maxLen-1) should have a result letter (since result is the longest word typically, or at least as long). Actually result must be at least as long as the longest addend for a valid sum. But not necessarily longer.

Hmm, let me think about the case where result is exactly the longest. Then the last column has a result letter. Good.

What if result is shorter than an addend? Then no solution (since sum >= largest addend). The algorithm would eventually hit `col.result === null` for the last column and recurse to `colIndex + 1` which is out of bounds. Then `columns[colIndex]` is undefined, and accessing `columns[colIndex].addends` throws. Let me guard against that.

Actually, let me add a guard: if `colIndex >= columns.length`, return false (or handle carry).

Wait, let me think. If we've processed all columns and there's still a carry, that's invalid. If colIndex >= columns.length, we should return carry === 0.

Let me restructure. Let me add a check at the start of backtrack:

```
function backtrack(colIndex, pos, carry) {
  if (colIndex >= columns.length) {
    return carry === 0;
  }
  const col = columns[colIndex];
  ...
}
```

This handles the case where result is shorter than addends.

Actually wait, but there's a subtlety. When `col.result === null`, I recurse with the same carry. If all remaining columns have null result, we eventually hit colIndex >= columns.length and check carry === 0. Good.

But actually, when col.result === null and it's the last column, we recurse to colIndex+1 which is >= columns.length, returns carry === 0. Good.

Let me also reconsider: the leading zero check. `leading` contains the first letter of each word with length > 1. For single-letter words, the letter can be zero. Good.

Now, one concern: the test `'A == B'`. Letters: A, B. Both single-letter words, so no leading zero restriction. A == B means A = B. But they must be different digits. So no solution. Let me trace.

words = ['A', 'B']. letters = ['A', 'B']. 
columns: maxLen = 1. c=0: addendLetters = ['A'] (from 'A'), result = 'B'. columns = [{addends: ['A'], result: 'B'}].

backtrack(0, 0, 0):
- col = {addends: ['A'], result: 'B'}
- pos=0, letter='A'. Not assigned. Try d=0..9.
  - d=0: used[0]=true, assignment.A=0. backtrack(0, 1, 0).
    - pos=1 === addends.length (1). col.result='B' not null.
    - sum = assignment.A + 0 = 0. lastDigit=0, newCarry=0.
    - assignment.B undefined. Check used[0] → true. Return false.
  - d=1: assignment.A=1. backtrack(0,1,0).
    - sum=1. lastDigit=1. used[1]? No. leading has B? No. used[1]=true, assignment.B=1. backtrack(1,0,0).
      - colIndex=1 >= columns.length (1). return carry===0 → 0===0 → true.
    - returns true.
  - So assignment = {A:1, B:1}. 

But wait, A and B are both 1! That violates uniqueness. The test expects null.

Hmm, so my algorithm returns {A:1, B:1} which is wrong. The issue is that when checking the result letter, I check `used[lastDigit]`, but I don't check that the result letter is different from the addend letters that were just assigned in this column... Actually I do check `used[lastDigit]`. Let me re-trace.

d=1: assignment.A=1, used[1]=true.
backtrack(0, 1, 0):
- pos=1 === 1. col.result='B'.
- sum = assignment.A (1) + carry(0) = 1. lastDigit = 1, newCarry = 0.
- assignment.B undefined.
- Check `used[lastDigit]` = used[1] = true. Return false.

Ah, I mis-traced. used[1] is true because A=1. So it returns false. Good.

Let me redo. d=1 fails because used[1] is true. Continue.
- d=2: assignment.A=2. backtrack(0,1,0). sum=2. lastDigit=2. used[2]? No. But wait, used[2]... A is 2, so used[2]=true. So assignment.B check: used[2]=true → false.

Ah right, A=2 means used[2]=true, so B can't be 2. So it fails. Good.

Actually for any d, A=d makes used[d]=true, so B=d fails the used check. So all d fail. backtrack returns false. So solve returns null. 

So the `'A == B'` case works. Good.

Now let me reconsider the leading zero test: `'ACA + DD == BD'`.

words = ['ACA', 'DD', 'BD']. 
leading: A (ACA), D (DD), B (BD). 
letters: A, C, D, B.

columns: maxLen = 3 (ACA has 3).
c=0: addendLetters: from 'ACA' idx 2 = 'A'; from 'DD' idx 1 = 'D'. result idx 2 = 'D'. So {addends: ['A', 'D'], result: 'D'}.
c=1: from 'ACA' idx 1 = 'C'; from 'DD' idx 0 = 'D'. result idx 1 = 'B'. So {addends: ['C', 'D'], result: 'B'}.
c=2: from 'ACA' idx 0 = 'A'; from 'DD' idx -1 = none. result idx 0 = 'B'. So {addends: ['A'], result: 'B'}.

backtrack(0, 0, 0):
col0 = {addends: ['A', 'D'], result: 'D'}.
pos=0, letter='A'. Try d from 0-9, skip if used or (d==0 and A is leading).
A is leading, so d=0 skipped.
d=1: A=1, used[1]=true. backtrack(0,1,0).
  pos=1, letter='D'. D is leading, d=0 skipped. Try d=2..9 (not used).
  Actually D not assigned yet. Try d=2: D=2, used[2]=true. backtrack(0,2,0).
    pos=2 === addends.length (2). col.result='D'.
    sum = A(1) + D(2) + 0 = 3. lastDigit=3, newCarry=0.
    assignment.D = 2 (already assigned). Check assignment.D === lastDigit? 2 === 3? No. Return false.
  d=3: D=3. sum=1+3=4. lastDigit=4. D=3 !== 4. false.
  ... 
  Actually sum = 1 + D. lastDigit = (1+D)%10. For assignment.D === lastDigit, need D = (1+D)%10. That means D ≡ 1+D (mod 10) → 0 ≡ 1 (mod 10), impossible. So no D works. backtrack(0,1,0) returns false.
d=2: A=2. Similar. sum=2+D. Need D=(2+D)%10 → 0≡2, impossible. false.
...
All fail. So returns null. 

Now the four-letter test: `'A + B == C + D'`? No wait, let me look. The test says:
```
Expected: {"A": 9, "M": 1, "O": 0, "S": 2}
```
Hmm, that's for some puzzle. Let me guess it's `'AS + AS == MA'` or something. Actually with letters A, M, O, S. Hmm. Let me not worry about the exact puzzle; my algorithm should handle it.

Wait, actually the expected has O: 0. O is probably a leading letter? If O is leading and O=0, that'd be invalid. So O must not be leading, or it's a single letter. Let me not worry.

Let me just make sure the algorithm is correct and returns the right structure.

Actually, let me reconsider. The expected output is a plain object like `{A: 9, M: 1, O: 0, S: 2}`. My `assignment` object should match. Good.

But there's a concern about the ORDER of letters processed affecting which solution is found. The test expects a specific solution. If there are multiple solutions, my algorithm might find a different one. But typically these puzzles have unique solutions. Let me trust that.

Hmm, but actually, the order in which I try digits matters. I try d=0,1,2,...,9. For the first addend letter, I try 0 first (if not leading). This might find a lexicographically/smaller solution first. The test expects a specific one. If the puzzle has a unique solution, order doesn't matter.

Let me check the four-letter test more carefully. I don't know the exact puzzle, but let me assume it has a unique solution.

Actually, wait. Let me reconsider. The expected `{A: 9, M: 1, O: 0, S: 2}`. Let me think what puzzle this could be. Letters A, M, O, S. 

Hmm, maybe `'MO + AS == OA'`? Let me check: MO + AS = OA. M=1, O=0, A=9, S=2. MO=10, AS=92, sum=102. OA=09=9. No, 102≠9.

Maybe `'AS + AS == MO'`? A=9, S=2. AS=92. 92+92=184. MO should be 184 but that's 3 digits. No.

Let me think differently. Maybe it's a simpler puzzle. Actually I don't need to know. Let me just make sure the algorithm works.

Actually, let me reconsider whether my algorithm finds THE expected solution or just A solution. If the test expects a specific solution and there are multiple, I need to match. But these exercises usually have unique solutions. Let me proceed.

Wait, actually there might be an issue. Let me reconsider the four-letter test. Let me look at the structure. The expected is `{A: 9, M: 1, O: 0, S: 2}`. 

Hmm, let me think about `'SEND + MORE = MONEY'` style. Actually, maybe it's `'GO + OUT == BOOK'`? No, that has G, O, U, T, B, K.

Let me just trust the algorithm. Let me reconsider potential issues.

One issue: the order of trying letters. I process columns left to right (rightmost first). Within a column, I process addend letters left to right. The first addend letter in the rightmost column gets tried first with d=0,1,2,...

For the expected solution to be found, the algorithm just needs to find SOME valid solution. If unique, it's fine.

Let me now also handle the edge case where the result could be shorter. Let me add the colIndex guard.

Let me also reconsider: what about when `parts.length` after filtering. Let me use a cleaner parse.

Let me rewrite:

```javascript
export const solve = (puzzle) => {
  const normalized = puzzle.replace('==', '=');
  const parts = normalized.split('=');
  if (parts.length !== 2) return null;

  const addends = parts[0]
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const result = parts[1].trim();
  if (!result) return null;
  ...
};
```

Wait, but what if the puzzle uses single `=`? Then `normalized = puzzle` (no `==` to replace), split gives 2 parts. Good.

What if puzzle uses `==`? replace gives single `=`, split gives 2 parts. Good.

Now return null instead of undefined.

Let me also double-check: the test `'A == B'` → normalized `'A = B'` → parts `['A ', ' B']`. addends=['A'], result='B'. Good.

Let me finalize the code.

Actually, let me reconsider the guard for colIndex >= columns.length. Let me add it at the top.

Let me also reconsider: in the `col.result === null` case, I recurse `backtrack(colIndex + 1, 0, carry)`. But what if colIndex+1 >= columns.length? Then the guard returns carry === 0. Good.

Let me also think: is it possible that a column has result === null but there are more addend columns? E.g., addends longer than result. Then result is shorter, sum would be too big, no solution. The algorithm handles it via the guard eventually.

Let me write the final code.

Actually, let me reconsider one more time the column processing when result is null. Consider `'AB + C == D'`. Hmm, that's weird. Let me not overthink.

Let me also reconsider: the `used` array and `assignment` are shared across the recursion. When I backtrack, I reset them. Good.

Let me also make sure I handle the case where a letter appears as both addend and result in the same column. E.g., col0 result is 'D' and addends include 'D'. When I assign D as an addend letter first, then when checking result, assignment.D is defined, so I check assignment.D === lastDigit. Good.

But wait, there's a subtle ordering issue. In col0, addends = ['A', 'D'], result = 'D'. I assign A first, then D (as addend). Then when pos reaches addends.length, I check result 'D'. assignment.D is already set (from addend). So I check assignment.D === lastDigit. Good.

But what if the result letter should be assigned a DIFFERENT value than the addend D? That's handled because I check equality.

Hmm, but actually there's a subtle issue. What if in a column, the result letter equals an addend letter, and I've assigned the addend letter. Then the result check uses that value. But what if a valid solution requires the result letter to be a different digit? Then it's correctly rejected.

OK let me also think about whether the result letter could be assigned in a LATER column before this column. No, because I process columns left to right, and within a column I process addends then result. A letter assigned in a later column hasn't been assigned yet. Good.

But here's a real concern: the SAME letter could appear as a result in one column and an addend in another. Since assignment is shared, once assigned it stays. The column-wise approach ensures consistency. Good.

Let me also reconsider: could there be an issue where a letter is assigned as result in column i, then appears as addend in column i+1? Yes, and assignment is shared, so it's consistent. Good.

Alright, let me finalize.

Actually, let me reconsider the performance for the 199 addends test. 199 addends, 10 letters. The column-wise approach should be efficient because it prunes early. Let me make sure the inner loop over addends is efficient.

For each column, I iterate over addend letters. With 199 addends, the rightmost column has ~199 letters. Assigning each one with 10 digit options... but pruning happens at the result check. Hmm, actually the pruning only happens after all addends in a column are assigned. So for a column with 199 addends, I'd try 10^199 combinations in the worst case? No, because letters repeat. There are only 10 distinct letters. So many addend letters are already assigned.

Wait, but the recursion assigns each addend letter. If a letter is already assigned, it skips the loop (just recurses). If not assigned, it tries 10 digits. Since there are only 10 distinct letters, at most 10 of the 199 addend letters in a column are unassigned. So the branching is at most 10^10 per column in the worst case. Hmm, that could be slow but with pruning it should be OK.

Actually, the key insight: within a column, only distinct unassigned letters cause branching. Once all distinct letters are assigned, the sum is determined and we check the result. So the branching per column is bounded by the number of distinct unassigned letters in that column, which is at most 10.

But across columns, the carry propagates. The total search space is bounded. For 199 addends, the rightmost column has all 10 letters possibly. Let me think... Actually, the pruning should make it fast enough. Let me trust it.

Hmm, but actually there's a concern. Let me reconsider. In the worst case, the column-wise backtracking could still be exponential. But for these test cases, it should be fine. The reference solution for this exercise typically uses permutation-based brute force or column-wise. Let me go with column-wise as it's more efficient.

Actually, let me reconsider. Let me think about whether there's a risk of the 199-addends test timing out. 10 letters, 199 addends. The rightmost column: each of the 199 words contributes a letter (their last letter). These letters are among the 10 distinct letters. So the sum of the rightmost column = sum of 199 letters (with repetition) + carry. 

The distinct letters in the rightmost column: could be up to 10. Assigning them: 10! = 3.6M combinations worst case per column. Then check result digit. With pruning, should be OK.

But actually, the way I assign: I go through addend letters in order. For the rightmost column, I assign the last letter of each word. Many words share the same last letter (since only 10 distinct letters). So once a letter is assigned, subsequent words with the same last letter skip the loop. So the branching is only for distinct letters. Good.

Let me estimate: rightmost column, 10 distinct letters, 10! = 3.6M assignments. For each, check result. If it fails, backtrack. This could be 3.6M iterations for the first column. Then subsequent columns prune more. Total might be manageable (a few million operations). Should run in well under a second.

Actually, hmm, 3.6M might be a bit much if there are many columns. But with pruning, most branches die early. Let me trust it.

Actually, let me reconsider. The typical approach for this exercise that passes is permutation-based. But column-wise is more efficient. Let me go with column-wise.

Wait, I realize there might be an issue with my column-wise approach and the order of finding solutions. Let me reconsider the four-letter test to make sure I find the expected solution.

Actually, I don't know the exact puzzle. Let me just make sure the algorithm is correct. If the puzzle has a unique solution, order doesn't matter.

Let me reconsider: is it possible the test expects a specific solution among multiple? Let me look at the expected values again:
- `{A: 9, M: 1, O: 0, S: 2}` 
- `{A: 0, E: 2, L: 1, N: 7, O: 4, T: 9}`
- `{E: 4, G: 2, H: 5, I: 0, L: 1, S: 9, T: 7}`
- `{D: 7, E: 5, M: 1, N: 6, O: 0, R: 8, S: 9, Y: 2}` — this is SEND + MORE = MONEY! S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2. Yes!
- `{A: 5, D: 3, E: 4, F: 7, G: 8, N: 0, O: 2, R: 1, S: 6, T: 9}`
- `{A: 1, E: 0, F: 5, H: 8, I: 7, L: 2, O: 6, R: 3, S: 4, T: 9}`

These are all unique solutions (standard puzzles). So my algorithm should find them regardless of order.

Wait, SEND + MORE = MONEY: S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2. Let me verify my algorithm finds this. It's the classic, unique solution. Good.

Let me now also double check: for SEND + MORE = MONEY, leading letters: S, M, M. So S and M can't be 0. S=9, M=1. Good.

Alright. Let me also reconsider the six-letter test: `{A: 0, E: 2, L: 1, N: 7, O: 4, T: 9}`. A=0. So A is not a leading letter. The puzzle is probably `'ALL + ... '`. Hmm, if A is leading it can't be 0. So A is not leading. Maybe `'TO + ALL == ...'`? No. Let me think. Letters: A, E, L, N, O, T. A=0. 

Maybe `'EAT + EAT == ...'`? No. Let me not worry. If A=0 and A is not leading, fine.

Actually, wait. Let me reconsider. The six-letter test. Let me guess it's `'GO + ... '`. Hmm. Actually, a common one: `'CAT + BIRD'`? No. Let me think of a puzzle with A, E, L, N, O, T where A=0, E=2, L=1, N=7, O=4, T=9.

Maybe `'LEAD + ... '`. Hmm. Actually let me just trust it.

Hmm wait, if A=0, then A must not be a leading letter in any word. Let me make sure my leading detection is correct. `words.filter((w) => w.length > 1).map((w) => w[0])`. So single-letter words' first letters are not in leading. And multi-letter words' first letters are. If A is always in a single-letter word or in a non-leading position, A can be 0. Good.

OK let me finalize the code.

Let me reconsider the structure once more and write clean code.

```javascript
export const solve = (puzzle) => {
  const normalized = puzzle.replace('==', '=');
  const parts = normalized.split('=');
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

Wait, there's a subtle bug. When `col.result === null` and I recurse `backtrack(colIndex + 1, 0, carry)`, but the current column still has addend letters that haven't been assigned (pos < addends.length). Actually no — I only reach the `col.result === null` check when `pos === col.addends.length`, meaning all addend letters are assigned. So recursing with pos=0 for the next column is fine.

But wait, if col.result === null, it means this column has no result letter (result is shorter). But there might still be addend letters in this column. When pos === addends.length, all addends are assigned, sum computed, but no result to check. So I just carry forward. But I should verify the sum doesn't produce a leftover that matters... Actually, if there's no result letter, the sum's contribution is just the carry to the next column. But the sum itself must be consistent — actually, if there's no result letter at this position, then this position in the result is empty, meaning the result has fewer digits. But the sum at this column produces a digit and a carry. If the result doesn't have a digit here, then... hmm.

Actually, this scenario (result shorter than an addend) means no valid solution typically. But let me handle it: if col.result === null, I recurse to next column with carry. But I don't check the sum's lastDigit. Is that correct?

Consider 'AB + C == D'. maxLen=2. 
c=0: addends=['A','C'], result='D' (result length 1, idx 0).
c=1: addends=['A'] (B is at idx... wait 'AB' last letter is B at idx 0, first letter A at idx 1). Let me recompute. 'AB': length 2. c=1: idx = 2-1-1 = 0, letter 'A'. 'C': length 1, c=1: idx=1-1-1=-1, skip. result 'D': length 1, c=1: idx=1-1-1=-1, null. So c=1: addends=['A'], result=null.

backtrack(0,0,0):
col0 = {addends:['A','C'], result:'D'}.
Assign A, C. sum = A + C + 0. lastDigit = (A+C)%10. Check D.
Say A=1, C=2, sum=3, D=3. But D must be distinct. Hmm.
Then backtrack(1,0,3):
col1 = {addends:['A'], result:null}.
pos=0, letter='A'. Already assigned (A=1). backtrack(1,1,3).
pos=1 === addends.length (1). col.result === null. backtrack(2,0,3).
colIndex=2 >= columns.length (2). return carry===0 → 3===0 → false.

So it returns false. Good, because 'AB + C == D' can't have a 2-digit sum equal to a 1-digit number.

But wait, what if the sum at col1 produces a carry that's non-zero? Then it's invalid. The guard catches it. Good.

But there's a subtle issue: when col.result === null, I don't check whether the sum's lastDigit should be zero or something. Actually, if the result is shorter, then this position has no result digit, which means... hmm, actually in proper addition, every column has a result digit unless it's a leading position with no carry. Let me not overthink; the guard handles the carry correctly.

Actually, wait. There's a real concern. If col.result === null and we just carry forward without checking the sum, we might accept an invalid solution. But as shown, the guard at the end checks carry === 0. And if there are more columns, they'll be processed. Let me think of a case where this gives a wrong answer.

'AB + CD == E'. maxLen=2. 
c=0: addends=['B','D'], result='E'.
c=1: addends=['A','C'], result=null.

For a valid solution, AB + CD = E (1 digit). But AB and CD are 2-digit, sum >= 100+10 = 110, way more than 1 digit. So no solution. The algorithm: at col1, result=null, carry forward. At the end, carry must be 0. But the carry from col1 would be large. So it returns false. Good.

Actually, the carry from col1 = floor((A+C+carry0)/10). For this to be 0, A+C+carry0 < 10. But A and C are leading (non-zero), so A>=1, C>=1, A+C>=2. Plus carry0. Hmm, could be < 10. But then the sum AB+CD = 10*A + B + 10*C + D = 10*(A+C) + (B+D). For this to equal E (1 digit, <10), we need 10*(A+C) + (B+D) < 10, impossible since A+C >= 2 means 10*(A+C) >= 20. So no solution. The algorithm correctly returns false because... let me trace.

At col1, sum = A + C + carry0. If A+C+carry0 < 10, carry=0, and we go to guard which returns 0===0 → true! Wait, that's a problem.

Wait, let me re-trace. col1: addends=['A','C'], result=null. pos goes 0→1. At pos=1===addends.length, col.result===null, backtrack(2,0,carry). colIndex=2>=2, return carry===0.

If carry (from col1) is 0, returns true. But is carry 0? carry = floor((A+C+carry0)/10). If A+C+carry0 < 10, carry=0. So returns true. That would be WRONG.

But wait, would A+C+carry0 < 10 actually happen with valid assignments? A and C are leading, so A>=1, C>=1. carry0 from col0 = floor((B+D)/10). B, D are digits. B+D could be up to 17, carry0 up to 1.

So A+C+carry0 could be, e.g., A=1, C=2, carry0=0, sum=3, carry=0. Then returns true. But is this a valid solution? AB + CD = 10*1 + B + 10*2 + D = 10 + B + 20 + D = 30 + B + D. For this to equal E (1 digit), impossible. So the algorithm would incorrectly return true.

Hmm, but wait. Let me reconsider. At col0, result='E'. sum = B + D + 0. lastDigit = (B+D)%10 = E. carry0 = floor((B+D)/10). 

At col1, result=null. We don't check the sum's lastDigit. We just carry. So the "tens" digit of the sum (A+C+carry0) is ignored except for the final carry check.

So the algorithm would find A=1, C=2, B, D such that (B+D)%10 = E, and A+C+carry0 < 10. Then it returns true with assignment {A:1, C:2, B, D, E}. But this is WRONG because AB+CD ≠ E.

So my handling of col.result === null is buggy. I need to check that the sum's lastDigit is 0 (or that there's no leftover). Actually, if the result has no digit at this position, it means the result's digit here is 0 AND there's a carry... no.

Hmm, let me think about this more carefully. In proper addition, the result has a fixed number of digits. If the result is shorter than a column, then... actually the result can't be shorter than the longest addend for a valid sum (sum >= max add

Time is up. Stop thinking and write the final answer now.