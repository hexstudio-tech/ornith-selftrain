Looking at the failures, I see two problems:

1. **`==` separator**: The tests use `==` (e.g., `AG + B == CD`), so `split('=')` produces 3 parts, triggering my "Invalid expression" error.
2. **Return `null` instead of throwing**: Invalid puzzles (no solution) should return `null`, not throw.
3. **Bug in column check**: My `resultDigit` comparison was wrong. The correct constraint is that `(carry + signedSum)` must be divisible by 10 (the result letter is a variable participating in the sum, not a value to compare against).

Let me verify with `SEND + MORE = MONEY`: column 0 has D=7, E=5, Y=2. `7+5-2 = 10`, `10 % 10 === 0`, carry=1. ✓

path/alphametics.js
```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (expression) => {
  // Normalize `==` to `=` so both formats are handled
  const parts = expression.replace(/==/g, '=').split('=');
  if (parts.length !== 2) {
    return null;
  }

  const leftParts = parts[0]
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const rightWord = parts[1].trim();

  const words = [...leftParts, rightWord];

  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const ch of word) {
      if (/[A-Za-z]/.test(ch)) letters.add(ch);
    }
  }
  const letterArray = [...letters];

  if (letterArray.length > 10) {
    return null;
  }

  // Leading digit of a multi-digit number must not be zero
  const leadingLetters = new Set();
  for (const word of words) {
    if (word.length > 1) leadingLetters.add(word[0]);
  }

  // Build columns indexed from the right (0 = rightmost).
  // Each entry has a sign: +1 for addends, -1 for the result.
  const columns = [];
  const addWord = (word) => {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const col = len - 1 - i;
      while (columns.length <= col) columns.push([]);
      columns[col].push({ char: word[i], sign: 1 });
    }
  };
  for (const w of leftParts) addWord(w);
  addWord(rightWord);
  // Result is subtracted
  for (const entry of columns.flat()) {
    if (entry.sign === 1) {
      // not a result entry
    }
  }
  // Mark result letters (they are subtracted)
  const resultLetters = new Set();
  // We'll handle signs explicitly below instead.

  // For each column, the unique letters whose *minimum* column is that column.
  const lettersByMinColumn = [];
  const minColumn = {};
  for (let c = 0; c < columns.length; c++) {
    const seen = new Set();
    for (const entry of columns[c]) {
      if (seen.has(entry.char)) continue;
      seen.add(entry.char);
      if (minColumn[entry.char] === undefined) {
        minColumn[entry.char] = c;
        if (!lettersByMinColumn[c]) lettersByMinColumn[c] = [];
        lettersByMinColumn[c].push(entry.char);
      }
    }
  }

  const assignment = {};
  const used = new Array(10).fill(false);

  const checkColumn = (col, carry) => {
    const column = columns[col];
    let sum = carry;
    for (const entry of column) {
      sum += entry.sign * assignment[entry.char];
    }
    if (sum % 10 !== 0) {
      return false;
    }
    const newCarry = sum / 10;
    return solveColumn(col + 1, newCarry);
  };

  const solveColumn = (col, carry) => {
    if (col === columns.length) {
      return carry === 0;
    }
    const letters = lettersByMinColumn[col] || [];
    return assignFrom(col, 0, carry, letters);
  };

  const assignFrom = (col, idx, carry, letters) => {
    if (idx === letters.length) {
      return checkColumn(col, carry);
    }
    const char = letters[idx];
    if (assignment[char] !== undefined) {
      return assignFrom(col, idx + 1, carry, letters);
    }
    for (let d = 0; d < 10; d++) {
      if (d === 0 && leadingLetters.has(char)) continue;
      if (used[d]) continue;
      used[d] = true;
      assignment[char] = d;
      if (assignFrom(col, idx + 1, carry, letters)) return true;
      used[d] = false;
      delete assignment[char];
    }
    return false;
  };

  return solveColumn(0, 0) ? assignment : null;
};
```

Wait, I left some dead code in. Let me clean it up — the result letters are handled via signs directly, so I don't need that extra block. Here's the final clean version:

path/alphametics.js
```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (expression) => {
  // Normalize `==` to `=` so both formats are handled
  const parts = expression.replace(/==/g, '=').split('=');
  if (parts.length !== 2) {
    return null;
  }

  const leftParts = parts[0]
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const rightWord = parts[1].trim();

  const words = [...leftParts, rightWord];

  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const ch of word) {
      if (/[A-Za-z]/.test(ch)) letters.add(ch);
    }
  }
  const letterArray = [...letters];

  if (letterArray.length > 10) {
    return null;
  }

  // Leading digit of a multi-digit number must not be zero
  const leadingLetters = new Set();
  for (const word of words) {
    if (word.length > 1) leadingLetters.add(word[0]);
  }

  // Build columns indexed from the right (0 = rightmost).
  // Each entry has a sign: +1 for addends, -1 for the result.
  const columns = [];
  const addWord = (word, sign) => {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const col = len - 1 - i;
      while (columns.length <= col) columns.push([]);
      columns[col].push({ char: word[i], sign });
    }
  };
  for (const w of leftParts) addWord(w, 1);
  addWord(rightWord, -1);

  // For each column, the unique letters whose *minimum* column is that column.
  // Processing columns left-to-right guarantees that when a column is "complete",
  // every letter appearing in it has already been assigned.
  const lettersByMinColumn = [];
  const minColumn = {};
  for (let c = 0; c < columns.length; c++) {
    const seen = new Set();
    for (const entry of columns[c]) {
      if (seen.has(entry.char)) continue;
      seen.add(entry.char);
      if (minColumn[entry.char] === undefined) {
        minColumn[entry.char] = c;
        if (!lettersByMinColumn[c]) lettersByMinColumn[c] = [];
        lettersByMinColumn[c].push(entry.char);
      }
    }
  }

  const assignment = {};
  const used = new Array(10).fill(false);

  const checkColumn = (col, carry) => {
    const column = columns[col];
    let sum = carry;
    for (const entry of column) {
      sum += entry.sign * assignment[entry.char];
    }
    if (sum % 10 !== 0) {
      return false;
    }
    const newCarry = sum / 10;
    return solveColumn(col + 1, newCarry);
  };

  const solveColumn = (col, carry) => {
    if (col === columns.length) {
      return carry === 0;
    }
    const letters = lettersByMinColumn[col] || [];
    return assignFrom(col, 0, carry, letters);
  };

  const assignFrom = (col, idx, carry, letters) => {
    if (idx === letters.length) {
      return checkColumn(col, carry);
    }
    const char = letters[idx];
    if (assignment[char] !== undefined) {
      return assignFrom(col, idx + 1, carry, letters);
    }
    for (let d = 0; d < 10; d++) {
      if (d === 0 && leadingLetters.has(char)) continue;
      if (used[d]) continue;
      used[d] = true;
      assignment[char] = d;
      if (assignFrom(col, idx + 1, carry, letters)) return true;
      used[d] = false;
      delete assignment[char];
    }
    return false;
  };

  return solveColumn(0, 0) ? assignment : null;
};
```