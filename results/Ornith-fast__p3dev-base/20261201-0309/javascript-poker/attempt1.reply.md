Looking at this problem, I need to:
1. Parse each poker hand into cards with rank values
2. Score each hand based on type (straight flush, four of a kind, etc.) with proper tie-breakers
3. Handle the special "wheel" straight (A-2-3-4-5)
4. Return indices of all hands tied for best

Let me implement this:

poker.js
```javascript
//
// This is only a SKELETON file for the 'Poker' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

const RANK_VALUES = {
  '2': 2,
  '3': 3,
  '4': 4,
  '5': 5,
  '6': 6,
  '7': 7,
  '8': 8,
  '9': 9,
  'T': 10,
  'J': 11,
  'Q': 12,
  'K': 13,
  'A': 14,
};

function evaluate(hand) {
  const cards = hand.split(' ').map((card) => ({
    value: RANK_VALUES[card[0]],
    suit: card[1],
  }));

  const values = cards.map((c) => c.value);
  const suits = cards.map((c) => c.suit);

  const isFlush = new Set(suits).size === 1;

  const sortedValues = [...values].sort((a, b) => b - a);

  const counts = {};
  for (const v of values) {
    counts[v] = (counts[v] || 0) + 1;
  }

  // Group ranks by frequency (desc), then by rank value (desc).
  const groups = Object.keys(counts)
    .map(Number)
    .sort((a, b) => counts[b] - counts[a] || b - a);

  const uniqueValues = [...new Set(values)].sort((a, b) => b - a);

  let isStraight = false;
  let straightHigh = 0;
  if (uniqueValues.length === 5) {
    if (uniqueValues[0] - uniqueValues[4] === 4) {
      isStraight = true;
      straightHigh = uniqueValues[0];
    } else if (uniqueValues[0] === 14 && uniqueValues[1] === 5) {
      // Wheel: A-2-3-4-5, Ace plays low so five is the high card.
      isStraight = true;
      straightHigh = 5;
    }
  }

  let score;
  if (isStraight && isFlush) {
    score = [8, straightHigh];
  } else if (counts[groups[0]] === 4) {
    score = [7, ...groups];
  } else if (counts[groups[0]] === 3 && counts[groups[1]] === 2) {
    score = [6, ...groups];
  } else if (isFlush) {
    score = [5, ...sortedValues];
  } else if (isStraight) {
    score = [4, straightHigh];
  } else if (counts[groups[0]] === 3) {
    score = [3, ...groups];
  } else if (counts[groups[0]] === 2 && counts[groups[1]] === 2) {
    score = [2, ...groups];
  } else if (counts[groups[0]] === 2) {
    score = [1, ...groups];
  } else {
    score = [0, ...sortedValues];
  }

  return score;
}

function compareScore(a, b) {
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    const av = a[i] || 0;
    const bv = b[i] || 0;
    if (av > bv) return 1;
    if (av < bv) return -1;
  }
  return 0;
}

export const bestHands = (hands) => {
  const scores = hands.map(evaluate);
  let best = scores[0];
  for (const score of scores) {
    if (compareScore(score, best) > 0) {
      best = score;
    }
  }
  const result = [];
  for (let i = 0; i < hands.length; i++) {
    if (compareScore(scores[i], best) === 0) {
      result.push(i);
    }
  }
  return result;
};
```