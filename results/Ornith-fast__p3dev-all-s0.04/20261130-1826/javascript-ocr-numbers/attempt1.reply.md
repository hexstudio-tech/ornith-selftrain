Looking at this problem, I need to:
1. Define all 10 digit patterns as 12-character strings (4 rows × 3 columns)
2. Validate input dimensions (multiple of 4 rows, multiple of 3 columns per row)
3. Parse chunks, match against patterns, replace unknowns with `?`
4. Join results with commas

Let me verify my digit patterns against the examples before finalizing.

```javascript
//
// This is only a SKELETON file for the 'OCR Numbers' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

const DIGITS = {
  ' _ | ||_|   ': '0',
  '     |  |   ': '1',
  ' _  _||_   ': '2',
  ' _  _|  _|   ': '3',
  '   |_|  |   ': '4',
  ' |_||_  _|   ': '5',
  ' |_||_|   ': '6',
  ' _   |  |   ': '7',
  ' _||_|||_|   ': '8',
  ' _||_|  _|   ': '9',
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