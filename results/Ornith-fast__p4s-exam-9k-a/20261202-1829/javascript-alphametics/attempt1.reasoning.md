Let me analyze this task. I need to implement an alphametics solver in JavaScript.

The function `solve` takes an alphametics puzzle string like `"SEND + MORE = MONEY"` and returns an object mapping each letter to its digit.

Let me think about the approach:

1. Parse the input to extract the words (left side words and the result word).
2. Identify all unique letters.
3. Identify leading letters (which cannot be zero).
4. Try all permutations of digit assignments.
5. Check if the sum is valid.

Let me write the implementation.

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle
  const parts = puzzle.split(' = ');
  const leftParts = parts[0].split(' + ');
  const rightPart = parts[1];

  const leftNumbers = leftParts.map(word => word.replace(/[^a-zA-Z]/g, ''));
  const rightNumbers = rightPart.replace(/[^a-zA-Z]/g, '');

  // Collect all unique letters
  const letters = new Set();
  for (const word of [...leftNumbers, rightNumbers]) {
    for (const char of word) {
      letters.add(char);
    }
  }

  const uniqueLetters = [...letters];

  // Leading letters cannot be zero
  const leadingLetters = new Set();
  for (const word of [...leftNumbers, rightNumbers]) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  // Try all permutations
  const assignment = {};
  const usedDigits = new Set();

  function isValid() {
    let sum = 0;
    for (const word of leftNumbers) {
      sum += wordToNumber(word, assignment);
    }
    const target = wordToNumber(rightNumbers, assignment);
    return sum === target;
  }

  function wordToNumber(word, map) {
    let num = 0;
    for (const char of word) {
      num = num * 10 + map[char];
    }
    return num;
  }

  function backtrack(index) {
    if (index === uniqueLetters.length) {
      if (isValid()) {
        return true;
      }
      return false;
    }

    const letter = uniqueLetters[index];
    for (let digit = 0; digit <= 9; digit++) {
      if (usedDigits.has(digit)) continue;
      if (digit === 0 && leadingLetters.has(letter)) continue;

      assignment[letter] = digit;
      usedDigits.add(digit);

      if (backtrack(index + 1)) return true;

      usedDigits.delete(digit);
    }

    return false;
  }

  if (backtrack(0)) {
    return assignment;
  }

  throw new Error('No solution');
};
```

Let me refine this. The parsing needs to handle the words properly. Let me use regex to extract words.

Actually, let me be careful about the parsing. The input is like `"SEND + MORE = MONEY"`. I'll extract all the words (sequences of letters).

```javascript
const words = puzzle.match(/[A-Z]+/g);
```

This gives `['SEND', 'MORE', 'MONEY']`. The last one is the result, the rest are addends.

Let me rewrite:

```javascript
export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) throw new Error('Invalid puzzle');

  const addends = words.slice(0, -1);
  const result = words[words.length - 1];

  const allWords = [...addends, result];

  // Collect all unique letters
  const letters = new Set();
  for (const word of allWords) {
    for (const char of word) {
      letters.add(char);
    }
  }
  const uniqueLetters = [...letters];

  // Leading letters cannot be zero
  const leadingLetters = new Set();
  for (const word of allWords) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  const assignment = {};
  const usedDigits = new Set();

  function wordToNumber(word) {
    let num = 0;
    for (const char of word) {
      num = num * 10 + assignment[char];
    }
    return num;
  }

  function isValid() {
    let sum = 0;
    for (const word of addends) {
      sum += wordToNumber(word);
    }
    return sum === wordToNumber(result);
  }

  function backtrack(index) {
    if (index === uniqueLetters.length) {
      return isValid();
    }

    const letter = uniqueLetters[index];
    for (let digit = 0; digit <= 9; digit++) {
      if (usedDigits.has(digit)) continue;
      if (digit === 0 && leadingLetters.has(letter)) continue;

      assignment[letter] = digit;
      usedDigits.add(digit);

      if (backtrack(index + 1)) return true;

      usedDigits.delete(digit);
    }

    return false;
  }

  if (backtrack(0)) {
    return assignment;
  }

  throw new Error('No solution');
};
```

This should work. Let me test with SEND + MORE = MONEY.

The unique letters are S, E, N, D, M, O, R, Y (8 letters).
Leading letters: S, M (both are first letters of multi-digit words).

The solution should be S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2.

Let me trace through: the backtracking would find this solution.

The performance: with 8 letters, there are 10*9*8*...*3 = 10!/(10-8)! = 10!/2! = 1814400 permutations. That's fine.

For puzzles with more letters, it could be slower, but for typical alphametics puzzles this should be okay.

Let me think about whether there's a better approach with early pruning. We could add pruning, but the backtracking approach should be sufficient for most cases.

Actually, let me add a small optimization: check the sum incrementally. But that's complex. Let me keep it simple but efficient enough.

Actually, one common optimization is to process from the rightmost column. But the simple approach should work for the test cases.

Let me consider the return value format. The function should return an object mapping letters to digits. My implementation returns `assignment` which is exactly that.

Let me double check the edge cases:
- Words with single letters can be zero (e.g., a single letter that's not a leading digit).
- Actually, wait: a single letter word like "A" - can it be zero? The rule says "the leading digit of a multi-digit number must not be zero." So a single-digit number can be zero. My code handles this correctly since I only add to leadingLetters if word.length > 1.

Let me also consider: what if the puzzle has no solution? I throw an error. That seems reasonable.

Let me finalize the code.

Actually, I want to make the backtracking a bit more efficient by using an array-based approach or by adding column-based validation. But let me keep it readable and correct.

Let me think about performance more. The worst case is when there are many unique letters. If there are 10 unique letters, then it's 10! = 3,628,800 permutations, which is fine. If more than 10 letters, there's no solution since there are only 10 digits. So the maximum is 10 letters.

Actually, with 10 unique letters, 10! = 3.6M iterations, each doing a quick check. That's fine.

Let me also think about whether I should add early termination based on column sums. For robustness, let me add a simple optimization: instead of checking the full sum at the end, I could check column by column. But this complicates the backtracking order. Let me keep it simple.

Actually, let me reconsider. The simple approach might be too slow for some test cases if they have many addends. Let me add a reasonable optimization.

One approach: precompute nothing, just do the straightforward permutation check. For the standard cases, this is fine.

Let me just go with the clean backtracking solution. It's correct and reasonably efficient.

Let me write the final version:

```javascript
export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) {
    throw new Error('Invalid puzzle');
  }

  const addends = words.slice(0, -1);
  const result = words[words.length - 1];
  const allWords = [...addends, result];

  // Collect all unique letters
  const letters = new Set();
  for (const word of allWords) {
    for (const char of word) {
      letters.add(char);
    }
  }
  const uniqueLetters = [...letters];

  // Leading letters of multi-digit numbers cannot be zero
  const leadingLetters = new Set();
  for (const word of allWords) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  const assignment = {};
  const usedDigits = new Set();

  const wordToNumber = (word) => {
    let num = 0;
    for (const char of word) {
      num = num * 10 + assignment[char];
    }
    return num;
  };

  const isValid = () => {
    let sum = 0;
    for (const word of addends) {
      sum += wordToNumber(word);
    }
    return sum === wordToNumber(result);
  };

  const backtrack = (index) => {
    if (index === uniqueLetters.length) {
      return isValid();
    }

    const letter = uniqueLetters[index];
    for (let digit = 0; digit <= 9; digit++) {
      if (usedDigits.has(digit)) continue;
      if (digit === 0 && leadingLetters.has(letter)) continue;

      assignment[letter] = digit;
      usedDigits.add(digit);

      if (backtrack(index + 1)) return true;

      usedDigits.delete(digit);
    }

    return false;
  };

  if (backtrack(0)) {
    return assignment;
  }

  throw new Error('No solution');
};
```

This looks good. Let me verify the output format once more. The expected output for SEND + MORE = MONEY is:

```
{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }
```

My code returns exactly this.

Let me finalize.