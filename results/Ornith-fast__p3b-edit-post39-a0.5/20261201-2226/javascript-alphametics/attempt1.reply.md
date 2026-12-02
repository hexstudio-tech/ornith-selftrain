Looking at this task, I need to implement an alphametics puzzle solver. Let me analyze the problem:
- Parse words from a puzzle like `"SEND + MORE = MONEY"`
- Assign unique digits to letters such that the sum holds
- Leading digits can't be zero
- Return a mapping of letters to digits, or null if no solution

I'll use backtracking with column-based pruning for efficiency (processing columns right-to-left, checking each column as soon as its letters are assigned).

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') return null;

  const eqIndex = puzzle.indexOf('=');
  if (eqIndex === -1) return null;

  const addends = puzzle.slice(0, eqIndex).match(/[A-Za-z]+/g);
  const result = puzzle.slice(eqIndex + 1).match(/[A-Za-z]+/g);

  if (!addends || !result || addends.length < 1) return null;

  const words = [...addends, ...result];

  // Collect unique letters
  const letterSet = new Set();
  for (const w of words) for (const ch of w) letterSet.add(ch);
  const letters = Array.from(letterSet);
  if (letters.length > 10) return null; // not enough digits

  // Leading letters cannot be zero
  const leading = new Set();
  for (const w of words) leading.add(w[0]);

  // Build columns (column 0 = rightmost)
  const numCols = Math.max(...words.map((w) => w.length));
  const columns = [];
  for (let c = 0; c < numCols; c++) {
    const add = [];
    for (const w of addends) {
      const idx = w.length - 1 - c;
      if (idx >= 0) add.push(w[idx]);
    }
    let res;
    const rIdx = result.length - 1 - c;
    if (rIdx >= 0) res = result[rIdx];
    columns.push({ add, result: res });
  }

  // Order letters so rightmost columns are assigned first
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

  // Position at which each column becomes fully assigned
  const completeAt = new Array(numCols).fill(-1);
  for (let c = 0; c < numCols; c++) {
    let maxPos = -1;
    for (const ch of columns[c].add) maxPos = Math.max(maxPos, order.indexOf(ch));
    if (columns[c].result) maxPos = Math.max(maxPos, order.indexOf(columns[c].result));
    completeAt[c] = maxPos;
  }

  const values = {};
  const used = new Uint8Array(10);
  let solution = null;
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
        if (sum % 10 !== values[columns[c].result]) { ok = false; break; }
        carry = Math.floor(sum / 10);
        c++;
      }

      if (ok) backtrack(i + 1);

      checkedColumn = savedChecked;
      carry = savedCarry;
      used[d] = 0;
      delete values[letter];

      if (solution) return;
    }
  }

  backtrack(0);
  return solution;
};
```