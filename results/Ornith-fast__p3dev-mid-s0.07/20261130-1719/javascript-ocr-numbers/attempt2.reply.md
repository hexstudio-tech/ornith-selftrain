ocr-numbers.js
```js
//
// This is only a SKELETON file for the 'OCR Numbers' exercise. It's been provided as a
// convenience to get you writing code faster.
//

const PATTERNS = {
  ' _ \n| |\n|_|\n   \n': '0',
  '   \n  |\n  |\n   \n': '1',
  ' _ \n _|\n|_ \n   \n': '2',
  ' _ \n _|\n _|\n   \n': '3',
  '   \n|_|\n  |\n   \n': '4',
  ' _ \n|_ \n _|\n   \n': '5',
  ' _ \n|_ \n|_|\n   \n': '6',
  ' _ \n  |\n  |\n   \n': '7',
  ' _ \n|_|\n|_|\n   \n': '8',
  ' _ \n|_|\n _|\n   \n': '9',
};

export const convert = (input) => {
  if (!input) return '';

  const lines = input.split('\n');

  // Validate number of rows (must be a multiple of 4).
  if (lines.length % 4 !== 0) {
    throw new Error('Number of input lines must be a multiple of 4.');
  }

  // Validate column width (must be a multiple of 3).
  const width = lines[0].length;
  if (width % 3 !== 0) {
    throw new Error('Number of columns must be a multiple of 3.');
  }

  // Every line must have the same length.
  for (const line of lines) {
    if (line.length !== width) {
      throw new Error('All lines in a group must have the same length.');
    }
  }

  const numGroups = lines.length / 4;
  const numDigits = width / 3;

  const results = [];

  for (let g = 0; g < numGroups; g++) {
    const group = lines.slice(g * 4, g * 4 + 4);
    let number = '';

    for (let d = 0; d < numDigits; d++) {
      const key =
        group[0].slice(d * 3, d * 3 + 3) +
        '\n' +
        group[1].slice(d * 3, d * 3 + 3) +
        '\n' +
        group[2].slice(d * 3, d * 3 + 3) +
        '\n' +
        group[3].slice(d * 3, d * 3 + 3) +
        '\n';

      number += PATTERNS[key] ?? '?';
    }

    results.push(number);
  }

  return results.join(',');
};
```