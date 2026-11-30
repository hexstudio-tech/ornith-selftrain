Let me analyze this poker hands task. I need to implement a `bestHands` function that picks the best hand(s) from a list of poker hands.

Let me recall the poker hand rankings from Wikipedia:

1. **High card** - two hands have the same number of made hands; the highest ranked card in each hand is compared; if the highest cards tie, compare the next highest, and so on.

2. **One pair** - hands with exactly one pair are ranked first by the total number of matching cards, then by the kicker.

3. **Two pair** - hands with two pairs are ranked first by their largest pair, then by their smallest pair, then by the kicker.

4. **Three of a kind** - hands with three of a kind are ranked first by the total number of matching cards, then by the kicker.

5. **Straight** - hands that make a straight are ranked by the highest ranked card in the hand.

6. **Flush** - hands that make a flush are ranked by the highest ranked card in the hand.

7. **Full house** - hands that make a full house are ranked first by the total number of matching cards, then by the second matching group.

8. **Four of a kind** - hands that make four of a kind are ranked first by the total number of matching cards, then by the kicker.

9. **Straight flush** - hands that make a straight flush are ranked by the highest ranked card in the hand.

10. **Royal flush** - a straight flush from 10 through Ace. (Actually royal flush is just the highest straight flush.)

The tie-breaking rules:
- If two hands have the same rank, the winner is determined by comparing the relevant cards.

Let me think about the comparison logic. Each hand can be evaluated into a ranking that can be compared.

A common approach: convert each hand into a score array that can be compared lexicographically.

Let me define the hand representation. Each hand is a string like "4S 5H 6C 7D 8H" or "AS KS QS JS 10D".

Cards: 
- Ranks: 2-10, J, Q, K, A
- Suits: C, D, H, S

Let me map ranks to values:
- 2-9: 2-9
- 10: 10
- J: 11
- Q: 12
- K: 13
- A: 14

For straights, Ace can be low (A, 2, 3, 4, 5), so the Ace becomes 1 in that case (wheel).

Let me write a function to evaluate a hand and return a comparable score.

The score should be an array where:
- First element: hand category (0 = high card, 1 = one pair, ..., 8 = straight flush, 9 = royal flush... actually royal flush is just a straight flush with high card Ace).

Wait, let me reconsider. Royal flush is technically a straight flush. Let me just categorize straight flush and royal flush the same, since a royal flush is the highest possible straight flush.

Actually, let me look at the standard categorization:
- 8: Straight flush (including royal flush)
- 7: Four of a kind
- 6: Full house
- 5: Flush
- 4: Straight
- 3: Three of a kind
- 2: Two pair
- 1: One pair
- 0: High card

Let me write the evaluation function.

```javascript
const rankValues = {
  '2': 2, '3': 3, '4': 4, '5': 5, '6': 6, '7': 7, '8': 8, '9': 10, '10': 10, 'J': 11, 'Q': 12, 'K': 13, 'A': 14
};
```

Wait, '9' should be 9, not 10. Let me fix:
```javascript
const rankValues = {
  '2': 2, '3': 3, '4': 4, '5': 5, '6': 6, '7': 7, '8': 8, '9': 9, '10': 10, 'J': 11, 'Q': 12, 'K': 13, 'A': 14
};
```

Now, parse a hand into an array of [rank, suit] pairs.

```javascript
function parseHand(hand) {
  return hand.split(' ').map(card => {
    const rank = card.slice(0, -1);
    const suit = card.slice(-1);
    return { rank, suit, value: rankValues[rank] };
  });
}
```

Now evaluate:

```javascript
function evaluate(hand) {
  const cards = parseHand(hand);
  const values = cards.map(c => c.value).sort((a, b) => a - b);
  const suits = cards.map(c => c.suit);
  
  const isFlush = suits.every(s => s === suits[0]);
  
  // Check straight
  let isStraight = false;
  let straightHigh = 0;
  
  const uniqueValues = [...new Set(values)];
  if (uniqueValues.length === 5) {
    // Normal straight
    if (values[4] - values[0] === 4) {
      isStraight = true;
      straightHigh = values[4];
    }
    // Wheel (A, 2, 3, 4, 5)
    else if (values[0] === 2 && values[1] === 3 && values[2] === 4 && values[3] === 5 && values[4] === 14) {
      isStraight = true;
      straightHigh = 5;
    }
  }
  
  // Count occurrences
  const counts = {};
  values.forEach(v => {
    counts[v] = (counts[v] || 0) + 1;
  });
  
  // Group by count
  const groups = Object.entries(counts).map(([v, count]) => ({ value: parseInt(v), count }));
  // Sort by count desc, then value desc
  groups.sort((a, b) => b.count - a.count || b.value - a.value);
  
  if (isStraight && isFlush) {
    return [8, straightHigh];
  }
  if (groups[0].count === 4) {
    return [7, groups[0].value, groups[1].value];
  }
  if (groups[0].count === 3 && groups[1].count === 2) {
    return [6, groups[0].value, groups[1].value];
  }
  if (isFlush) {
    return [5, ...values.reverse()]; // high to low
  }
  if (isStraight) {
    return [4, straightHigh];
  }
  if (groups[0].count === 3) {
    return [3, groups[0].value, groups[1].value, groups[2].value];
  }
  if (groups[0].count === 2 && groups[1].count === 2) {
    return [2, groups[0].value, groups[1].value, groups[2].value];
  }
  if (groups[0].count === 2) {
    return [1, groups[0].value, groups[1].value, groups[2].value, groups[3].value];
  }
  return [0, ...values.reverse()];
}
```

Hmm, wait, for the flush and high card, I need the values in descending order for comparison. Let me be careful.

Actually, let me reconsider. For a flush, the ranking is by the highest card. So I should return values in descending order. Similarly for high card.

Let me use a cleaner approach.

Actually, let me reconsider the whole thing. Let me build the score array carefully.

For each hand, I'll produce a score array. Comparing two score arrays lexicographically gives the winner.

Let me redo:

```javascript
function evaluate(hand) {
  const cards = parseHand(hand);
  const values = cards.map(c => c.value).sort((a, b) => a - b);
  const suits = cards.map(c => c.suit);
  
  const isFlush = suits.every(s => s === suits[0]);
  
  let isStraight = false;
  let straightHigh = 0;
  
  const uniqueValues = [...new Set(values)];
  if (uniqueValues.length === 5) {
    if (values[4] - values[0] === 4) {
      isStraight = true;
      straightHigh = values[4];
    } else if (values[0] === 2 && values[1] === 3 && values[2] === 4 && values[3] === 5 && values[4] === 14) {
      isStraight = true;
      straightHigh = 5;
    }
  }
  
  const counts = {};
  values.forEach(v => {
    counts[v] = (counts[v] || 0) + 1;
  });
  
  const groups = Object.entries(counts).map(([v, count]) => ({ value: parseInt(v), count }));
  groups.sort((a, b) => b.count - a.count || b.value - a.value);
  
  const descValues = [...values].reverse();
  
  if (isStraight && isFlush) {
    return [8, straightHigh];
  }
  if (groups[0].count === 4) {
    return [7, groups[0].value, groups[1].value];
  }
  if (groups[0].count === 3 && groups[1].count === 2) {
    return [6, groups[0].value, groups[1].value];
  }
  if (isFlush) {
    return [5, ...descValues];
  }
  if (isStraight) {
    return [4, straightHigh];
  }
  if (groups[0].count === 3) {
    return [3, groups[0].value, groups[1].value, groups[2].value];
  }
  if (groups[0].count === 2 && groups[1].count === 2) {
    return [2, groups[0].value, groups[1].value, groups[2].value];
  }
  if (groups[0].count === 2) {
    return [1, groups[0].value, groups[1].value, groups[2].value, groups[3].value];
  }
  return [0, ...descValues];
}
```

Now for comparing two scores:

```javascript
function compareScore(a, b) {
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    if (a[i] > b[i]) return 1;
    if (a[i] < b[i]) return -1;
  }
  return 0;
}
```

Then bestHands:

```javascript
export const bestHands = (hands) => {
  const scores = hands.map(h => ({ hand: h, score: evaluate(h) }));
  let best = scores[0];
  for (const s of scores) {
    if (compareScore(s.score, best.score) > 0) {
      best = s;
    }
  }
  // Find all hands with the best score
  const result = [];
  for (const s of scores) {
    if (compareScore(s.score, best.score) === 0) {
      result.push(hands.indexOf(s.hand));
    }
  }
  return result;
};
```

Wait, there's a subtlety. The result should be indices. Let me check the test expectations. Typically the bestHands function returns an array of indices of the best hands.

Let me reconsider the indexOf issue - if there are duplicate hands, indexOf would return the first. Let me use a cleaner approach.

```javascript
export const bestHands = (hands) => {
  const evaluated = hands.map(h => ({ hand: h, score: evaluate(h) }));
  const bestScore = evaluated.reduce((best, e) => {
    return compareScore(e.score, best.score) > 0 ? e.score : best;
  }, evaluated[0].score);
  
  const result = [];
  evaluated.forEach((e, i) => {
    if (compareScore(e.score, bestScore) === 0) {
      result.push(i);
    }
  });
  return result;
};
```

This is cleaner.

Let me double-check the tie-breaking logic with some examples.

Example: "4S 5H 6C 7D 8H" vs "5S 6H 7C 8D 9H"
- First is a straight 4-8, high card 8. Score: [4, 8]
- Second is a straight 5-9, high card 9. Score: [4, 9]
- Second wins. Correct.

Example: "4S 5H 6C 7D 8H" vs "4H 5D 6S 7C 9S"
- First: straight 4-8, high 8. Score [4, 8]
- Second: straight 5-9, high 9. Score [4, 9]
- Second wins.

Hmm wait, that's the second being 5-9 which is higher. Correct.

Let me think about a full house example.
"9H 9S 9D 5C 5H" - full house, nines over fives. Score [6, 9, 5]
"9D 9S 9H 6C 6H" - full house, nines over sixes. Score [6, 9, 6]
Second wins. Correct.

Let me think about the wheel straight. "AH 2D 3S 4C 5H" - wheel straight, high card 5. Score [4, 5]
"5S 6H 7C 8D 9H" - straight high 9. Score [4, 9]
Second wins. Correct.

But "AH 2D 3S 4C 5H" (wheel) vs "2H 3D 4S 5C 6H" (high 6): wheel score [4,5], second [4,6]. Second wins. Correct.

Now let me think about the case where the wheel beats a lower... no, wheel is the lowest straight at high card 5.

Let me verify the four of a kind. "9H 9S 9D 9C 5H" - four nines. Score [7, 9, 5]
"9D 9S 9H 9H 5C" - wait can't have duplicate suits. Let me not worry about that.

Let me also handle the edge case where hands array might be empty. But probably not needed.

Let me reconsider the rank parsing. What about "10"? The card "10D" - rank is "10", suit is "D". `card.slice(0, -1)` = "10", `card.slice(-1)` = "D". Good.

Let me also make sure the rankValues handles "10" correctly. Yes.

Now, let me reconsider the flush comparison. For a flush, I return [5, ...descValues]. The descValues are sorted descending. Good.

For high card, same.

Let me reconsider the two pair case. "9H 9S 5D 5C 2H" - two pair, nines and fives, kicker 2. 
groups sorted by count desc then value desc: [{9,2}, {5,2}, {2,1}]
Score [2, 9, 5, 2]. Correct.

Another: "9H 9S 5D 5C 2S" vs "9D 9H 5S 5C 3H"
First: [2, 9, 5, 2], Second: [2, 9, 5, 3]. Second wins. Correct.

Now let me reconsider one pair. "AH AS KD 5C 2H" - one pair aces.
groups: [{14,2}, {13,1}, {5,1}, {2,1}]
Score [1, 14, 13, 5, 2]. Correct.

Now let me reconsider the sort stability for groups. When counts are equal, sort by value desc. When I have, say, three of a kind plus two singletons, groups[0] is the trip, groups[1] and groups[2] are kickers sorted by value desc. Good.

Wait, for three of a kind, I return [3, groups[0].value, groups[1].value, groups[2].value]. groups[1] and groups[2] are the two kickers. Since groups are sorted by count desc then value desc, groups[1] has the higher kicker. Good.

Let me also double check: for a hand like "AH KD QC JC 9H" (high card ace), groups all have count 1. Sorted by value desc: [{14,1},{13,1},{12,1},{11,1},{9,1}]. Score [0, 14, 13, 12, 11, 9]. Correct.

Now let me finalize the code. Let me also think about whether the return should be indices as numbers. Yes, based on typical exercism tests.

Let me reconsider - the exercism Poker test. Let me recall the test cases.

The test expects bestHands to return an array of indices (0-based) of the winning hands.

Let me write the final code.

Actually, let me reconsider the straight detection more carefully. The condition `values[4] - values[0] === 4` works when all values are unique (which they are since uniqueValues.length === 5). For example, 4,5,6,7,8: 8-4=4. Good. 10,11,12,13,14 (T,J,Q,K,A): 14-10=4. Good.

But wait, what about 2,3,4,5,14 (wheel)? 14-2=12, not 4. So it falls to the else branch. Good.

Let me also handle a potential issue: what if values has duplicates but uniqueValues.length is 5? That can't happen since if there are 5 cards and 5 unique values, all are unique.

Actually wait, what if there are fewer than 5 cards? The problem guarantees 5 cards per hand.

Let me also reconsider: I compute uniqueValues.length === 5 for straight check. But I should make sure values has 5 elements. Yes.

Let me finalize.

Actually, I realize there might be an issue with how I handle the wheel. Let me re-examine. For the wheel A,2,3,4,5, the sorted values are [2,3,4,5,14]. The check `values[0] === 2 && values[1] === 3 && values[2] === 4 && values[3] === 5 && values[4] === 14`. Correct. And straightHigh = 5 (since 5 is the highest card in the wheel). Correct.

Let me write the complete file.

```javascript
//
// This is only a SKELETON file for the 'Poker' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

const rankValues = {
  '2': 2, '3': 3, '4': 4, '5': 5, '6': 6, '7': 7, '8': 8, '9': 9,
  '10': 10, 'J': 11, 'Q': 12, 'K': 13, 'A': 14,
};

function parseHand(hand) {
  return hand.split(' ').map((card) => {
    const rank = card.slice(0, -1);
    const suit = card.slice(-1);
    return { rank, suit, value: rankValues[rank] };
  });
}

function evaluate(hand) {
  const cards = parseHand(hand);
  const values = cards.map((c) => c.value).sort((a, b) => a - b);
  const suits = cards.map((c) => c.suit);

  const isFlush = suits.every((s) => s === suits[0]);

  let isStraight = false;
  let straightHigh = 0;
  const uniqueValues = [...new Set(values)];
  if (uniqueValues.length === 5) {
    if (values[4] - values[0] === 4) {
      isStraight = true;
      straightHigh = values[4];
    } else if (
      values[0] === 2 &&
      values[1] === 3 &&
      values[2] === 4 &&
      values[3] === 5 &&
      values[4] === 14
    ) {
      isStraight = true;
      straightHigh = 5;
    }
  }

  const counts = {};
  values.forEach((v) => {
    counts[v] = (counts[v] || 0) + 1;
  });
  const groups = Object.entries(counts).map(([v, count]) => ({ value: parseInt(v), count }));
  groups.sort((a, b) => b.count - a.count || b.value - a.value);

  const descValues = [...values].reverse();

  if (isStraight && isFlush) return [8, straightHigh];
  if (groups[0].count === 4) return [7, groups[0].value, groups[1].value];
  if (groups[0].count === 3 && groups[1].count === 2) return [6, groups[0].value, groups[1].value];
  if (isFlush) return [5, ...descValues];
  if (isStraight) return [4, straightHigh];
  if (groups[0].count === 3) return [3, groups[0].value, groups[1].value, groups[2].value];
  if (groups[0].count === 2 && groups[1].count === 2) return [2, groups[0].value, groups[1].value, groups[2].value];
  if (groups[0].count === 2) return [1, groups[0].value, groups[1].value, groups[2].value, groups[3].value];
  return [0, ...descValues];
}

function compareScore(a, b) {
  const len = Math.max(a.length, b.length);
  for (let i = 0; i < len; i++) {
    if (a[i] > b[i]) return 1;
    if (a[i] < b[i]) return -1;
  }
  return 0;
}

export const bestHands = (hands) => {
  const evaluated = hands.map((h) => ({ hand: h, score: evaluate(h) }));
  const bestScore = evaluated.reduce((best, e) => {
    return compareScore(e.score, best.score) > 0 ? e.score : best;
  }, evaluated[0].score);

  const result = [];
  evaluated.forEach((e, i) => {
    if (compareScore(e.score, bestScore) === 0) {
      result.push(i);
    }
  });
  return result;
};
```

This looks good. Let me double check the edge cases once more.

Wait, I want to reconsider the tie-breaking for the case where the reduce starts with evaluated[0].score. If all hands tie, it returns the first score, and all indices are added. Good.

Let me reconsider whether there could be an issue with the `groups` array when there are exactly 5 distinct cards (high card). groups has 5 elements, all count 1. The final return [0, ...descValues]. But wait, I don't use groups for the high card case. I use descValues. That's fine and equivalent.

Actually, for high card, descValues is the sorted descending values, which is correct.

Hmm, but let me reconsider: for the high card case, should I use groups or descValues? They're equivalent since all counts are 1. descValues is simpler. Good.

Let me reconsider the two pair case. If we have two pair, groups = [{highPair,2}, {lowPair,2}, {kicker,1}]. I return [2, groups[0].value, groups[1].value, groups[2].value]. Correct.

One pair: groups = [{pair,2}, {k1,1}, {k2,1}, {k3,1}]. Return [1, groups[0].value, groups[1].value, groups[2].value, groups[3].value]. Since groups sorted by count desc then value desc, groups[1..3] are kickers sorted desc. Correct.

Three of a kind: groups = [{trip,3}, {k1,1}, {k2,1}]. Return [3, groups[0].value, groups[1].value, groups[2].value]. Correct.

Full house: groups = [{trip,3}, {pair,2}]. Return [6, groups[0].value, groups[1].value]. Correct.

Four of a kind: groups = [{quad,4}, {kicker,1}]. Return [7, groups[0].value, groups[1].value]. Correct.

Great, the logic is sound.

Let me reconsider the comparison function once more. For scores of different lengths, e.g., [8, 5] vs [8, 5, ...]. Actually straight flush and royal flush both return [8, high]. So they're the same length. The different categories have different first elements, so comparison stops at index 0 mostly. Fine.

Actually, there's a subtle issue: what if one score is [8, 14] (royal/straight flush) and we compare with [8, 13]? compareScore returns 1 for [8,14]. Correct.

I think this is solid. Let me also make sure I handle the case where hands could be empty - but the problem probably always has at least one hand. If empty, evaluated[0] is undefined and it would throw. But that's an edge case not typically tested. Let me not worry.

Let me finalize the code. I'm confident in this solution.

Actually, let me reconsider one thing about the exercise. Some versions of this exercise expect the output to be indices. Let me verify by recalling the exercism test.

The exercism "Poker" test in JavaScript:
```javascript
describe('Poker', () => {
  test('the highest hand', () => {
    const hands = [
      ['4S', '5H', '6C', '7D', '8H'],
      ['5S', '6H', '7C', '8D', '9H'],
    ];
    expect(bestHands(hands)).toEqual([1]);
  });
  ...
```

Yes, it returns indices. My solution returns indices. 

Let me also verify a tie case:
```javascript
test('a tie', () => {
  const hands = [
    ['4H', '5H', '6H', '7H', '8H'],
    ['4D', '5D', '6D', '7D', '8D'],
  ];
  expect(bestHands(hands)).toEqual([0, 1]);
});
```

My solution: both hands evaluate to [4, 8]. bestScore = [4, 8]. Both indices 0 and 1 added. Returns [0, 1]. Correct.

I'm confident. Let me write the final answer.

Let me clean up the code a bit and make it readable.

Final code:

```javascript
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

function parseHand(hand) {
  return hand
    .split(' ')
    .map((card) => {
      const rank = card.slice(0, -1);
      const suit = card.slice(-1);
      return { rank, suit, value: rankValues[rank] };
    });
}

function evaluate(hand) {
  const cards = parseHand(hand);
  const values = cards.map((c) => c.value).sort((a, b) => a - b);
  const suits = cards.map((c) => c.suit);

  const isFlush = suits.every((s) => s === suits[0]);

  let isStraight = false;
  let straightHigh = 0;
  const uniqueValues = [...new Set(values)];
  if (uniqueValues.length === 5) {
    if (values[4] - values[0] === 4) {
      isStraight = true;
      straightHigh = values[4];
    } else if (
      values[0] === 2 &&
      values[1] === 3 &&
      values[2] === 4 &&
      values[3] === 5 &&
      values[4] === 14
    ) {
      isStraight = true;
      straightHigh = 5;
    }
  }

  const counts = {};
  values.forEach((v) => {
    counts[v] = (counts[v] || 0) + 1;
  });
  const groups = Object.entries(counts).map(([v, count]) => ({
    value: parseInt(v, 10),
    count,
  }));
  groups.sort((a, b) => b.count - a.count || b.value - a.value);

  const descValues = [...values].reverse();

  if (isStraight && isFlush) return [8, straightHigh];
  if (groups[0].count === 4) return [7, groups[0].value, groups[1].value];
  if (groups[0].count === 3 && groups[1].count === 2) {
    return [6, groups[0].value, groups[1].value];
  }
  if (isFlush) return [5, ...descValues];
  if (isStraight) return [4, straightHigh];
  if (groups[0].count === 3) {
    return [3, groups[0].value, groups[1].value, groups[2].value];
  }
  if (groups[0].count === 2 && groups[1].count === 2) {
    return [2, groups[0].value, groups[1].value, groups[2].value];
  }
  if (groups[0].count === 2) {
    return [1, groups[0].value, groups[1].value, groups[2].value, groups[3].value];
  }
  return [0, ...descValues];
}

function compareScore(a, b) {
  const len = Math.max(a.length, b.length);
  for (let i = 0; i < len; i++) {
    if (a[i] > b[i]) return 1;
    if (a[i] < b[i]) return -1;
  }
  return 0;
}

export const bestHands = (hands) => {
  const evaluated = hands.map((h) => ({ hand: h, score: evaluate(h) }));

  const bestScore = evaluated.reduce((best, e) => {
    return compareScore(e.score, best.score) > 0 ? e.score : best;
  }, evaluated[0].score);

  const result = [];
  evaluated.forEach((e, i) => {
    if (compareScore(e.score, bestScore) === 0) {
      result.push(i);
    }
  });

  return result;
};
```

This is my final solution. Let me present it.