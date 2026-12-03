The task is to implement an alphametics solver in JavaScript. Let me think about the approach.

The classic approach is to use brute force with permutations. Given the words, we collect all unique letters, then try all permutations of digits assigned to those letters, checking if the sum is valid.

Let me write a clean implementation.

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle into words
  const match = puzzle.match(/[A-Z]+/g);
  if (!match) return undefined;
  const words = match;
  
  // Collect unique letters
  const letters = new Set();
  for (const word of words) {
    for (const c of word) {
      letters.add(c);
    }
  }
  const uniqueLetters = [...letters];
  
  // Words that can't start with zero
  const leadingLetters = new Set();
  for (const word of words) {
    leadingLetters.add(word[0]);
  }
  
  // Brute force
  const digits = '0123456789'.split('').map(Number);
  
  // We need to assign digits to uniqueLetters
  // Use a recursive permutation approach
  
  const n = uniqueLetters.length;
  const assignment = {};
  const used = new Set();
  
  function isValid(assignment) {
    // Check leading zeros
    for (const word of words) {
      if (assignment[word[0]] === 0 && word.length > 1) {
        return false;
      }
    }
    // Compute sum
    let sum = 0;
    for (let i = 0; i < words.length - 1; i++) {
      sum += wordToNumber(words[i], assignment);
    }
    const target = wordToNumber(words[words.length - 1], assignment);
    return sum === target;
  }
  
  function wordToNumber(word, assignment) {
    let num = 0;
    for (const c of word) {
      num = num * 10 + assignment[c];
    }
    return num;
  }
  
  function recurse(index) {
    if (index === n) {
      if (isValid(assignment)) {
        return { ...assignment };
      }
      return null;
    }
    const letter = uniqueLetters[index];
    for (const d of digits) {
      if (used.has(d)) continue;
      // Prune leading zero
      if (d === 0 && letter in leadingLetters) continue;
      used.add(d);
      assignment[letter] = d;
      const result = recurse(index + 1);
      if (result) return result;
      used.delete(d);
    }
    return null;
  }
  
  return recurse(0);
};
```

Wait, there's an issue with the leading zero check. The leading letter check should be done during recursion for efficiency, but also need to handle it. Let me reconsider.

Actually the leading zero check in `isValid` is fine, but we can prune earlier. Let me keep it simple but correct.

Actually, let me reconsider the pruning. During recursion, if a letter is a leading letter, we skip d=0. That handles the leading zero constraint. But we also need to make sure the target word's leading digit isn't zero. Since target is in words, its leading letter is in leadingLetters, so it's covered.

Let me refine:

```javascript
export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) return undefined;
  
  const letters = [...new Set(words.join(''))];
  const leading = new Set(words.map(w => w[0]));
  const n = letters.length;
  const digits = [0,1,2,3,4,5,6,7,8,9];
  const assignment = {};
  const used = new Set();
  
  function wordToNumber(word) {
    let num = 0;
    for (const c of word) num = num * 10 + assignment[c];
    return num;
  }
  
  function recurse(index) {
    if (index === n) {
      let sum = 0;
      for (let i = 0; i < words.length - 1; i++) sum += wordToNumber(words[i]);
      return sum === wordToNumber(words[words.length - 1]) ? { ...assignment } : null;
    }
    const letter = letters[index];
    for (const d of digits) {
      if (used.has(d)) continue;
      if (d === 0 && leading.has(letter)) continue;
      used.add(d);
      assignment[letter] = d;
      const result = recurse(index + 1);
      if (result) return result;
      used.delete(d);
    }
    return null;
  }
  
  return recurse(0);
};
```

This looks good. Let me think about edge cases. The problem says "find the correct solution" and return an object mapping letters to digits.

Let me also consider that the puzzle might have multiple words on the left and one on the right. The regex `/[A-Z]+/g` will capture all word tokens. The last one is the result.

Actually, wait. What about the format? The puzzle is typically "SEND + MORE = MONEY". The regex captures ["SEND", "MORE", "MONEY"]. Good.

But what if there are lowercase letters? The problem uses uppercase. Let me handle uppercase only, but maybe also handle case-insensitively. Let me stick with uppercase as per the examples.

Let me also think about performance. For SEND + MORE = MONEY, there are 10 unique letters (S,E,N,D,M,O,R,Y), so 10! = 3,628,800 permutations. That's fine.

For larger puzzles with more letters, it could be slow but should still work for typical test cases.

Let me optimize slightly by computing the sum incrementally or by checking partial sums. But for simplicity, the brute force should be acceptable.

Actually, let me add a small optimization: check the last digit sum first, or do column-based validation. But let's keep it simple and correct first.

Hmm, let me think about whether there could be performance issues. Some alphametics puzzles have up to 10 distinct letters. 10! = 3.6M which is fine in JS within a second or two.

Let me finalize the implementation. I'll return the assignment object.

Let me reconsider the return value. The test likely expects an object like `{ S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2 }`. If no solution, return undefined.

Let me write the final version.

Actually, I want to double check the leading zero logic. The constraint: "the leading digit of a multi-digit number must not be zero." So a single-digit word can be zero? Well, a single digit number like "A = B" — if A is a single digit, it could be 0. But typically the leading letter check should only apply to words with length > 1. Let me handle that.

In my recursion, I skip d=0 if `leading.has(letter)`. But this would prevent a single-letter word from being 0. Let me only add leading letters from words with length > 1.

```javascript
const leading = new Set();
for (const w of words) {
  if (w.length > 1) leading.add(w[0]);
}
```

This is more correct.

Let me finalize.

Actually, I realize I should double-check: what does the test expect for the return type? Let me think about the standard exerciselab test. It typically does:

```javascript
expect(solve('SEND + MORE = MONEY')).toEqual({
  D: 7, E: 5, M: 1, N: 6, O: 0, R: 8, S: 9, Y: 2
});
```

So returning an object is correct.

Let me write the final code.

I'll also add a guard: if the number of unique letters exceeds 10, return undefined (can't assign distinct digits).

Let me write it cleanly.

```javascript
export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) return undefined;

  const letters = [...new Set(words.join(''))];
  if (letters.length > 10) return undefined;

  const leading = new Set();
  for (const w of words) {
    if (w.length > 1) leading.add(w[0]);
  }

  const digits = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
  const assignment = {};
  const used = new Set();
  const n = letters.length;

  function wordToNumber(word) {
    let num = 0;
    for (const c of word) {
      num = num * 10 + assignment[c];
    }
    return num;
  }

  function recurse(index) {
    if (index === n) {
      let sum = 0;
      for (let i = 0; i < words.length - 1; i++) {
        sum += wordToNumber(words[i]);
      }
      return sum === wordToNumber(words[words.length - 1]) ? { ...assignment } : null;
    }

    const letter = letters[index];
    for (const d of digits) {
      if (used.has(d)) continue;
      if (d === 0 && leading.has(letter)) continue;
      used.add(d);
      assignment[letter] = d;
      const result = recurse(index + 1);
      if (result) return result;
      used.delete(d);
    }
    return null;
  }

  return recurse(0);
};
```

This is good. Let me finalize.

I think this is a solid solution. Let me present it.