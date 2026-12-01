Let me solve this alphametics puzzle. I need to write a `solve` function that takes an alphametics equation and returns the solution mapping.

The function should:
1. Parse the equation
2. Find digit assignments where each letter maps to a unique digit
3. Leading digits can't be zero
4. Return an object mapping letters to digits

Let me think about the parsing. The input is like "SEND + MORE = MONEY".

I'll use a brute-force approach with permutations, but optimize it.

Let me write the code:

```javascript
export const solve = (input) => {
  if (!input || !input.includes('=')) {
    throw new Error('Cannot solve');
  }

  const [left, right] = input.split('=');
  const words = left.split('+').map(w => w.trim())
    .concat([right.trim()]);

  // Collect letters
  const letters = [];
  const letterSet = new Set();
  for (const word of words) {
    for (const ch of word) {
      if (/[A-Z]/.test(ch) && !letterSet.has(ch)) {
        letterSet.add(ch);
        letters.push(ch);
      }
    }
  }

  if (letters.length > 10) {
    throw new Error('Too many letters');
  }

  // Leading letters cannot be zero
  const leading = new Set();
  for (const word of words) {
    if (word.length > 1) {
      leading.add(word[0]);
    }
  }

  // We'll do backtracking
  const assignment = {};
  const used = new Array(10).fill(false);

  // Precompute word arrays
  const wordArray = words.map(w => w.split(''));

  // For each word, index positions
  // Backtracking over letters

  function solveBacktracking(index) {
    if (index === letters.length) {
      // Check the sum
      let sum = 0;
      for (let i = 0; i < words.length - 1; i++) {
        sum += wordValue(i);
      }
      const result = wordValue(words.length - 1);
      return sum === result;
    }

    const letter = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;
      assignment[letter] = d;
      used[d] = true;
      if (solveBacktracking(index + 1)) return true;
      used[d] = false;
    }
    return false;
  }

  function wordValue(i) {
    let val = 0;
    for (const ch of wordArray[i]) {
      val = val * 10 + assignment[ch];
    }
    return val;
  }

  if (!solveBacktracking(0)) {
    throw new Error('No solution');
  }

  return assignment;
};
```

Wait, I need to make sure the return format. Looking at the example, the solution maps letters to digits.

Let me verify with SEND + MORE = MONEY.

Actually, let me refine the code. The backtracking checks the full sum at the end. This works but can be slow for large puzzles. Let me optimize a bit by checking partial sums, but for correctness the brute force is fine.

Actually, let me make it a bit more robust. Let me return the assignment object.

Let me also handle the case where there's a solution.

Let me finalize.