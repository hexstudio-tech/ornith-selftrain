The bugs:
1. `'10'` cards parse wrong because `c[0]` gives `'1'` and `c[1]` gives `'0'` instead of rank 10.
2. Four of a kind has only 2 groups (quads + kicker), so `groups[2]`/`groups[3]` were undefined.

poker.js
```js
//
// This is only a SKELETON file for the 'Poker' exercise. It's been provided as a
// convenience to get you writing code faster.
//

const rankValues = {
  '2': 2, '3': 3, '4': 4, '5': 5, '6': 6, '7': 7, '8': 8, '9': 9,
  'T': 10, 'J': 11, 'Q': 12, 'K': 13, 'A': 14
};

const parseCard = (c) => {
  const rankStr = c.startsWith('1') ? '10' : c.slice(0, 1);
  return { rank: rankValues[rankStr], suit: c.slice(-1) };
};

const compareScore = (a, b) => {
  const len = Math.max(a.length, b.length);
  for (let i = 0; i < len; i++) {
    const av = a[i] !== undefined ? a[i] : 0;
    const bv = b[i] !== undefined ? b[i] : 0;
    if (av !== bv) return av - bv;
  }
  return 0;
};

const evaluate = (hand) => {
  const parsed = hand.split(' ').map(parseCard);

  const isFlush = parsed.every((c, i, arr) => i === 0 || arr[i].suit === arr[0].suit);
  const ranks = parsed.map((c) => c.rank).sort((a, b) => b - a);

  // Straight detection
  let isStraight = false;
  let straightHigh = 0;

  let normal = true;
  for (let i = 1; i < ranks.length; i++) {
    if (ranks[i] !== ranks[i - 1] - 1) { normal = false; break; }
  }
  if (normal) { isStraight = true; straightHigh = ranks[0]; }

  // Wheel: A, 5, 4, 3, 2 (Ace acts as low)
  if (!isStraight) {
    const sortedAsc = [...ranks].sort((a, b) => a - b);
    if (sortedAsc.join(',') === '2,3,4,5,14') {
      isStraight = true;
      straightHigh = 5;
    }
  }

  // Rank counts
  const counts = {};
  ranks.forEach((r) => { counts[r] = (counts[r] || 0) + 1; });
  const groups = Object.entries(counts).map(([r, c]) => ({ rank: parseInt(r), count: c }));
  groups.sort((a, b) => b.count - a.count || b.rank - a.rank);

  const kickers = (n) => groups.slice(1, n).map((g) => g.rank);

  let score;

  if (isStraight && isFlush) {
    score = [8, straightHigh];
  } else if (groups[0].count === 4) {
    score = [7, groups[0].rank, groups[1].rank];
  } else if (groups[0].count === 3 && groups[1].count === 2) {
    score = [6, groups[0].rank, groups[1].rank];
  } else if (isFlush) {
    score = [5, ...ranks];
  } else if (isStraight) {
    score = [4, straightHigh];
  } else if (groups[0].count === 3) {
    score = [3, groups[0].rank, ...kickers(4)];
  } else if (groups[0].count === 2 && groups[1].count === 2) {
    score = [2, groups[0].rank, groups[1].rank, groups[2].rank];
  } else if (groups[0].count === 2) {
    score = [1, groups[0].rank, ...kickers(4)];
  } else {
    score = [0, ...ranks];
  }

  return score;
};

export const bestHands = (hands) => {
  const scored = hands.map((hand, idx) => ({ hand, score: evaluate(hand) }));

  let best = null;
  scored.forEach((s) => {
    if (best === null || compareScore(s.score, best) > 0) {
      best = s.score;
    }
  });

  return scored.filter((s) => compareScore(s.score, best) === 0).map((s) => s.hand);
};
```