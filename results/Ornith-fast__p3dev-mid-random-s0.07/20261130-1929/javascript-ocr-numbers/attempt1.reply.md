Looking at this problem, I need to:
1. Parse a grid of characters into digit patterns
2. Handle single/multi-character strings
3. Handle multiple lines (joined by commas)
4. Return '?' for unrecognized-but-sized input, throw for wrong size

Let me analyze the digit patterns and write a robust implementation.

ocr-numbers.js
```javascript
//
// This is only a SKELETON file for the 'OCR Numbers' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const convert = (input) => {
  if (typeof input !== 'string') {
    throw new Error('Input must be a string');
  }

  const lines = input.split('\n');

  // Each number occupies 4 rows (the 4th is always blank).
  if (lines.length % 4 !== 0) {
    throw new Error('Number of lines must be a multiple of 4');
  }

  // Build the digit lookup table. Each key is a 3x3 block (the blank 4th row
  // is irrelevant since it is always empty).
  const digits = {
    ' _ \n| |\n|_|': '0',
    '   \n  |\n  |': '1',
    ' _ \n _|\n|_ ': '2',
    ' _ \n _|\n _|': '3',
    '   \n|_|\n  |': '4',
    ' _ \n|_ \n _|': '5',
    ' _ \n|_ \n|_|': '6',
    ' _ \n  |\n  |': '7',
    ' _ \n|_|\n|_|': '8',
    ' _ \n|_|\n _|': '9',
  };

  const result = [];

  // Process each group of 4 rows (one "line" of numbers).
  for (let row = 0; row < lines.length; row += 4) {
    const line1 = lines[row];
    const line2 = lines[row + 1];
    const line3 = lines[row + 2];

    // The width must be consistent within this row and a multiple of 3.
    const width = Math.max(line1.length, line2.length, line3.length);
    if (width % 3 !== 0) {
      throw new Error('Line width must be a multiple of 3');
    }

    let number = '';
    for (let col = 0; col < width; col += 3) {
      const d1 = line1.slice(col, col + 3).padEnd(3, ' ');
      const d2 = line2.slice(col, col + 3).padEnd(3, ' ');
      const d3 = line3.slice(col, col + 3).padEnd(3, ' ');
      const key = d1 + '\n' + d2 + '\n' + d3;
      number += digits[key] || '?';
    }

    result.push(number);
  }

  return result.join(',');
};
```