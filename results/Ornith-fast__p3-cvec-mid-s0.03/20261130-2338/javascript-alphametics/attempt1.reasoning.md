Let me solve this alphametics puzzle. I need to write a solution in JavaScript.

The `solve` function should take a string like `"SEND + MORE = MONEY"` and return an object mapping each letter to its digit.

Let me think about the approach:

1. Parse the input to extract the words (addends and result).
2. Identify all unique letters.
3. Identify leading letters (which cannot be zero).
4. Try permutations of digits for the letters.
5. Check if the sum is valid.

Let me write this.

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle
  const parts = puzzle.split(/\s*\+\s*|\s*=\s*/);
  const words = parts.map(p => p.trim()).filter(p => p.length > 0);
  
  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const char of word) {
      if (/[A-Z]/.test(char)) {
        letters.add(char);
      }
    }
  }
  
  const letterArray = Array.from(letters);
  
  // Leading letters cannot be zero
  const leadingLetters = new Set(words.map(w => w[0]));
  
  // Generate all permutations
  const digits = '0123456789';
  const n = letterArray.length;
  
  // We'll use recursion to try assignments
  const assignment = {};
  const used = new Set();
  
  function isValid(assignment) {
    const nums = words.map(word => {
      let num = 0;
      for (const char of word) {
        num = num * 10 + assignment[char];
      }
      return num;
    });
    
    const sum = nums.slice(0, nums.length - 1).reduce((a, b) => a + b, 0);
    return sum === nums[nums.length - 1];
  }
  
  function permute(index) {
    if (index === n) {
      if (isValid(assignment)) {
        return { ...assignment };
      }
      return null;
    }
    
    const letter = letterArray[index];
    for (let d = 0; d <= 9; d++) {
      if (used.has(d)) continue;
      if (d === 0 && leadingLetters.has(letter)) continue;
      
      assignment[letter] = d;
      used.add(d);
      
      const result = permute(index + 1);
      if (result) return result;
      
      used.delete(d);
      delete assignment[letter];
    }
    
    return null;
  }
  
  const result = permute(0);
  if (!result) {
    throw new Error('No solution exists');
  }
  return result;
};
```

Wait, I need to consider efficiency. The brute force approach with permutations can be slow for puzzles with many letters. Let me optimize a bit.

Actually, a common optimization is to compute the coefficient of each letter. For example, in SEND + MORE = MONEY:
- S: 1000 - 10000 = -9000
- E: 100 + 1 - 100 = 1
- N: 10 - 10 = 0
- D: 1
- M: 10000 - 1000 = 9000
- O: 100 - 100 = 0
- R: 10
- Y: -1

Then the equation becomes: sum(coefficient[letter] * digit[letter]) = 0.

This is more efficient because we can prune early.

Let me implement this optimized version.

Actually, let me think about the coefficient approach more carefully.

For an equation like A + B = C, we move everything to one side:
A + B - C = 0

Each letter gets a coefficient based on its position in each word (positive for addends, negative for result).

Let me implement this.

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle
  const parts = puzzle.split(/\s*\+\s*|\s*=\s*/);
  const words = parts.map(p => p.trim()).filter(p => p.length > 0);
  
  // Compute coefficients
  const coefficients = {};
  const leadingLetters = new Set();
  
  for (let i = 0; i < words.length; i++) {
    const word = words[i];
    if (word.length > 1) leadingLetters.add(word[0]);
    const sign = i < words.length - 1 ? 1 : -1;
    for (let j = 0; j < word.length; j++) {
      const char = word[j];
      const place = Math.pow(10, word.length - 1 - j);
      coefficients[char] = (coefficients[char] || 0) + sign * place;
    }
  }
  
  const letters = Object.keys(coefficients);
  const n = letters.length;
  
  const assignment = {};
  const used = new Array(10).fill(false);
  
  function permute(index) {
    if (index === n) {
      let total = 0;
      for (const letter of letters) {
        total += coefficients[letter] * assignment[letter];
      }
      return total === 0 ? { ...assignment } : null;
    }
    
    const letter = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leadingLetters.has(letter)) continue;
      
      assignment[letter] = d;
      used[d] = true;
      
      const result = permute(index + 1);
      if (result) return result;
      
      used[d] = false;
      delete assignment[letter];
    }
    
    return null;
  }
  
  const result = permute(0);
  if (!result) {
    throw new Error('No solution exists');
  }
  return result;
};
```

This is a solid solution. Let me test it mentally with SEND + MORE = MONEY.

Actually, the coefficient approach is efficient. Let me also consider the ordering of letters to improve pruning, but that might be overkill. Let me keep it simple but efficient.

Actually, one improvement: order letters by absolute coefficient value descending, so that larger coefficients are assigned first, allowing for better pruning. But without pruning in the recursive function, it won't help much. Let me add a check that computes partial sums... Actually, that's complex. Let me keep the simple version but order by coefficient magnitude.

Let me finalize. I'll add letter ordering by absolute coefficient for slightly better performance.

Actually, let me keep it clean and correct. The simple permutation approach works.

Let me write the final version.

I'll order letters by absolute coefficient descending for better performance.

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split(/\s*\+\s*|\s*=\s*/);
  const words = parts.map(p => p.trim()).filter(p => p.length > 0);
  
  const coefficients = {};
  const leadingLetters = new Set();
  
  for (let i = 0; i < words.length; i++) {
    const word = words[i];
    if (word.length > 1) leadingLetters.add(word[0]);
    const sign = i < words.length - 1 ? 1 : -1;
    for (let j = 0; j < word.length; j++) {
      const char = word[j];
      const place = Math.pow(10, word.length - 1 - j);
      coefficients[char] = (coefficients[char] || 0) + sign * place;
    }
  }
  
  const letters = Object.keys(coefficients).sort(
    (a, b) => Math.abs(coefficients[b]) - Math.abs(coefficients[a])
  );
  const n = letters.length;
  
  const assignment = {};
  const used = new Array(10).fill(false);
  
  function permute(index) {
    if (index === n) {
      let total = 0;
      for (const letter of letters) {
        total += coefficients[letter] * assignment[letter];
      }
      return total === 0 ? { ...assignment } : null;
    }
    
    const letter = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leadingLetters.has(letter)) continue;
      
      assignment[letter] = d;
      used[d] = true;
      
      const result = permute(index + 1);
      if (result) return result;
      
      used[d] = false;
      delete assignment[letter];
    }
    
    return null;
  }
  
  const result = permute(0);
  if (!result) {
    throw new Error('No solution exists');
  }
  return result;
};
```

This looks good. Let me verify the output format matches the expected `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }`.

The function returns an object mapping letters to digits. 

Let me finalize.