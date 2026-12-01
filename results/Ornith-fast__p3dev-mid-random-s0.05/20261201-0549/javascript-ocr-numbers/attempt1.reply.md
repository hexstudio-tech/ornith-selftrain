Looking at this problem, I need to implement an OCR system that:
1. Converts a single 4-row digit to a number
2. Handles multi-character strings
3. Recognizes all digits 0-9, replacing unrecognized ones with `?`
4. Handles multiple lines joined by commas
5. Throws errors for incorrect dimensions

Let me analyze the digit patterns and build a robust solution.

ocr-numbers.js
```javascript
//
// This is only a SKELETON file for the 'OCR Numbers' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

// Each digit is represented by its 3 meaningful rows (the 4th row is always blank).
const DIGIT_PATTERNS = {
  '0': [' _ ', '| |', '|_|'],
  '1': ['   ', '  |', '  |'],
  '2': [' _ ', ' _|', '|_ '],
  '3': [' _ ', ' _|', ' _|'],
  '4': ['   ', '|_|', '  |'],
  '5': [' _ ', '|_ ', ' _|'],
  '6': [' _ ', '|_ ', '|_|'],
  '7': [' _ ', '  |', '  |'],
  '8': [' _ ', '|_|', '|_|'],
  '9': [' _ ', '|_|', ' _|'],
};

// Build a lookup from the concatenated pattern to the digit character.
const PATTERN_TO_DIGIT = {};
for (const [digit, rows] of Object.entries(DIGIT_PATTERNS)) {
  PATTERN_TO_DIGIT[rows.join('\n')] = digit;
}

export const convert = (input) => {
  const lines = input.split('\n');

  // Each number occupies exactly 4 rows; the number of rows must be a multiple of 4.
  if (lines.length % 4 !== 0) {
    throw new Error('Incorrect number of rows');
  }

  // Every line must be a multiple of 3 columns wide.
  for (const line of lines) {
    if (line.length % 3 !== 0) {
      throw new Error('Incorrect number of columns');
    }
  }

  const resultLines = [];

  // Process each group of 4 rows as a horizontal line of digits.
  for (let start = 0; start < lines.length; start += 4) {
    const block = lines.slice(start, start + 4);
    const numDigits = block[0].length / 3;

    let lineResult = '';
    for (let col = 0; col < numDigits; col++) {
      const pattern = [block[0], block[1], block[2]]
        .map((row) => row.substring(col * 3, col * 3 + 3))
        .join('\n');

      lineResult += PATTERN_TO_DIGIT[pattern] ?? '?';
    }

    resultLines.push(lineResult);
  }

  return resultLines.join(',');
};
```