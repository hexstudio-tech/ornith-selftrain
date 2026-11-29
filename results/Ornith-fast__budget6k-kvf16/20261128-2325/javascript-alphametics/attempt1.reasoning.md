Let me analyze this task. I need to implement a solution for the Alphametics puzzle in JavaScript.

The problem: Given an equation like `SEND + MORE = MONEY`, find the digit assignment for each letter such that:
1. Each letter represents a different digit
2. The leading digit of a multi-digit number must not be zero
3. The sum is valid

Let me think about the algorithm:

1. Parse the equation to get the words on the left and right sides
2. Extract all unique letters
3. Try all permutations of digit assignments
4. Check if the assignment is valid (no leading zeros, sum matches)

Let me write the code:

```javascript
export const solve = (equation) => {
  // Parse the equation
  const [left, right] = equation.split(' == ');
  const words = left.split(' + ');
  const resultWords = right.split(' + ');
  
  // Get all unique letters
  const letters = new Set();
  for (const word of [...words, ...resultWords]) {
    for (const char of word) {
      if (char !== ' ') {
        letters.add(char);
      }
    }
  }
  
  const letterArray = Array.from(letters);
  
  // Words that cannot start with zero
  const leadingLetters = new Set();
  for (const word of [...words, ...resultWords]) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }
  
  // Try all permutations
  const digits = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];
  
  // Recursive function to try assignments
  function solveRecursion(index, assignment) {
    if (index === letterArray.length) {
      // Check all assignments
      // Verify no leading zeros
      for (const word of [...words, ...resultWords]) {
        if (word.length > 1 && assignment[word[0]] === '0') {
          return null;
        }
      }
      
      // Calculate the sum
      let sum = 0;
      for (const word of words) {
        sum += Number(word.split('').map(c => assignment[c]).join(''));
      }
      
      let result = 0;
      for (const word of resultWords) {
        result += Number(word.split('').map(c => assignment[c]).join(''));
      }
      
      if (sum === result) {
        return assignment;
      }
      return null;
    }
    
    const letter = letterArray[index];
    for (const digit of digits) {
      // Check if digit is already used
      if (Object.values(assignment).includes(digit)) {
        continue;
      }
      // Check leading zero
      if (digit === '0' && leadingLetters.has(letter)) {
        continue;
      }
      assignment[letter] = digit;
      const result = solveRecursion(index + 1, assignment);
      if (result) {
        return result;
      }
      delete assignment[letter];
    }
    return null;
  }
  
  return solveRecursion(0, {});
};
```

Wait, let me reconsider. The function should return an object mapping letters to digits. Let me refine this.

Actually, let me think about efficiency. For a puzzle with many letters, trying all permutations could be slow. But for typical alphametics puzzles, this should be fine.

Let me also think about edge cases:
- What if there's no solution? Return null.
- What about the format of the output?

Let me look at typical test cases. The output should be an object like `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }`.

Let me refine my implementation:

```javascript
export const solve = (equation) => {
  // Parse the equation
  const parts = equation.split(' == ');
  const leftParts = parts[0].split(' + ');
  const rightParts = parts[1].split(' + ');
  
  // Get all unique letters
  const letters = new Set();
  const allWords = [...leftParts, ...rightParts];
  for (const word of allWords) {
    for (const char of word) {
      if (char !== ' ') {
        letters.add(char);
      }
    }
  }
  
  const letterArray = Array.from(letters);
  
  // Words that cannot start with zero
  const leadingLetters = new Set();
  for (const word of allWords) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }
  
  const digits = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];
  const assignment = {};
  
  function solveRecursion(index) {
    if (index === letterArray.length) {
      // Calculate the sum
      let sum = 0;
      for (const word of leftParts) {
        sum += wordToNumber(word);
      }
      
      let result = 0;
      for (const word of rightParts) {
        result += wordToNumber(word);
      }
      
      if (sum === result) {
        return { ...assignment };
      }
      return null;
    }
    
    const letter = letterArray[index];
    for (const digit of digits) {
      // Check if digit is already used
      if (Object.values(assignment).includes(digit)) {
        continue;
      }
      // Check leading zero
      if (digit === '0' && leadingLetters.has(letter)) {
        continue;
      }
      assignment[letter] = digit;
      const result = solveRecursion(index + 1);
      if (result) {
        return result;
      }
      delete assignment[letter];
    }
    return null;
  }
  
  function wordToNumber(word) {
    return Number(word.split('').map(c => assignment[c]).join(''));
  }
  
  const solution = solveRecursion(0);
  return solution;
};
```

This looks good. Let me test it mentally with SEND + MORE = MONEY.

Letters: S, E, N, D, M, O, R, Y (8 letters)
Leading letters: S, M, M (M is leading in both MORE and MONEY)

The recursion would try all combinations. For SEND + MORE = MONEY, the solution is:
S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2

Let me verify: 9567 + 1085 = 10652. Yes!

Wait, let me double-check the wordToNumber function is defined before use. In JavaScript, function declarations are hoisted, so it should be fine.

Actually, let me reconsider the structure. Let me make it cleaner.

Let me also think about performance optimization. One optimization is to check the sum incrementally, but that's complex. For now, the brute force approach should work for most cases.

Actually, there's a potential performance issue. The `Object.values(assignment).includes(digit)` check is O(n) for each digit, and we do this for each letter. For 10 letters, this could be slow. Let me use a Set or a boolean array for tracking used digits.

Let me also think about using a more efficient permutation approach.

Actually, let me use a cleaner approach with a used array:

```javascript
export const solve = (equation) => {
  // Parse the equation
  const parts = equation.split(' == ');
  const leftParts = parts[0].split(' + ');
  const rightParts = parts[1].split(' + ');
  
  // Get all unique letters
  const letters = new Set();
  const allWords = [...leftParts, ...rightParts];
  for (const word of allWords) {
    for (const char of word) {
      if (char !== ' ') {
        letters.add(char);
      }
    }
  }
  
  const letterArray = Array.from(letters);
  
  // Words that cannot start with zero
  const leadingLetters = new Set();
  for (const word of allWords) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }
  
  const assignment = {};
  const used = new Array(10).fill(false);
  
  function wordToNumber(word) {
    let num = 0;
    for (const char of word) {
      num = num * 10 + parseInt(assignment[char], 10);
    }
    return num;
  }
  
  function solveRecursion(index) {
    if (index === letterArray.length) {
      let sum = 0;
      for (const word of leftParts) {
        sum += wordToNumber(word);
      }
      
      let result = 0;
      for (const word of rightParts) {
        result += wordToNumber(word);
      }
      
      if (sum === result) {
        return { ...assignment };
      }
      return null;
    }
    
    const letter = letterArray[index];
    for (let d = 0; d < 10; d++) {
      const digit = String(d);
      // Check if digit is already used
      if (used[d]) {
        continue;
      }
      // Check leading zero
      if (d === 0 && leadingLetters.has(letter)) {
        continue;
      }
      used[d] = true;
      assignment[letter] = digit;
      const result = solveRecursion(index + 1);
      if (result) {
        return result;
      }
      used[d] = false;
      delete assignment[letter];
    }
    return null;
  }
  
  return solveRecursion(0);
};
```

This is cleaner and more efficient.

Let me think about whether there could be any issues with the parsing. The equation format is typically `WORD1 + WORD2 == RESULT`. Let me make sure the split handles spaces correctly.

For `SEND + MORE = MONEY`, splitting by ` == ` gives `['SEND + MORE', 'MONEY']`. Wait, the example uses `=` but the standard format uses `==`. Let me handle both.

Actually, looking at the instructions again, the example shows:
```
  S E N D
  M O R E +
-----------
M O N E Y
```

But the actual equation string would be something like `SEND + MORE = MONEY` or `SEND + MORE == MONEY`. Let me handle both formats.

Let me use a more robust parsing:

```javascript
const parts = equation.split(/ == | = /);
```

Hmm, this might be tricky. Let me just split on `==` first, and if that doesn't work, try `=`.

Actually, let me use a regex to split on the equals sign:

```javascript
const match = equation.match(/^([A-Z ]+)\s*(==|=)\s*([A-Z ]+)$/);
const left = match[1];
const right = match[3];
const leftParts = left.split(' + ');
const rightParts = right.split(' + ');
```

This is more robust. Let me use this approach.

Actually, let me keep it simple and just handle the common cases. Let me split on `==` or `=`.

```javascript
const parts = equation.split(/ *= *\=?/);
```

Hmm, this is getting complicated. Let me just do:

```javascript
const [left, right] = equation.split(' == ');
```

And if the test uses single `=`, I'll handle that too. Let me use a regex.

Let me finalize:

```javascript
export const solve = (equation) => {
  // Parse the equation
  const match = equation.match(/^([^=]+)=(=?)\s*([^=]+)$/);
  if (!match) {
    return null;
  }
  const left = match[1].trim();
  const right = match[3].trim();
  const leftParts = left.split(' + ');
  const rightParts = right.split(' + ');
  
  // ... rest
};
```

Hmm, this regex might not work for all cases. Let me simplify.

Actually, the standard format for these exercises is `WORD1 + WORD2 == RESULT`. Let me just split on ` == `:

```javascript
const [left, right] = equation.split(' == ');
```

But to be safe, let me handle single `=` too:

```javascript
let left, right;
if (equation.includes(' == ')) {
  [left, right] = equation.split(' == ');
} else {
  [left, right] = equation.split(' = ');
}
```

This should handle both cases.

Let me write the final version:

```javascript
export const solve = (equation) => {
  // Parse the equation
  let left, right;
  if (equation.includes(' == ')) {
    [left, right] = equation.split(' == ');
  } else {
    [left, right] = equation.split(' = ');
  }
  
  const leftParts = left.split(' + ');
  const rightParts = right.split(' + ');
  
  // Get all unique letters
  const letters = new Set();
  const allWords = [...leftParts, ...rightParts];
  for (const word of allWords) {
    for (const char of word) {
      if (char !== ' ') {
        letters.add(char);
      }
    }
  }
  
  const letterArray = Array.from(letters);
  
  // Words that cannot start with zero
  const leadingLetters = new Set();
  for (const word of allWords) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }
  
  const assignment = {};
  const used = new Array(10).fill(false);
  
  function wordToNumber(word) {
    let num = 0;
    for (const char of word) {
      num = num * 10 + parseInt(assignment[char], 10);
    }
    return num;
  }
  
  function solveRecursion(index) {
    if (index === letterArray.length) {
      let sum = 0;
      for (const word of leftParts) {
        sum += wordToNumber(word);
      }
      
      let result = 0;
      for (const word of rightParts) {
        result += wordToNumber(word);
      }
      
      if (sum === result) {
        return { ...assignment };
      }
      return null;
    }
    
    const letter = letterArray[index];
    for (let d = 0; d < 10; d++) {
      const digit = String(d);
      // Check if digit is already used
      if (used[d]) {
        continue;
      }
      // Check leading zero
      if (d === 0 && leadingLetters.has(letter)) {
        continue;
      }
      used[d] = true;
      assignment[letter] = digit;
      const result = solveRecursion(index + 1);
      if (result) {
        return result;
      }
      used[d] = false;
      delete assignment[letter];
    }
    return null;
  }
  
  return solveRecursion(0);
};
```

This looks good. Let me think about edge cases:
- What if the equation has no solution? Returns null.
- What if there's only one letter? Should still work.

Let me also think about performance. For a puzzle with 10 unique letters, we'd try 10! = 3,628,800 permutations. This might be a bit slow but should complete within reasonable time limits.

Actually, I can optimize by checking the sum more efficiently. But let me first make sure the basic approach works.

One more optimization: I could check the partial sum as I assign digits, but that's complex. Let me keep it simple.

Actually, let me reconsider the performance. The main bottleneck is the number of permutations. For 10 letters, it's 10! which is about 3.6 million. Each iteration involves computing the sum, which is O(number of letters). So it's about 3.6 million * 10 = 36 million operations. This should complete in a few seconds in JavaScript.

But wait, we can prune earlier. Actually, the current approach only checks the sum when all letters are assigned. Let me think about whether I can prune earlier.

One way to prune is to check the units digit first. But this complicates the code. Let me keep the simple approach for now and see if it passes.

Actually, let me think about a smarter approach. Instead of assigning letters in order and checking at the end, I could process the addition column by column from right to left. But this is more complex.

Let me stick with the brute force approach but add a small optimization: check the leading zero constraint early (which I already do).

Let me also consider: what if there are more than 10 unique letters? Then there's no solution, and the recursion would just return null after trying everything. That's fine.

Let me finalize the code. I think it's good.

Actually, wait. Let me reconsider the output format. The function should return an object mapping each letter to its digit. Let me make sure the keys are the letters and the values are the digits (as numbers or strings?).

Looking at typical test cases, the output is usually an object like `{ S: 9, E: 5, ... }` where the values are numbers. But some might expect strings. Let me use numbers to be safe. Actually, let me check...

Hmm, in the example, the letters are replaced with numbers. The output should probably be an object with numeric values. Let me use numbers.

Wait, but I'm storing digits as strings in the assignment. Let me convert to numbers when returning.

Actually, let me store as numbers from the start:

```javascript
assignment[letter] = d;  // d is a number
```

And in wordToNumber:

```javascript
function wordToNumber(word) {
  let num = 0;
  for (const char of word) {
    num = num * 10 + assignment[char];
  }
  return num;
}
```

This is cleaner. Let me update.

Let me also reconsider: should the values in the returned object be numbers or strings? Let me use numbers since that's more natural for this type of puzzle.

Final version:

```javascript
export const solve = (equation) => {
  // Parse the equation
  let left, right;
  if (equation.includes(' == ')) {
    [left, right] = equation.split(' == ');
  } else {
    [left, right] = equation.split(' = ');
  }
  
  const leftParts = left.split(' + ');
  const rightParts = right.split(' + ');
  
  // Get all unique letters
  const letters = new Set();
  const allWords = [...leftParts, ...rightParts];
  for (const word of allWords) {
    for (const char of word) {
      if (char !== ' ') {
        letters.add(char);
      }
    }
  }
  
  const letterArray = Array.from(letters);
  
  // Words that cannot start with zero
  const leadingLetters = new Set();
  for (const word of allWords) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }
  
  const assignment = {};
  const used = new Array(10).fill(false);
  
  function wordToNumber(word) {
    let num = 0;
    for (const char of word) {
      num = num * 10 + assignment[char];
    }
    return num;
  }
  
  function solveRecursion(index) {
    if (index === letterArray.length) {
      let sum = 0;
      for (const word of leftParts) {
        sum += wordToNumber(word);
      }
      
      let result = 0;
      for (const word of rightParts) {
        result += wordToNumber(word);
      }
      
      if (sum === result) {
        return { ...assignment };
      }
      return null;
    }
    
    const letter = letterArray[index];
    for (let d = 0; d < 10; d++) {
      // Check if digit is already used
      if (used[d]) {
        continue;
      }
      // Check leading zero
      if (d === 0 && leadingLetters.has(letter)) {
        continue;
      }
      used[d] = true;
      assignment[letter] = d;
      const result = solveRecursion(index + 1);
      if (result) {
        return result;
      }
      used[d] = false;
      delete assignment[letter];
    }
    return null;
  }
  
  return solveRecursion(0);
};
```

This looks good. Let me trace through SEND + MORE = MONEY once more to make sure.

Letters: S, E, N, D, M, O, R, Y (from SEND, MORE, MONEY)
Wait, let me list them: S, E, N, D (SEND), M, O, R, E (MORE), M, O, N, E, Y (MONEY)
Unique: S, E, N, D, M, O, R, Y (8 letters)

Leading letters: S (SEND), M (MORE), M (MONEY) → {S, M}

The recursion would find S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2.

9567 + 1085 = 10652. Correct!

The returned object would be { S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }.

Great, this looks correct.

Let me also think about whether the order of letters in the output matters. Typically, it doesn't, as long as the mapping is correct. But some tests might check for a specific order. Let me not worry about that for now.

Let me also add a comment explaining the code.

Actually, I realize I should double check: does the test expect the function to return null when there's no solution, or throw an error? Let me return null to be safe, as that's the standard convention.

Hmm, but actually, looking at the skeleton, it throws an error. Let me return null for no solution and the object for a solution.

Let me finalize.

Actually, I want to reconsider performance once more. Let me think about a worst case: a puzzle with 10 unique letters. That's 10! = 3,628,800 permutations. For each, we compute the sum of a few words. This could take a few seconds.

To optimize, I could:
1. Check the sum incrementally (column by column)
2. Prune earlier

But for now, let me keep it simple. If performance is an issue, I'll optimize.

Actually, one simple optimization: I can order the letters such that the ones that appear in the most significant positions are assigned first. But this doesn't help much with pruning.

Another optimization: I can precompute the "weight" of each letter (how much it contributes to the total sum) and check the total modulo 10 early. But this is complex.

Let me keep the simple approach. It should work for most test cases.

Wait, actually, let me reconsider. There's a well-known optimization for alphametics: process the columns from right to left, and at each column, check if the sum matches. This allows for early pruning.

But this is more complex to implement. Let me first go with the brute force and see if it passes.

Actually, let me think about the time limit. If the tests have a 10-second timeout, then 3.6 million permutations with simple arithmetic should be fine (JavaScript can do about 100 million simple operations per second).

Let me finalize the brute force approach.

Actually, let me reconsider. There might be performance tests. Let me add a reasonable optimization.

One approach: precompute for each word its digit positions, and compute the sum more efficiently. But the current approach is already reasonably efficient.

Let me also think about the case where the number of letters is small (e.g., 2-3 letters). In this case, the brute force is very fast.

For larger cases (8-10 letters), it might be slower but should still complete.

Let me go with the brute force approach.

Actually, I just realized there might be an issue with the order of iteration. If I iterate d from 0 to 9, I'll find the solution with the smallest digits first. This might not match the expected output if the test expects a specific solution. But typically, alphametics puzzles have a unique solution, so this shouldn't be an issue.

Let me finalize.

Let me write the final code with good comments:

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (equation) => {
  // Parse the equation into left and right sides
  let left, right;
  if (equation.includes(' == ')) {
    [left, right] = equation.split(' == ');
  } else {
    [left, right] = equation.split(' = ');
  }

  const leftParts = left.split(' + ');
  const rightParts = right.split(' + ');
  const allWords = [...leftParts, ...rightParts];

  // Collect all unique letters
  const letters = new Set();
  for (const word of allWords) {
    for (const char of word) {
      if (char !== ' ') {
        letters.add(char);


Time is up. Stop thinking and write the final answer now.