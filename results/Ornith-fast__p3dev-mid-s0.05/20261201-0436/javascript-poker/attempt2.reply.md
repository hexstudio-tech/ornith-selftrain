Looking at the failures, I found two bugs:

1. **Missing `'1': 10`** — the card `'10D'` parses `card[0]` as `'1'`, which wasn't in `RANKS`, so the straight returned `undefined` ranks.
2. **Swapped straight/flush categories** — I had straight=5 and flush=4, but a straight must beat a flush, so straight=4 and flush=5.

```
poker.js
```

```javascript
//
// This is only a SKELETON file for the 'Poker' exercise. It's been provided as a
// convenience to get you writing code faster.
//

const RANKS = {
  '2': 2,
  '3': 3,
  '4': 4,
  '5': 5,
  '6': 6,
  '7': 7,
  '8': 8,
  '9': 9,
  '1': 10,
  'T': 10,
  'J': 11,
  'Q': 12,
  'K': 13,
  'A': 14,
};

const parseCard = (card) => {
  const rank = RANKS[card[0]];
  const suit = card[1];
  return { rank, suit };
};

const evaluate = (hand) => {
  const cards = hand.split(' ').map(parseCard);
  const ranks = cards.map((c) => c.rank).sort((a, b) => b - a);
  const suits = cards.map((c) => c.suit);

  const isFlush = suits.every((s) => s === suits[0]);

  const uniqueRanks = [...new Set(ranks)];

  let isStraight = false;
  let straightHigh = 0;

  if (uniqueRanks.length === 5) {
    if (uniqueRanks[0] - uniqueRanks[4] === 4) {
      isStraight = true;
      straightHigh = uniqueRanks[0];
    }
  }

  // Ace-low straight (wheel): A, 2, 3, 4, 5
  if (!isStraight && uniqueRanks.length === 5) {
    const sorted = [...uniqueRanks].sort((a, b) => a - b);
    if (sorted.join(',') === [2, 3, 4, 5, 14].join(',')) {
      isStraight = true;
      straightHigh = 5; // Ace counts as 1
    }
  }

  const rankCount = {};
  ranks.forEach((r) => {
    rankCount[r] = (rankCount[r] || 0) + 1;
  });

  const groups = Object.entries(rankCount)
    .map(([rank, count]) => ({ rank: Number(rank), count }))
    .sort((a, b) => b.count - a.count || b.rank - a.rank);

  let category;
  let tiebreakers;

  if (isStraight && isFlush) {
    category = 8; // Straight Flush
    tiebreakers = [straightHigh];
  } else if (groups[0].count === 4) {
    category = 7; // Four of a Kind
    tiebreakers = [groups[0].rank, groups[1].rank];
  } else if (groups[0].count === 3 && groups[1].count === 2) {
    category = 6; // Full House
    tiebreakers = [groups[0].rank, groups[1].rank];
  } else if (isStraight) {
    category = 4; // Straight
    tiebreakers = [straightHigh];
  } else if (isFlush) {
    category = 5; // Flush
    tiebreakers = [...ranks];
  } else if (groups[0].count === 3) {
    category = 3; // Three of a Kind
    tiebreakers = [groups[0].rank, ...groups.slice(1).map((g) => g.rank)];
  } else if (groups[0].count === 2 && groups[1].count === 2) {
    category = 2; // Two Pair
    tiebreakers = [groups[0].rank, groups[1].rank, groups[2].rank];
  } else if (groups[0].count === 2) {
    category = 1; // One Pair
    tiebreakers = [groups[0].rank, ...groups.slice(1).map((g) => g.rank)];
  } else {
    category = 0; // High Card
    tiebreakers = [...ranks];
  }

  return { category, tiebreakers };
};

const compare = (a, b) => {
  if (a.category !== b.category) return a.category - b.category;
  const len = Math.min(a.tiebreakers.length, b.tiebreakers.length);
  for (let i = 0; i < len; i++) {
    if (a.tiebreakers[i] !== b.tiebreakers[i]) {
      return a.tiebreakers[i] - b.tiebreakers[i];
    }
  }
  return 0;
};

export const bestHands = (hands) => {
  const evaluated = hands.map((h) => ({ e: evaluate(h), original: h }));

  let best = 0;
  for (let i = 1; i < evaluated.length; i++) {
    if (compare(evaluated[i].e, evaluated[best].e) > 0) {
      best = i;
    }
  }

  const result = [];
  for (let i = 0; i < evaluated.length; i++) {
    if (compare(evaluated[i].e, evaluated[best].e) === 0) {
      result.push(hands[i]);
    }
  }

  return result;
};
```