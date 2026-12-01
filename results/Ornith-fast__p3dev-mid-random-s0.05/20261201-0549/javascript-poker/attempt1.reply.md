# Analysis

I need to implement `bestHands` which evaluates each poker hand, ranks them, and returns the index/indices of the best hand(s).

My approach:
1. **Parse** each card into rank value + suit.
2. **Evaluate** each hand into a `{ category, tiebreakers }` score where higher category = better hand, and tiebreakers break ties lexicographically.
3. **Compare** scores and collect all hands tied for best.

I handle the special "wheel" straight (A-2-3-4-5) where Ace plays low, and royal flush is just the top straight flush.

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

function parseCard(card) {
  const suit = card[card.length - 1];
  const rank = card.slice(0, -1);
  return { rank, value: RANK_VALUES[rank], suit };
}

function evaluateHand(hand) {
  const cards = hand.split(' ').map(parseCard);
  const values = cards.map((c) => c.value);
  const suits = cards.map((c) => c.suit);

  const isFlush = suits.every((s) => s === suits[0]);

  const sortedValues = [...values].sort((a, b) => b - a);

  // Straight detection (including the wheel A-2-3-4-5)
  let isStraight = false;
  let straightHigh = 0;

  let isConsecutive = true;
  for (let i = 0; i < values.length - 1; i++) {
    if (sortedValues[i] - sortedValues[i + 1] !== 1) {
      isConsecutive = false;
      break;
    }
  }

  if (isConsecutive) {
    isStraight = true;
    straightHigh = sortedValues[0];
  }

  const isWheel =
    sortedValues[0] === 14 &&
    sortedValues[1] === 5 &&
    sortedValues[2] === 4 &&
    sortedValues[3] === 3 &&
    sortedValues[4] === 2;
  if (isWheel) {
    isStraight = true;
    straightHigh = 5;
  }

  // Count ranks
  const counts = {};
  for (const v of values) {
    counts[v] = (counts[v] || 0) + 1;
  }

  const groups = Object.entries(counts).map(([rank, count]) => ({
    rank: parseInt(rank),
    count,
  }));
  groups.sort((a, b) => b.count - a.count || b.rank - a.rank);

  let category;
  let tiebreakers;

  if (isStraight && isFlush) {
    category = 8;
    tiebreakers = [straightHigh];
  } else if (groups[0].count === 4) {
    category = 7;
    tiebreakers = [groups[0].rank, groups[1].rank];
  } else if (groups[0].count === 3 && groups[1].count === 2) {
    category = 6;
    tiebreakers = [groups[0].rank, groups[1].rank];
  } else if (isFlush) {
    category = 5;
    tiebreakers = sortedValues;
  } else if (isStraight) {
    category = 4;
    tiebreakers = [straightHigh];
  } else if (groups[0].count === 3) {
    category = 3;
    tiebreakers = [groups[0].rank, groups[1].rank, groups[2].rank];
  } else if (groups[0].count === 2 && groups[1].count === 2) {
    category = 2;
    tiebreakers = [groups[0].rank, groups[1].rank, groups[2].rank];
  } else if (groups[0].count === 2) {
    category = 1;
    tiebreakers = [groups[0].rank, groups[1].rank, groups[2].rank, groups[3].rank];
  } else {
    category = 0;
    tiebreakers = sortedValues;
  }

  return { category, tiebreakers };
}

function compareScores(a, b) {
  if (a.category !== b.category) {
    return a.category - b.category;
  }
  for (let i = 0; i < Math.max(a.tiebreakers.length, b.tiebreakers.length); i++) {
    const av = a.tiebreakers[i] || 0;
    const bv = b.tiebreakers[i] || 0;
    if (av !== bv) {
      return av - bv;
    }
  }
  return 0;
}

export const bestHands = (hands) => {
  const evaluated = hands.map((hand, index) => ({
    hand,
    index,
    score: evaluateHand(hand),
  }));

  let best = evaluated[0];
  for (const e of evaluated) {
    if (compareScores(e.score, best.score) > 0) {
      best = e;
    }
  }

  const bestIndices = [];
  for (const e of evaluated) {
    if (compareScores(e.score, best.score) === 0) {
      bestIndices.push(e.index);
    }
  }

  return bestIndices;
};
```