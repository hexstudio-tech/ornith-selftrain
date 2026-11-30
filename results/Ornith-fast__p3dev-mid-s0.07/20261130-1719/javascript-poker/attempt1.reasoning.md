Let me think about the poker hands solver.

I need to implement `bestHands` that takes a list of poker hands and returns the index/indices of the best hand(s).

A poker hand is a string like "4S 5H 6S 7D 8C" or "2H 3H 5H 6H 7H" (flush).

Let me design the algorithm:

1. Parse each hand into 5 cards.
2. Each card: rank + suit.
3. Evaluate the hand: rank, tiebreakers.

Ranks:
- 2-10, J, Q, K, A
- Values: 2=2, ..., 10=10, J=11, Q=12, K=13, A=14

Hand categories (from best to worst):
1. Straight flush
2. Four of a kind
3. Full house
4. Flush
5. Straight
6. Three of a kind
7. Two pair
8. One pair
9. High card

I'll create a scoring function that returns a comparable tuple.

Let me write:

```js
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

const HAND_TYPES = {
  STRAIGHT_FLUSH: 8,
  FOUR_KIND: 7,
  FULL_HOUSE: 6,
  FLUSH: 5,
  STRAIGHT: 4,
  THREE_KIND: 3,
  TWO_PAIR: 2,
  ONE_PAIR: 1,
  HIGH_CARD: 0,
};

const parseHand = (hand) => {
  const cards = hand.trim().split(/\s+/);
  return cards.map((card) => {
    const rank = card.slice(0, -1);
    const suit = card.slice(-1);
    return { rank, suit, value: RANK_VALUES[rank] };
  });
};

const evaluate = (hand) => {
  const cards = parseHand(hand);
  const values = cards.map((c) => c.value).sort((a, b) => b - a);
  const suits = cards.map((c) => c.suit);
  
  const rankCounts = {};
  for (const v of values) {
    rankCounts[v] = (rankCounts[v] || 0) + 1;
  }
  
  // group by count
  const groups = Object.entries(rankCounts)
    .map(([rank, count]) => ({ rank: Number(rank), count }))
    .sort((a, b) => b.count - a.count || b.rank - a.rank);
  
  const isFlush = suits.length === new Set(suits).size;
  
  // Check straight
  let isStraight = false;
  const uniqueVals = [...new Set(values)];
  if (uniqueVals.length === 5) {
    if (uniqueVals[0] - uniqueVals[4] === 4) {
      isStraight = true;
    } else if (uniqueVals[0] === 14 && uniqueVals[1] === 5 && uniqueVals[2] === 4) {
      // wait
    }
  }
  ...
};
```

Let me be careful with the wheel straight (A,2,3,4,5).

For the wheel, values sorted descending: 14, 5, 4, 3, 2.

Let me write the full scoring function.

The score should be a tuple: [category, ...tiebreakers].

For comparison, I'll compare tuples.

Let me write it:

```js
const RANK_VALUES = {
  '2': 2, '3': 3, '4': 4, '5': 5, '6': 6, '7': 7, '8': 8, '9': 9,
  '10': 10, 'J': 11, 'Q': 12, 'K': 13, 'A': 14,
};

export const bestHands = (hands) => {
  const scores = hands.map((hand) => ({ hand, score: evaluate(hand) }));
  
  let best = scores[0].score;
  let bestIndex = 0;
  
  for (let i = 0; i < scores.length; i++) {
    if (compare(scores[i].score, best) > 0) {
      best = scores[i].score;
      bestIndex = i;
    }
  }
  
  // find all with best score
  const result = [];
  for (let i = 0; i < scores.length; i++) {
    if (compare(scores[i].score, best) === 0) {
      result.push(i);
    }
  }
  
  return result;
};
```

Wait, I need to define compare and evaluate.

Let me structure the code:

```js
const RANK_VALUES = { ... };

const evaluate = (hand) => {
  const cards = hand.trim().split(/\s+/).map((card) => {
    const rank = card.slice(0, -1);
    const suit = card.slice(-1);
    return { rank, suit, value: RANK_VALUES[rank] };
  });
  
  const values = cards.map((c) => c.value).sort((a, b) => b - a);
  const suits = cards.map((c) => c.suit);
  
  const rankCounts = {};
  for (const v of values) rankCounts[v] = (rankCounts[v] || 0) + 1;
  
  const groups = Object.entries(rankCounts)
    .map(([rank, count]) => ({ rank: Number(rank), count }))
    .sort((a, b) => b.count - a.count || b.rank - a.rank);
  
  const isFlush = new Set(suits).size === 1;
  
  const uniqueVals = [...new Set(values)].sort((a, b) => b - a);
  
  let isStraight = false;
  let straightHigh = 0;
  if (uniqueVals.length === 5) {
    if (uniqueVals[0] - uniqueVals[4] === 4) {
      isStraight = true;
      straightHigh = uniqueVals[0];
    } else if (uniqueVals[0] === 14 && uniqueVals[1] === 5 && uniqueVals[2] === 4 && uniqueVals[3] === 3 && uniqueVals[4] === 2) {
      isStraight = true;
      straightHigh = 5;
    }
  }
  
  const counts = groups.map((g) => g.count);
  
  let category;
  let tiebreakers;
  
  if (isStraight && isFlush) {
    category = 8;
    tiebreakers = [straightHigh];
  } else if (counts[0] === 4) {
    category = 7;
    tiebreakers = [groups[0].rank, groups[1].rank];
  } else if (counts[0] === 3 && counts[1] === 2) {
    category = 6;
    tiebreakers = [groups[0].rank, groups[1].rank];
  } else if (isFlush) {
    category = 5;
    tiebreakers = values;
  } else if (isStraight) {
    category = 4;
    tiebreakers = [straightHigh];
  } else if (counts[0] === 3) {
    category = 3;
    tiebreakers = [groups[0].rank, groups[1].rank, groups[2].rank];
  } else if (counts[0] === 2 && counts[1] === 2) {
    category = 2;
    tiebreakers = [groups[0].rank, groups[1].rank, groups[2].rank];
  } else if (counts[0] === 2) {
    category = 1;
    tiebreakers = [groups[0].rank, groups[1].rank, groups[2].rank, groups[3].rank];
  } else {
    category = 0;
    tiebreakers = values;
  }
  
  return [category, ...tiebreakers];
};
```

Wait, for the tiebreakers, I need to make sure they're sorted properly.

For four of a kind: [fourRank, kicker]. groups[0] is the four, groups[1] is kicker.

For full house: [tripleRank, pairRank].

For three of a kind: [tripleRank, then kickers sorted descending]. groups[1], groups[2], groups[3] sorted by rank descending - but groups is already sorted by count desc then rank desc, so groups[1], groups[2], groups[3] are the kickers in descending order.

For two pair: [rank1, rank2, kicker].

For one pair: [pairRank, 3 kickers].

Let me make sure the groups sorting is correct. groups sorted by count desc, then rank desc.

For compare function:

```js
const compare = (a, b) => {
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    const av = a[i] || 0;
    const bv = b[i] || 0;
    if (av !== bv) return av - bv;
  }
  return 0;
};
```

Now let me double check the full house and other cases with the groups.

Example: "4H 5H 6H 7H 8H"
values: 8 7 6 5 4
rankCounts: {8:1, 7:1, 6:1, 5:1, 4:1}
groups sorted by count desc (all 1), then rank desc: [8,7,6,5,4]
isFlush = true
isStraight: uniqueVals = [8,7,6,5,4], 8-4=4, straight, high=8
category 8, tiebreakers [8]

Example: "4C 5H 6S 7D 8C"
straight, not flush, category 4, [8]

Example with wheel: "AH 2H 3H 4H 5H"
values: 14,5,4,3,2
rankCounts
groups: [14,5,4,3,2] (all count 1, sorted by rank desc)
isFlush = true
isStraight: uniqueVals = [14,5,4,3,2], 14-2=12 != 4, check wheel: yes, high=5
category 8, [5]

Now let me verify the compare handles everything.

Let me also handle the edge case where hands array is passed.

Let me write the final file.

Actually, let me reconsider the structure and make it clean.

One thing to note: the score comparison. Let me use a proper compare.

Let me finalize.