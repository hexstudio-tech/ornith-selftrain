The failures are due to incorrect digit patterns in my `DIGITS` map. Let me fix them with correctly formatted 12-character keys (3 rows × 4 rows, where each digit is 3 columns wide and the 4th row is blank).

path/ocr-numbers.js
```javascript
//
// This is only a SKELETON file for the 'OCR Numbers' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

const DIGITS = {
  // 0
  ' _ | ||_|   ': '0',
  // 1
  '    |  |   ': '1',
  // 2
  ' _  _| |_   ': '2',
  // 3
  ' _  _|  _|   ': '3',
  // 4
  '   |_|   |   ': '4',
  // 5
  ' _ |_  _|   ': '5',
  // 6
  ' _ |_ ||_|   ': '6',
  // 7
  ' _    |   |   ': '7',
  // 8
  ' _ |_| |_|   ': '8',
  // 9
  ' _ |_|  _|   ': '9',
};

export const convert = (input) => {
  if (!input) {
    throw new Error('Input cannot be empty');
  }

  const lines = input.split('\n');

  // A single number is exactly 4 rows high.
  if (lines.length % 4 !== 0) {
    throw new Error('Number of input lines must be a multiple of 4');
  }

  const width = Math.max(...lines.map((l) => l.length));

  // Each digit is 3 columns wide.
  if (width % 3 !== 0) {
    throw new Error('Number of columns must be a multiple of 3');
  }

  // Normalize every line to the same length (pad with spaces).
  const normalized = lines.map((l) => l.padEnd(width, ' '));

  // Every row must share the same length.
  for (const l of normalized) {
    if (l.length !== width) {
      throw new Error('All lines must have the same length');
    }
  }

  const numPerRow = width / 3;

  const output = [];

  for (let i = 0; i < lines.length; i += 4) {
    const block = normalized.slice(i, i + 4);
    let number = '';

    for (let col = 0; col < numPerRow; col++) {
      const key =
        block[0].slice(col * 3, col * 3 + 3) +
        block[1].slice(col * 3, col * 3 + 3) +
        block[2].slice(col * 3, col * 3 + 3) +
        block[3].slice(col * 3, col * 3 + 3);

      number += DIGITS[key] ?? '?';
    }

    output.push(number);
  }

  return output.join(',');
};
```