## Approach

I'll implement the OCR numbers solution:

1. **Validate** the input: number of lines must be a multiple of 4, each line must be the same length, and that length must be a multiple of 3. Otherwise throw an error.
2. **Map** each 4×3 digit block (joined into a string) to its digit using a lookup table.
3. **Parse** each group of 4 lines into 3-column digit blocks, replacing unrecognized blocks with `?`.
4. **Join** digits within a line and join lines with commas.

```js
//
// This is only a SKELETON file for the 'OCR Numbers' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

const DIGITS = {
  ' _ \n| |\n|_|\n   ': '0',
  '   \n  |\n  |\n   ': '1',
  ' _ \n _|\n|_ \n   ': '2',
  ' _ \n _|\n _|\n   ': '3',
  '   \n|_|\n  |\n   ': '4',
  ' _ \n|_ \n _|\n   ': '5',
  ' _ \n|_ \n|_|\n   ': '6',
  ' _ \n  |\n  |\n   ': '7',
  ' _ \n|_|\n|_|\n   ': '8',
  ' _ \n|_|\n _|\n   ': '9',
};

export const convert = (input) => {
  const lines = input.split('\n');

  // Step 1: validate dimensions.
  if (lines.length % 4 !== 0) {
    throw new Error('Number of input lines must be a multiple of four');
  }

  if (lines.length === 0) {
    return '';
  }

  const width = lines[0].length;

  if (width % 3 !== 0) {
    throw new Error('Number of input columns must be a multiple of three');
  }

  for (const line of lines) {
    if (line.length !== width) {
      throw new Error('All input lines must be the same length');
    }
  }

  // Steps 2-4: parse each group of four lines.
  const outputLines = [];

  for (let i = 0; i < lines.length; i += 4) {
    const group = lines.slice(i, i + 4).map((l) => l.padEnd(width));
    let result = '';

    for (let col = 0; col < width; col += 3) {
      const block = [
        group[0].substring(col, col + 3),
        group[1].substring(col, col + 3),
        group[2].substring(col, col + 3),
        group[3].substring(col, col + 3),
      ].join('\n');

      result += DIGITS[block] ?? '?';
    }

    outputLines.push(result);
  }

  return outputLines.join(',');
};
```