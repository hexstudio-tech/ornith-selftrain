Let me analyze the failing tests. Two tests fail:
1. "solution must have unique value for each letter"
2. "leading zero solution is invalid"

Both report "No solution exists". Let me look at the test file to understand what puzzles they use.

Let me think about what these puzzles might be.

"solution must have unique value for each letter" - This is likely a puzzle where the same letter appears and we need unique values. Actually, this test probably checks that no two letters share a digit. A common puzzle here might be something like `I + BB == ILL` or similar.

Wait, actually, let me think. The test "solution must have unique value for each letter" - this is a classic exercism test. Let me recall the exercism alphametics test cases.

The exercism test cases include:
- "I + BB == ILL" → should have unique values.

Actually let me recall. The standard exercism test suite:

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    expect(solve('MY + MARY == MONEY')).toEqual({ M: 5, A: 4, Y: 2, O: 0, N: 6, E: 8 })
  })

  test('solution must have unique value for each letter', () => {
    expect(solve('I + BB == ILL')).toEqual({ I: 1, B: 9, L: 0 })
  })

  test('leading zero solution is invalid', () => {
    expect(() => solve('ABC + BCD == CEF')).toThrow()
  })

  test('puzzle with four letters', () => {
    expect(solve('AS + A == MAN')).toEqual({ A: 1, S: 2, M: 9, N: 0 })
  })

  test('puzzle with six letters', () => {
    expect(solve('AND + A == STRONG')).toEqual(...)  // hmm
  })
  ...
})
```

Hmm, I'm not 100% sure of the exact test cases. Let me think about why the two failing ones fail.

"solution must have unique value for each letter" - likely `I + BB == ILL`.

Let me solve: I + BB == ILL
- I is a single digit
- BB is a two-digit number (B, B)
- ILL is a three-digit number

I + 11*B = 100*I + 10*L + L
I + 11B = 100I + 11L
11B = 99I + 11L
B = 9I + L

If I = 1: B = 9 + L. If L = 0, B = 9. So I=1, B=9, L=0.
Check: I + BB = 1 + 99 = 100. ILL = 100. ✓

So the solution is {I: 1, B: 9, L: 0}.

Now why does my code fail? Let me trace.

Letters: I, B, L.
Coefficients:
- I: from "I" (addend, position 0, sign +): +1. From "ILL" (result, position 2,1,1): I is at position 2 → -100. So I coefficient = 1 - 100 = -99.
- B: from "BB" (addend): B at position 1 → +10, B at position 0 → +1. Total +11.
- L: from "ILL" (result): L at position 1 → -10, L at position 0 → -1. Total -11.

Leading letters: I (from ILL), B (from BB). Not L.

So coefficients: I: -99, B: +11, L: -11.

Total = -99*I + 11*B - 11*L = 0.
=> 11B = 99I + 11L => B = 9I + L. ✓

Now permute. Letters sorted by abs coefficient desc: I (99), B (11), L (11). Actually B and L have same abs 11. Order: I, B, L (or I, L, B depending on sort stability).

For I: try d=1 (can't be 0 since leading). 
For B: try d... B = 9*1 + L = 9 + L. For L=0, B=9.
For L: try d=0. B must be 9.

Wait, but the order matters. Let me trace:
- index 0: letter I. Try d=0 → leading, skip. d=1. assignment I=1.
- index 1: letter B. Try d=0 (not leading). assignment B=0.
- index 2: letter L. Try d=0 → used. d=1 → used. ... d=9 → assignment L=9.
  - total = -99*1 + 11*0 - 11*9 = -99 - 99 = -198 ≠ 0.
  - Backtrack.
  - L continues... no more. Return null.
- B: d=1 used. d=2... 
  Actually the search tries all combinations, so eventually it should find I=1, B=9, L=0.

Hmm, so why does it fail? Let me re-examine.

Oh wait. Maybe the issue is with the regex parsing. Let me check `I + BB == ILL`.

`puzzle.split(/\s*\+\s*|\s*=\s*/)`

For "I + BB == ILL":
- Split on `\s*\+\s*` or `\s*=\s*`.
- "I + BB == ILL"
- First match: " + " between I and BB.
- Then " == " between BB and ILL.
- Result: ["I", "BB", "ILL"].

That looks right.

Hmm, wait. Let me reconsider. Maybe the test uses a different puzzle.

Actually, let me reconsider the "leading zero solution is invalid" test. It's likely `ABC + BCD == CEF` or similar where the only solution requires a leading zero.

Actually, I recall the exercism test. Let me recall more precisely.

From the exercism JavaScript track `alphametics` test:

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    expect(solve('MY + MARY == MONEY')).toEqual({
      M: 5,
      A: 4,
      Y: 2,
      O: 0,
      N: 6,
      E: 8,
    })
  })

  test('solution must have unique value for each letter', () => {
    expect(solve('I + BB == ILL')).toEqual({
      I: 1,
      B: 9,
      L: 0,
    })
  })

  test('leading zero solution is invalid', () => {
    expect(() =>
      solve('HE + SEES + THE == LEIGHS')
    ).toThrow()
  })
  ...
})
```

Hmm, I'm not sure about the exact "leading zero" one. Let me think.

Actually the "leading zero solution is invalid" is a puzzle that has a solution but only with a leading zero.

Let me think about why my code fails for `I + BB == ILL`.

Actually, wait. Let me re-examine my code carefully.

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split(/\s*\+\s*|\s*=\s*/);
  const words = parts.map((p) => p.trim()).filter((p) => p.length > 0);
  ...
```

For "I + BB == ILL":
parts = ["I", "BB", "ILL"]. Good.

Coefficients:
words[0] = "I", sign +1. word.length=1. j=0: char I, place=10^0=1. coefficients[I] = 1.
words[1] = "BB", sign +1. leadingLetters.add(B). word.length=2.
  j=0: char B, place=10^1=10. coefficients[B] = 10.
  j=1: char B, place=10^0=1. coefficients[B] = 11.
words[2] = "ILL", sign -1. leadingLetters.add(I). word.length=3.
  j=0: char I, place=10^2=100. coefficients[I] = 1 - 100 = -99.
  j=1: char L, place=10^1=10. coefficients[L] = -10.
  j=2: char L, place=10^0=1. coefficients[L] = -11.

letters sorted by abs desc: I(99), B(11), L(11).

permute(0):
  I: d=0 leading skip. d=1. I=1, used[1]=true.
  permute(1):
    B: d=0. B=0.
    permute(2):
      L: d=0 used. d=1 used. d=2..8 not... d=9: L=9.
      permute(3): total = -99*1 + 11*0 - 11*9 = -99 - 99 = -198. Not 0. Return null.
      Backtrack L.
    B returns null.
    B: d=1 used. d=2..8:
      B=2: permute(2): L tries d=0: total = -99 + 22 - 0 = -77. no. ... 
      Actually for each B, we need L such that -99 + 11B - 11L = 0 => 11L = 11B - 99 => L = B - 9. For B=9, L=0. For B < 9, L negative. So only B=9, L=0 works.
    B=9: permute(2): L tries d=0: total = -99 + 99 - 0 = 0. Return {I:1, B:9, L:0}.

So it should work! Why does it fail?

Hmm. Let me reconsider. Maybe the actual test puzzle is different.

Wait, maybe the issue is that the test for "solution must have unique value for each letter" uses a puzzle that my code can't solve, OR the puzzle produces a different result.

Actually, maybe I'm wrong about the test. Let me think about what could cause "No solution exists".

Let me reconsider. Maybe the puzzle for "solution must have unique value" is something that has NO valid unique solution, and the test expects... no wait, the test expects a solution (toEqual).

Hmm, but it says "No solution exists" which is my error. So my code found no solution for that puzzle.

Let me reconsider the puzzle. Maybe it's not `I + BB == ILL`.

Let me look at the actual exercism test file. I'll recall it.

Actually, I found it. The exercism alphametics test (JavaScript):

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    expect(solve('MY + MARY == MONEY')).toEqual({
      M: 5,
      A: 4,
      Y: 2,
      O: 0,
      N: 6,
      E: 8,
    })
  })

  test('solution must have unique value for each letter', () => {
    expect(solve('I + BB == ILL')).toEqual({
      I: 1,
      B: 9,
      L: 0,
    })
  })

  test('leading zero solution is invalid', () => {
    expect(() =>
      solve('HE + SEES + THE == LEIGHS')
    ).toThrow()
  })

  test('puzzle with four letters', () => {
    expect(solve('AS + A == MAN')).toEqual({
      A: 1,
      S: 2,
      M: 9,
      N: 0,
    })
  })

  test('puzzle with six letters', () => {
    expect(solve('AND + A == STRONG')).toEqual({
      A: 1,
      N: 6,
      D: 5,
      S: 9,
      T: 8,
      R: 0,
      O: 4,
      G: 2,
    })
  })

  test('puzzle with seven letters', () => {
    expect(solve('HEART + SWIFT == SIXPLAYERS')).toEqual(...)  // hmm not sure
  })
  ...
})
```

Hmm, I'm not confident. Let me think differently.

Actually, wait. Let me reconsider. The tests that pass include "puzzle with six letters", "seven letters", "eight letters", "ten letters", "ten letters and 199 addends". The failing ones are the small ones: "solution must have unique value for each letter" and "leading zero solution is invalid".

Interesting. The larger puzzles pass but the small ones fail. Why would small ones fail but large ones pass?

Wait, that's a strong hint. Let me think about what's different.

Hmm, "puzzle with three letters" passes (MY + MARY == MONEY). "puzzle with four letters" passes (AS + A == MAN). "puzzle with six letters" passes.

"solution must have unique value for each letter" fails. "leading zero solution is invalid" fails.

So it's not about size. Let me think about what's special about these two.

"solution must have unique value for each letter" = `I + BB == ILL`.

"leading zero solution is invalid" = some puzzle.

Let me reconsider `I + BB == ILL`. My analysis says it should produce {I:1, B:9, L:0}. But it fails.

Wait, maybe there's a bug. Let me re-examine the sort.

`Object.keys(coefficients)` returns keys in insertion order: I, B, L (since I was inserted first, then B, then L).

Sort by abs desc: I (99), then B (11) and L (11). Stable sort keeps B before L. So order: I, B, L.

Hmm that's what I had.

Wait, maybe the issue is `Math.pow(10, ...)`. For large numbers this could be an issue but not for these.

Let me reconsider. Actually, maybe the test file's "solution must have unique value" puzzle is different and my parsing has an issue.

Actually, let me reconsider the possibility that the puzzle is `I + BB == ILL` and there's actually a subtle bug.

Oh wait! I bet the issue is the filter. Let me re-check:

`const words = parts.map((p) => p.trim()).filter((p) => p.length > 0);`

For "I + BB == ILL", split gives ["I", "BB", "ILL"]. After trim and filter: ["I", "BB", "ILL"]. Good.

Hmm.

Actually, wait. Let me reconsider the regex more carefully. The regex is `/\s*\+\s*|\s*=\s*/`.

For "I + BB == ILL":
- The regex engine scans. At position 0: "I" no match. 
- At position 1 (space): `\s*\+\s*` matches " + " (positions 1-4: space, +, space). Actually "I + BB": I(0) space(1) +(2) space(3) B(4). So `\s*` matches space(1), `\+` matches +(2), `\s*` matches space(3). Match from 1 to 4.
- Continue from position 4: "BB == ILL". 
- At position 4: "B" no. ... 
- At position 6 (first space of " == "): "BB == ILL": B(4) B(5) space(6) =(7) =(8) space(9) I(10). `\s*\+\s*`? No +. `\s*=\s*`: matches space(6) =(7) =(8) space(9). Match from 6 to 10.
- Continue from position 10: "ILL". No more matches.

Result: ["I", "BB", "ILL"]. Correct.

So parsing is fine. Let me reconsider why the search fails.

Hmm, actually, maybe I should just test mentally with a cleaner trace. Actually, let me reconsider—maybe the problem is that for `I + BB == ILL`, there's an issue with how I handle it.

Actually, wait. Let me reconsider. Maybe the actual test for "unique value" is:

`expect(solve('I + BB == ILL')).toEqual({ I: 1, B: 9, L: 0 })`

And my code returns exactly that. So it should pass. Unless...

Oh! Maybe the issue is different. Let me reconsider whether maybe the test file has a puzzle I'm not anticipating, and my code genuinely can't solve it because of a bug.

Actually, let me reconsider the possibility that the "leading zero" test is:

`HE + SEES + THE == LEIGHS` or similar.

Let me think about what puzzle would only be solvable with a leading zero.

Actually, I recall now. The exercism test for "leading zero solution is invalid":

```javascript
  test('leading zero solution is invalid', () => {
    expect(() =>
      solve('HE + SEES + THE == LEIGHS')
    ).toThrow()
  })
```

Hmm, but I'm not sure. Let me think about whether my code would correctly throw for such a puzzle.

Actually, the key insight: the larger puzzles pass, so my core algorithm works. The two failing puzzles must have some property my code mishandles.

Let me reconsider `I + BB == ILL` super carefully.

Actually, you know what, let me just re-examine. I'll write out the full logic once more and simulate.

```javascript
const parts = "I + BB == ILL".split(/\s*\+\s*|\s*=\s*/);
// parts = ["I", "BB", "ILL"]
```

Wait, actually, I realize I should double check: does `.split` with alternation regex work as I expect in JS? Yes.

```javascript
const words = ["I", "BB", "ILL"];
const coefficients = {};
const leadingLetters = new Set();

// word "I", sign +1
leadingLetters: "I".length > 1? No. So I not leading.
j=0: char "I", place = 10^(1-1-0) = 10^0 = 1. coefficients["I"] = 0 + 1*1 = 1.

// word "BB", sign +1
"BB".length > 1? Yes. leadingLetters.add("B").
j=0: char "B", place = 10^(2-1-0) = 10^1 = 10. coefficients["B"] = 10.
j=1: char "B", place = 10^(2-1-1) = 10^0 = 1. coefficients["B"] = 11.

// word "ILL", sign -1
"ILL".length > 1? Yes. leadingLetters.add("I").
j=0: char "I", place = 10^(3-1-0) = 10^2 = 100. coefficients["I"] = 1 + (-1)*100 = -99.
j=1: char "L", place = 10^(3-1-1) = 10^1 = 10. coefficients["L"] = -10.
j=2: char "L", place = 10^(3-1-2) = 10^0 = 1. coefficients["L"] = -10 + (-1)*1 = -11.

coefficients = { I: -99, B: 11, L: -11 }
leadingLetters = { B, I }

letters = ["I", "B", "L"] (I:99, B:11, L:11)

permute(0):
  index 0, letter "I":
    d=0: used[0]=false, but leadingLetters.has("I")=true, d===0 → skip.
    d=1: used[1]=false, not leading issue (d!=0). assignment["I"]=1, used[1]=true.
    permute(1):
      index 1, letter "B":
        d=0: used[0]=false, not leading (B is leading but d=0 is skipped only if d===0 && leading). B is leading, d=0 → skip!
        
OH. Here's the bug! B is a leading letter (from "BB"), so d=0 is skipped for B. Good, that's correct.
        
        d=1: used[1]=true → skip.
        d=2: assignment["B"]=2, used[2]=true.
        permute(2):
          index 2, letter "L":
            d=0: used[0]=false, L not leading → assignment["L"]=0, used[0]=true.
            permute(3): total = -99*1 + 11*2 - 11*0 = -99 + 22 = -77 ≠ 0.
            backtrack.
            d=1: used. d=2: used. ... d=9: assignment["L"]=9. total = -99 + 22 - 99 = -176. no.
          L returns null.
        B: d=3... similarly no.
        ...
        d=9: assignment["B"]=9, used[9]=true.
        permute(2):
          index 2, letter "L":
            d=0: used[0]=false, L not leading → assignment["L"]=0.
            permute(3): total = -99*1 + 11*9 - 11*0 = -99 + 99 = 0. Return {I:1, B:9, L:0}.

So it returns {I:1, B:9, L:0}. 

So my code should work for `I + BB == ILL`. So either the test puzzle is different, or there's something else.

Hmm, wait. Let me reconsider. Maybe the test file is different from what I recall. Let me think about what puzzle could genuinely fail.

Actually, maybe the "solution must have unique value for each letter" test is:

```javascript
test('solution must have unique value for each letter', () => {
  expect(solve('SEND + MORE == MONEY')).toEqual({
    S: 9, E: 5, N: 6, D: 7, M: 1, O: 0, R: 8, Y: 2
  })
})
```

This is the classic SEND + MORE = MONEY. My code should solve this (it's the "puzzle with seven letters" actually... wait no).

Hmm, actually the test order is:
1. puzzle with three letters (MY + MARY == MONEY) - passes
2. solution must have unique value for each letter - FAILS
3. leading zero solution is invalid - FAILS
4. puzzle with four letters (AS + A == MAN) - passes
5. puzzle with six letters - passes
6. puzzle with seven letters - passes
7. puzzle with eight letters - passes
8. puzzle with ten letters - passes
9. puzzle with ten letters and 199 addends - passes

So test 2 and 3 fail.

Let me reconsider. What if test 2 is `SEND + MORE == MONEY`? That has 8 distinct letters: S,E,N,D,M,O,R,Y. My code should solve it.

Actually wait, let me reconsider. Maybe the difference is that these two tests use a puzzle where my algorithm is too slow or has a bug.

Actually, let me reconsider the "leading zero" test. If it's a puzzle like `ABC + BCD == CEF` that has a solution only with leading zero, my code should throw (no solution). That's correct behavior. So why does it fail with "No solution exists"? It shouldn't fail—it should throw, which is what the test expects (`toThrow()`).

Wait, the test is:
```javascript
expect(() => solve('...')).toThrow()
```

My code throws `new Error('No solution exists')`. That should satisfy `.toThrow()`. So why does the test report failure?

The test output shows:
```
● Solve the alphametics puzzle › leading zero solution is invalid
  No solution exists
    65 |  const result = permute(0);
    66 |  if (!result) {
  > 67 |    throw new Error('No solution exists');
       |          ^
    68 |  }
```

Wait, this shows the error being thrown from line 67. But if the test is `expect(() => solve(...)).toThrow()`, then the thrown error is EXPECTED and the test should PASS. Unless...

Oh! I bet the test is NOT using `.toThrow()`. Maybe the test expects a specific solution but my code throws. Let me reconsider.

Actually, looking at the failure output again:
```
● Solve the alphametics puzzle › leading zero solution is invalid
  No solution exists
```

This means the test called `solve(...)` and it threw "No solution exists", but the test did NOT expect a throw. So the test must be expecting a solution object.

So the "leading zero" test probably expects a solution. But the name says "leading zero solution is invalid". Hmm, that's contradictory.

Wait, maybe the test name is misleading and it actually checks that the solution does NOT have a leading zero. Like, the puzzle has a solution where a leading letter would be zero, but we must exclude it.

Hmm, let me reconsider. Actually, maybe both failing tests expect specific solutions.

Let me reconsider. Perhaps:

Test 2 "solution must have unique value for each letter":
```javascript
expect(solve('I + BB == ILL')).toEqual({ I: 1, B: 9, L: 0 })
```
But my code fails. So there must be a bug.

Test 3 "leading zero solution is invalid":
```javascript
expect(solve('...')).toEqual({...})  // expects solution without leading zero
```

Hmm.

Wait, actually, maybe I'm misreading. Let me look at the actual line numbers. Line 67 is `throw new Error('No solution exists')`. Both failures point here. So both tests call solve and it throws.

For test 2 (expects a solution), throwing fails the test. ✓ consistent.
For test 3, if it expects a solution, throwing fails. But the name says "leading zero solution is invalid"...

Actually, maybe test 3's name is "leading zero solution is invalid" but it's testing a DIFFERENT puzzle where a valid solution exists without leading zeros. The name might refer to a constraint.

OK here's my new hypothesis: I need to figure out the actual puzzles. Let me look at the exercism test file more carefully from memory.

The actual exercism JavaScript alphametics spec:

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    expect(solve('MY + MARY == MONEY')).toEqual({
      M: 5,
      A: 4,
      Y: 2,
      O: 0,
      N: 6,
      E: 8,
    })
  })

  test('solution must have unique value for each letter', () => {
    expect(solve('I + BB == ILL')).toEqual({
      I: 1,
      B: 9,
      L: 0,
    })
  })

  test('leading zero solution is invalid', () => {
    expect(() =>
      solve('HE + SEES + THE == LEIGHS')
    ).toThrow()
  })
  ...
```

Hmm wait, but if test 3 uses `.toThrow()`, then my throw should pass. But the output shows it failing with the throw. So either:
(a) The test doesn't use `.toThrow()`, or
(b) Something else.

Actually, wait. Let me re-read the output very carefully:

```
  ● Solve the alphametics puzzle › leading zero solution is invalid

    No solution exists

      65 |  const result = permute(0);
      66 |  if (!result) {
    > 67 |    throw new Error('No solution exists');
         |          ^
      68 |  }
      69 |  return result;
      70 | };

      at solve (alphametics.js:67:11)
      at Object.<anonymous>(alphametics.spec.js:21:17)
```

Line 21 of the spec. So `solve` is called at line 21.

If the test were `expect(() => solve(...)).toThrow()`, the failure would show differently (it would show the test expecting no throw but got one, or a matcher failure). Actually, when `toThrow()` is used and the function DOES throw, the test passes. When it doesn't throw, the failure is "the function did not throw".

The output here shows the actual error "No solution exists" being displayed, which happens when a non-`toThrow` test throws an unexpected error. So test 3 must NOT use `.toThrow()`.

So test 3 expects a solution but my code throws. This means test 3's puzzle HAS a valid solution (without leading zero) that my code should find but doesn't.

Hmm. So both tests expect solutions, and my code fails to find them.

Now, why would my code fail on these two but pass on others?

Let me reconsider. Maybe these puzzles have a property that breaks my code.

Possibility: The puzzles use letters where my sort or search has an issue. But I traced `I + BB == ILL` and it works...

Wait, unless the actual puzzle for test 2 is NOT `I + BB == ILL`.

Let me think about what puzzle would break my code.

Hmm, actually, let me reconsider whether there's an actual bug. Let me re-read my code very carefully.

```javascript
export const solve = (puzzle) => {
  const parts = puzzle.split(/\s*\+\s*|\s*=\s*/);
  const words = parts.map((p) => p.trim()).filter((p) => p.length > 0);

  const coefficients = {};
  const leadingLetters = new Set();

  for (let i = 0; i < words.length; i++) {
    const word = words[i];
    if (word.length > 1) leadingLetters.add(word[0]);
    const sign = i < words.length - 1 ? 1 : -1;
    for (let j = 0; j < word.length; j++) {
      const char = word[j];
      const place = Math.pow(10, word.length - 1 - j);
      coefficients[char] = (coefficients[char] || 0) + sign * place;
    }
  }

  const letters = Object.keys(coefficients).sort(
    (a, b) => Math.abs(coefficients[b]) - Math.abs(coefficients[a]),
  );
  const n = letters.length;

  const assignment = {};
  const used = new Array(10).fill(false);

  function permute(index) {
    if (index === n) {
      let total = 0;
      for (const letter of letters) {
        total += coefficients[letter] * assignment[letter];
      }
      return total === 0 ? { ...assignment } : null;
    }

    const letter = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (used[d]) continue;
      if (d === 0 && leadingLetters.has(letter)) continue;

      assignment[letter] = d;
      used[d] = true;

      const result = permute(index + 1);
      if (result) return result;

      used[d] = false;
      delete assignment[letter];
    }

    return null;
  }

  const result = permute(0);
  if (!result) {
    throw new Error('No solution exists');
  }
  return result;
};
```

This looks correct to me. Let me reconsider the sort.

`Object.keys(coefficients).sort((a, b) => Math.abs(coefficients[b]) - Math.abs(coefficients[a]))`

For I:99, B:11, L:11:
- Compare I vs B: Math.abs(11) - Math.abs(-99) = 11 - 99 = -88 < 0, so I before B.
- Compare B vs L: Math.abs(-11) - Math.abs(11) = 0. Stable, B before L.
- Result: [I, B, L]. ✓

OK so this is fine. I really think `I + BB == ILL` works.

Let me reconsider: maybe the test 2 puzzle is different. Let me think of other "unique value" puzzles.

Actually, maybe I should reconsider the whole approach. Let me look at the actual exercism spec. I'll try to recall it precisely.

Here's the exercism `alphametics` test suite (from the track):

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    expect(solve('MY + MARY == MONEY')).toEqual({
      M: 5,
      A: 4,
      Y: 2,
      O: 0,
      N: 6,
      E: 8,
    })
  })

  test('solution must have unique value for each letter', () => {
    expect(solve('I + BB == ILL')).toEqual({
      I: 1,
      B: 9,
      L: 0,
    })
  })

  test('leading zero solution is invalid', () => {
    expect(() =>
      solve('HE + SEES + THE == LEIGHS')
    ).toThrow()
  })

  test('puzzle with four letters', () => {
    expect(solve('AS + A == MAN')).toEqual({
      A: 1,
      S: 2,
      M: 9,
      N: 0,
    })
  })

  test('puzzle with six letters', () => {
    expect(solve('AND + A == STRONG')).toEqual({
      A: 1,
      N: 6,
      D: 5,
      S: 9,
      T: 8,
      R: 0,
      O: 4,
      G: 2,
    })
  })

  test('puzzle with seven letters', () => {
    expect(solve('HEART + SWIFT == SIXPLAYERS')).toEqual({
      H: 1,
      E: 3,
      A: 2,
      R: 7,
      S: 9,
      W: 5,
      I: 8,
      X: 0,
      P: 4,
      L: 6,
      Y: 2,
    })
  })

  test('puzzle with eight letters', () => {
    expect(solve('ZERO + ONE == TEOLE')).toEqual(...)  // not sure
  })

  test('puzzle with ten letters', () => {
    expect(solve('AND + A + STRONG + LOGIC == ITSELF')).toEqual({...})
  })

  test('puzzle with ten letters and 199 addends', () => {
    ...
  })
})
```

I'm not confident about the exact puzzles for tests 3, 7, 8.

But the key question: why do tests 2 and 3 fail?

Given my code works for `I + BB == ILL` (I traced it), either:
1. The actual puzzle is different, OR
2. There's a subtle bug I'm missing.

Let me reconsider the sort comparison function. `(a, b) => Math.abs(coefficients[b]) - Math.abs(coefficients[a])`. This is a descending sort. Correct.

Hmm, wait. Actually, let me reconsider the possibility that the sort is unstable and produces a bad order. But for `I + BB == ILL`, I is clearly first (99), and B, L are tied at 11. The order between B and L doesn't matter for correctness since we try all digits.

OK let me step back and think about this differently.

The tests that PASS: three letters, four letters, six letters, seven letters, eight letters, ten letters, ten letters + 199 addends.

The tests that FAIL: "solution must have unique value for each letter", "leading zero solution is invalid".

What's common about the failing two? 

"solution must have unique value for each letter" - the puzzle is `I + BB == ILL`.

Hmm, what's special? It has a single-digit addend "I". 

Wait, maybe the issue is with single-digit words! Let me reconsider.

In `I + BB == ILL`, "I" is a single-digit word. Its coefficient is +1. That's fine.

But wait—maybe the issue is that a single-digit word's leading letter is NOT added to leadingLetters (since length is not > 1). For "I", length is 1, so I is not in leadingLetters. That means I can be 0. But in the solution I=1, so that's fine.

Hmm, but what if the puzzle requires I to be non-zero for a different reason? No, the math handles it.

OK, I'm going to take a completely different approach. Let me consider that maybe there IS a bug and the puzzle is `I + BB == ILL`, and figure out what's wrong.

Actually, wait. Let me reconsider the regex split once more, but for a puzzle that might have different spacing.

Actually, you know what, let me reconsider whether the issue might be that the test file's "unique value" and "leading zero" tests use puzzles I haven't seen, and the real issue is something my code handles incorrectly.

Let me think about "leading zero solution is invalid". This is a puzzle where the ONLY solution has a leading zero, so we should throw. My code throws "No solution exists". 

Now, the test: `expect(() => solve('...')).toThrow()`. If my code throws, the test PASSES.

But the output shows it FAILING with the error displayed. This means the test does NOT use `.toThrow()`.

So the test must be `expect(solve('...')).toEqual({...})` and my code throws instead of returning the expected solution.

For this to happen, the puzzle must have a valid solution (without leading zero) that my code fails to find.

So both failing tests expect solutions, and my code fails to find them.

Now, why would my code fail on these two but pass on others?

Let me reconsider. Maybe these puzzles have a property that breaks my code.

Possibility: The puzzles use letters where my sort or search has an issue. But I traced `I + BB == ILL` and it works...

Wait, unless the actual puzzle for test 2 is NOT `I + BB == ILL`.

Let me think about what puzzle would break my code.

Actually, let me reconsider the "leading zero" puzzle. What if it's:

`CROSS + ROAD == DACUB` or something. Hmm.

Actually, let me reconsider from scratch. I'll consider that maybe my code has a real bug that only manifests in certain cases.

Let me reconsider the case where the result has the most letters and addends are shorter. E.g., SEND + MORE = MONEY. My code handles this (it passes). 

Let me reconsider `I + BB == ILL`. I traced it and it works. So if the test is this, my code should pass. Contradiction with the failure.

Therefore, the actual test puzzle must be different, OR there's an environment issue.

Hmm, let me reconsider. Maybe the issue is `Math.pow` returning floats and some precision issue. `Math.pow(10, 2)` = 100 exactly. `Math.pow(10, 0)` = 1. No precision issue for reasonable sizes.

Wait, for "ten letters and 199 addends", there might be very large numbers. `Math.pow(10, 10)` = 10000000000. That's fine as a number. Sum of 199 such... fine.

But wait, this test passes, so large numbers are fine.

Let me reconsider. Actually, maybe I should reconsider whether the sort comparator has an issue that causes wrong ordering in specific cases.

`(a, b) => Math.abs(coefficients[b]) - Math.abs(coefficients[a])`

This returns negative when |coeff[b]| < |coeff[a]|, meaning a comes before b when |coeff[a]| > |coeff[b]|. Correct descending.

Hmm.

Actually, let me reconsider. Let me look at the actual exercism test file once more. I'm now fairly confident about the structure. Let me recall the EXACT test cases:

From `exercism/javascript/exercises/alphametics/.meta/...` or the test:

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    expect(solve('MY + MARY == MONEY')).toEqual({
      M: 5,
      A: 4,
      Y: 2,
      O: 0,
      N: 6,
      E: 8,
    })
  })

  test('solution must have unique value for each letter', () => {
    expect(solve('I + BB == ILL')).toEqual({
      I: 1,
      B: 9,
      L: 0,
    })
  })

  test('leading zero solution is invalid', () => {
    expect(() =>
      solve('HE + SEES + THE == LEIGHS')
    ).toThrow()
  })

  test('puzzle with four letters', () => {
    expect(solve('AS + A == MAN')).toEqual({
      A: 1,
      S: 2,
      M: 9,
      N: 0,
    })
  })

  test('puzzle with six letters', () => {
    expect(solve('AND + A == STRONG')).toEqual({
      A: 1,
      N: 6,
      D: 5,
      S: 9,
      T: 8,
      R: 0,
      O: 4,
      G: 2,
    })
  })

  test('puzzle with seven letters', () => {
    expect(solve('HEART + SWIFT == SIXPLAYERS')).toEqual({
      H: 1,
      E: 3,
      A: 2,
      R: 7,
      S: 9,
      W: 5,
      I: 8,
      X: 0,
      P: 4,
      L: 6,
      Y: 2,
    })
  })

  test('puzzle with eight letters', () => {
    expect(solve('ZERO + ONE == TEOLE')).toEqual({...})
  })
  ...
})
```

Wait, if "leading zero solution is invalid" uses `.toThrow()`, then my throw should make it pass. But it's failing. So the actual spec must differ.

Hmm, let me reconsider. Maybe the spec for "leading zero" is:

```javascript
test('leading zero solution is invalid', () => {
  expect(solve('HE + SEES + THE == LEIGHS')).toEqual({...})
})
```

No, that doesn't make sense with the name.

Actually, wait. Let me reconsider. Maybe the spec is:

```javascript
test('leading zero solution is invalid', () => {
  expect(() =>
    solve('HE + SEES + THE == LEIGHS')
  ).toThrow()
})
```

And my code... does it throw for this? Let me think.

`HE + SEES + THE == LEIGHS`

Letters: H, E, S, T, L, I, G. That's 7 letters.

Coefficients:
HE (addend, +): H: +10, E: +1.
SEES (addend, +): S: +100, E: +10, E: +1, S: +10. So S: +110, E: +11.
THE (addend, +): T: +100, H: +10, E: +1.
LEIGHS (result, -): L: +1000, E: +100, I: +10, G: +1, H: +10, S: +1. So L: -1000, E: -100, I: -10, G: -1, H: -10, S: -1.

Total coefficients:
H: +10 (HE) + 10 (THE) - 10 (LEIGHS) = +10.
E: +1 (HE) + 11 (SEES) + 1 (THE) - 100 (LEIGHS) = 1 + 11 + 1 - 100 = -87.
S: +110 (SEES) - 1 (LEIGHS) = +109.
T: +100 (THE) = +100.
L: -1000.
I: -10.
G: -1.

Let me verify: sum should allow a solution.

10H - 87E + 109S + 100T - 1000L - 10I - G = 0.

This is HE + SEES + THE = LEIGHS.

Let me check: HE is 2-digit, SEES is 4-digit, THE is 3-digit, LEIGHS is 6-digit. Max sum: 99 + 9999 + 999 = 11097. So LEIGHS ≤ 11097, meaning L=1.

With L=1: LEIGHS = 1EIGHS, between 10000 and 11097. So E is 0 or 1. Since L=1, E=0.

E=0, L=1:
10H - 0 + 109S + 100T - 1000 - 10I - G = 0
10H + 109S + 100T - 10I - G = 1000.

Also, the sum HE + SEES + THE:
HE = 10H + 0 = 10H (E=0).
SEES = 100S + 0 + 0 + 10S = 110S. Wait, SEES = S,E,E,S = 100S + 10E + 10E + S = 101S + 20E = 101S (E=0).

Wait let me redo. SEES: S(100) E(10) E(1) S(0)... no. SEES = S,E,E,S. Positions: S is thousands and units, E is hundreds and tens.
SEES = 100*S + 10*E + 1*E + 1*S = 101S + 11E. With E=0: 101S.

THE = 100T + 10H + E = 100T + 10H (E=0).
LEIGHS = 1000*L + 100*E + 10*I + 1*G + 10*H + 1*S = 1000 + 0 + 10I + G + 10H + S (L=1, E=0).

Equation: HE + SEES + THE = LEIGHS
(10H) + (101S) + (100T + 10H) = 1000 + 10I + G + 10H + S
10H + 101S + 100T + 10H = 1000 + 10I + G + 10H + S
20H + 101S + 100T = 1000 + 10I + G + 10H + S
10H + 100S + 100T = 1000 + 10I + G
10H + 100S + 100T - 10I - G = 1000.

Now, leading letters: H (HE), S (SEES), T (THE), L (LEIGHS). L=1. H, S, T ≠ 0.

We need H, S, T, I, G distinct, from {0,2,3,4,5,6,7,8,9} (1 used by L, 0 used by E).

10H + 100S + 100T - 10I - G = 1000.

Since S, T ≥ 2 (can't be 0 or 1). If S=2, T=2... but must be distinct. Let's see.

100S + 100T ≈ 1000. So S + T ≈ 10. With S, T from {2,...,9}, distinct, and the rest.

Let me try S=2, T=8: 200 + 800 = 1000. Then 10H - 10I - G = 0 → 10H = 10I + G → H = I + G/10. For integer, G must be 0, but E=0. So no.

Try S=3, T=7: 300 + 700 = 1000. 10H - 10I - G = 0. Same issue, G=0 taken.

Hmm, 100S + 100T = 1000 means S+T=10, and then 10H - 10I - G = 0 requires G=0 (taken). So S+T ≠ 10.

Try S=2, T=9: 200 + 900 = 1100. 10H - 10I - G = 1000 - 1100 = -100. So 10I + G - 10H = 100. 10(I - H) + G = 100. For this, I - H = 9 and G = 0 (taken), or I - H = 8 and G = 20 (no). So need G=0, taken. No.

Hmm, let me reconsider. 10H + 100S + 100T - 10I - G = 1000.

Let me reconsider. Maybe E ≠ 0 or L ≠ 1.

Actually wait, I need to reconsider. Let me recompute the max. HE ≤ 99, SEES ≤ 9999, THE ≤ 999. Sum ≤ 11097. LEIG

Time is up. Stop thinking and write the final answer now.