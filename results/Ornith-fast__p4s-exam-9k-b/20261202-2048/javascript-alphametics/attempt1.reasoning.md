Let me solve this Alphametics puzzle. I need to implement the `solve` function that finds the correct solution.

The function should take a string like "SEND + MORE = MONEY" and return an object mapping each letter to its digit.

Let me think about the algorithm:
1. Parse the input to get the words and the result.
2. Extract all unique letters.
3. Try all permutations of digits for the letters.
4. Check if the sum is valid and no leading zeros.

Let me write the implementation.

The function signature: `solve(input)`. It should return an object like `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }`.

Let me implement it:

```javascript
export const solve = (input) => {
  const match = input.match(/^(\S+)\s*\+\s*(\S+)\s*=\s*(\S+)$/);
  if (!match) {
    throw new Error('Invalid input');
  }
  const [_, word1, word2, result] = match;
  
  const words = [word1, word2, result];
  const letters = new Set();
  for (const word of words) {
    for (const char of word) {
      letters.add(char);
    }
  }
  
  const letterArray = Array.from(letters);
  
  // Leading letters cannot be zero
  const leadingLetters = new Set();
  for (const word of words) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }
  
  const digits = '0123456789'.split('').map(Number);
  
  // Generate all permutations
  const used = new Array(10).fill(false);
  const assignment = {};
  
  function isValid(assignment) {
    const nums = words.map(word => {
      let num = 0;
      for (const char of word) {
        num = num * 10 + assignment[char];
      }
      return num;
    });
    return nums[0] + nums[1] === nums[2];
  }
  
  function backtrack(index) {
    if (index === letterArray.length) {
      if (isValid(assignment)) {
        return { ...assignment };
      }
      return null;
    }
    
    const letter = letterArray[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leadingLetters.has(letter)) continue;
      used[d] = true;
      assignment[letter] = d;
      
      const result = backtrack(index + 1);
      if (result) return result;
      
      used[d] = false;
      delete assignment[letter];
    }
    return null;
  }
  
  const result = backtrack(0);
  if (!result) {
    throw new Error('No solution');
  }
  return result;
};
```

This should work. Let me verify with SEND + MORE = MONEY.

Actually, let me reconsider the leading zero logic. The problem says "the leading digit of a multi-digit number must not be zero." So if a word has length > 1, its first letter cannot be zero. Single digit words could be zero? Well, in practice all words in these puzzles are multi-digit, but let me handle it correctly.

Actually, wait - even single digit could be considered. Let me just apply the rule: leading digit of multi-digit number must not be zero. So if word.length > 1, word[0] cannot be 0.

Hmm, but what about a single letter word that could be 0? Let me keep the check as word.length > 1.

Let me refine the implementation and make it clean.

Let me also consider edge cases with the regex. The input could have varying whitespace. Let me use a more robust regex.

Actually, let me think about whether the function should handle the case where there's no solution. The typical exercism test expects it to throw an error when no solution exists.

Let me write the final version.

I'll make the parsing more robust:

```javascript
export const solve = (input) => {
  const parts = input.split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid input');
  }
  const left = parts[0].split('+');
  const right = parts[1].trim();
  
  const words = left.map(w => w.trim()).concat(right);
  ...
};
```

This is cleaner. Let me finalize.

Let me write the complete file.