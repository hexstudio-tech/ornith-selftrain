//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (input) => {
  const parts = input.split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid input');
  }

  const words = parts[0]
    .split('+')
    .map((w) => w.trim())
    .concat([parts[1].trim()]);

  // Collect all unique letters, preserving first-seen order.
  const letters = [];
  const letterSet = new Set();
  for (const word of words) {
    for (const char of word) {
      if (!letterSet.has(char)) {
        letterSet.add(char);
        letters.push(char);
      }
    }
  }

  // Leading digit of a multi-digit number must not be zero.
  const leadingLetters = new Set();
  for (const word of words) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  const used = new Array(10).fill(false);
  const assignment = {};

  // Check whether the current full assignment satisfies the sum.
  const satisfiesSum = () => {
    const nums = words.map((word) => {
      let num = 0;
      for (const char of word) {
        num = num * 10 + assignment[char];
      }
      return num;
    });
    return nums[0] + nums[1] === nums[2];
  };

  function backtrack(index) {
    if (index === letters.length) {
      if (satisfiesSum()) {
        return { ...assignment };
      }
      return null;
    }

    const letter = letters[index];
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

  const solution = backtrack(0);
  if (!solution) {
    throw new Error('No solution');
  }
  return solution;
};
