Looking at this task, I need to implement an alphametics solver. I'll use a backtracking approach with column-based incremental validation for efficiency, which validates each column (units, tens, etc.) as letters are assigned rather than checking the full sum only at the leaves.

Here's my implementation:

alphametics.js
```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  // Parse the puzzle: "WORD + WORD == RESULT"
  const parts = puzzle.split(' == ');
  if (parts.length !== 2) return undefined;

  const addends = parts[0].split(' + ').map((s) => s.trim());
  const result = parts[1].trim();

  if (addends.length < 1 || result.length < 1) return undefined;

  const words = [...addends, result];

  // Collect unique letters (preserving first-seen order)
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

  // More than 10 distinct letters => impossible
  if (letters.length > 10) return undefined;

  // Leading letters cannot be zero
  const leading = new Set(words.map((w) => w[0]));

  const maxLen = Math.max(...words.map((w) => w.length));

  // Build columns indexed by significance (0 = units / least significant)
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

  // For each letter, which columns it appears in and with what sign
  const letterContrib = {};
  for (let c = 0; c < maxLen; c++) {
    for (const { letter, sign } of columns[c]) {
      (letterContrib[letter] || (letterContrib[letter] = [])).push({ col: c, sign });
    }
  }

  // Order letters so that all letters of column c are assigned before column c+1 is validated.
  // Track, for each column, how many assigned letters make it complete.
  const assignedOrder = [];
  const seen = new Set();
  const columnCompleteAt = new Array(maxLen);
  for (let c = 0; c < maxLen; c++) {
    for (const { letter } of columns[c]) {
      if (!seen.has(letter)) {
        seen.add(letter);
        assignedOrder.push(letter);
      }
    }
    columnCompleteAt[c] = seen.size;
  }

  const colSum = new Array(maxLen).fill(0);
  const assignment = {};
  const used = new Array(10).fill(false);

  function backtrack(index, currentColumn, carry) {
    // Validate any columns that have become complete with the letters assigned so far.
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

      const res = backtrack(index + 1, currentColumn, carry);
      if (res) return res;

      used[d] = false;
      delete assignment[letter];
      for (const { col, sign } of contribs) colSum[col] -= sign * d;
    }

    return undefined;
  }

  return backtrack(0, 0, 0);
};
```

**How it works:**

1. **Parsing** — Splits the puzzle into addends and the result.
2. **Letter collection** — Gathers all unique letters; if there are more than 10, no solution exists.
3. **Column construction** — Each column holds the letters at that digit position with `+1` for addends and `-1` for the result, so a column is "valid" when `colSum + carry` is a non-negative multiple of 10 (yielding the next carry).
4. **Pruned backtracking** — Letters are assigned in an order that lets us validate columns incrementally (units first, then tens, ...). This rejects invalid partial assignments early instead of only checking full numbers at the leaves, making it very fast. Leading-zero letters are forbidden from being `0`.
5. **Verification** — `SEND + MORE = MONEY` resolves to `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }`. Returns `undefined` when no assignment satisfies the equation.