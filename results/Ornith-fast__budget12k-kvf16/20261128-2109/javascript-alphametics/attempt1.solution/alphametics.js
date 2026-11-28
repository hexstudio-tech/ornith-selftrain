//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    throw new Error('Invalid puzzle');
  }

  // Extract all words (sequences of letters)
  const words = puzzle.match(/[A-Za-z]+/g);
  if (!words || words.length < 2) {
    throw new Error('Invalid puzzle');
  }

  // The last word is the result; the rest are summands
  const summands = words.slice(0, -1);
  const resultWord = words[words.length - 1];
  const allWords = [...summands, resultWord];

  // Reverse each word so index 0 is the rightmost (least significant) digit
  const reversed = allWords.map((w) => w.split('').reverse());
  const maxLength = Math.max(...reversed.map((w) => w.length));

  // Build columns: for each position, gather summand letters and the result letter
  const columns = [];
  for (let i = 0; i < maxLength; i++) {
    const summandLetters = [];
    for (let w = 0; w < summands.length; w++) {
      if (reversed[w][i]) {
        summandLetters.push(reversed[w][i]);
      }
    }
    const resultLetter = reversed[summands.length][i] ?? null;
    columns.push({ summands: summandLetters, result: resultLetter });
  }

  // Leading digits of multi-digit numbers cannot be zero
  const leadingLetters = new Set();
  for (const word of allWords) {
    if (word.length > 1) {
      leadingLetters.add(word[0]);
    }
  }

  const assignment = {};
  const used = new Set();
  let result = null;

  // Solve column by column from least significant to most significant.
  // At each column, assign any unassigned letters, then validate the
  // column against the incoming carry.
  function solveColumn(colIndex, carry) {
    if (result !== null) return;

    if (colIndex === columns.length) {
      // All columns processed; a valid solution requires no leftover carry.
      if (carry === 0) {
        result = { ...assignment };
      }
      return;
    }

    const col = columns[colIndex];
    const columnLetters = [...col.summands, col.result].filter(Boolean);

    // Find the first unassigned letter in this column
    let firstUnassigned = -1;
    for (let k = 0; k < columnLetters.length; k++) {
      if (assignment[columnLetters[k]] === undefined) {
        firstUnassigned = k;
        break;
      }
    }

    if (firstUnassigned === -1) {
      // Every letter in this column is assigned; verify the column sum
      const sum =
        col.summands.reduce((acc, letter) => acc + assignment[letter], 0) + carry;
      if (col.result !== null && sum % 10 === assignment[col.result]) {
        solveColumn(colIndex + 1, Math.floor(sum / 10));
      }
      return;
    }

    const letter = columnLetters[firstUnassigned];
    for (let digit = 0; digit <= 9; digit++) {
      if (used.has(digit)) continue;
      if (digit === 0 && leadingLetters.has(letter)) continue;

      assignment[letter] = digit;
      used.add(digit);
      solveColumn(colIndex, carry); // continue filling the same column
      used.delete(digit);
    }
  }

  solveColumn(0, 0);

  if (result === null) {
    throw new Error('No solution found');
  }

  return result;
};
