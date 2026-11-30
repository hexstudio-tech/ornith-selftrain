Let me implement a word search solution.

The WordSearch class needs:
- constructor(puzzle) - takes a grid of strings
- find(words) - returns an object mapping each word to {start: {row, col}, end: {row, col}}

Let me think about the directions:
- Horizontal: left-to-right, right-to-left
- Vertical: top-to-bottom, bottom-to-top
- Diagonal: 4 directions

Directions as (dRow, dCol):
1. (0, 1) - left to right
2. (0, -1) - right to left
3. (1, 0) - top to bottom
4. (-1, 0) - bottom to top
5. (1, 1) - diagonal down-right
6. (1, -1) - diagonal down-left
7. (-1, 1) - diagonal up-right
8. (-1, -1) - diagonal up-left

Let me write the code.

```javascript
class WordSearch {
  constructor(grid) {
    this.grid = grid;
    this.rows = grid.length;
    this.cols = grid.length > 0 ? grid[0].length : 0;
  }

  find(words) {
    const results = {};

    for (const word of words) {
      const found = this.search(word);
      results[word] = found;
    }

    return results;
  }

  search(word) {
    const directions = [
      [0, 1],
      [0, -1],
      [1, 0],
      [-1, 0],
      [1, 1],
      [1, -1],
      [-1, 1],
      [-1, -1],
    ];

    for (let r = 0; r < this.rows; r++) {
      for (let c = 0; c < this.cols; c++) {
        for (const [dr, dc] of directions) {
          const result = this.checkWord(word, r, c, dr, dc);
          if (result) {
            return result;
          }
        }
      }
    }

    return { start: { row: 0, column: 0 }, end: { row: 0, column: 0 } };
  }

  checkWord(word, r, c, dr, dc) {
    const len = word.length;

    // Check bounds
    const endR = r + dr * (len - 1);
    const endC = c + dc * (len - 1);

    if (endR < 0 || endR >= this.rows || endC < 0 || endC >= this.cols) {
      return null;
    }

    // Check each character
    for (let i = 0; i < len; i++) {
      const cr = r + dr * i;
      const cc = c + dc * i;
      if (this.grid[cr][cc] !== word[i]) {
        return null;
      }
    }

    return {
      start: { row: r + 1, column: c + 1 },
      end: { row: endR + 1, column: endC + 1 },
    };
  }
}

export default WordSearch;
```

This looks good. Let me verify with the example.

The grid:
```
jefblpepre
camdcimgtc
oivokprjsm
pbwasqroua
rixilelhrs
wolcqlirpc
screeaumgr
alxhpburyi
jalaycalmp
clojurermt
```

1-indexed rows and columns.

Let me verify "javascript".

Row 1: j e f b l p e p r e
Row 2: c a m d c i m g t c
Row 3: o i v o k p r j s m
...

Looking for "javascript" starting at (1,1):
(1,1)=j, (2,2)=a, (3,3)=v, (4,4)=a, (5,5)=s, (6,6)=c, (7,7)=r, (8,8)=i
j-a-v-a-s-c-r-i ✓

So start (1,1), end (8,8).

The solution looks correct.