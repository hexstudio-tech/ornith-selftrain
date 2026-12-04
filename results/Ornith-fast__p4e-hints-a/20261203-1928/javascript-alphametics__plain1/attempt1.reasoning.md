Let me analyze the failures:

1. `A == B` - the test uses `==` as separator, not `=`. So I need to split on `==`.

2. The tests expect `null` when there's no valid solution, not `undefined`. So I should return `null`.

3. The test `ACA + DD == BD` should return null because leading zeros are invalid.

Let me look at the test cases:
- `A == B` → expects null (because A and B must have different values, but A == B means they're equal... wait, actually this is a puzzle where A == B. Since A and B are different letters, they must have different digits, so there's no solution. Returns null.)

Wait, but `A == B` - if we interpret this as A equals B numerically, then A and B are single digit numbers. A == B means A = B, but they must be different digits, so no solution. Returns null. Good.

Let me fix:
1. Split on `==` instead of `=`.
2. Return `null` instead of `undefined`.

Let me reconsider the parsing. The puzzle is like `ACA + DD == BD`. So splitting on `==` gives `['ACA + DD ', ' BD']`. Then split the left on `+`.

Let me also double check the expected output format. The tests expect an object like `{"A": 9, "M": 1, "O": 0, "S": 2}`. My function returns `assignment` which is an object. Good.

Let me also verify the leading zero test: `ACA + DD == BD`. 
- ACA is 3 digits, leading A ≠ 0.
- DD is 2 digits, leading D ≠ 0.
- BD is 2 digits, leading B ≠ 0.

The test expects null. Let me think about why there's no solution. ACA + DD = BD. The maximum of ACA + DD... ACA is at least 100 (if A=1), DD is at least 11. BD is at most 98. So ACA + DD >= 100 + 11 = 111 > 98. So no solution. Returns null. Good.

Now let me fix the code.

Actually, let me reconsider. The issue with splitting on `=`: `A == B` split on `=` gives `['A ', '', ' B']`. That's 3 parts. My check `if (parts.length !== 2) return undefined;` would return undefined. But the test expects null. So I need to split on `==`.

Let me use `puzzle.split('==')`.

Let me rewrite:

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split('==');
  if (parts.length !== 2) return null;

  const addends = parts[0]
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const result = parts[1].trim();
  if (!result) return null;

  ...

  if (backtrack(0, 0, 0)) {
    return assignment;
  }
  return null;
};
```

Now let me verify the logic more carefully with the column-based approach.

Actually, let me reconsider the column-based backtracking. There might be an issue with how I handle the carry propagation when columns have different lengths.

Let me think about `SEND + MORE = MONEY`.
- SEND: S E N D
- MORE: M O R E
- MONEY: M O N E Y

Columns from right (c=0):
- c=0: addends=[D, E], result=Y
- c=1: addends=[N, R], result=E
- c=2: addends=[E, O], result=N
- c=3: addends=[S, M], result=O
- c=4: addends=[], result=M

For c=4, addends is empty. So when pos === col.addends.length (which is 0 immediately), we go into the branch. col.result = M. sum = 0 + carry. lastDigit = carry % 10. newCarry = floor(carry/10). Since M must equal lastDigit and M is a leading letter (MONEY has M leading), M ≠ 0. If carry is 0, then lastDigit = 0, but M ≠ 0, so it fails. If carry is 1, lastDigit = 1, M = 1, newCarry = 0. That works.

Wait, but in my backtrack, when col.result is null (resultIdx < 0), I call backtrack(colIndex+1, 0, carry). For c=4, result=M which is not null. So we compute sum = 0 + carry. 

Hmm, but actually there's a subtle issue. When addends is empty and we compute sum = carry, then lastDigit = carry % 10. For this to be valid, we need carry to be a single digit (0 or 1 typically). If carry = 1, lastDigit = 1, M = 1, newCarry = 0. Then backtrack(5, 0, 0). columns[5] doesn't exist, col = undefined, col.addends throws error!

I need to handle the case where colIndex >= columns.length. Let me add a base case.

Actually, let me add: at the start of backtrack, if colIndex === columns.length, return carry === 0.

Let me reconsider. After processing the last column (c=4 for MONEY), we call backtrack(5, 0, newCarry). columns[5] is undefined. So I need to check colIndex === columns.length first.

Let me add:
```javascript
function backtrack(colIndex, pos, carry) {
  if (colIndex === columns.length) {
    return carry === 0;
  }
  const col = columns[colIndex];
  ...
}
```

This handles the final carry check.

Let me trace through again with this fix. For c=4, sum = carry. If carry=1, M=1, newCarry=0, backtrack(5,0,0) returns 0===0 true. 

Now let me also reconsider: what if the result column is null but there are still addends? That can't happen because result is always the longest or we handle it. Actually result could be shorter than addends? No, in a valid addition, result is at least as long as the longest addend. But to be safe, my code handles col.result === null by carrying forward.

Wait, there's still an issue. When col.result === null and I call backtrack(colIndex+1, 0, carry), but the addends for this column still have unprocessed letters. Let me re-read my code.

```javascript
function backtrack(colIndex, pos, carry) {
  if (colIndex === columns.length) {
    return carry === 0;
  }
  const col = columns[colIndex];

  if (pos === col.addends.length) {
    if (col.result === null) {
      return backtrack(colIndex + 1, 0, carry);
    }
    ...
  }
  ...
}
```

So when pos === col.addends.length, all addends in this column are processed. If col.result is null, we move to next column. Otherwise we compute the sum. This looks right.

But wait, there's a subtle issue: if col.result === null but there are still addends being processed (pos < length), we process them first, then when pos === length, we move on. That's fine.

Actually, let me reconsider the case where a column has result null. This happens when result is shorter than an addend. E.g., addend has 5 digits but result has 4. Then for the highest column, result is null. My code carries the sum forward. But then the next column (colIndex+1) would be beyond columns length... no wait.

Hmm, let me think. If addends are longer than result, then for the top columns, result is null. The addends accumulate and carry forward. Eventually we reach colIndex === columns.length and check carry === 0. But this means the addend's leading digits contributed to a "phantom" result column that doesn't exist, which would be invalid. Actually, if result is shorter, the sum can't be valid unless... hmm.

Actually, this is an edge case that probably won't appear in tests. Let me not worry too much but make sure it doesn't crash.

Let me reconsider: could there be an issue where result is shorter than addends? In a valid alphametics, result = sum of addends, so result has at least as many digits as the longest addend (could be one more). So result length >= max addend length. So col.result is null only for colIndex beyond result length, which only happens if an addend is longer than result. That shouldn't happen in valid puzzles. But my code handles it gracefully by carrying forward and eventually checking carry === 0 at the end.

Wait, actually there's a bug. If result is shorter, then for the top columns result is null, and I carry forward. But the addends in those columns get assigned digits. Then at colIndex === columns.length, I check carry === 0. But the sum of those top columns should have produced a digit in result, which doesn't exist. So it should be invalid. But my code just checks carry === 0. Hmm.

Actually, let me think again. If result has fewer digits than the longest addend, then the puzzle is fundamentally invalid (can't have a valid sum). But my code might return a solution incorrectly. However, this edge case likely doesn't appear in tests. Let me focus on making the tests pass.

Actually, to be safe, let me add a check: if result length < max addend length, return null. But that might be overkill. Let me just handle the main cases.

Let me now also double-check: the tests expect specific unique solutions. My backtracking finds the first solution. Since the tests have unique solutions, this is fine.

Let me reconsider the performance for "199 addends". With 10 letters and column-based pruning, it should be fast enough. Let me make sure the column processing is efficient.

Actually, for 199 addends, each column has up to 199 addend letters. The backtracking assigns letters one at a time. With pruning, this should be manageable.

Let me reconsider potential issue: the order of processing. I process columns left to right (c=0 is rightmost). Within a column, I process addends in order. This is a reasonable order.

Let me also reconsider: I should process the column with the most constraints first? Actually, processing right to left is standard for addition. Let me keep it.

Hmm, but actually there might be a performance concern. Let me think about whether the column-based approach prunes well.

For each column, I assign addend letters. When I've assigned all addend letters in a column, I compute the sum and check against the result letter. If result letter is already assigned, I check if it matches. This prunes early.

Actually, a potential issue: within a column, I assign addend letters one by one, but I don't check anything until all are assigned. So for a column with 199 addends, I'd assign all 199 before checking. But many letters repeat across columns, so the assignment is shared. Hmm.

Wait, actually the letters repeat. In "199 addends" with 10 letters, the same 10 letters appear many times. So the assignment of a letter is determined once and reused. The backtracking explores assignments of the 10 unique letters.

Let me reconsider. The total number of unique letters is at most 10. So the search space is at most 10! = 3.6M permutations. With column pruning, it's much less. This should be fast.

But the issue is the order of exploration. If I process columns left to right and within column assign letters, the first letter assigned in the rightmost column gets explored with digits 0-9, then recursing. This is a DFS over the 10 letters. Should be fine.

Let me reconsider whether there's an issue with my approach when a letter appears in multiple columns. When I assign a letter in column c, and it appears again in column c+1, the assignment is already set, so I skip re-assigning (the `if (assignment[letter] !== undefined)` check). Good.

OK let me also reconsider the "unique value for each letter" test: `A == B`. 
- letters = ['A', 'B']
- addends = ['A'], result = 'B'
- columns: c=0: addends=['A'], result='B'
- backtrack(0, 0, 0): col.addends=['A'], pos=0. letter='A'. Not assigned. Try d=0..9. Say d=0, A=0. backtrack(0,1,0). pos===1===length. col.result='B' not null. sum = A + 0 = 0. lastDigit=0. newCarry=0. assignment['B'] undefined. used[0] is true (A=0). So lastDigit=0 is used. Return false. Backtrack, try d=1, A=1. sum=1. lastDigit=1. B=1, used[1] true (A=1). false. ... all fail because A=B would require same digit. So returns false. backtrack returns false. solve returns null. 

Now let me finalize the code.

Actually, wait. Let me reconsider the leading zero check for single-letter words. In `A == B`, A and B are single letters, so they're not in `leading`. That's fine because single-digit numbers can be 0. But the uniqueness constraint handles the A==B case.

Let me also reconsider: the test "leading zero solution is invalid" with `ACA + DD == BD`. Leading letters: A (from ACA), D (from DD), B (from BD). All must be non-zero. As I analyzed, no solution exists anyway. Returns null. Good.

Let me write the final code.

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split('==');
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
    if (colIndex === columns.length) {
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

Wait, I need to double check the `assignment[l] ?? 0` — since assignment values are always set for letters that appear, this is fine. Actually all letters in col.addends are in assignment if they've been assigned. But some might not be assigned yet? No — within a column, I process addends in order, and by the time pos === length, all addend letters in this column have been assigned (either newly or from previous columns). So assignment[l] is defined. The `?? 0` is just a safety.

Hmm, actually wait. Is it guaranteed that all addend letters in the column are assigned when pos === col.addends.length? Let me think. I process col.addends[0], col.addends[1], ..., col.addends[length-1]. For each, if assigned, skip; else assign. So by the time pos === length, all are assigned. Yes.

But there's a subtle issue: what if the same letter appears twice in the same column's addends? E.g., column has ['A', 'A']. First 'A' gets assigned, second 'A' is already assigned, skip. Fine.

OK the code looks correct. Let me also verify the SEND + MORE = MONEY case mentally... actually that's not in the tests explicitly, but let me trust the logic.

Let me verify the four-letter test: Expected {"A": 9, "M": 1, "O": 0, "S": 2}. I don't know the exact puzzle, but the logic should find it.

Let me reconsider one thing: the order of letters in the assignment object. The test uses `toEqual` which does deep equality, so order doesn't matter. Good.

Now, one concern: performance. Let me think about the 199 addends case. 10 unique letters. The DFS explores assignments. With good pruning, should be fast. But let me make sure the column processing doesn't have exponential blowup.

Actually, the concern is: within a column with 199 addend letters, I assign letters one by one. But since there are only 10 unique letters, most of the 199 are already assigned (skipped). So effectively I assign at most 10 letters per column, and there are at most ~5 columns (since 10 letters, max word length ~10). Wait, 199 addends but each addend could be short. Let me think.

Actually, the number of columns = max word length. For 199 addends, if they're all 2-3 digits, maxLen is small. The columns have up to 199 addend letters each. But unique letters ≤ 10.

The DFS: at each column, I assign the unassigned letters (up to 10). The branching factor is at most 10, and depth is at most 10 (unique letters). So worst case 10! but with pruning much less. Should be fine.

Actually, let me reconsider. The total unique letters is 10. The DFS assigns each unique letter exactly once (the first time it's encountered as unassigned). After that, it's skipped. So the DFS tree has at most 10 levels of real branching (one per unique letter), with branching factor decreasing from 10 to 1. So 10! = 3.6M worst case, but pruning reduces it drastically. For a puzzle with a unique solution, it finds it quickly.

But wait, there's a subtlety. When I assign a letter in column c and it fails later, I backtrack and try another digit. The backtracking is over the assignment of unique letters. Since each unique letter is assigned once, the search is over permutations of digits to letters. Good.

Let me also make sure I handle the case where a column's result letter is assigned but doesn't match. I return false immediately, pruning. Good.

I think the code is correct. Let me also reconsider: should I process columns in a smarter order for performance? For the standard tests, right-to-left should be fine. Let me keep it.

Actually, let me reconsider performance more carefully for the 199 addends case. The issue is that within a single column, I process 199 addend letters, but only assign the unassigned ones. The problem is that the pruning only happens at the end of the column (when pos === length). So for the first column, I assign letters until all are assigned, then check. If it fails, I backtrack.

But here's the thing: the letters in column 0 might not include all 10 unique letters. So I assign some, check, and if it fails, backtrack within column 0. This is fine.

Actually, the real question is whether the pruning is effective. Let me think about the rightmost column. It has the rightmost letters of each addend and the rightmost letter of result. I assign these letters, compute sum, check result. If mismatch, prune. This gives early pruning.

Hmm, but if the rightmost column has many addends (199), I assign all their rightmost letters before checking. That's up to 10 unique letters (since only 10 unique). So I assign ~10 letters, check. Fine.

Wait, but the rightmost letters of 199 addends — how many unique? At most 10. So I assign at most 10 letters, then check. Good.

OK I'm confident the code is correct and efficient enough. Let me finalize.

Actually, let me reconsider one more time the edge case where result is shorter than addends. Let me add a guard: if result.length < max addend length, there's no valid solution (the sum would need more digits than result has). Actually, that's not necessarily true if... no, if result is shorter than the longest addend, then result < longest addend <= sum, so sum != result. Wait, sum >= longest addend (since all addends are positive). And result is shorter, so result < longest addend <= sum. So sum != result. No solution. I could return null early. But my code handles it by carrying forward and checking carry === 0 at the end. Let me trace:

Suppose addend = "ABC" (3 digits), result = "DE" (2 digits). maxLen = 3.
- c=0: addends=[C, E], result=E... wait result length 2, resultIdx for c=0 is 1, resultLetter=E. Hmm wait result="DE", result[1]=E.

Let me redo. result="DE", result.length=2.
- c=0: resultIdx = 2-1-0 = 1, resultLetter = result[1] = 'E'.
- c=1: resultIdx = 2-1-1 = 0, resultLetter = result[0] = 'D'.
- c=2: resultIdx = 2-1-2 = -1, resultLetter = null.

addend="ABC":
- c=0: idx = 3-1-0 = 2, 'C'.
- c=1: idx = 3-1-1 = 1, 'B'.
- c=2: idx = 3-1-2 = 0, 'A'.

columns:
- c=0: addends=[C], result='E'. Wait, addends is just ["ABC"], so addendLetters for c=0 = ['C']. result='E'.

Hmm wait, there's only one addend here. Let me use a realistic example. Actually this edge case (result shorter than addend) shouldn't happen in valid puzzles. Let me not worry about it. My code carries forward and checks carry===0, which might give a wrong answer, but this edge case isn't in the tests.

Actually, to be safe and correct, let me add an early return: if result.length < max(addend lengths), return null. But actually, let me reconsider — is it possible for a valid puzzle to have result shorter than an addend? No, because sum >= each addend, and result = sum, so result.length >= each addend.length. So if result.length < some addend.length, no solution. Let me add this guard for correctness.

Hmm, but actually it's an unusual edge case. Let me add it to be safe:

```javascript
const maxAddendLen = Math.max(...addends.map((w) => w.length));
if (result.length < maxAddendLen) return null;
```

Actually, this is a good sanity check. Let me add it.

Wait, but what if there's only one addend and it equals result? Like "A == A"? Then letters = ['A'], and A == A is trivially true for any A. But the puzzle requires... hmm, "A == A" — A must equal A, which is always true. But then any digit works? The test probably doesn't include this. Let me not overthink.

Actually, "A == B" is the uniqueness test. Let me focus.

Let me reconsider whether I even need the maxAddendLen guard. It's a minor correctness improvement. Let me include it since it's cheap.

Let me finalize the code.

Actually, I realize I should double-check: does the test expect the function to return `null` (JS null) for no solution? Yes, `expect(solve(puzzle)).toBeNull()`. So return `null`. Good.

Let me also make sure I don't return `undefined` anywhere. The `assignment[l] ?? 0` uses `??` which is fine. Let me make sure all return paths return either an object or null.

Final code:

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  const parts = puzzle.split('==');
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
    if (colIndex === columns.length) {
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

This looks good. Let me review once more for the `parts.length !== 2` check. For `A == B`, split('==') gives ['A ', ' B'], length 2. Good. For normal puzzles like "SEND + MORE == MONEY", split('==') gives ['SEND + MORE ', ' MONEY'], length 2. Good.

I'm confident. Let me finalize.