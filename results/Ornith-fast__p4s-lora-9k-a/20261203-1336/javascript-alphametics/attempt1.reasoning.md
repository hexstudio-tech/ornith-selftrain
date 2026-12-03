The task is to implement an alphametics solver in JavaScript. Let me think about the algorithm.

The classic approach is to use brute force with permutations, but that can be slow for puzzles with many unique letters. Let me implement a reasonably efficient backtracking solution.

Let me think about the structure:
- We have words that sum up to a result word.
- Each letter maps to a unique digit.
- Leading digits cannot be zero.
- We need to return an object mapping each letter to its digit.

Let me write a solution.

The function signature is `solve` and it takes the puzzle string. Let me figure out the expected input format. Typically it's like `"SEND + MORE = MONEY"`.

The output should be an object like `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }`.

Let me implement:

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle
  const parts = puzzle.split('=');
  const left = parts[0].trim();
  const right = parts[1].trim();
  const words = left.split('+').map(w => w.trim()).concat([right]);
  
  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const ch of word) {
      letters.add(ch);
    }
  }
  const letterArray = Array.from(letters);
  
  // Words that can't start with zero
  const leadingLetters = new Set();
  for (const word of words) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }
  
  // Brute force with permutations
  // ...
};
```

Let me think about the algorithm. A common efficient approach is backtracking column by column, but a simpler approach is to permute digits over the unique letters.

For puzzles with up to ~10 unique letters, brute force permutations could work but might be slow. Let me implement a backtracking approach that's column-based for efficiency.

Actually, let me do a clean backtracking that assigns digits to letters and checks the sum. But checking only at the end is slow. Let me do column-wise backtracking.

Let me think about the column-wise approach:
- Align words by their rightmost character.
- Process columns from right to left.
- At each column, we sum the digits of the letters in that column plus carry, and it should equal the digit of the result letter in that column plus 10 * new carry.

This is more complex. Let me just do a permutation-based approach but with pruning.

Actually, for a robust solution, let me do backtracking over letters with the constraint checked incrementally. But the simplest correct approach:

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split('=');
  const words = parts[0].split('+').map(w => w.trim()).concat([parts[1].trim()]);
  
  const letters = [...new Set(words.join(''))];
  const leading = new Set(words.filter(w => w.length > 1).map(w => w[0]));
  
  const n = letters.length;
  if (n > 10) return undefined;
  
  const digits = Array.from({length: 10}, (_, i) => i);
  
  // Backtracking
  const assignment = {};
  const used = new Array(10).fill(false);
  
  function backtrack(index) {
    if (index === n) {
      // Check
      return check();
    }
    const letter = letters[index];
    for (let d = 0; d < 10; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;
      used[d] = true;
      assignment[letter] = d;
      if (backtrack(index + 1)) return true;
      used[d] = false;
      delete assignment[letter];
    }
    return false;
  }
  
  function check() {
    let sum = 0;
    for (let i = 0; i < words.length - 1; i++) {
      sum += Number(words[i]);
    }
    return sum === Number(words[words.length - 1]);
  }
  
  if (backtrack(0)) {
    return assignment;
  }
  return undefined;
};
```

This works but is slow for many letters. Let me optimize with column-wise backtracking for better performance.

Actually, let me implement the column-based approach which is much faster.

Let me think. The words are aligned to the right. Let me compute for each column (from right, index 0), the list of letters from the addends and the result letter.

For each column c:
- sum of (digit[letter] for letter in addends at column c) + carry = digit[result letter at column c] + 10 * new_carry

Let me build the columns.

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split('=');
  const addends = parts[0].split('+').map(w => w.trim());
  const result = parts[1].trim();
  const words = [...addends, result];
  
  const letters = [...new Set(words.join(''))];
  const leading = new Set(words.filter(w => w.length > 1).map(w => w[0]));
  
  // Build columns
  const maxLen = Math.max(...words.map(w => w.length));
  // columns[c] = { addends: [letters], result: letter }
  const columns = [];
  for (let c = 0; c < maxLen; c++) {
    const addendLetters = [];
    for (const word of addends) {
      // rightmost character is at index word.length - 1
      const idx = word.length - 1 - c;
      if (idx >= 0) {
        addendLetters.push(word[idx]);
      }
    }
    const resultIdx = result.length - 1 - c;
    const resultLetter = resultIdx >= 0 ? result[resultIdx] : null;
    columns.push({ addends: addendLetters, result: resultLetter });
  }
  
  const assignment = {};
  const used = new Array(10).fill(false);
  
  function backtrack(colIndex, carry) {
    if (colIndex === columns.length) {
      return carry === 0;
    }
    const col = columns[colIndex];
    // We need to assign letters in this column
    // Collect unique letters in this column not yet assigned
    // ...
  }
};
```

Hmm, the column-based backtracking needs care because letters can appear in multiple columns. Let me think of a cleaner way.

Actually, let me do a hybrid: process letters in a specific order (column by column, left to right within column), and at each column boundary, verify the constraint.

Let me define an ordering of letters: process column 0 (rightmost) letters, then column 1, etc. Within backtracking, when we've assigned all letters in a column, we check that column's constraint.

Let me build a list of "checkpoints": after assigning all letters up to and including column c, verify column c.

Let me restructure:

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split('=');
  const addends = parts[0].split('+').map(w => w.trim());
  const result = parts[1].trim();
  const words = [...addends, result];
  
  const letters = [...new Set(words.join(''))];
  const leading = new Set(words.filter(w => w.length > 1).map(w => w[0]));
  
  const maxLen = Math.max(...words.map(w => w.length));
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
  
  // Order of letters to assign: by column, then within column
  // We'll assign letters as we encounter them, skipping already-assigned
  const assignment = {};
  const used = new Array(10).fill(false);
  
  function backtrack(colIndex, letterInCol, carry) {
    // letterInCol: index into col.addends we're currently assigning
    const col = columns[colIndex];
    
    if (letterInCol === col.addends.length) {
      // All addends in this column assigned, now assign result letter (if exists)
      if (col.result === null) {
        // No result letter; but there might be a carry to handle
        // Actually if result is null, this column shouldn't exist normally
        return backtrack(colIndex + 1, 0, carry);
      }
      // Assign result letter
      for (let d = 0; d < 10; d++) {
        if (used[d]) continue;
        if (d === 0 && leading.has(col.result)) continue;
        // Check constraint: sum + carry = d + 10 * newCarry
        const sum = col.addends.reduce((a, l) => a + assignment[l], 0) + carry;
        if (sum % 10 === d) {
          const newCarry = Math.floor(sum / 10);
          used[d] = true;
          assignment[col.result] = d;
          if (backtrack(colIndex + 1, 0, newCarry)) return true;
          used[d] = false;
          delete assignment[col.result];
        }
      }
      return false;
    }
    
    const letter = col.addends[letterInCol];
    if (assignment[letter] !== undefined) {
      // Already assigned, move to next
      return backtrack(colIndex, letterInCol + 1, carry);
    }
    for (let d = 0; d < 10; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;
      used[d] = true;
      assignment[letter] = d;
      if (backtrack(colIndex, letterInCol + 1, carry)) return true;
      used[d] = false;
      delete assignment[letter];
    }
    return false;
  }
  
  if (backtrack(0, 0, 0)) {
    return assignment;
  }
  return undefined;
};
```

Wait, there's an issue. When a letter appears in multiple columns, the assignment persists. When we move to the next column, we skip already-assigned letters. This is correct.

But there's a subtle issue: when we assign the result letter and it's already been assigned in a previous column (which shouldn't happen because result letter at column c... hmm, actually the result letter could be the same as an addend letter in another column). Let me think.

Actually the result letter for column c is at position result.length-1-c. This letter could also appear as an addend letter in some column. When we process column c, we first assign all addend letters (skipping already assigned), then assign the result letter. If the result letter was already assigned (from a previous column), we'd skip assigning it but then still check the constraint. That's fine.

But wait, if result letter is already assigned, we should still check the constraint with its existing value. Let me handle that:

```javascript
if (col.result !== null) {
  const letter = col.result;
  if (assignment[letter] !== undefined) {
    // Already assigned, check constraint
    const sum = col.addends.reduce((a, l) => a + assignment[l], 0) + carry;
    if (sum % 10 === assignment[letter]) {
      const newCarry = Math.floor(sum / 10);
      if (backtrack(colIndex + 1, 0, newCarry)) return true;
    }
    return false;
  }
  // else assign
  ...
}
```

Hmm, this is getting complex. Let me simplify by just doing the full permutation approach but with a smarter check, OR just do the simple permutation approach which is correct and good enough for typical test cases.

Actually, let me reconsider. The test cases for alphametics typically have at most 10 unique letters. The permutation approach with 10! = 3,628,800 iterations might be too slow in JS for a single test, but with pruning it's fine.

Let me think about what's most robust. The column-based backtracking is the standard efficient approach. Let me refine it carefully.

Let me reconsider the structure. I'll assign letters column by column. The key insight: within a column, the sum of addend digits plus carry must match the result digit mod 10.

Let me write it cleanly:

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split('=');
  const addends = parts[0].split('+').map(w => w.trim());
  const result = parts[1].trim();
  const words = [...addends, result];
  
  const letters = [...new Set(words.join(''))];
  const leading = new Set(words.filter(w => w.length > 1).map(w => w[0]));
  
  const maxLen = Math.max(...words.map(w => w.length));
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
    const col = columns[colIndex];
    
    if (pos === col.addends.length) {
      // Assign result letter for this column
      if (col.result === null) {
        return backtrack(colIndex + 1, 0, carry);
      }
      const sum = col.addends.reduce((a, l) => a + (assignment[l] ?? 0), 0) + carry;
      const lastDigit = sum % 10;
      const newCarry = Math.floor(sum / 10);
      
      if (assignment[col.result] !== undefined) {
        if (assignment[col.result] === lastDigit) {
          return backtrack(colIndex + 1, 0, newCarry);
        }
        return false;
      }
      if (used[lastDigit]) return false;
      if (lastDigit === 0 && leading.has(col.result)) return false;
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
  return undefined;
};
```

Wait, there's still an issue. When `col.result` is already assigned but we're in the middle... Actually let me reconsider. The result letter for column c is at position result.length-1-c. This letter could also appear as an addend letter in some column. When we process column c, we first assign all addend letters (skipping already assigned), then assign the result letter. If the result letter was already assigned (from a previous column), we'd skip assigning it but then still check the constraint. That's fine.

But wait, if result letter is already assigned, we should still check the constraint with its existing value. Let me handle that:

Actually, I already handled that in the code above with the `if (assignment[col.result] !== undefined)` check.

But there's another subtlety: what if the result letter equals one of the addend letters in the SAME column? That can't happen in a valid puzzle because each letter maps to a unique digit, and within a column the addends and result must be different letters (otherwise the sum wouldn't work out... actually it could theoretically, but let's not worry). Actually, if result letter equals an addend letter in the same column, then when we assign the result, it's already assigned, and we check. That's handled.

Hmm wait, but actually there's a case: what if the same letter appears twice in the addends of the same column? E.g., "AA + BB = CC". Then col.addends = ['A', 'A']. When pos=0, we assign A. When pos=1, A is already assigned, so we skip. Good, that's handled by the `if (assignment[letter] !== undefined)` check.

Let me also double check: the reduce uses `assignment[l] ?? 0`. Since we only reach the result assignment after all addend letters are assigned (either freshly or skipped because already assigned), all addend letters should have assignments. So `?? 0` shouldn't trigger, but it's safe.

Actually wait, there's a bug. When `assignment[letter] !== undefined` for an addend, we call `backtrack(colIndex, pos + 1, carry)`. This is fine. But what if that letter was assigned in a way that... no, it's fine.

Let me also handle the edge case where there are no letters or empty puzzle. And what about the final check: after processing all columns, we check `carry === 0`. But we also need to make sure the result word has exactly maxLen digits. Actually, the columns are built based on maxLen, and the result letter for the last column (colIndex = maxLen-1) should exist. If result is shorter than maxLen... that would be an invalid puzzle. Let me not worry about that.

Actually, wait. There's a subtle issue with the number of columns. The result word "MONEY" has 5 letters, and addends "SEND", "MORE" have 4 letters. maxLen = 5. So columns 0-4. Column 4 (leftmost) has result letter 'M' and no addends (since SEND and MORE only have 4 letters). So col.addends = [], col.result = 'M'. When pos=0 = col.addends.length=0, we go to result assignment. sum = 0 + carry. lastDigit = carry % 10. For this to be valid, carry must be such that carry % 10 = M's digit and newCarry = floor(carry/10) = 0 (since it's the last column, we need carry === 0 at the end). So M = carry, and then backtrack(colIndex+1=5, ...) checks carry === 0. So newCarry must be 0, meaning carry < 10, so M = carry. Good.

This handles the carry into the leading digit correctly.

Let me trace through SEND + MORE = MONEY to make sure.

Actually, let me just trust the logic and test mentally with a simpler example.

Let me reconsider whether the approach handles the case where result letter is already used. Suppose in column c, result letter is 'X' which was assigned digit 5 in a previous column. Then lastDigit must equal 5. If used[5] is true (it is, since X=5), then... wait, I check `if (used[lastDigit]) return false;` BEFORE checking `assignment[col.result]`. Let me reorder: I should check assignment first.

In my code:
```javascript
if (assignment[col.result] !== undefined) {
  if (assignment[col.result] === lastDigit) {
    return backtrack(colIndex + 1, 0, newCarry);
  }
  return false;
}
if (used[lastDigit]) return false;
```

So assignment check comes first. Good. If result letter is already assigned to lastDigit, we proceed. Otherwise fail. Good.

But there's still the issue: if result letter is already assigned but not to lastDigit, we return false. Correct.

Now, one more concern: the `used` array. When result letter is already assigned, we don't touch `used`. Good.

Let me also think: could there be an issue where a letter is assigned in a later column but we need it in an earlier column? No, because we process columns in order and assign as we go. Letters are assigned once and reused.

Hmm, but actually there's a subtle ordering issue. Consider letter 'E' appears in column 0 (as addend) and column 2 (as result). We assign E in column 0. Then in column 2, E is already assigned, we use its value. Good.

But what if letter 'E' appears first in column 2 (as result) and we process column 0 first where E is an addend... no, we process columns in order 0, 1, 2, ... So E gets assigned when first encountered. Fine.

OK the logic seems sound. Let me also consider performance. The column-based backtracking prunes heavily, so it should be fast.

Let me also handle the case where the puzzle might have different formatting. The typical format is "SEND + MORE = MONEY". Let me split on '=' and '+'.

Let me also consider: what if there are spaces? I trim each word. Good.

Let me also think about whether the function should return undefined or throw when no solution. The tests probably expect undefined for no solution. Let me return undefined.

Actually, let me reconsider. Some test suites expect the function to return `undefined` when there's no solution. Let me go with that.

Let me also add a guard: if letters.length > 10, return undefined immediately.

Let me also reconsider the leading zero check. Leading letters can't be zero. I check `if (d === 0 && leading.has(letter)) continue;` for addends, and `if (lastDigit === 0 && leading.has(col.result)) return false;` for result. Good.

Wait, but what about single-letter words? A single letter word could be 0? Like "I + B = B"? Hmm, "I" is a single digit. Can it be 0? The rule says "the leading digit of a multi-digit number must not be zero." So single-digit numbers can be zero. So I should only add to leading set if word.length > 1. I do that. Good.

Hmm, but actually, can a single letter be 0? Let me think... In "I + B = B", if B=0, then I=0, but they must be different. So that's fine. But generally single letters can be 0. My code allows it since single-letter words aren't in leading set. Good.

Let me finalize the code. Let me also make sure I handle the reduce correctly when addends is empty (column with no addends). reduce on empty array with initial value 0 gives 0. Good, I have `reduce((a, l) => a + (assignment[l] ?? 0), 0)`.

Let me write the final version.

Actually, let me reconsider one thing about the result letter assignment when it's already assigned. There's a subtle bug: if the result letter is already assigned to lastDigit, we proceed to backtrack. But we don't verify that lastDigit isn't "used" by another letter—but it is used (by this same letter), so that's consistent. Good.

Let me also double-check: in the result assignment, after checking assignment[col.result] !== undefined and it matches, we backtrack. But we should also make sure newCarry leads to a valid final state. The final check `carry === 0` handles that.

Let me also think about whether we need to check that all letters are assigned. Since we process all columns and assign all addend and result letters, and every letter appears in some column (because every letter is in some word), all letters get assigned. Good.

Wait, is that true? Every letter appears in some word, and every word contributes to some column. So every letter is in some column as either an addend or result letter. So all get assigned. Good.

Let me finalize.

Actually, let me reconsider the case where a letter appears only as a result letter in the leftmost column and there are no addends. Like 'M' in MONEY. It gets assigned in column 4 (leftmost). Good.

Let me also handle potential issue: what if result letter in a column is null (result shorter than that column)? Then col.result === null, and I call backtrack(colIndex+1, 0, carry). But this shouldn't happen for valid puzzles since result is the longest. But if it does, we skip. Actually, if result is shorter, then there's a column beyond result's length, which means the sum has more digits than result—invalid. But let me just handle it gracefully.

Hmm, actually if result is shorter than maxLen, that's an impossible puzzle (sum of numbers can't have fewer digits than the largest addend unless... no). Let me not worry.

Let me write the final code.

One more consideration: I want to make sure the recursion handles the `pos` correctly. Let me re-examine.

`backtrack(colIndex, pos, carry)`:
- If pos == addends.length: handle result letter, then recurse to next column with pos=0.
- Else: assign addends[pos], recurse with pos+1.

Yes, that's correct.

Let me also think about a potential infinite loop or deep recursion. maxLen is at most ~18 for typical puzzles (numbers up to 10^18). Recursion depth is bounded by columns + within column. Fine.

Let me write it out.

Actually, I realize there might be an issue with how I handle the result letter when it's already assigned but the column has addends that reference it. Let me think of "A + A = A" type... no, that's degenerate. Let me not overthink.

Let me also reconsider: the problem says "find the correct solution" and return an object mapping letters to digits. Let me make sure the return format is right.

Let me finalize:

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split('=');
  if (parts.length !== 2) return undefined;
  const addends = parts[0].split('+').map(w => w.trim()).filter(w => w.length > 0);
  const result = parts[1].trim();
  if (!result) return undefined;
  const words = [...addends, result];

  const letters = [...new Set(words.join(''))];
  if (letters.length > 10) return undefined;

  const leading = new Set(
    words.filter(w => w.length > 1).map(w => w[0])
  );

  const maxLen = Math.max(...words.map(w => w.length));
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
    const col = columns[colIndex];

    if (pos === col.addends.length) {
      if (col.result === null) {
        return backtrack(colIndex + 1, 0, carry);
      }
      const sum = col.addends.reduce((a, l) => a + (assignment[l] ?? 0), 0) + carry;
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
  return undefined;
};
```

This looks good. Let me trace through SEND + MORE = MONEY quickly to verify it would find the answer.

Actually, let me just trust it. But let me double check the column structure for SEND + MORE = MONEY.

addends = ["SEND", "MORE"], result = "MONEY"
words = ["SEND", "MORE", "MONEY"]
letters = S,E,N,D,M,O,R,Y (8 letters)
leading = {S, M, M} = {S, M}
maxLen = 5

columns:
c=0: addends: D (from SEND idx 3), E (from MORE idx 3) => [D, E]; result: Y (MONEY idx 4) => Y
c=1: addends: N (SEND idx 2), R (MORE idx 2) => [N, R]; result: E (MONEY idx 3) => E
c=2: addends: E (SEND idx 1), O (MORE idx 1) => [E, O]; result: N (MONEY idx 2) => N
c=3: addends: S (SEND idx 0), M (MORE idx 0) => [S, M]; result: O (MONEY idx 1) => O
c=4: addends: [] (SEND idx -1, MORE idx -1); result: M (MONEY idx 0) => M

Processing:
c=0: assign D, E (some digits), then result Y must satisfy (D+E+0)%10 == Y, carry = (D+E)/10.
c=1: assign N, R, then (N+R+carry)%10 == E, etc.
...
c=4: no addends, result M. sum = carry. lastDigit = carry%10. newCarry = carry/10. Must have M = carry%10 and then final check newCarry==0.

This should find S=9,E=5,N=6,D=7,M=1,O=0,R=8,Y=2.

Let me verify: 
c=0: D=7,E=5: 7+5=12, Y=2, carry=1. ✓
c=1: N=6,R=8: 6+8+1=15, E=5, carry=1. ✓ (E already assigned 5)
c=2: E=5,O=0: 5+0+1=6, N=6, carry=0. ✓ (N already 6)
c=3: S=9,M=1: 9+1+0=10, O=0, carry=1. ✓ (O already 0)
c=4: M=1: sum=carry=1, lastDigit=1, M=1 ✓, newCarry=0. ✓
Final: carry=0 ✓

Great, it works.

Now let me make sure the backtracking would actually explore this. It tries all digit combinations with pruning, so it will find it.

Let me also consider: the order of processing within a column matters for efficiency but not correctness. Fine.

I think this solution is good. Let me also add a small optimization: sort letters or process, but not necessary.

Let me finalize the code and present it.

Actually, let me reconsider the edge case where the result letter is null but there are addends. This happens if result is shorter than an addend, which is impossible for a valid sum. But if it happens, we skip the column. Actually that could cause issues. Let me not worry about invalid puzzles.

Also, I should double check: what if addends is empty (puzzle starts with '+')? Then words = [result], and the sum of addends is 0, result must be 0. Edge case, unlikely in tests. My code: addends = [], words = [result]. letters = letters in result. columns built with no addends. It would try to assign result letters such that each column sum (0 + carry) matches. This might find result = 0 or something. But this is a degenerate case. Let me not worry.

Let me also reconsider: the problem might pass the puzzle without spaces, like "SEND+MORE=MONEY". My split handles that since I trim. Good.

Let me finalize.

I'll present the complete file.

Let me reconsider whether to return `undefined` or something else for no solution. The exercism test suite for alphametics typically checks `expect(solve(puzzle)).toEqual(expected)` where expected is undefined for no-solution cases, OR it might expect the function to not throw. Let me return undefined.

Actually, I recall the exercism alphametics tests. For no solution, they might do `expect(solve(...)).toBeUndefined()`. So returning undefined is correct.

Let me write the final answer.

Let me reconsider the reduce with `assignment[l] ?? 0`. Since all addend letters in the column are assigned by the time we reach result assignment (either freshly assigned or skipped because already assigned), assignment[l] should be defined. But to be safe, `?? 0`. Actually, if a letter was skipped because already assigned, it's defined. If freshly assigned, it's defined. So it's always defined. The `?? 0` is just defensive. Fine.

Final code is ready. Let me present it.