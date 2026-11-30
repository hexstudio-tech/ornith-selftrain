Looking at this task, I need to:
1. Parse each poker hand into cards
2. Score each hand based on poker rules (with proper tiebreakers)
3. Compare hands and return the index/indices of the best hand(s), handling ties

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
  '10': 10,
  'J': 11,
  'Q': 12,
  'K': 13,
  'A': 14,
};

const parseHand = (hand) =>
  hand
    .split(' ')
    .map((card) => ({
      rank: RANK_VALUES[card.slice(0, -1)],
      suit: card.slice(-1),
    }));

// Returns a comparable score array: [category, ...tiebreakers]
const scoreHand = (hand) => {
  const cards = parseHand(hand);
  const ranks = cards.map((c) => c.rank).sort((a, b) => b - a);

  const isFlush = cards.length === new Set(cards.map((c) => c.suit)).size;

  const uniqueRanks = [...new Set(ranks)];
  let isStraight = false;
  let straightHigh = 0;

  if (uniqueRanks.length === 5) {
    if (uniqueRanks[0] - uniqueRanks[4] === 4) {
      isStraight = true;
      straightHigh = uniqueRanks[0];
    } else if (uniqueRanks[0] === 14 && uniqueRanks[1] === 5) {
      // Wheel straight: A, 5, 4, 3, 2
      isStraight = true;
      straightHigh = 5;
    }
  }

  const counts = {};
  for (const r of ranks) {
    counts[r] = (counts[r] || 0) + 1;
  }

  // Sort ranks by frequency (desc), then by value (desc)
  const rankByFreq = Object.keys(counts)
    .map(Number)
    .sort((a, b) => counts[b] - counts[a] || b - a);

  const freqCounts = Object.values(counts);

  if (isStraight && isFlush) return [8, straightHigh];
  if (freqCounts[0] === 4) return [7, rankByFreq[0], rankByFreq[1]];
  if (freqCounts[0] === 3 && freqCounts[1] === 2) {
    return [6, rankByFreq[0], rankByFreq[1]];
  }
  if (isFlush) return [5, ...ranks];
  if (isStraight) return [4, straightHigh];
  if (freqCounts[0] === 3) {
    return [3, rankByFreq[0], rankByFreq[1], rankByFreq[2]];
  }
  if (freqCounts[0] === 2 && freqCounts[1] === 2) {
    return [2, rankByFreq[0], rankByFreq[1], rankByFreq[2]];
  }
  if (freqCounts[0] === 2) {
    return [1, rankByFreq[0], rankByFreq[1], rankByFreq[2], rankByFreq[3]];
  }
  return [0, ...ranks];
};

const compareScore = (a, b) => {
  const len = Math.max(a.length, b.length);
  for (let i = 0; i < len; i++) {
    if (a[i] > b[i]) return 1;
    if (a[i] < b[i]) return -1;
  }
  return 0;
};

export const bestHands = (hands) => {
  const scored = hands.map((hand, index) => ({ index, score: scoreHand(hand) }));

  let best = null;
  for (const { score } of scored) {
    if (best === null || compareScore(score, best) > 0) {
      best = score;
    }
  }

  return scored
    .filter(({ score }) => compareScore(score, best) === 0)
    .map(({ index }) => index);
};
```