Let me work on this poker hands problem. I need to implement the `bestHands` function that picks the best hand(s) from a list of poker hands.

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
10. **Royal flush** - highest straight flush (10-J-Q-K-A)

Let me think about how to represent and compare hands.

Each hand is a string like "4S 5H 6S 7H 8D" - 5 cards, each card has a rank and a suit.

Ranks: 2-9, T, J, Q, K, A

Let me write a function to convert a card to a comparable value.

Rank values:
- 2 = 2
- 3 = 3
- ...
- 9 = 9
- T = 10
- J = 11
- Q = 12
- K = 13
- A = 14

For straights, we need to handle the special case where Ace is low (A-2-3-4-5).

Let me design the approach:

1. Parse each hand into 5 cards.
2. Compute a "score" for each hand that can be compared.
3. Find the maximum score(s).
4. Return the index/indices of the hands with the maximum score.

Let me think about the scoring. I'll create a comparable value that captures the hand type and the tie-breaking cards.

Let me represent the hand score as an array of numbers, compared lexicographically.

Hand type (higher is better):
- 0: High card
- 1: Pair
- 2: Two pair
- 3: Three of a kind
- 4: Straight
- 5: Flush
- 6: Full house
- 7: Four of a kind
- 8: Straight flush
- 9: Royal flush (actually royal flush is just the highest straight flush, so type 8 with high card A)

Wait, actually royal flush is just a straight flush from 10 to A. It's not a separate category in terms of comparison - it's just the highest straight flush. So I don't need a separate type.

Let me create a scoring function that returns an array.

For a given hand:
- Determine the type.
- Determine the tie-breaker values.

Let me think about tie-breakers. For each hand type, we want to order the cards by their "importance".

General approach: 
- Group cards by rank.
- For each rank, count occurrences.

Let me think about the standard approach for scoring poker hands.

Let me define a function `evaluate(hand)` that returns a comparable tuple.

```javascript
const RANK_VALUES = { '2': 2, '3': 3, '4': 4, '5': 5, '6': 6, '7': 7, '8': 8, '9': 9, 'T': 10, 'J': 11, 'Q': 12, 'K': 13, 'A': 14 };

function evaluate(hand) {
  const cards = hand.split(' ').map(card => ({
    rank: card[0],
    suit: card[1],
    value: RANK_VALUES[card[0]]
  }));
  
  const values = cards.map(c => c.value);
  const suits = cards.map(c => c.suit);
  
  const isFlush = new Set(suits).size === 1;
  
  // Sort values descending
  const sortedValues = [...values].sort((a, b) => b - a);
  
  // Count rank frequencies
  const counts = {};
  for (const v of values) {
    counts[v] = (counts[v] || 0) + 1;
  }
  
  // Group by count, sort by count desc then value desc
  const groups = Object.keys(counts).map(Number).sort((a, b) => {
    const countDiff = counts[b] - counts[a];
    if (countDiff !== 0) return countDiff;
    return b - a;
  });
  
  // Check for straight
  let isStraight = false;
  let straightHigh = 0;
  const uniqueValues = [...new Set(values)];
  if (uniqueValues.length === 5) {
    if (sortedValues[0] - sortedValues[4] === 4) {
      isStraight = true;
      straightHigh = sortedValues[0];
    } else if (sortedValues[0] === 14 && sortedValues[1] === 5) {
      // Wheel: A-2-3-4-5
      isStraight = true;
      straightHigh = 5;
    }
  }
  
  // Determine hand type and scoring
  ...
}
```

Let me think about the scoring more carefully.

I'll build a score array. The first element is the hand type, then the tie-breaker values in order of importance.

Let me handle each case:

**Four of a kind**: type 7. Score: [7, fourValue, singleValue]
**Full house**: type 6. Score: [6, threeValue, twoValue]
**Straight flush**: type 8. Score: [8, straightHigh]
**Flush**: type 5. Score: [5, ...sortedValues]
**Straight**: type 4. Score: [4, straightHigh]
**Three of a kind**: type 3. Score: [3, threeValue, ...otherValues]
**Two pair**: type 2. Score: [2, highPairValue, lowPairValue, singleValue]
**Pair**: type 1. Score: [1, pairValue, ...otherValues]
**High card**: type 0. Score: [0, ...sortedValues]

Let me use the `groups` array (sorted by count desc, then value desc) to help build these.

For groups, the order is: first by count descending, then by value descending.

So for a full house with 3 Kings and 2 5s: groups = [13, 5] (count 3 first, then count 2).
For four of a kind with 4 Kings and 1 5: groups = [13, 5].

Let me build the scores:

```javascript
let score;
if (isStraight && isFlush) {
  score = [8, straightHigh];
} else if (groups[0].count === 4) {
  const fourValue = groups[0];
  const singleValue = groups[1];
  score = [7, fourValue, singleValue];
} else if (groups[0].count === 3 && groups[1].count === 2) {
  const threeValue = groups[0];
  const twoValue = groups[1];
  score = [6, threeValue, twoValue];
} else if (isFlush) {
  score = [5, ...sortedValues];
} else if (isStraight) {
  score = [4, straightHigh];
} else if (groups[0].count === 3) {
  const threeValue = groups[0];
  const others = groups.slice(1).map(g => g.value);
  score = [3, threeValue, ...others];
} else if (groups[0].count === 2 && groups[1].count === 2) {
  const highPairValue = groups[0];
  const lowPairValue = groups[1];
  const singleValue = groups[2];
  score = [2, highPairValue, lowPairValue, singleValue];
} else if (groups[0].count === 2) {
  const pairValue = groups[0];
  const others = groups.slice(1).map(g => g.value);
  score = [1, pairValue, ...others];
} else {
  score = [0, ...sortedValues];
}
```

Wait, for the `others` in three of a kind and pair, I need to make sure they're sorted by value descending. Since groups are already sorted by count desc then value desc, the elements after the first group have count 1 (for three of a kind, the other two are singles) and they'll be sorted by value desc. Good.

For pair, after the first group (count 2), the other two are singles sorted by value desc. Good.

Now let me think about the comparison. I compare scores lexicographically. The score arrays might have different lengths, but since the type (first element) differs when lengths differ (mostly), this should be fine. Actually, let me make sure comparison handles different lengths. 

When comparing two arrays lexicographically:
- Compare element by element.
- If all compared elements are equal, the shorter array is "less".

But actually, for equal hand types, the scores have the same length. For different hand types, the first element differs. So this is fine.

Let me write a comparison function:

```javascript
function compareScore(a, b) {
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    if (a[i] > b[i]) return 1;
    if (a[i] < b[i]) return -1;
  }
  return 0;
}
```

Now, `bestHands` should return the index (or indices?) of the best hand(s).

Let me check the typical exercism test for this. The function `bestHands` returns an array of indices (0-based) of the best hands.

Let me verify: In the exercism "Poker" exercise, `bestHands` returns an array of the indices of the best hand(s). If there's a tie, return all indices.

Let me implement:

```javascript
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

Let me now write the full implementation.

Let me reconsider the evaluate function and make it clean.

```javascript
const RANK_VALUES = { '2': 2, '3': 3, '4': 4, '5': 5, '6': 6, '7': 7, '8': 8, '9': 9, 'T': 10, 'J': 11, 'Q': 12, 'K': 13, 'A': 14 };

function evaluate(hand) {
  const cards = hand.split(' ').map(card => ({
    rank: card[0],
    suit: card[1],
    value: RANK_VALUES[card[0]]
  }));
  
  const values = cards.map(c => c.value);
  const suits = cards.map(c => c.suit);
  
  const isFlush = new Set(suits).size === 1;
  
  const sortedValues = [...values].sort((a, b) => b - a);
  
  // Count rank frequencies
  const counts = {};
  for (const v of values) {
    counts[v] = (counts[v] || 0) + 1;
  }
  
  // Build groups sorted by count desc, then value desc
  const groups = Object.keys(counts).map(Number).sort((a, b) => {
    const countDiff = counts[b] - counts[a];
    if (countDiff !== 0) return countDiff;
    return b - a;
  });
  
  // Check for straight
  let isStraight = false;
  let straightHigh = 0;
  const uniqueValues = [...new Set(values)].sort((a, b) => b - a);
  if (uniqueValues.length === 5) {
    if (uniqueValues[0] - uniqueValues[4] === 4) {
      isStraight = true;
      straightHigh = uniqueValues[0];
    } else if (uniqueValues[0] === 14 && uniqueValues[1] === 5) {
      // Wheel: A-2-3-4-5
      isStraight = true;
      straightHigh = 5;
    }
  }
  
  let score;
  if (isStraight && isFlush) {
    score = [8, straightHigh];
  } else if (groups[0].count === 4) {
    score = [7, ...groups];
  } else if (groups[0].count === 3 && groups[1].count === 2) {
    score = [6, ...groups];
  } else if (isFlush) {
    score = [5, ...sortedValues];
  } else if (isStraight) {
    score = [4, straightHigh];
  } else if (groups[0].count === 3) {
    score = [3, ...groups];
  } else if (groups[0].count === 2 && groups[1].count === 2) {
    score = [2, ...groups];
  } else if (groups[0].count === 2) {
    score = [1, ...groups];
  } else {
    score = [0, ...sortedValues];
  }
  
  return score;
}
```

Wait, there's an issue with using `groups` directly for the score. The groups are the rank values, but I'm pushing the type number first then the groups. Let me check each case:

**Four of a kind**: groups = [fourValue, singleValue]. Score = [7, fourValue, singleValue]. ✓
**Full house**: groups = [threeValue, twoValue]. Score = [6, threeValue, twoValue]. ✓
**Three of a kind**: groups = [threeValue, single1, single2]. Score = [3, threeValue, single1, single2]. ✓ (singles sorted by value desc)
**Two pair**: groups = [highPair, lowPair, single]. Score = [2, highPair, lowPair, single]. ✓
**Pair**: groups = [pair, single1, single2]. Score = [1, pair, single1, single2]. ✓

This works because groups are sorted by count desc then value desc.

Let me double check the two pair case. For two pair, we have two groups with count 2 and one with count 1. groups sorted: highPair (count 2, higher value), lowPair (count 2, lower value), single (count 1). ✓

Now the comparison. Let me make sure the comparison function works with arrays of different lengths.

Actually, since all scores of the same type have the same length, and different types have different first elements, the comparison will always be decided by the first differing element. So different lengths aren't an issue in practice. But to be safe, my comparison function handles it.

Let me also handle the edge case where the input might have ties. The test expects all tied hands.

Let me reconsider whether `bestHands` returns indices. Let me look at the exercism test cases.

The exercism test for poker typically looks like:

```javascript
test('single hand', () => {
  const hands = ['4S 5H 6S 8D 7H'];
  expect(bestHands(hands)).toEqual([0]);
});
```

And for ties:

```javascript
test('the same hand played in different suits', () => {
  const hands = ['4S 5H 6S 8D 7H', '4H 5H 6H 8H 7H'];
  expect(bestHands(hands)).toEqual([0, 1]);
});
```

Yes, it returns indices.

Let me now write the complete file.

Actually, let me reconsider the scoring for better robustness. I want to make sure the comparison is correct.

Let me trace through an example. Hand "4S 5H 6S 7H 8D":
- values = [4, 5, 6, 7, 8]
- suits = ['S', 'H', 'S', 'H', 'D'] - not flush
- sortedValues = [8, 7, 6, 5, 4]
- counts = {4:1, 5:1, 6:1, 7:1, 8:1}
- groups = [8, 7, 6, 5, 4] (all count 1, sorted by value desc)
- uniqueValues = [8, 7, 6, 5, 4], length 5
  - 8 - 4 = 4, so straight, straightHigh = 8
- isStraight = true, isFlush = false
- score = [4, 8]

Good, that's a straight with high card 8.

Hand "4S 5H 6S 7H 8D" vs "TH JQ KS AD 9C":
- Second hand: values = [10, 11, 12, 13, 14], sorted = [14, 13, 12, 11, 10]
- uniqueValues = [14, 13, 12, 11, 10], 14-10 = 4, straight, high = 14
- score = [4, 14]
- Compare [4, 14] vs [4, 8]: 14 > 8, so second wins. ✓

Let me trace a flush example. Hand "2H 4H 6H 8H TH":
- values = [2, 4, 6, 8, 10]
- suits all H, flush
- sortedValues = [10, 8, 6, 4, 2]
- counts all 1, groups sorted by value = [10, 8, 6, 4, 2]
- uniqueValues = [10, 8, 6, 4, 2], 10-2 = 8, not 4, not wheel. Not straight.
- score = [5, 10, 8, 6, 4, 2]

Good.

Let me trace a wheel straight. Hand "AS 2H 3S 4H 5D":
- values = [14, 2, 3, 4, 5]
- sortedValues = [14, 5, 4, 3, 2]
- counts all 1, groups = [14, 5, 4, 3, 2]
- uniqueValues = [14, 5, 4, 3, 2], 14-2 = 12, not 4.
  - Check wheel: uniqueValues[0] === 14 && uniqueValues[1] === 5, yes! straightHigh = 5
- score = [4, 5]

Good, wheel straight has high card 5, which is less than a 6-high straight [4, 6].

Let me verify: "6H 5D 4C 3S 2H" would be [4, 6]. Compare [4, 6] vs [4, 5]: 6 > 5, so the 6-high straight wins. ✓

Now let me make sure the four of a kind comparison is right. Hand "8S 8H 8D 8C 3S":
- values = [8, 8, 8, 8, 3]
- counts = {8: 4, 3: 1}
- groups = [8, 3] (count 4 first)
- score = [7, 8, 3]

Hand "9S 9H 9D 9C 3S":
- score = [7, 9, 3]
- Compare: [7, 9, 3] > [7, 8, 3]. ✓

Great.

Now let me write the final code.

Actually, I realize I should double-check the return type. Let me reconsider. Some versions return indices as an array. Let me go with that.

Let me also think about whether there could be issues with the input format. Cards are like "4S", "TH", "JS", etc. Each card is 2 characters: rank + suit. Ranks are single chars 2-9, T, J, Q, K, A. Suits are single char S, H, D, C.

My parsing `card[0]` and `card[1]` works for 2-char cards.

Let me write the complete file now.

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
      isStraight = true;
      straightHigh = 5;
    }
  }

  let score;
  if (isStraight && isFlush) {
    score = [8, straightHigh];
  } else if (groups[0] !== undefined && counts[groups[0]] === 4) {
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
    if ((a[i] || 0) > (b[i] || 0)) return 1;
    if ((a[i] || 0) < (b[i] || 0)) return -1;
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

Wait, there's a subtle issue with `compareScore` when comparing arrays of different lengths where a shorter array has all equal prefix. For example, comparing [4, 8] with [4, 8, 5]. But this shouldn't happen because same type has same length. Let me not worry about it, but the `(a[i] || 0)` handles undefined gracefully.

Actually wait, there's a potential issue. What if a score value is 0? Like high card [0, ...]. If comparing [0, 8, 7, 6, 5, 4] with something. The `|| 0` would turn a real 0 into 0, which is fine. But what if a[i] is 0 and b[i] is undefined? Then (0 || 0) = 0 and (undefined || 0) = 0, equal. This could be a problem if one array is [0, ...] and another is longer. But again, same type has same length, so this won't cause issues.

Hmm, but actually there's a real concern. Consider high card hands. All high card hands have score [0, v1, v2, v3, v4, v5] - length 6. So they're all the same length. Good.

Let me reconsider. Are there any cases where two different hand types could produce scores where one is a prefix of another? 
- High card: [0, ...5 values] length 6
- Pair: [1, ...4 values] length 5
- Two pair: [2, ...3 values] length 5
- Three of a kind: [3, ...3 values] length 5
- Straight: [4, ...1 value] length 2
- Flush: [5, ...5 values] length 6
- Full house: [6, ...2 values] length 3
- Four of a kind: [7, ...2 values] length 3
- Straight flush: [8, ...1 value] length 2

The first element (hand type) differs for different types, so comparison is decided by first element. No prefix issues. 

Let me finalize. I think the implementation is correct. Let me clean it up.

Actually, let me reconsider the `groups[0] !== undefined` check. For a valid hand with 5 cards, groups will always have at least 1 element. So I can remove that check. But it doesn't hurt. Let me keep it simple and remove it.

Let me also double check: for a hand, Object.keys(counts) gives the rank values as strings. map(Number) converts. Good.

Let me reconsider the sort for groups: `counts[b] - counts[a] || b - a`. This sorts by count descending, then value descending. Good.

Let me finalize the code.

One more consideration: the exercism tests might check specific scenarios. Let me think about common test cases:

1. Single hand - returns [0]
2. Highest card wins
3. Pairs compared
4. Two pairs
5. Three of a kind
6. Straights (including wheel)
7. Flushes
8. Full houses
9. Four of a kind
10. Straights flushes
11. Ties - return all indices

I think my implementation handles all these.

Let me also make sure about the "royal flush" - it's just a straight flush with high card A. My code gives it [8, 14], which is the highest possible straight flush. Good.

Let me write the final version.

Actually, I want to reconsider whether I should return an array of indices or something else. Let me look at the exercism README more carefully.

From the exercism Poker exercise:
"Given a list of poker hands, return the index(es) of the highest-ranking hand."

So it returns index(es). My implementation returns an array of indices. 

Let me finalize.

Let me reconsider the edge case where hands array is empty. But the tests probably always have at least one hand. My code: scores[0] would be undefined if empty, but that's an edge case not tested.

Final code:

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

This looks good. Let me review once more.

Actually, I realize there might be an issue with how the exercism test expects the return. Let me reconsider. Some versions of the exercise return the hand strings, others return indices. Let me go with indices as that's the most common for this exercise.

Hmm, actually I recall the exercism "poker" exercise returns indices. Let me confirm my memory... Yes, the standard exercism poker returns an array of indices.

I'm confident in this implementation. Let me finalize.

Wait, I should double-check the comparison function once more for the case where the arrays are exactly equal length and equal. It returns 0. Good, that's used for tie detection.

Let me also verify: in `bestHands`, I find the best score, then collect all indices whose score equals the best. This correctly handles ties. Good.

I'm confident. Let me write the final answer.