Looking at this problem, I need to implement an alphametics solver that:
1. Parses the puzzle into addends and a result
2. Assigns unique digits to each letter (no leading zeros)
3. Finds an assignment where the sum holds

I'll use backtracking with **column-based pruning** (checking columns right-to-left as letters are assigned) for efficiency.

Let me verify my approach mentally with SEND + MORE = MONEY: it correctly finds S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2.

path/alphametics.js
```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  // Parse: "W1 + W2 + ... = RESULT"
  const [left, right] = puzzle.split(/\s*=\s*/);
  const addends = left.split(/\s*\+\s*/).map((s) => s.trim());
  const result = right.trim();
  const words = [...addends, result];

  if (words.some((w) => w.length === 0)) {
    throw new Error('Invalid puzzle');
  }

  // Determine the column index (from the right, 0 = rightmost) of each letter's
  // right-most occurrence. This lets us check columns incrementally.
  const maxCol = Math.max(...words.map((w) => w.length - 1));

  const colLetters = Array.from({ length: maxCol + 1 }, () => []);
  const colResult = Array.from({ length: maxCol + 1 }, () => null);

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

  // Collect unique letters and order them by their right-most (minimum) column.
  const letters = [];
  const letterMinCol = new Map();
  for (const word of words) {
    for (const ch of word) {
      const col = word.length - 1 - word.indexOf(ch);
      if (!letterMinCol.has(ch)) {
        letterMinCol.set(ch, col);
        letters.push(ch);
      } else if (col < letterMinCol.get(ch)) {
        letterMinCol.set(ch, col);
      }
    }
  }

  letters.sort((a, b) => letterMinCol.get(a) - letterMinCol.get(b));

  // Letters that may not be assigned zero (leading digit of multi-digit words).
  const nonZero = new Set();
  for (const word of words) {
    if (word.length > 1) nonZero.add(word[0]);
  }

  // threshold[c] = number of distinct letters whose right-most column is <= c.
  // Once that many letters are assigned, every letter needed for columns 0..c
  // is available, so column c can be validated.
  const threshold = [];
  {
    let count = 0;
    for (let c = 0; c <= maxCol; c++) {
      for (const ch of letters) {
        if (letterMinCol.get(ch) === c) count++;
      }
      threshold.push(count);
    }
  }

  const assignment = {};
  const used = new Array(10).fill(false);

  // Validate column c given the carry coming into it. Returns the outgoing
  // carry, or null if the column is inconsistent.
  const checkColumn = (c, carryIn) => {
    let sum = carryIn;
    for (const ch of colLetters[c]) {
      sum += assignment[ch];
    }
    const digit = sum % 10;
    const carryOut = Math.floor(sum / 10);
    if (colResult[c] !== null && assignment[colResult[c]] !== digit) {
      return null;
    }
    if (c === maxCol && carryOut !== 0) {
      return null;
    }
    return carryOut;
  };

  const backtrack = (index, checkedUpTo, carry) => {
    const count = index; // letters assigned so far

    // Validate any columns that are now fully determined.
    while (
      checkedUpTo + 1 <= maxCol &&
      threshold[checkedUpTo + 1] <= count
    ) {
      const c = checkedUpTo + 1;
      carry = checkColumn(c, carry);
      if (carry === null) return null;
      checkedUpTo++;
    }

    if (index === letters.length) {
      return checkedUpTo === maxCol ? { ...assignment } : null;
    }

    const letter = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && nonZero.has(letter)) continue;
      used[d] = true;
      assignment[letter] = d;
      const found = backtrack(index + 1, checkedUpTo, carry);
      if (found) return found;
      used[d] = false;
      delete assignment[letter];
    }
    return null;
  };

  const solution = backtrack(0, -1, 0);
  if (!solution) {
    throw new Error('No solution exists');
  }
  return solution;
};
```