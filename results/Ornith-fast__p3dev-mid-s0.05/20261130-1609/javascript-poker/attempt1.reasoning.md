Let me implement a poker hand evaluator.

Let me think about the poker hand ranking:

1. Royal Flush: A, K, Q, J, 10 all same suit
2. Straight Flush: five consecutive same suit
3. Four of a Kind
4. Full House
5. Flush
6. Straight
7. Three of a Kind
8. Two Pair
9. One Pair
10. High Card

Card values: 2-10, J=11, Q=12, K=13, A=14.

The tricky part is the tie-breaking. Let me write a function that returns a ranking tuple that can be compared.

Let me parse each hand into a comparable value.

Card parsing:
- Split hand into 5 cards.
- Each card: rank + suit.
- rank: 2-9, T=10, J=11, Q=12, K=13, A=14.

Determine:
- isFlush: all same suit.
- sorted ranks descending.
- check straight.

Straight detection: 
- ranks sorted descending.
- check if consecutive.
- Special case: A,5,4,3,2 (wheel) where Ace is low. In that case, treat Ace as 1.

Let me build the ranking tuple. I'll create a function that returns an array of numbers for comparison.

Let me write:

```js
const rankValues = {
  '2': 2, '3': 3, '4': 4, '5': 5, '6': 6, '7': 7, '8': 8, '9': 9,
  'T': 10, 'J': 11, 'Q': 12, 'K': 13, 'A': 14
};

export const bestHands = (hands) => {
  const scored = hands.map((hand, idx) => ({ hand, idx, score: evaluate(hand) }));
  // find max
  let best = -1;
  const results = [];
  scored.forEach((s) => {
    if (s.score > best) {
      best = s.score;
    }
  });
  return scored.filter(s => arraysEqual(s.score, best)).map(s => s.hand);
};
```

Wait, I need to compare arrays. Let me write a comparison.

Actually, let me make the score an array and write a compare function.

```js
const compareScore = (a, b) => {
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    const av = a[i] || 0;
    const bv = b[i] || 0;
    if (av !== bv) return av - bv;
  }
  return 0;
};
```

Now evaluate:

```js
const evaluate = (hand) => {
  const cards = hand.split(' ');
  const parsed = cards.map(c => ({
    rank: rankValues[c[0]],
    suit: c[1]
  }));
  
  const isFlush = parsed.every((c, i, arr) => i === 0 || arr[i].suit === arr[0].suit);
  
  const ranks = parsed.map(c => c.rank).sort((a, b) => b - a);
  
  // straight detection
  let isStraight = false;
  let straightHigh = 0;
  
  // check normal straight
  let normal = true;
  for (let i = 1; i < ranks.length; i++) {
    if (ranks[i] !== ranks[i-1] - 1) normal = false;
  }
  if (normal) { isStraight = true; straightHigh = ranks[0]; }
  
  // wheel
  if (!isStraight) {
    // check A,5,4,3,2
    const sortedAsc = [...ranks].sort((a,b)=>a-b);
    if (sortedAsc.join(',') === '2,3,4,5,14') {
      isStraight = true;
      straightHigh = 5;
    }
  }
  
  // count ranks
  const counts = {};
  ranks.forEach(r => counts[r] = (counts[r] || 0) + 1);
  
  // group by count
  const groups = Object.entries(counts).map(([r, c]) => ({ rank: parseInt(r), count: c }));
  // sort by count desc, then rank desc
  groups.sort((a, b) => b.count - a.count || b.rank - a.rank);
  
  const category = ...;
```

Let me determine category and build score.

Category numbers (higher = better):
- Straight Flush: 8
- Four of a Kind: 7
- Full House: 6
- Flush: 5
- Straight: 4
- Three of a Kind: 3
- Two Pair: 2
- One Pair: 1
- High Card: 0

Now build score arrays.

Straight Flush: [8, straightHigh]
Four of a kind: [7, quad rank, kicker]
  groups: [4-count, then kicker]
Full house: [6, trip rank, pair rank]
Flush: [5, ranks desc]
Straight: [4, straightHigh]
Three of a kind: [3, trip rank, kickers desc]
Two pair: [2, high pair, low pair, kicker]
One pair: [1, pair, kickers desc]
High card: [0, ranks desc]

Let me code this carefully.

For four of a kind, groups sorted: first is quad, rest kickers.
For full house: groups[0] trip, groups[1] pair.
For three of a kind: groups[0] trip, then kickers (groups[1..]).
For two pair: groups[0], groups[1] pairs, groups[2] kicker.
For one pair: groups[0] pair, rest kickers.

Let me write it.

```js
const rankValues = {
  '2': 2, '3': 3, '4': 4, '5': 5, '6': 6, '7': 7, '8': 8, '9': 9,
  'T': 10, 'J': 11, 'Q': 12, 'K': 13, 'A': 14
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
  const parsed = hand.split(' ').map(c => ({
    rank: rankValues[c[0]],
    suit: c[1]
  }));

  const isFlush = parsed.every((c, i, arr) => i === 0 || arr[i].suit === arr[0].suit);
  const ranks = parsed.map(c => c.rank).sort((a, b) => b - a);

  let isStraight = false;
  let straightHigh = 0;

  let normal = true;
  for (let i = 1; i < ranks.length; i++) {
    if (ranks[i] !== ranks[i - 1] - 1) { normal = false; break; }
  }
  if (normal) { isStraight = true; straightHigh = ranks[0]; }

  if (!isStraight) {
    const sortedAsc = [...ranks].sort((a, b) => a - b);
    if (sortedAsc.join(',') === '2,3,4,5,14') {
      isStraight = true;
      straightHigh = 5;
    }
  }

  const counts = {};
  ranks.forEach(r => { counts[r] = (counts[r] || 0) + 1; });
  const groups = Object.entries(counts).map(([r, c]) => ({ rank: parseInt(r), count: c }));
  groups.sort((a, b) => b.count - a.count || b.rank - a.rank);

  let score;
  const kickers = (n) => groups.slice(1, n).map(g => g.rank);

  if (isStraight && isFlush) {
    score = [8, straightHigh];
  } else if (groups[0].count === 4) {
    score = [7, groups[0].rank, groups[1].rank, groups[2].rank, groups[3].rank];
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
  const scored = hands.map((hand, idx) => ({ hand, idx, score: evaluate(hand) }));
  let best = null;
  let bestIdx = -1;
  const results = [];
  scored.forEach((s) => {
    if (best === null || compareScore(s.score, best) > 0) {
      best = s.score;
    }
  });
  return scored.filter(s => compareScore(s.score, best) === 0).map(s => s.hand);
};
```

Wait, I need to handle the tie-breaking by index? The problem says "Pick the best hand(s)". Typically when there's a tie, return all hands with the best score. The order should match input order. Let me keep the filter in order.

Actually, let me reconsider whether to return indices or hands. The test expects hands (strings). Let me return the hand strings.

Let me double check the wheel case. ranks sorted desc for A,5,4,3,2 = [14,5,4,3,2]. sortedAsc = [2,3,4,5,14]. join = "2,3,4,5,14". Correct.

Let me verify four of a kind output. E.g. "4s 4h 4d 5c 2h" → ranks [4,4,4,5,2] sorted desc [5,4,4,4,2]. counts: 5→1, 4→3, 2→1. groups: [4:3, 5:1, 2:1] sorted by count desc then rank desc: [rank4 count3, rank5 count1, rank2 count1]. groups[0].count=3, groups[1].count=1 → three of a kind. score = [3, 4, 5, 2]. Good.

Now let me finalize.

Let me also double-check the `kickers` function returns groups.slice(1, n).map. For three of a kind, kickers(4) returns groups[1], groups[2] (2 kickers). Good. For one pair, kickers(4) returns groups[1], groups[2], groups[3] (3 kickers). Good.

The compareScore handles arrays of different lengths by padding with 0.

Let me write the final file.