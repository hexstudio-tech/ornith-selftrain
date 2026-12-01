Looking at the failures, I can identify the key issues:

1. **Separator**: Tests use `==` (not just `=`), e.g. `A == B`
2. **Return value**: Return `null` when no solution exists (not throw)
3. **Parsing**: Robustly handle whitespace and the `==` separator

```javascript
path/alphametics.js
```

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (input) => {
  if (!input) {
    return null;
  }

  // Split on '==' (falling back to '=')
  let left;
  let right;
  if (input.includes('==')) {
    const parts = input.split('==');
    left = parts[0].trim();
    right = parts[1].trim();
  } else {
    const parts = input.split('=');
    left = parts[0].trim();
    right = parts[1].trim();
  }

  const words = left.split('+').map((w) => w.trim()).concat([right.trim()]);

  // Collect unique letters (uppercase A-Z only)
  const letters = [];
  const letterSet = new Set();
  for (const word of words) {
    for (const ch of word) {
      if (ch >= 'A' && ch <= 'Z' && !letterSet.has(ch)) {
        letterSet.add(ch);
        letters.push(ch);
      }
    }
  }

  if (letters.length > 10) {
    return null;
  }

  // Leading letters of multi-digit words cannot be zero
  const leading = new Set();
  for (const word of words) {
    if (word.length > 1) {
      leading.add(word[0]);
    }
  }

  const assignment = {};
  const used = new Array(10).fill(false);
  const wordArray = words.map((w) => w.split(''));

  const wordValue = (i) => {
    let val = 0;
    for (const ch of wordArray[i]) {
      val = val * 10 + assignment[ch];
    }
    return val;
  };

  const backtracking = (index) => {
    if (index === letters.length) {
      let sum = 0;
      for (let i = 0; i < words.length - 1; i++) {
        sum += wordValue(i);
      }
      return sum === wordValue(words.length - 1);
    }

    const letter = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leading.has(letter)) continue;
      assignment[letter] = d;
      used[d] = true;
      if (backtracking(index + 1)) return true;
      used[d] = false;
    }
    return false;
  };

  if (!backtracking(0)) {
    return null;
  }

  return assignment;
};
```