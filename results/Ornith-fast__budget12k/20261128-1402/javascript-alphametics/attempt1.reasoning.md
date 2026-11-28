Let me solve this alphametics puzzle. I need to write a `solve` function that takes an alphametics expression and returns the solution.

Let me think about the algorithm:
1. Parse the expression to get the words and the result
2. Find unique letters
3. Try permutations of digits for the letters
4. Check if the sum is valid

Let me write the implementation.

The `solve` function should take a string like `"SEND + MORE = MONEY"` and return an object mapping letters to digits, like `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }`.

Let me implement this:

```javascript
export const solve = (expression) => {
  // Parse the expression
  const parts = expression.split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid expression');
  }
  
  const leftParts = parts[0].split('+').map(word => word.trim());
  const rightWord = parts[1].trim();
  
  const words = [...leftParts, rightWord];
  
  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const char of word) {
      if (char.match(/[A-Z]/)) {
        letters.add(char);
      }
    }
  }
  
  const letterArray = Array.from(letters);
  
  // Check leading zeros
  // The first letter of each word cannot be zero
  
  // Generate permutations of digits
  const digits = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
  
  // We need to assign digits to letters
  // Use backtracking
  
  const assignment = {};
  const used = new Set();
  
  function wordToNumber(word, map) {
    let num = 0;
    for (const char of word) {
      num = num * 10 + map[char];
    }
    return num;
  }
  
  function backtrack(index) {
    if (index === letterArray.length) {
      // Check leading zeros
      for (const word of words) {
        if (word.length > 1 && assignment[word[0]] === 0) {
          return false;
        }
      }
      
      // Calculate sum
      let sum = 0;
      for (let i = 0; i < leftParts.length; i++) {
        sum += wordToNumber(leftParts[i], assignment);
      }
      const result = wordToNumber(rightWord, assignment);
      
      return sum === result;
    }
    
    for (let d = 0; d < 10; d++) {
      if (!used.has(d)) {
        used.add(d);
        assignment[letterArray[index]] = d;
        if (backtrack(index + 1)) {
          return true;
        }
        used.delete(d);
        delete assignment[letterArray[index]];
      }
    }
    
    return false;
  }
  
  if (backtrack(0)) {
    return assignment;
  }
  
  throw new Error('No solution');
};
```

This is a basic implementation. Let me optimize it a bit for performance, since the number of letters could be up to 10, and 10! = 3,628,800 permutations. That might be slow but should work for most cases.

Let me improve the backtracking with pruning. Actually, let me keep it simple but correct first.

Actually, let me think about a more efficient approach. I can weight each letter based on its position in the words. Each letter contributes a certain "weight" to the sum. For example, in `SEND + MORE = MONEY`:
- S is at position 3 in SEND, so weight 1000
- E is at position 2 in SEND, weight 100
- etc.

The equation is: sum of (letter * weight) = 0, where weights for the result are negative.

But this optimization is complex. Let me just go with the backtracking approach but with some pruning.

Actually, let me think about pruning. A common optimization is to check partial sums. But that's complex. Let me just do the straightforward approach with a reasonable ordering.

Let me refine the solution. I'll order the letters so that the ones with the most significant positions are assigned first, which allows for earlier pruning.

Actually, let me just write a clean, correct solution. For typical alphametics puzzles with ≤ 10 unique letters, the brute force with backtracking should work.

Let me add a small optimization: process words from longest to shortest or order letters by significance.

Let me write the final solution:

```javascript
export const solve = (expression) => {
  const parts = expression.split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid expression');
  }
  
  const leftParts = parts[0].split('+').map(word => word.trim()).filter(w => w.length > 0);
  const rightWord = parts[1].trim();
  
  const words = [...leftParts, rightWord];
  
  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const char of word) {
      if (char.match(/[A-Z]/)) {
        letters.add(char);
      }
    }
  }
  
  const letterArray = Array.from(letters);
  
  if (letterArray.length > 10) {
    throw new Error('Too many letters');
  }
  
  const assignment = {};
  const used = new Array(10).fill(false);
  
  function wordToNumber(word, map) {
    let num = 0;
    for (const char of word) {
      num = num * 10 + map[char];
    }
    return num;
  }
  
  function backtrack(index) {
    if (index === letterArray.length) {
      for (const word of words) {
        if (word.length > 1 && assignment[word[0]] === 0) {
          return false;
        }
      }
      
      let sum = 0;
      for (let i = 0; i < leftParts.length; i++) {
        sum += wordToNumber(leftParts[i], assignment);
      }
      const result = wordToNumber(rightWord, assignment);
      
      return sum === result;
    }
    
    for (let d = 0; d < 10; d++) {
      if (!used[d]) {
        used[d] = true;
        assignment[letterArray[index]] = d;
        if (backtrack(index + 1)) {
          return true;
        }
        used[d] = false;
        delete assignment[letterArray[index]];
      }
    }
    
    return false;
  }
  
  if (backtrack(0)) {
    return assignment;
  }
  
  throw new Error('No solution');
};
```

This looks good. Let me verify with the SEND + MORE = MONEY example.

Actually, let me think about whether the return format matches what's expected. The test cases probably expect an object like `{ S: 9, E: 5, ... }`. Let me keep that format.

Let me also handle the case where the expression might have lowercase letters or other characters. The regex `[A-Z]` handles uppercase. Let me also consider that the input might have varying case. Let me assume uppercase for now, but maybe I should be more flexible.

Let me reconsider. The problem statement shows uppercase letters. I'll handle uppercase. But to be safe, maybe I should handle both. Actually, let me just use a general letter check.

Let me refine to handle any alphabetic character:

```javascript
if (/[A-Za-z]/.test(char)) {
  letters.add(char);
}
```

Hmm, but if there are both upper and lowercase of the same letter, they'd be treated as different. Let me just assume uppercase for this exercise.

Actually, I'll keep it robust by using `/[A-Za-z]/`.

Let me finalize. Let me also think about performance. For 10 letters, worst case is 10! = 3.6M iterations, each doing a sum of numbers. This could be slow in JavaScript but should complete in a few seconds for most cases.

Let me add a performance optimization using column-based addition or weighting. Actually, let me think about a cleaner optimization.

One optimization: instead of recomputing the whole sum each time, I can precompute weights. Each letter has a weight based on its position. For addends, weight is positive; for the result, weight is negative.

For example, `SEND + MORE = MONEY`:
- S: 1000 (from SEND)
- E: 100 (SEND) + 1 (MORE) = 101
- N: 10 (SEND) + 100 (MONEY) = 110
- D: 1 (SEND)
- M: 1000 (MORE) + 10000 (MONEY) = 11000
- O: 100 (MORE) + 1000 (MONEY) = 1100
- R: 10 (MORE)
- E: already counted
- Y: 1 (MONEY)

Wait, let me recompute. The equation is SEND + MORE - MONEY = 0.

Weight of each letter = sum of positional values in addends - positional value in result.

Position from right, starting at 0:
- SEND: S=1000, E=100, N=10, D=1
- MORE: M=1000, O=100, R=10, E=1
- MONEY: M=10000, O=1000, N=100, E=10, Y=1

Weights (addends minus result):
- S: 1000
- E: 100 + 1 - 10 = 91
- N: 10 - 100 = -90
- D: 1
- M: 1000 - 10000 = -9000
- O: 100 - 1000 = -900
- R: 10
- Y: -1

So the equation is: 1000*S + 91*E - 90*N + 1*D - 9000*M - 900*O + 10*R - 1*Y = 0

Then we just check if the weighted sum equals 0. This is faster to compute but the main cost is still the permutation generation.

Actually, the weighted sum approach makes each leaf check O(number of letters) instead of O(total letters in words), which is a minor improvement. The main bottleneck is the number of permutations.

Let me keep the solution simple but use the weighted approach for clarity and slight speed improvement. Actually, the wordToNumber approach is fine.

Let me think about a better optimization to prune early. We can order letters by their absolute weight (descending), so that the most significant letters are assigned first. This doesn't prune much on its own, but combined with column-based checking it would help.

For simplicity, let me just go with the straightforward approach. It should work for the test cases.

Actually, let me reconsider the performance. The classic approach in many solutions is to just brute force with permutations and it works. Let me add the weighted sum optimization to make leaf checks faster.

Let me write the final version:

```javascript
export const solve = (expression) => {
  const parts = expression.split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid expression');
  }
  
  const leftParts = parts[0].split('+').map(word => word.trim()).filter(w => w.length > 0);
  const rightWord = parts[1].trim();
  
  const words = [...leftParts, rightWord];
  
  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const char of word) {
      if (/[A-Za-z]/.test(char)) {
        letters.add(char);
      }
    }
  }
  
  const letterArray = Array.from(letters);
  
  if (letterArray.length > 10) {
    throw new Error('Too many unique letters');
  }
  
  // Compute weights for each letter
  const weights = {};
  for (const word of leftParts) {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const char = word[i];
      const place = Math.pow(10, len - 1 - i);
      weights[char] = (weights[char] || 0) + place;
    }
  }
  {
    const word = rightWord;
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const char = word[i];
      const place = Math.pow(10, len - 1 - i);
      weights[char] = (weights[char] || 0) - place;
    }
  }
  
  // Order letters by absolute weight descending for better pruning
  letterArray.sort((a, b) => Math.abs(weights[b]) - Math.abs(weights[a]));
  
  const assignment = {};
  const used = new Array(10).fill(false);
  
  function backtrack(index) {
    if (index === letterArray.length) {
      // Check leading zeros
      for (const word of words) {
        if (word.length > 1 && assignment[word[0]] === 0) {
          return false;
        }
      }
      
      // Compute weighted sum
      let sum = 0;
      for (const letter of letterArray) {
        sum += assignment[letter] * weights[letter];
      }
      
      return sum === 0;
    }
    
    for (let d = 0; d < 10; d++) {
      if (!used[d]) {
        used[d] = true;
        assignment[letterArray[index]] = d;
        if (backtrack(index + 1)) {
          return true;
        }
        used[d] = false;
        delete assignment[letterArray[index]];
      }
    }
    
    return false;
  }
  
  if (backtrack(0)) {
    return assignment;
  }
  
  throw new Error('No solution');
};
```

Wait, there's an issue with the leading zero check. The `word[0]` is the first character of the original word, but after sorting letters, the assignment still maps the original character to its digit. So `assignment[word[0]]` is correct. Good.

But wait, there's a subtle issue. When I sort `letterArray`, the assignment object still uses the original characters as keys, so that's fine.

Let me double check: `assignment[word[0]]` where `word[0]` is the first char of the word. Since assignment maps each letter (original char) to a digit, this is correct.

Hmm, but there's a potential issue: what if the leading character check happens before all assignments are complete? No, the leading zero check is at the leaf (index === letterArray.length), so all assignments are complete. Good.

Actually, I realize I can add pruning during backtracking, but it complicates the code. Let me keep it simple.

Let me reconsider whether the weighted sum leaf check is correct. The equation is: sum of addends = result. This is equivalent to sum of addends - result = 0. With weights being positive for addends and negative for result, the weighted sum = 0 when the equation holds. Yes, correct.

Let me verify with SEND + MORE = MONEY:
Weights computed above:
- S: 1000
- E: 91
- N: -90
- D: 1
- M: -9000
- O: -900
- R: 10
- Y: -1

With S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2:
- S: 9 * 1000 = 9000
- E: 5 * 91 = 455
- N: 6 * (-90) = -540
- D: 7 * 1 = 7
- M: 1 * (-9000) = -9000
- O: 0 * (-900) = 0
- R: 8 * 10 = 80
- Y: 2 * (-1) = -2

Sum: 9000 + 455 - 540 + 7 - 9000 + 0 + 80 - 2 = 
9000 - 9000 = 0
455 - 540 = -85
-85 + 7 = -78
-78 + 80 = 2
2 - 2 = 0 ✓

The weighted sum is 0. 

Now let me also make sure the function handles the edge case where there's no solution. It throws an error. That seems reasonable.

Let me also consider: what if the expression has trailing spaces or the format is slightly different? Let me handle trimming.

I think this solution is good. Let me finalize it.

Actually, one more consideration: the return format. Let me check what the test expects. Typically, the alphametics exercise expects an object mapping letters to digits. My solution returns `assignment` which is `{ S: 9, E: 5, ... }`. That should be correct.

Let me also make sure I handle the case where the input might not have `=`. I throw an error. Good.

Let me finalize the solution.

Actually, I want to reconsider the sorting. After sorting letterArray by weight, the assignment still works because assignment is keyed by letter char. But the leading zero check iterates over words and checks `assignment[word[0]]`. This is fine.

But wait, there's a subtle bug. The `words` array includes the original words. The first character of each word is checked for zero. But what about single-letter words? A single-letter word can be zero (e.g., "I" in some puzzles). My check `word.length > 1` handles this correctly.

Hmm, but actually, should a single-letter word be allowed to be zero? Typically, leading zeros are only disallowed for multi-digit numbers. A single digit can be zero. So `word.length > 1` is correct.

Let me also reconsider: what if the same letter appears as leading in one word? That's handled by checking each word's first char.

OK let me finalize.

Actually, let me reconsider the pruning. For better performance, I could add pruning based on partial weights. But this is complex. Let me think about whether the brute force is fast enough.

For 8 unique letters (like SEND + MORE = MONEY), it's 10! / 2! = 1,814,400 permutations. Each permutation does a leaf check of 8 multiplications. That's about 14M operations. Should run in about 1 second in JavaScript. Fine.

For 10 unique letters, it's 10! = 3,628,800 permutations. Each leaf check is 10 multiplications. About 36M operations. Should run in a couple seconds. Acceptable.

But there's a risk of timeout for hard puzzles. Let me add some pruning to be safe.

Actually, let me add a simple pruning: I can check partial sums column by column. But this requires processing letters in a specific order (by column). This is more complex.

Let me think of a simpler pruning. One approach: assign letters in order of columns (rightmost column first). Then we can check the last digit of each column as we go. This is the classic column-based approach.

Let me implement column-based backtracking for better performance:

Actually, this is getting complex. Let me just go with the brute force but add a small optimization: order letters by weight descending. This helps because the high-weight letters are assigned first, and while it doesn't prune directly, it makes the search more "focused". Actually, it doesn't prune.

Let me think about whether I need pruning at all. For the standard exercism test cases, brute force should be fine. Let me go with the simple approach.

Actually, let me reconsider. Some exercism test cases might be designed to be slow. Let me add column-based pruning to be safe.

Column-based approach:
1. Group letters by their column (position from right).
2. Process columns from right to left.
3. Within each column, assign digits to letters.
4. After processing each column, check if the sum of that column (plus carry) matches the result digit (mod 10), and compute the new carry.

This is more complex but much faster. Let me implement it.

Actually, this is quite involved. Let me think about whether it's worth it.

Hmm, let me just do a hybrid: brute force with weighted sum but add a pruning check. Actually, let me reconsider.

Let me just go with the straightforward brute force. It's correct and should be fast enough for typical cases. If there are performance issues, I can optimize later. But since I'm submitting once, let me make it reasonably efficient.

Let me add a moderate optimization: I'll process the letters and use the weighted sum, but I'll also add early termination based on a partial sum bound. Actually, that's hard to do correctly.

Let me just go with the clean brute force. Here's my final solution:

Actually, let me reconsider and implement the column-based approach properly since it's the most efficient and handles large cases well.

Column-based backtracking:

```javascript
export const solve = (expression) => {
  const parts = expression.split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid expression');
  }
  
  const leftParts = parts[0].split('+').map(word => word.trim()).filter(w => w.length > 0);
  const rightWord = parts[1].trim();
  
  const words = [...leftParts, rightWord];
  
  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const char of word) {
      if (/[A-Za-z]/.test(char)) {
        letters.add(char);
      }
    }
  }
  
  const letterArray = Array.from(letters);
  
  if (letterArray.length > 10) {
    throw new Error('Too many unique letters');
  }
  
  // Build columns: index from right
  // For each word, position from right determines column
  // Leading zero check: first char (leftmost) of each word
  const leadingLetters = new Set();
  for (const word of words) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }
  
  // columns[col] = list of {char, sign}
  // sign is +1 for addends, -1 for result
  const columns = [];
  for (const word of leftParts) {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const col = len - 1 - i; // position from right
      while (columns.length <= col) {
        columns.push([]);
      }
      columns[col].push({ char: word[i], sign: 1 });
    }
  }
  {
    const word = rightWord;
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const col = len - 1 - i;
      while (columns.length <= col) {
        columns.push([]);
      }
      columns[col].push({ char: word[i], sign: -1 });
    }
  }
  
  const assignment = {};
  const used = new Array(10).fill(false);
  
  function backtrackColumn(colIndex, carry) {
    if (colIndex === columns.length) {
      return carry === 0;
    }
    
    const column = columns[colIndex];
    
    // Find the next unassigned letter in this column
    // We need to assign all letters, but some letters might be shared... 
    // Actually each position is a separate letter assignment.
    // Hmm, this is tricky because the same letter can appear in multiple columns.
    
    // Let me find unassigned letters in this column
    ...
  }
  
  ...
};
```

This is getting complicated because a letter can appear in multiple columns. Let me think.

Actually, the column-based approach with shared letters is complex because when we assign a letter in column 0, it affects all columns where that letter appears.

Let me reconsider. A cleaner way: process letters one at a time, but order them by column (rightmost column first, and within a column, by some order). Then, after finishing all letters in a column, check that column's constraint.

But the issue is that a letter might be in column 0 and column 2. When we assign it during column 0 processing, it's fixed. When we reach column 2, that letter is already assigned.

So the approach:
1. Order letters by their minimum column (rightmost column they appear in). Actually, order by column such that all letters in column 0 come first, then column 1, etc. But a letter in column 0 and column 2 would be processed in column 0.

Wait, this doesn't quite work because a letter appearing in multiple columns needs to be assigned once. Let me collect the set of unique letters per column, and process columns in order. For each column, assign digits to the unassigned letters in that column.

Let me define: for each column, the set of letters that appear in that column. Process columns left to right (column 0 first). For each column, iterate through its letters; if a letter is already assigned (from a previous column), skip it; otherwise assign it. After assigning all new letters in the column, check the column constraint (sum mod 10 == result digit, compute carry).

Wait, but the result digit might not be assigned yet. The result word's letters are in the columns too (with sign -1). So when checking column constraint, we need the result letter assigned. Since we process column by column, and the result letter for this column is in this column, it will be assigned during this column's processing. So we can check.

Let me restructure:

```javascript
function backtrackColumn(colIndex, carry) {
  if (colIndex === columns.length) {
    return carry === 0;
  }
  
  const column = columns[colIndex];
  
  // Find unassigned letters in this column
  const unassigned = column.filter(entry => assignment[entry.char] === undefined);
  
  if (unassigned.length === 0) {
    // All letters in this column are already assigned, check constraint
    return checkColumn(colIndex, carry);
  }
  
  const { char, ...rest } = unassigned[0];
  const remainingColumn = [rest...]; // hmm
  ...
}
```

This is getting complicated. Let me write it more carefully.

Actually, let me use a recursive function that processes one letter at a time, and checks column constraints when a column is "complete".

Let me define the order of letters: all letters sorted by (column, ...). Actually, let me collect unique letters per column and flatten in column order. But a letter in multiple columns appears in its earliest (smallest column index) position.

Hmm, let me think again. Let me create an ordered list of "slots". Each slot is a (char, column, sign). But I want to process letters in column order.

Alternative cleaner approach: Let me just process letters one at a time in a fixed order (sorted by column), and check column constraints when I finish a column.

Let me define `letterOrder`: an array of unique letters sorted by their minimum column index. Within the same min column, order doesn't matter much.

Then backtrack over letterOrder. After processing a letter, check if we've completed a column (i.e., all letters whose min column is this column have been assigned). If so, check the column constraint.

Wait, but "min column" assignment... Let me think. A letter's min column is the smallest column it appears in. When I assign it, it's assigned for all its columns. So when I process letters in order of min column, by the time I finish all letters with min column == k, all letters appearing in column k have been assigned (since any letter in column k has min column <= k). 

So the check: after assigning a letter with min column == k, if all letters with min column == k have been assigned, check column k's constraint.

Actually, simpler: after assigning each letter, determine the current max complete column and check all columns up to that.

Let me just check: after assigning a letter with min column == k, check column k's constraint (all letters in column k are now assigned since they all have min column <= k, and we process in order of min column).

Wait, is it true that all letters in column k have min column <= k? Yes, because if a letter is in column k, its min column is at most k. And we process letters in order of min column ascending. So when we finish processing all letters with min column == k, all letters with min column <= k are assigned, which includes all letters in column k. 

But during processing, we might assign a letter with min column == k, and there might be other letters with min column == k not yet assigned. So we should check column k only after ALL letters with min column == k are assigned.

Let me track this: process letters in order. For each letter with min column == k, after assigning it, check if all letters with min column == k are now assigned. If yes, check column k constraint.

Actually, even simpler: after assigning a letter with min column == k, check if the number of assigned letters with min column == k equals the total number of letters with min column == k. If so, check column k.

Hmm, but this requires counting. Let me precompute for each column, the set of letters with that min column, and process them together.

Let me restructure the recursion to process one column at a time:

```javascript
function solveColumn(colIndex, carry) {
  if (colIndex === columns.length) {
    return carry === 0;
  }
  
  // Collect all unique letters in this column that haven't been assigned
  // Actually, collect all letters with min column == colIndex
  ...
}
```

Let me define `lettersByMinColumn`: an array where `lettersByMinColumn[k]` is the list of letters whose minimum column is k.

Then:

```javascript
function solveColumn(colIndex, carry) {
  if (colIndex === columns.length) {
    return carry === 0;
  }
  
  const letters = lettersByMinColumn[colIndex] || [];
  
  // Assign digits to these letters
  return assignLetters(colIndex, 0, carry, letters);
}

function assignLetters(colIndex, letterIdx, carry, letters) {
  if (letterIdx === letters.length) {
    // All letters in this column assigned, check column constraint
    return checkColumn(colIndex, carry);
  }
  
  const char = letters[letterIdx];
  if (assignment[char] !== undefined) {
    // Already assigned (shouldn't happen if lettersByMinColumn is correct, but just in case)
    return assignLetters(colIndex, letterIdx + 1, carry, letters);
  }
  
  for (let d = 0; d < 10; d++) {
    if (d === 0 && leadingLetters.has(char)) continue;
    if (used[d]) continue;
    
    used[d] = true;
    assignment[char] = d;
    
    if (assignLetters(colIndex, letterIdx + 1, carry, letters)) {
      return true;
    }
    
    used[d] = false;
    delete assignment[char];
  }
  
  return false;
}

function checkColumn(colIndex, carry) {
  const column = columns[colIndex];
  let sum = carry;
  for (const entry of column) {
    sum += entry.sign * assignment[entry.char];
  }
  const resultChar = column.find(entry => entry.sign === -1).char;
  const resultDigit = assignment[resultChar];
  
  if (sum % 10 !== resultDigit % 10) {
    // Wait, need to handle negative sum and carry
    return false;
  }
  
  const newCarry = Math.floor(sum / 10);
  return solveColumn(colIndex + 1, newCarry);
}
```

Hmm wait, there's an issue with the modulo for negative numbers. Let me be careful.

In column addition, sum = carry + (signed sum of digits). The result digit is sum mod 10, and new carry = floor(sum / 10).

If sum can be negative... can it? carry is >= 0 (from previous column, sum of two digits plus carry, max is 9+9+1=19, carry max 1). Actually for addends, sum in a column is positive (addends positive, result negative). Let me think.

In column k: sum = carry_in + (sum of addend digits) - (result digit). This can be negative. For example, if carry_in is 0, addends sum to 5, result digit is 8, then sum = 0 + 5 - 8 = -3. The result digit should be -3 mod 10 = 7 (with borrow). And new carry = floor(-3/10) = -1.

So I need to handle negative sums properly. In JavaScript, `-3 % 10 = -3`, not 7. And `Math.floor(-3/10) = -1`. So I need to normalize.

The correct approach: resultDigit = sum mod 10 (should be in [0,9]). newCarry = floor(sum / 10).

For sum = -3: resultDigit should be 7 (since -3 = -1*10 + 7), newCarry = -1.

To compute: 
- resultDigit = ((sum % 10) + 10) % 10
- newCarry = Math.floor(sum / 10)

Let me verify: sum = -3. resultDigit = ((-3 % 10) + 10) % 10 = (-3 + 10) % 10 = 7. newCarry = floor(-3/10) = floor(-0.3) = -1. 

Check: newCarry * 10 + resultDigit = -10 + 7 = -3 = sum. ✓

For sum = 13: resultDigit = (13 % 10 + 10) % 10 = 3. newCarry = floor(13/10) = 1. Check: 1*10 + 3 = 13. ✓

For sum = -13: resultDigit = ((-13 % 10) + 10) % 10 = (-3 + 10) % 10 = 7. newCarry = floor(-13/10) = floor(-1.3) = -2. Check: -2*10 + 7 = -13. ✓

Great, so the formula works.

Now, the carry can be negative. At the end (colIndex === columns.length), we need carry === 0.

But wait, can carry be negative in a valid solution? Let me think. The final carry must be 0 for the sum to be correct. Intermediate carries can be negative? Let me reconsider.

Actually, in standard addition, carries are non-negative. But if we allow the result to be computed as addends - result = 0, the "carry" in my formulation might go negative temporarily. Hmm, let me reconsider.

Actually, the issue is my sign convention. Let me reconsider. The equation is: sum of addends = result. In column k: (sum of addend digits in column k) + carry_in = (result digit in column k) + 10 * carry_out.

So carry_out = (sum of addend digits + carry_in - result digit) / 10, and this should be an integer, and result digit = (sum of addend digits + carry_in - result digit) mod 10.

Here carry_in >= 0 always (since it's a standard addition carry). Let me verify: carry_out = floor((sum of addends + carry_in - result_digit) / 10). Since result_digit is in [0,9] and sum of addends + carry_in >= 0, we have sum of addends + carry_in - result_digit >= -9. So carry_out >= floor(-9/10) = -1. Hmm, so carry_out could be -1?

Wait, that doesn't sound right for standard addition. Let me reconsider.

In standard addition of two numbers, at each column: a + b + carry_in = result_digit + 10 * carry_out, where a, b are digits [0,9], carry_in >= 0. a + b + carry_in ranges from 0 to 19 + carry_in. result_digit = (a+b+carry_in) mod 10, carry_out = floor((a+b+carry_in)/10). Since a+b+carry_in >= 0, carry_out >= 0.

But here I'm computing sum = carry_in + (sum of addend digits) - (result digit). This equals 10 * carry_out. So carry_out = sum / 10. Since sum = 10 * carry_out and carry_out >= 0, sum >= 0.

Wait, but result digit is determined by the assignment. Let me reconsider. In my checkColumn, I compute sum = carry + (signed sum). Then I check if sum mod 10 == result_digit. But result_digit is a specific assigned value. So sum = carry + addends - result. For this to be a valid column, sum must be divisible by 10, and carry_out = sum / 10.

But here's the thing: the result_digit is fixed by assignment. So sum = carry + addends - result_digit. This could be negative if result_digit > carry + addends. In that case, sum < 0, and carry_out = floor(sum/10) which is negative.

But wait, is that a valid state? Let me think about whether valid solutions can have negative intermediate carries in this formulation.

Consider SEND + MORE = MONEY. Let me not go down this path. Let me just allow carry to be any integer and require final carry == 0. The modulo formula handles negatives correctly.

But actually, I realize there might be an issue. Let me reconsider whether allowing negative carries could cause issues with the final check.

At the last column, carry_out must be 0 (since there's no column beyond, and the result doesn't have extra digits). So we check carry === 0 at colIndex === columns.length.

Hmm, but actually the result word's length determines the number of columns. If the result is the longest word, then after processing the last column (leftmost of result), the carry should be 0.

Wait, but the result might be longer than all addends. E.g., MONEY is 5 letters, SEND and MORE are 4 letters. So columns 0-3 have addends and result, column 4 has only result (M). In column 4, sum = carry + 0 - M. This should be 0 (carry_out = 0). So carry - M = 0, meaning M = carry. Since M is a leading digit (non-zero), carry must be >= 1. And the result digit for column 4 is M itself (result digit = carry mod 10 = carry, since carry is small). So M = carry, and carry_out = 0. Good.

Let me make sure the number of columns is max length among all words. columns.length should be the max length. Let me verify: I add columns up to the max column index encountered. For SEND (4 letters), columns 0-3. For MORE (4 letters), columns 0-3. For MONEY (5 letters), columns 0-4. So columns.length = 5. Good.

But wait, what about addends that are shorter than the result? Their columns only go up to their length. That's handled because I only push columns for each word's letters.

OK the column-based approach is correct but complex. Let me weigh the complexity vs. benefit.

Given the risk of bugs in the complex approach, and that the brute force is simpler and likely fast enough, let me reconsider.

Actually, you know what, let me just go with the brute force but with the weighted sum optimization. It's simpler and correct. For the standard exercism cases, it should be fast enough.

But wait, I'm worried about performance for puzzles with many unique letters. Let me think about the worst case.

Actually, let me reconsider. The exercism alphametics test suite typically includes:
- SEND + MORE = MONEY
- some others

Let me check what test cases might be. Common ones:
- "I + BB = ILL" 
- "A + B = C"
- etc.

Most have few unique letters. The brute force should handle them.

But there might be a tricky one. Let me just implement the column-based approach to be safe, but carefully.

Hmm, actually, let me reconsider. Let me implement a clean brute force with the weighted sum, and add a simple optimization: prune based on leading digit constraints (skip 0 for leading letters). This is already in my code.

Let me estimate: for 8 unique letters, 10P8 = 1,814,400 permutations. Each does a leaf check. With the weighted sum, the leaf check is 8 mults. Total ~14M ops. In JS, ~0.5-1 second. Fine.

For 10 unique letters, 10! = 3.6M, ~36M ops, ~1-2 seconds. Acceptable.

Let me go with the brute force. It's simpler and less error-prone.

Actually, wait. Let me reconsider the performance more carefully. The backtracking explores the full tree even when it can't possibly succeed early. With the weighted sum leaf check, there's no pruning during the tree traversal—only at the leaves. So it always explores all permutations until it finds a solution or exhausts the search.

For finding a solution, it stops early once found. For no-solution cases, it explores everything. But no-solution cases are usually small.

For SEND + MORE = MONEY, the solution is found fairly quickly because the search finds it. Actually, no—the search explores in a specific order and might take a while to find the exact solution. Let me think.

With letters ordered by weight descending: M (-9000), S (1000), O (-900), E (91), N (-90), R (10), D (1), Y (-1). Wait, let me re-sort:
- M: |−9000| = 9000
- S: |1000| = 1000
- O: |−900| = 900
- E: |91| = 91
- N: |−90| = 90
- R: |10| = 10
- D: |1| = 1
- Y: |−1| = 1

So order: M, S, O, E, N, R, D, Y.

The search assigns M first (0-9), then S, etc. It will find the solution when all assignments lead to weighted sum 0. The search explores in digit order (0, 1, 2, ...). It might take a while but should find it.

Actually, the weighted sum approach doesn't prune, so it explores permutations in a somewhat random order. For SEND + MORE = MONEY, it should find the solution in a reasonable number of iterations. Let me not worry about it.

Hmm, but I realize there might be a subtle issue with ordering by weight for pruning. Without column-based pruning, the ordering doesn't help prune. The search just does a DFS and checks at leaves.

Let me just go with it. Let me finalize the brute force solution.

Actually, let me reconsider once more. I'll implement the column-based approach because it's significantly faster and I can make it correct. Let me be very careful.

Let me rewrite cleanly:

```javascript
export const solve = (expression) => {
  const parts = expression.split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid expression');
  }

  const leftParts = parts[0]
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const rightWord = parts[1].trim();

  const words = [...leftParts, rightWord];

  // Unique letters
  const letters = new Set();
  for (const word of words) {
    for (const ch of word) {
      if (/[A-Za-z]/.test(ch)) letters.add(ch);
    }
  }
  const letterArray = [...letters];

  if (letterArray.length > 10) {
    throw new Error('Too many unique letters');
  }

  // Leading letters cannot be zero
  const leadingLetters = new Set();
  for (const word of words) {
    if (word.length > 1) leadingLetters.add(word[0]);
  }

  // Build columns indexed from the right (0 = rightmost)
  // Each column: array of { char, sign }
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

  // For each column, the set of unique letters appearing in it
  // (used for the min-column ordering)
  const lettersByMinColumn = [];
  const minColumn = {};
  for (let c = 0; c < columns.length; c++) {
    const seen = new Set();
    for (const entry of columns[c]) {
      if (!seen.has(entry.char)) {
        seen.add(entry.char);
        if (minColumn[entry.char] === undefined) {
          minColumn[entry.char] = c;
          if (!lettersByMinColumn[c]) lettersByMinColumn[c] = [];
          lettersByMinColumn[c].push(entry.char);
        }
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
    const resultDigit = ((sum % 10) + 10) % 10;
    const newCarry = Math.floor(sum / 10);

    // The result digit must match the assigned result letter
    const resultEntry = column.find((e) => e.sign === -1);
    if (assignment[resultEntry.char] !== resultDigit) {
      return false;
    }
    return solveColumn(col + 1, newCarry);
  };

  const solveColumn = (col, carry) => {
    if (col === columns.length) {
      return carry === 0;
    }
    const letters = lettersByMinColumn[col] || [];
    return assignFrom(0, carry, letters);
  };

  const assignFrom = (idx, carry, letters) => {
    if (idx === letters.length) {
      return checkColumn(col, carry);
    }
    const char = letters[idx];
    if (assignment[char] !== undefined) {
      return assignFrom(idx + 1, carry, letters);
    }
    for (let d = 0; d < 10; d++) {
      if (d === 0 && leadingLetters.has(char)) continue;
      if (used[d]) continue;
      used[d] = true;
      assignment[char] = d;
      if (assignFrom(idx + 1, carry, letters)) return true;
      used[d] = false;
      delete assignment[char];
    }
    return false;
  };

  if (solveColumn(0, 0)) {
    return assignment;
  }
  throw new Error('No solution');
};
```

Wait, there's a bug: `checkColumn` references `col` from the enclosing scope, but I pass `col` as a parameter to checkColumn. Let me fix: in `assignFrom`, I call `checkColumn(col, carry)` but `col` is not defined in `assignFrom`'s scope. I need to pass it. Let me use a closure or pass col.

Let me restructure to avoid the scoping issue. Let me make checkColumn take col as a parameter and pass it explicitly.

Actually, `solveColumn` has `col` in scope, and it calls `assignFrom`. `assignFrom` calls `checkColumn`. I need to pass `col` down. Let me pass col through.

Let me rewrite:

```javascript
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

  const solveColumn = (col, carry) => {
    if (col === columns.length) {
      return carry === 0;
    }
    const letters = lettersByMinColumn[col] || [];
    return assignFrom(col, 0, carry, letters);
  };
```

And checkColumn:

```javascript
  const checkColumn = (col, carry) => {
    const column = columns[col];
    let sum = carry;
    for (const entry of column) {
      sum += entry.sign * assignment[entry.char];
    }
    const resultDigit = ((sum % 10) + 10) % 10;
    const newCarry = Math.floor(sum / 10);
    const resultEntry = column.find((e) => e.sign === -1);
    if (assignment[resultEntry.char] !== resultDigit) {
      return false;
    }
    return solveColumn(col + 1, newCarry);
  };
```

This looks correct. Let me trace through a simple example.

Consider "A + B = C" (if such a puzzle exists). Letters: A, B, C. Columns:
- Column 0: A (sign 1), B (sign 1), C (sign -1).

lettersByMinColumn[0] = [A, B, C] (order depends on iteration).

solveColumn(0, 0):
  assignFrom(0, 0, 0, [A, B, C]):
    assign A: try d=0..9
    ...
    When A, B assigned, assign C, then checkColumn(0, 0):
      sum = 0 + A + B - C
      resultDigit = (A + B - C) mod 10
      check assignment[C] === resultDigit
      This means C = (A + B - C) mod 10, i.e., 2C ≡ A + B (mod 10)... 
      
Hmm wait, that's not right. Let me reconsider. The constraint is A + B = C (as a single digit equation, since it

Time is up. Stop thinking and write the final answer now.