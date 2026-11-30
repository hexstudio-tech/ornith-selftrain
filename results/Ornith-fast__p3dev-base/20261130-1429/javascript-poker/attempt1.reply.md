# Analysis

I need to implement a poker hand evaluator that:
1. Parses each hand into cards
2. Evaluates each hand into a comparable score
3. Finds the best hand(s), returning indices (handling ties)

**Hand rankings** (highest first): straight flush, four of a kind, full house, flush, straight, three of a kind, two pair, one pair, high card.

**Strategy**: Convert each hand into a lexicographically-comparable score array `[category, ...tiebreakers]`. Then find the max score and return all indices matching it.

Key edge cases: the "wheel" straight (A,2,3,4,5) where Ace counts low (high card 5), and proper tie-breaking within each category.

```
poker.js
```

```javascript
//
// This is only a SKELETON file for the 'Poker' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

const rankValues = {
  '2': 2,
  '3': 3,
  '4': 4,
  '5': 5,
  '6': 6,
  '7': 7,
  '8': 8,
  '9': 9,
  '10': 10,
  'J': 11,
  'Q': 12,
  'K': 13,
  'A': 14,
};

function parseHand(hand) {
  return hand
    .split(' ')
    .map((card) => {
      const rank = card.slice(0, -1);
      const suit = card.slice(-1);
      return { rank, suit, value: rankValues[rank] };
    });
}

function evaluate(hand) {
  const cards = parseHand(hand);
  const values = cards.map((c) => c.value).sort((a, b) => a - b);
  const suits = cards.map((c) => c.suit);

  const isFlush = suits.every((s) => s === suits[0]);

  let isStraight = false;
  let straightHigh = 0;
  const uniqueValues = [...new Set(values)];
  if (uniqueValues.length === 5) {
    if (values[4] - values[0] === 4) {
      isStraight = true;
      straightHigh = values[4];
    } else if (
      values[0] === 2 &&
      values[1] === 3 &&
      values[2] === 4 &&
      values[3] === 5 &&
      values[4] === 14
    ) {
      // Wheel: A, 2, 3, 4, 5 — Ace counts low, high card is 5
      isStraight = true;
      straightHigh = 5;
    }
  }

  const counts = {};
  values.forEach((v) => {
    counts[v] = (counts[v] || 0) + 1;
  });
  const groups = Object.entries(counts).map(([v, count]) => ({
    value: parseInt(v, 10),
    count,
  }));
  // Rank by count desc, then value desc — gives ordered groups for tie-breaking
  groups.sort((a, b) => b.count - a.count || b.value - a.value);

  const descValues = [...values].reverse();

  if (isStraight && isFlush) return [8, straightHigh];
  if (groups[0].count === 4) return [7, groups[0].value, groups[1].value];
  if (groups[0].count === 3 && groups[1].count === 2) {
    return [6, groups[0].value, groups[1].value];
  }
  if (isFlush) return [5, ...descValues];
  if (isStraight) return [4, straightHigh];
  if (groups[0].count === 3) {
    return [3, groups[0].value, groups[1].value, groups[2].value];
  }
  if (groups[0].count === 2 && groups[1].count === 2) {
    return [2, groups[0].value, groups[1].value, groups[2].value];
  }
  if (groups[0].count === 2) {
    return [1, groups[0].value, groups[1].value, groups[2].value, groups[3].value];
  }
  return [0, ...descValues];
}

function compareScore(a, b) {
  const len = Math.max(a.length, b.length);
  for (let i = 0; i < len; i++) {
    if (a[i] > b[i]) return 1;
    if (a[i] < b[i]) return -1;
  }
  return 0;
}

export const bestHands = (hands) => {
  const evaluated = hands.map((h) => ({ hand: h, score: evaluate(h) }));

  const bestScore = evaluated.reduce((best, e) => {
    return compareScore(e.score, best.score) > 0 ? e.score : best;
  }, evaluated[0].score);

  const result = [];
  evaluated.forEach((e, i) => {
    if (compareScore(e.score, bestScore) === 0) {
      result.push(i);
    }
  });

  return result;
};
```