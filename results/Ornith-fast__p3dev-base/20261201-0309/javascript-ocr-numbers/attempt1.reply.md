Looking at this problem, I need to:
1. Parse a grid into 4-row × 3-column digit chunks
2. Match each chunk against known digit patterns
3. Handle multiple lines joined by commas
4. Validate input dimensions

Let me trace through the logic and implement it.

ocr-numbers.js
```javascript
//
// This is only a SKELETON file for the 'OCR Numbers' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

const DIGIT_PATTERNS = {
  0: [' _ ', '| |', '|_|', '   '],
  1: ['   ', '  |', '  |', '   '],
  2: [' _ ', ' _|', '|_ ', '   '],
  3: [' _ ', ' _|', ' _|', '   '],
  4: ['   ', '|_|', '  |', '   '],
  5: [' _ ', '|_ ', ' _|', '   '],
  6: [' _ ', '|_ ', '|_|', '   '],
  7: [' _ ', '  |', '  |', '   '],
  8: [' _ ', '|_|', '|_|', '   '],
  9: [' _ ', '|_|', ' _|', '   '],
};

// Build a lookup map from the concatenated rows (12 chars) to the digit string.
const LOOKUP = {};
for (const [digit, rows] of Object.entries(DIGIT_PATTERNS)) {
  LOOKUP[rows.join('')] = digit;
}

export const convert = (input) => {
  if (!input) {
    return '';
  }

  const lines = input.split('\n');

  // The input must consist of whole groups of 4 rows.
  if (lines.length % 4 !== 0) {
    throw new Error('Number of input lines is not a multiple of 4');
  }

  // Every line must share the same length, and that length must be a multiple of 3.
  const lineLength = lines[0].length;
  if (lineLength % 3 !== 0) {
    throw new Error('Width of input is not a multiple of 3');
  }

  for (const line of lines) {
    if (line.length !== lineLength) {
      throw new Error('All input lines must have the same length');
    }
  }

  const result = [];

  // Process each group of four rows independently.
  for (let group = 0; group < lines.length; group += 4) {
    const rows = lines.slice(group, group + 4);

    let decoded = '';
    for (let col = 0; col < lineLength; col += 3) {
      const chunk =
        rows[0].slice(col, col + 3) +
        rows[1].slice(col, col + 3) +
        rows[2].slice(col, col + 3) +
        rows[3].slice(col, col + 3);

      decoded += LOOKUP[chunk] ?? '?';
    }

    result.push(decoded);
  }

  return result.join(',');
};
```