Let me solve this Alphametics puzzle. I need to implement a `solve` function that takes an alphametics expression and returns the solution as an object mapping letters to digits.

Let me think about the algorithm:

1. Parse the expression to extract the words and the result.
2. Identify all unique letters.
3. Identify leading letters (cannot be zero).
4. Try all permutations of digit assignments.
5. Check if the assignment is valid.

Let me write the code.

The function should take a string like `"SEND + MORE = MONEY"` and return an object like `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }`.

Let me implement this:

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle
  const parts = puzzle.split(/\s*\+\s*|\s*=\s*/);
  const words = parts.slice(0, -1);
  const result = parts[parts.length - 1];
  
  // Collect all letters
  const letters = [...new Set(puzzle.replace(/[^a-zA-Z]/g, ''))];
  
  // Collect leading letters
  const leading = new Set(words.map(w => w[0]).concat(result[0]));
  
  // Get digits
  const digits = '0123456789';
  
  // Try permutations
  let assignment = {};
  const used = new Set();
  
  function isValid(assignment) {
    const sum = words.reduce((acc, w) => acc + evaluate(w, assignment), 0);
    return sum === evaluate(result, assignment);
  }
  
  function evaluate(word, assignment) {
    let num = 0;
    for (const ch of word) {
      num = num * 10 + assignment[ch];
    }
    return num;
  }
  
  // Backtracking
  function backtrack(index, assignment) {
    if (index === letters.length) {
      if (isValid(assignment)) {
        return { ...assignment };
      }
      return null;
    }
    
    const letter = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (used.has(d)) continue;
      if (d === 0 && leading.has(letter)) continue;
      
      used.add(d);
      assignment[letter] = d;
      
      const result = backtrack(index + 1, assignment);
      if (result) return result;
      
      used.delete(d);
      delete assignment[letter];
    }
    
    return null;
  }
  
  const solution = backtrack(0, {});
  
  if (!solution) {
    throw new Error('No solution');
  }
  
  return solution;
};
```

Let me verify with SEND + MORE = MONEY:
- Letters: S, E, N, D, M, O, R, Y (8 unique letters)
- Leading: S, M, M
- Expected: S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2

The algorithm should find this.

Let me refine the code and make sure it's clean.

Actually, I should double-check the parsing. The expression is like `"SEND + MORE = MONEY"`. Splitting by `+` or `=`:
- `puzzle.split(/\s*\+\s*|\s*=\s*/)` → `['SEND', 'MORE', 'MONEY']`

Good.

Let me also handle edge cases and make sure the code is robust.

One concern: performance. For 8-10 letters, permutations could be up to 10! = 3,628,800 which is manageable. For more letters, it might be slow, but typically these puzzles have fewer than 10 unique letters.

Let me finalize.