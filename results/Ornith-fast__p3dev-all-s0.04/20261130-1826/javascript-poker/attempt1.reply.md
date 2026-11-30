I'll implement a complete poker solver that parses hands, evaluates each ranking, and compares them to find the best hand(s).

poker.js
```js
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

function evaluate(hand) {
  const cards = hand.split(' ');
  const parsed = cards.map((c) => ({
    rank: rankValues[c.slice(0, -1)],
    suit: c.slice(-1),
  }));

  const ranks = parsed.map((c) => c.rank).sort((a, b) => b - a);
  const isFlush = parsed.every((c) => c.suit === parsed[0].suit);

  const rankCounts = {};
  for (const r of ranks) {
    rankCounts[r] = (rankCounts[r] || 0) + 1;
  }

  const grouped = Object.entries(rankCounts)
    .map(([r, count]) => ({ rank: +r, count }))
    .sort((a, b) => b.count - a.count || b.rank - a.rank);

  const uniqueRanks = [...new Set(ranks)].sort((a, b) => b - a);

  let isStraight = false;
  let straightHigh = 0;

  if (uniqueRanks.length === 5) {
    if (uniqueRanks[0] - uniqueRanks[4] === 4) {
      isStraight = true;
      straightHigh = uniqueRanks[0];
    } else if (JSON.stringify(uniqueRanks) === JSON.stringify([14, 5, 4, 3, 2])) {
      isStraight = true;
      straightHigh = 5;
    }
  }

  if (isStraight && isFlush) return [8, straightHigh];
  if (grouped[0].count === 4) return [7, grouped[0].rank, grouped[1].rank];
  if (grouped[0].count === 3 && grouped[1].count === 2)
    return [6, grouped[0].rank, grouped[1].rank];
  if (isFlush) return [5, ...ranks];
  if (isStraight) return [4, straightHigh];
  if (grouped[0].count === 3) {
    const kick = grouped.filter((g) => g.count !== 3).map((g) => g.rank);
    return [3, grouped[0].rank, ...kick];
  }
  if (grouped[0].count === 2 && grouped[1].count === 2) {
    const kick = grouped.filter((g) => g.count === 1).map((g) => g.rank);
    return [2, grouped[0].rank, grouped[1].rank, ...kick];
  }
  if (grouped[0].count === 2) {
    const kick = grouped.filter((g) => g.count === 1).map((g) => g.rank);
    return [1, grouped[0].rank, ...kick];
  }
  return [0, ...ranks];
}

function compareScores(a, b) {
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    const av = a[i] ?? 0;
    const bv = b[i] ?? 0;
    if (av > bv) return 1;
    if (av < bv) return -1;
  }
  return 0;
}

export const bestHands = (hands) => {
  const evaluated = hands.map((hand) => ({ hand, score: evaluate(hand) }));

  let best = evaluated[0];
  const results = [best.hand];

  for (let i = 1; i < evaluated.length; i++) {
    const cmp = compareScores(evaluated[i].score, best.score);
    if (cmp > 0) {
      best = evaluated[i];
      results.length = 0;
      results.push(best.hand);
    } else if (cmp === 0) {
      results.push(evaluated[i].hand);
    }
  }

  return results;
};
```