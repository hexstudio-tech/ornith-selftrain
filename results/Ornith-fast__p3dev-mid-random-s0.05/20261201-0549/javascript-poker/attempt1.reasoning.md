Let me analyze this poker hands problem. I need to implement a function `bestHands` that picks the best hand(s) from a list of poker hands.

Let me think about the poker hand rankings:

1. **High card** - highest card wins
2. **Pair** - two cards of same rank
3. **Two pair** - two different pairs
4. **Three of a kind** - three cards of same rank
5. **Straight** - five consecutive ranks
6. **Flush** - five cards of same suit
7. **Full house** - three of a kind + a pair
8. **Four of a kind** - four cards of same rank
9. **Straight flush** - straight + flush
10. **Royal flush** - highest straight flush (A-K-Q-J-10)

Let me think about how to represent cards and evaluate hands.

Cards are represented like "A5" or "10J" etc. The format is rank followed by suit. Ranks are: A, K, Q, J, 10, 9, 8, 7, 6, 5, 4, 3, 2. Suits are: C (clubs), D (diamonds), H (hearts), S (spades).

Let me write a function to parse a hand into cards, then evaluate each hand to get a comparable value.

Let me think about the ranking system. I'll assign each hand a score that can be compared.

A common approach:
- Each hand gets a list of comparison values. We compare these lists lexicographically.

Let me define:
- Category (0-8 for the 9 hand types, where higher is better). Actually let me use the standard.

Let me think about the structure. Each hand evaluates to:
- `category`: the type of hand (higher = better)
- `tiebreakers`: list of values to break ties, compared in order

Hand categories (higher = better):
- 0: High card
- 1: One pair
- 2: Two pair
- 3: Three of a kind
- 4: Straight
- 5: Flush
- 6: Full house
- 7: Four of a kind
- 8: Straight flush
- (Royal flush is just the highest straight flush)

For tiebreakers, we need to handle each case.

Let me write the parsing:

```javascript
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
```

Wait, for straights, Ace can be low (A-2-3-4-5). So I need to handle that.

Let me parse each card. A card is rank + suit. For "10", it's two characters. Let me handle parsing carefully.

```javascript
function parseCard(card) {
  const suit = card[card.length - 1];
  const rank = card.slice(0, -1);
  return { rank, value: RANK_VALUES[rank], suit };
}
```

Now let me evaluate a hand:

```javascript
function evaluateHand(hand) {
  const cards = hand.split(' ').map(parseCard);
  const values = cards.map(c => c.value).sort((a, b) => b - a); // descending
  const suits = cards.map(c => c.suit);
  
  const isFlush = suits.every(s => s === suits[0]);
  
  // Check straight
  let isStraight = false;
  let straightHigh = 0;
  const sortedValues = [...values].sort((a, b) => a - b);
  
  // Normal straight check
  let isConsecutive = true;
  for (let i = 0; i < values.length - 1; i++) {
    if (values[i] - values[i + 1] !== 1) {
      isConsecutive = false;
      break;
    }
  }
  
  if (isConsecutive) {
    isStraight = true;
    straightHigh = values[0];
  }
  
  // Wheel straight (A-2-3-4-5)
  if (sortedValues[0] === 2 && sortedValues[1] === 3 && sortedValues[2] === 4 && sortedValues[3] === 5 && sortedValues[4] === 14) {
    isStraight = true;
    straightHigh = 5; // Ace is low, so the high card is 5
  }
  
  // Count ranks
  const counts = {};
  for (const v of values) {
    counts[v] = (counts[v] || 0) + 1;
  }
  
  // Group by count
  const groups = Object.entries(counts).map(([rank, count]) => ({ rank: parseInt(rank), count }));
  // Sort by count desc, then rank desc
  groups.sort((a, b) => b.count - a.count || b.rank - a.rank);
  
  ...
}
```

Let me now determine the category and tiebreakers.

Actually, let me think about this more carefully. I'll build a comparison tuple for each hand.

Let me structure it as an array where I can compare element by element.

```javascript
function evaluateHand(hand) {
  const cards = hand.split(' ').map(parseCard);
  const values = cards.map(c => c.value);
  const suits = cards.map(c => c.suit);
  
  const isFlush = suits.every(s => s === suits[0]);
  
  const sortedValues = [...values].sort((a, b) => b - a);
  
  // Straight detection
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
  
  // Wheel
  const isWheel = sortedValues[0] === 14 && sortedValues[1] === 5 && sortedValues[2] === 4 && sortedValues[3] === 3 && sortedValues[4] === 2;
  if (isWheel) {
    isStraight = true;
    straightHigh = 5;
  }
  
  // Count ranks
  const counts = {};
  for (const v of values) {
    counts[v] = (counts[v] || 0) + 1;
  }
  
  const groups = Object.entries(counts).map(([rank, count]) => ({ rank: parseInt(rank), count }));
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
```

Then to find the best hand(s):

```javascript
export const bestHands = (hands) => {
  const evaluated = hands.map((hand, index) => ({ hand, index, score: evaluateHand(hand) }));
  
  let best = evaluated[0];
  for (const e of evaluated) {
    if (compareScores(e.score, best.score) > 0) {
      best = e;
    }
  }
  
  // Find all hands with the same best score
  const bestIndices = [];
  for (const e of evaluated) {
    if (compareScores(e.score, best.score) === 0) {
      bestIndices.push(e.index);
    }
  }
  
  return bestIndices;
};
```

Wait, I need to return the indices of the best hands (0-based). Let me check the problem. The typical exercism poker problem returns an array of indices (0-based) of the best hands.

Let me verify. Yes, in the exercism "poker" exercise, `bestHands` returns an array of indices.

Let me write the compareScores function:

```javascript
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
```

Let me double check the full house tiebreakers. For a full house, the three-of-a-kind rank matters first, then the pair rank. Good.

For two pair, the higher pair first, then lower pair, then the kicker. groups sorted by count desc then rank desc. So groups[0] and groups[1] are the pairs, groups[2] is the kicker. Good.

For one pair, groups[0] is the pair, then groups[1], groups[2], groups[3] are kickers. Good.

For high card, sortedValues are the kickers in descending order. Good.

Let me verify the wheel case. A-2-3-4-5. sortedValues descending would be [14, 5, 4, 3, 2]. isWheel checks sortedValues[0] === 14 && sortedValues[1] === 5 && ... === 4 && 3 && 2. Yes. straightHigh = 5. Good.

Now, let me consider the edge case where the straight is detected via isConsecutive. For A-K-Q-J-10, sortedValues = [14, 13, 12, 11, 10]. isConsecutive is true, straightHigh = 14. Good. This is a royal flush if it's also a flush.

Let me trace through carefully.

Actually, let me reconsider the parsing. The rank "10" — when I do `card.slice(0, -1)`, for "10C" I get "10". Good. For "AC" I get "A". Good.

Let me also handle the RANK_VALUES for "10". Yes I have it.

Let me now also double-check: in the counts object, keys are strings (since object keys are strings). `parseInt(rank)` converts back to number. Good.

Let me write the complete file.

Actually, let me reconsider whether the return should be indices. Let me re-read the task.

"Pick the best hand(s) from a list of poker hands."

The exercism problem returns indices. Let me confirm with the signature `bestHands = (hands) => {...}`. Yes, it returns an array of indices.

Let me finalize.

Let me write clean code:

```javascript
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
  const values = cards.map(c => c.value);
  const suits = cards.map(c => c.suit);

  const isFlush = suits.every(s => s === suits[0]);

  const sortedValues = [...values].sort((a, b) => b - a);

  // Straight detection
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

  const isWheel = sortedValues[0] === 14 && sortedValues[1] === 5 && sortedValues[2] === 4 && sortedValues[3] === 3 && sortedValues[4] === 2;
  if (isWheel) {
    isStraight = true;
    straightHigh = 5;
  }

  // Count ranks
  const counts = {};
  for (const v of values) {
    counts[v] = (counts[v] || 0) + 1;
  }

  const groups = Object.entries(counts).map(([rank, count]) => ({ rank: parseInt(rank), count }));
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
  const evaluated = hands.map((hand, index) => ({ hand, index, score: evaluateHand(hand) }));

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

This looks good. Let me double check the return type. The exercism test expects an array of indices. Let me verify with a known example.

Example: 
```
bestHands(['4S', '5H', '6C', '7D', '8H']) // straight, index 0
```
Only one hand, returns [0].

Example with ties:
```
bestHands(['4D', '5S', '6S', '8D', '3D'], ['4S', '5H', '6C', '7D', '8H'])
```
First is a flush (all diamonds), second is a straight. Flush beats straight, so index 0 wins. Returns [0].

Let me make sure my code handles these.

I think this is correct. Let me also consider potential issue with the `|| 0` in tiebreakers comparison. If one tiebreaker array is shorter... but for the same category, tiebreakers should have the same length. High card: 5 values. One pair: 4. Two pair: 3. Three of a kind: 3. Straight: 1. Flush: 5. Full house: 2. Four of a kind: 2. Straight flush: 1. So within same category, lengths match. The `|| 0` is just a safety.

Wait, there's a subtle issue. In the `compareScores`, if `av` is 0 legitimately (like a tiebreaker of 0)... but ranks are always >= 2, so 0 won't be a legit value. Fine.

Let me finalize this. Let me also make sure I export correctly. The skeleton uses `export const bestHands`. Good.

Let me write the final file.

Actually, I realize I should double check the wheel detection more robustly. What if there are duplicate cards? In valid poker hands there shouldn't be, but let me not worry about that.

The wheel detection: sortedValues[0] === 14 (Ace), sortedValues[1] === 5, sortedValues[2] === 4, sortedValues[3] === 3, sortedValues[4] === 2. This is correct for A-5-4-3-2.

I'm confident in this solution. Let me write it out.

Let me reconsider — should I keep the comment block at the top? The instructions say to reply with the complete new content of every file I change. I'll keep the skeleton comment and replace the function.

Let me write the final version.