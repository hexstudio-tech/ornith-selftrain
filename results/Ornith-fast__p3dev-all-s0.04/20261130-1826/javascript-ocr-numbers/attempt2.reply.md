Looking at the failures, the digit patterns for 2, 3, 5, 6, 8, and 9 don't match the expected output. Let me carefully construct each digit as exactly 12 characters (3×4 grid) and verify against the reference.

```javascript
//
// This is only a SKELETON file for the 'OCR Numbers' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

const DIGITS = {
  ' _ | ||_|   ': '0',
  '     |  |   ': '1',
  ' _  _||__   ': '2',
  ' _  |_|   ': '3',
  '     ||_||   ': '4',
  ' _| |_   ': '5',
  ' _| |_|   ': '6',
  ' _     |   ': '7',
  ' _||_|||   ': '8',
  ' |_|  |   ': '9',
};

export const convert = (input) => {
  if (input === '') return '';

  const lines = input.split('\n');

  if (lines.length % 4 !== 0) {
    throw new Error('Number of input lines must be a multiple of four');
  }

  const width = lines[0].length;

  if (width % 3 !== 0) {
    throw new Error('Number of input columns must be a multiple of three');
  }

  for (const line of lines) {
    if (line.length !== width) {
      throw new Error('All input lines must be the same width');
    }
  }

  const results = [];

  for (let i = 0; i < lines.length; i += 4) {
    const rows = lines.slice(i, i + 4);
    let result = '';

    for (let col = 0; col < width; col += 3) {
      const chunk = rows.map((row) => row.slice(col, col + 3)).join('');
      result += DIGITS[chunk] ?? '?';
    }

    results.push(result);
  }

  return results.join(',');
};
```