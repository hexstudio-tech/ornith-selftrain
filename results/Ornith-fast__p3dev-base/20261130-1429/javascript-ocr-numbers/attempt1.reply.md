Looking at this problem, I need to implement an OCR number recognizer that:
1. Parses a grid of pipes/underscores/spaces
2. Recognizes digits 0-9 using a 3-wide × 4-tall binary font
3. Handles multi-digit strings and multiple lines (comma-separated)
4. Returns '?' for garbled-but-sized-correct digits, and throws errors for wrong sizes

Let me write the implementation:

path/ocr-numbers.js
```javascript
//
// This is only a SKELETON file for the 'OCR Numbers' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

// Each digit is represented by its first three rows (the 4th row is always blank).
const DIGITS = {
  ' _ \n| |\n_|_': '0',
  '   \n  |\n  |': '1',
  ' _ \n _|\n|_ ': '2',
  ' _ \n _|\n_| ': '3',
  '   \n|_|\n  |': '4',
  ' _ \n|_\n _|': '5',
  ' _ \n|_\n_|_': '6',
  ' _ \n _|\n  |': '7',
  ' _ \n_|_\n_|_': '8',
  ' _ \n_|_\n _|': '9',
};

export const convert = (input) => {
  if (input == null) {
    throw new Error('Input is required');
  }

  const lines = input.split('\n');

  // Step One / Four: number of rows must be a multiple of 4 (four rows per line of numbers).
  if (lines.length % 4 !== 0) {
    throw new Error('Number of input rows is not a multiple of 4');
  }

  const result = [];

  // Process each group of four rows (one "line" of numbers).
  for (let i = 0; i < lines.length; i += 4) {
    const row1 = lines[i];
    const row2 = lines[i + 1];
    const row3 = lines[i + 2];

    // The width must be a multiple of 3 (three columns per digit).
    const width = Math.max(row1.length, row2.length, row3.length);
    if (width % 3 !== 0) {
      throw new Error('Number of input columns is not a multiple of 3');
    }

    let number = '';

    // Read each three-column-wide digit in turn.
    for (let j = 0; j < width; j += 3) {
      const digit =
        row1.slice(j, j + 3) +
        '\n' +
        row2.slice(j, j + 3) +
        '\n' +
        row3.slice(j, j + 3);

      // Step Two: unrecognized but correctly-sized digits become '?'.
      number += DIGITS[digit] || '?';
    }

    result.push(number);
  }

  // Step Four: join multiple lines of numbers with commas.
  return result.join(',');
};
```