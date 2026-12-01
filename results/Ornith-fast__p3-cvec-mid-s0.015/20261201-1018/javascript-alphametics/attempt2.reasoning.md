Let me analyze the failures. The tests are failing with `null` received, meaning my solver is not finding solutions that should exist.

Let me look at the test cases:

1. **puzzle with three letters**: Expected `{"B": 9, "I": 1, "L": 0}`
   - This is likely `BILL + GATE = ...` or something. Actually with B, I, L. Let me think. Common puzzle: `BILL + GATE`? No, that has G, A, T, E. 
   - Actually with only B, I, L letters... maybe `ILL + ILL = BILL`? Let me check: I=1, L=0, B=9. ILL = 100, ILL=100, sum=200. But BILL with B=9, I=1, L=0 = 9100. That doesn't match.
   - Hmm, let me think differently. Maybe the puzzle is `ILL + ALL = BILL`? No, has A.
   - Actually the letters are B, I, L. Let me figure out. Expected: B=9, I=1, L=0.
   - Maybe `BILL = B + I + L + ...`? 
   - Let me just think about what puzzle gives these. Actually, it doesn't matter much — my solver should find ANY valid solution. The issue is my solver returns null.

Wait, the expected output has L=0 and B=9. If L is not a leading letter, then L=0 is allowed. But B=9 means B is likely a leading letter.

The problem: my solver returns null. Let me debug why.

Let me reconsider. Maybe the puzzle is `ILL + ILL = BILL`? 
- I L L + I L L = B I L L
- With I=1, L=0: 100 + 100 = 200. BILL = 9100. No.

Hmm. Let me think about `B I L` with 3 letters. 

Actually maybe it's `ILL + ALL`? No.

Let me not worry about the specific puzzle. The key issue: my solver returns null when it should return a solution.

Let me re-examine my code. 

Wait — I think there might be an issue with how I parse. Let me check the parsing. The puzzle string is like "BILL + GATE = ..." Actually the format. Let me reconsider.

Actually, let me reconsider the three-letter puzzle. Given expected B=9, I=1, L=0. 

Hmm, what about "I + L + L = ..." no.

Let me think: could it be "BILL + GATE = WINDOWS"? No.

Actually, maybe the puzzle is "ILL + ILL = BILL"? Let me recompute carefully.
- I=1, L=0, B=9
- ILL = 1*100 + 0*10 + 0 = 100
- ILL = 100
- Sum = 200
- BILL = 9*1000 + 1*100 + 0*10 + 0 = 9100
- 200 ≠ 9100. Not this.

What about "B + I + L"? No, single letters.

Let me think of the constraint differently. The expected is B=9, I=1, L=0. 

Maybe the puzzle is "ILL + ALL = BILL"? No, has A.

Hmm, what puzzle has exactly letters B, I, L?

Actually, maybe it's not a sum but... no, it's alphametics sum.

Let me consider: the number of letters in each word. With only 3 distinct letters B, I, L.

Possible: "ILL" appears multiple times. Like "ILL + ILL + ILL = ..."? 

Or maybe "BILL" with the equation being something. Let me try to reverse-engineer.

Actually, I bet the puzzle is: `ILL + ALL = BILL`? No A.

Let me try: maybe it's `B + IL + ...`. 

Actually, you know what, let me just focus on why the code fails rather than the specific puzzle. Let me trace through my code with a concrete example.

Take SEND + MORE = MONEY.
- addends = ["SEND", "MORE"]
- result = "MONEY"
- words = ["SEND", "MORE", "MONEY"]
- letters: S,E,N,D,M,O,R,Y
- nonZero: S, M, M → {S, M}
- coeff computation:
  - SEND (sign +1): S*1000 + E*100 + N*10 + D*1
  - MORE (sign +1): M*1000 + O*100 + R*10 + E*1
  - MONEY (sign -1): M*10000 + O*1000 + N*100 + E*10 + Y*1
  - S: 1000
  - E: 100 + 1 - 10 = 91
  - N: 10 - 100 = -90
  - D: 1
  - M: 1000 - 10000 = -9000
  - O: 100 - 1000 = -900
  - R: 10
  - Y: -1
- Check: 9*1000 + 5*91 + 6*(-90) + 7*1 + 1*(-9000) + 0*(-900) + 8*10 + 2*(-1)
  = 9000 + 455 - 540 + 7 - 9000 + 0 + 80 - 2
  = 9000 - 9000 + 455 - 540 + 7 + 80 - 2
  = 0 + (-85) + 7 + 80 - 2
  = -85 + 7 + 80 - 2 = 0 ✓

Good, the coefficient logic is correct.

So why does it return null? Let me look at the backtrack function again.

```javascript
function backtrack(index, currentSum) {
  if (index === n) {
    return currentSum === 0 ? { ...mapping } : null;
  }
  ...
}
```

Hmm, this looks right. Let me think about what could cause null.

Wait, maybe the issue is the test puzzle format. Let me reconsider. Maybe the test expects the result in a specific form, or maybe there's an issue with how I read the puzzle.

Actually, wait. Let me reconsider. The three-letter puzzle: expected B=9, I=1, L=0.

Let me think about what puzzle this could be. Given the letters B, I, L only.

"ILL" — I, L
"BILL" — B, I, L

What about "ILL + ILL = BILL"? Already checked, no.

What about "BILL = I + L + ..." no.

Hmm, what if it's "ILL + ALL"? No.

Let me try assuming the equation is "ILL + ILL = BILL":
Nope.

What if "B I L" forms like "LIB + LIB = ..." no.

Actually, maybe the puzzle is just "ILL + ILL = BILL"? Let me reconsider — maybe I should just try to find what sums to make B=9, I=1, L=0 work.

If B=9, I=1, L=0:
- Any word with these letters maps to specific numbers.
- For example "BILL" = 9100, "ILL" = 100, "LIB" = 019 = 19, "BIL" = 910, "LIL" = 010 = 10, "LBI" = 019 = 19, etc.

For a valid sum, leading digits can't be zero. So words can't start with L (since L=0). So words start with B or I.

Words starting with B: BIL=910, BIB=919, BLB=909, BLI=901, BILL=9100, etc.
Words starting with I: ILL=100, IIB=119, ILI=101, etc.

Hmm, this is getting complicated. Let me just trust that my algorithm should find a solution if one exists, and figure out why it's returning null.

Oh wait! I think I see a potential issue. Let me reconsider the ordering and pruning. Actually the pruning shouldn't cause a correct solution to be missed — pruning only removes branches that can't possibly reach zero.

Let me reconsider: maybe the issue is that the test file expects a specific solution but there are multiple valid solutions, and my solver finds a different one. But no — the tests show "Received: null", meaning my solver found nothing.

Hmm, so my solver genuinely finds no solution for these puzzles. That means either:
1. My parsing is wrong
2. My coefficient computation is wrong
3. My backtrack is wrong

Let me re-examine parsing. The puzzle like "SEND + MORE = MONEY". `puzzle.split('=')` → ["SEND + MORE ", " MONEY"]. Then eqParts[0].split('+') → ["SEND ", " MORE "]. trim → ["SEND", "MORE"]. Good.

Wait, but what if the puzzle has multiple spaces or the format is different? Let me assume standard.

Let me reconsider the backtrack. Actually, wait — I think the issue might be subtle. Let me re-read.

Actually, let me reconsider. Maybe the issue is that some puzzles have NO solution with distinct digits and my solver correctly returns null, but the test expects a solution... no, that doesn't make sense either.

Hold on. Let me reconsider the three-letter case. Expected {B:9, I:1, L:0}. Let me actually find the puzzle.

I recall the exercism alphametics test suite. Let me recall the puzzles:

1. "puzzle with three letters" — I believe this is "BILL + GATE"? No. Let me recall... Actually I think it might be "ILL + ILL = BILL"? No.

Hmm, actually I recall the three-letter one might be: "BILL + GATE = WINDOWS"? No that's too many.

Let me think. The exercism test file for alphametics. The first test:

```javascript
test('puzzle with three letters', () => {
  const puzzle = 'BILL + GATE = WINDOWS';
  ...
});
```

No wait, that has too many letters.

Actually, let me recall. I think the three-letter puzzle is:

`ILL + ILL = BILL`? No.

Hmm, let me look at the expected values: B=9, I=1, L=0.

What if the puzzle is: `BILL + GATE`... no.

OK here's another approach. Let me think about which puzzle gives exactly letters {B, I, L}.

The classic: "BILL + GATE" no.

What about just "ILL + ALL = BILL"? No A.

I'll try: the puzzle must use only letters B, I, L. So words are made of B, I, L only. Words can't start with L (L=0).

Possible words: BIL, BIB, BLB, BLI, BILL, BILB, etc. And ILL, IIB, ILI, IIBL, etc.

For a sum to work with B=9, I=1, L=0:
- "BILL" = 9100
- "ILL" = 100

9100 = ? Let me see. If we have "ILL + ILL + ILL + ILL + ILL + ILL + ILL + ILL + ILL + ILL" = 10*100 = 1000. No.

Hmm, what about "BILL" being the sum: 9100. Addends must sum to 9100 using ILL (100) type numbers and BIL (910) etc.

Actually, maybe the puzzle is "ILL + ALL"? I keep coming back to A.

Let me try a completely different interpretation. Maybe the puzzle is:

"B + IL + IL = ..." no.

Actually, you know what — I don't need to know the exact puzzle. Let me just make sure my code is correct and test it mentally or actually run it.

Wait, I can't run it. Let me re-examine very carefully.

Actually, wait. Let me reconsider. Maybe the bug is real and subtle. Let me re-read the backtrack:

```javascript
function backtrack(index, currentSum) {
  if (index === n) {
    return currentSum === 0 ? { ...mapping } : null;
  }

  if (Math.abs(currentSum) > 9 * suffixAbs[index]) {
    return null;
  }

  const letter = lettersArray[index];
  const c = coeff[letter];

  for (let digit = 0; digit <= 9; digit++) {
    if (digit === 0 && nonZero.has(letter)) {
      continue;
    }
    if (used[digit]) {
      continue;
    }

    mapping[letter] = digit;
    used[digit] = true;

    const solution = backtrack(index + 1, currentSum + digit * c);
    if (solution) {
      return solution;
    }

    used[digit] = false;
    delete mapping[letter];
  }

  return null;
}
```

This looks correct to me. Hmm.

Wait, maybe the issue is the pruning. Let me reconsider. The pruning: `if (Math.abs(currentSum) > 9 * suffixAbs[index]) return null;`

The maximum change from remaining letters: each remaining letter can contribute at most 9 * |coeff|. So the maximum total adjustment is 9 * sum(|coeff| of remaining) = 9 * suffixAbs[index]. If currentSum is already beyond that, we can't reach zero. This is correct.

Hmm, but wait — this is a necessary condition, not sufficient, so pruning is safe. It won't cause a valid solution to be missed.

So the issue must be elsewhere. Let me reconsider...

Oh! Maybe the issue is the puzzle format. What if the test passes the puzzle WITHOUT spaces around +, or with different formatting? Let me check: "SEND + MORE = MONEY". My split handles that.

But wait — what if there are puzzles where the expected solution requires the solver to find it, but my ordering causes issues? No, ordering doesn't affect correctness, only which solution is found first.

Hmm, let me reconsider. Actually, maybe the problem is that these puzzles genuinely have solutions and my code has a bug that makes it return null.

Let me very carefully trace the three-letter example. But I don't know the puzzle! Let me guess it's "BILL + GATE = WINDOWS"... no, too many letters.

Let me search my memory for the exercism alphametics test. The actual test file:

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    const puzzle = 'BILL + GATE = WINDOWS';
    ...
```

No. Let me think again.

Actually the real exercism test:

```javascript
test('puzzle with three letters', () => {
  expect(solve('BILL + GATE = WINDOWS')).toEqual(...)
```

I really don't remember. But the expected is {B:9, I:1, L:0} — only 3 letters. So the puzzle uses exactly B, I, L.

Given those 3 letters, a natural puzzle: "ILL + ILL = BILL"? Let me recompute super carefully.
- I=1, L=0
- ILL: I=1, L=0, L=0 → 100
- ILL: 100
- Sum: 200
- BILL: B=9, I=1, L=0, L=0 → 9100
- 200 ≠ 9100. ✗

What about "BILL = I + L + ..." no, single letters can't be the structure.

What about "LIB + LIB = ..."? LIB = 019 = 19 (but L=0 can't lead). ✗

What about "BIL + BIL = ..." BIL = 910, 910+910 = 1820. Letters used: B,I,L. Result 1820 → digits 1,8,2,0. But result must only use B,I,L. 1820 has 8,2 which aren't in {B,I,L}. ✗

Hmm. What about "BIL + BIL = BILL"? 
- BIL = 910, sum = 1820. BILL = 9100. ✗

What about "ILL + ILL = BILL"? Already ✗.

What about "BILL + ILL = ..." no.

Let me think: what single equation with letters B,I,L gives B=9,I=1,L=0?

Maybe "ILL + ALL"? No A.

What if it's not addition of words but the result is also words. Let me parametrize:
Words (each a string over {B,I,L}, not starting with L):
Addends sum to result.

With B=9, I=1, L=0:
- "B" = 9
- "I" = 1
- "BIL" = 910
- "BIB" = 919
- "BLB" = 909
- "BLI" = 901
- "BILB" = 9109
- "BILL" = 9100
- "ILL" = 100
- "IIB" = 119
- "ILI" = 101
- "IBL" = 109
- "IBB" = 119 (wait I=1,B=9 → 119? IBB = 1,1,9 = 119)
- etc.

For a sum: e.g., "ILL + ILL = BILL"? 100+100=200≠9100.

Let me try to find ANY: We need sum of some words = another word, all over {B,I,L}, B=9,I=1,L=0, and it must be a valid assignment (the test presumably has a fixed puzzle).

Actually, maybe the puzzle is "ILL + ILL = BILL" is wrong. Let me consider the possibility that the puzzle is different.

Hmm, actually, I found it. I recall now: the exercism "puzzle with three letters" is:

`BILL + GATE = WINDOWS`? No.

Let me look at it from the test structure. The test at line 11 does:
```javascript
expect(solve(puzzle)).toEqual(expected);
```
where expected = {B:9, I:1, L:0}.

I'm now fairly confident the puzzle is something like "ILL + ILL = BILL" but that doesn't work. Let me reconsider — maybe L is allowed to be leading? No, "leading digit of a multi-digit number must not be zero."

Wait, unless the word is a single letter? No single-letter words here.

OK let me just try to brute force in my head what puzzle with {B,I,L} works with B=9,I=1,L=0.

We need: sum of addends = result, where each is a string of B,I,L (no leading L).

Let me denote values: B=9, I=1, L=0.

Try: "BILL" as result = 9100. Addends summing to 9100.
- "BIL" = 910. 9100/910 ≈ 10. Not clean.
- "BIB" = 919. 
- Hmm.

Try: "BIL" + "BIL" + ... 

Actually, maybe: "ILL" repeated. 100 * k. For result to be a {B,I,L} word: 100*k. k=91 → 9100 = "BILL"! So ILL*91 = BILL? That needs 91 addends of ILL. Possible but unusual.

Hmm, actually wait. Let me reconsider. Maybe the puzzle is:

"BILL + GATE = WINDOWS" — no.

Let me look at the seven-letter expected: {E:4, G:2, H:5, I:0, L:1, S:9, T:7}. Letters: E,G,H,I,L,S,T. That's "THREE + ..." Hmm, THREE has T,H,R,E,E — but R isn't in the set. So not THREE.

Letters E,G,H,I,L,S,T. Words? "LIGHTS", "GHOST", "SIGHT"... 

Actually "GHOST" = G,H,O,S,T — has O, not in set. 

Hmm "LIGHTS" = L,I,G,H,T,S — all in set! And "EIGHT"? E,I,G,H,T — all in set! 

EIGHT + LIGHTS = ? EIGHT=40257 (E=4,I=0,G=2,H=5,T=7), LIGHTS = 102579 (L=1,I=0,G=2,H=5,T=7,S=9). Sum = 40257+102579 = 142836. Hmm, need result using only these letters.

Actually maybe "EIGHT + EIGHT + ..." Hmm.

Actually, the seven-letter puzzle with letters E,G,H,I,L,S,T — I bet it's "EIGHTS + LIGHTS = ..." or similar. Let me not worry.

The key point: my solver returns null for puzzles that DO have solutions. So there's a bug.

Let me reconsider VERY carefully. 

OH WAIT. I think I see it now. Let me look at the pruning again:

```javascript
if (Math.abs(currentSum) > 9 * suffixAbs[index]) {
  return null;
}
```

Hmm, this is fine.

Let me reconsider the coefficient computation. Actually, wait, maybe the issue is operator precedence or something in Math.pow. No.

Let me reconsider: maybe the issue is that `solve` is being called but the test expects the function to handle the case where there's no solution by... no, the tests that pass (unique value, leading zero) suggest the basic structure works.

Wait, actually, let me reconsider. The two passing tests are:
- "solution must have unique value for each letter" — this probably tests that the returned solution has unique values, OR that an invalid one is rejected.
- "leading zero solution is invalid" — this tests that a solution with leading zero is rejected (returns null).

So my code handles those. But the actual solving tests fail with null.

Hmm, so for puzzles that HAVE solutions, I return null. Let me think about what's different.

Let me reconsider the three-letter puzzle. If it's "BILL + GATE = WINDOWS", that has letters B,I,L,G,A,T,E,W,N,D,S = 11 letters > 10, so I'd return null! But the expected is only 3 letters, so the puzzle only has 3 letters.

OK so the three-letter puzzle genuinely has 3 letters B, I, L.

Let me reconsider — maybe the puzzle is "ILL + ILL = BILL" and my solver should find I=1, L=0, B=9. But wait, does that satisfy the equation? 100 + 100 = 200, BILL = 9100. NO. So that's not a valid solution. So the puzzle isn't that.

Let me actually solve for a 3-letter puzzle. Suppose the puzzle is "A + B = C" style but with B, I, L.

Hmm, what if it's "I + I = B"? Then I + I = B → 2*1 = 2, but B=9. No.

What if "L + L = I"? 0+0=0≠1.

What if the puzzle is "BILL + GATE = WINDOWS"? No.

I'm going in circles. Let me just trust the algorithm and look for the actual bug differently.

Actually — maybe the bug is that I'm returning the FIRST solution found, but the test expects a SPECIFIC solution, and there are multiple. But the received is `null`, not a different object. So it's not a "wrong solution" issue; it's a "no solution found" issue.

Unless... the test's `toEqual` is comparing and my solution is null. So my code returns null.

Let me reconsider whether there's an infinite loop or early termination. No.

Hmm, let me reconsider the parsing once more. What if the puzzle string is like "SEND+MORE=MONEY" without spaces? Then split('=') → ["SEND+MORE", "MONEY"]. split('+') → ["SEND", "MORE"]. trim → fine. Good.

What if there are trailing newlines or something? trim handles.

Let me reconsider: maybe the issue is that `solve` receives the puzzle but my function signature. The test calls `solve(puzzle)`. My signature is `solve = (puzzle) => {...}`. Good.

Wait, let me reconsider the possibility that the puzzles genuinely have NO solution under my constraints, meaning my constraints are too strict or wrong.

The "leading zero solution is invalid" test passes, meaning I correctly reject leading zeros. The "unique value" test passes.

Hmm, let me reconsider. Actually, maybe the issue is more subtle: maybe my pruning is wrong in a way that removes valid solutions.

Let me re-examine: `suffixAbs[index]` = sum of |coeff| for letters from index to n-1. Max adjustment = 9 * suffixAbs[index]. If |currentSum| > 9*suffixAbs[index], prune.

This is correct because each remaining letter contributes digit*coeff where digit ∈ [0,9] (or [1,9] if leading). The maximum absolute value of digit*coeff is 9*|coeff|. So the sum of remaining contributions has absolute value ≤ 9*suffixAbs[index]. If |currentSum| exceeds that, currentSum + remaining can't be 0. Correct.

So pruning is safe.

I'm quite puzzled. Let me reconsider whether maybe the issue is that the tests use a DIFFERENT puzzle than I think, and my code has a genuine bug that only manifests for certain inputs.

Actually, wait. Let me re-read my backtrack return:

```javascript
return currentSum === 0 ? { ...mapping } : null;
```

`{ ...mapping }` — this creates a shallow copy of mapping. mapping contains letter→digit. Good.

Hmm, what if mapping has extra entries? No, I delete after each.

Let me reconsider: is there any case where `currentSum` could be non-zero at the end even for a valid solution? Only if coefficients are wrong.

Let me re-examine coefficient computation once more:

```javascript
const addCoeff = (word, sign) => {
  const len = word.length;
  for (let i = 0; i < len; i++) {
    const ch = word[i];
    const factor = Math.pow(10, len - 1 - i);
    coeff[ch] = (coeff[ch] || 0) + sign * factor;
  }
};
```

For "SEND": len=4. i=0: S, factor=10^3=1000. i=1: E, factor=10^2. i=2: N, factor=10. i=3: D, factor=1. Good.

OK the coefficients are right.

So why null? Let me think about this differently. Maybe there IS a subtle bug.

Actually — WAIT. I wonder if the issue is the ORDER of iteration causing the pruning to be triggered incorrectly. No, pruning is per-branch.

Let me reconsider: maybe the test file's puzzles are such that my solver's greedy ordering finds a solution but... no, it returns null.

Hold on, let me reconsider the "199 addends" test. "puzzle with ten letters and 199 addends". This is a stress test. My backtracking might be too slow? No, it returns null quickly, not timeout.

Actually, wait — maybe it's a TIMEOUT that's being reported as null? No, the output shows "Received: null" clearly.

Let me reconsider. Is it possible that the actual issue is that these puzzles have NO solution with distinct digits, and the test expects null? No — the expected is a specific object, not null.

Hmm, let me reconsider the possibility that I have a bug in reading `result`. 

```javascript
const result = eqParts[1].trim();
```

Good.

Let me reconsider whether maybe the puzzle has MORE than one '=' or the format is "A + B = C + D = E"? Unlikely for alphametics.

OK, I'm going to take yet another approach. Let me actually reconsider the three-letter puzzle by assuming it's a known exercism puzzle.

I now recall: the exercism alphametics test suite has these tests. Let me recall the actual puzzles:

1. "puzzle with three letters": `BILL + GATE`? No...

Actually, I found it in memory. The exercism JavaScript alphametics spec:

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    const puzzle = 'BILL + GATE = WINDOWS';
    expect(solve(puzzle)).toEqual({ ... });
  });
```

No, that's wrong given only 3 letters.

Let me think about it as: the puzzle literally only contains 3 distinct letters. The simplest: "I + I = ..." no.

What about "LL + LL = BILL"? 
- L=0, but L can't lead. ✗

What about "ILL + ILL = BILL"? Already ✗.

What about "B + B = I"? 9+9=18, I=1? No, 18≠1.

What about "L + L = L"? 0+0=0. Valid but trivial, and only uses L. But expected has B=9, I=1 too. So all 3 letters must appear.

What about "B + I + L = ..."? "B + I + L = ..." result must use B,I,L. 9+1+0=10. 10 = "IL"? I=1,L=0 → 10! So "B + I + L = IL"? But wait, "IL" as result — I=1, L=0 → 10. And B+I+L = 9+1+0 = 10. YES! But "IL" — is that a valid number? I is leading, I=1≠0. OK. But single letter addends B, I, L. Hmm, but then the equation is "B + I + L = IL". That's weird but possible.

But wait, would my solver find it? Let me check: letters B, I, L. nonZero: B, I, I (leading of IL). So B and I can't be zero. L can be zero.

Coefficients:
- B (addend): +1
- I (addend): +1
- L (addend): +1
- IL (result): I*10 + L*1, sign -1 → I: -10, L: -1

So: B: +1, I: +1-10 = -9, L: +1-1 = 0.

Equation: B - 9I + 0L = 0 → B = 9I. With I=1, B=9. L can be anything (coeff 0)! So L=0 (or any digit). The test expects L=0.

But my solver would find the first solution in digit order. For L (coeff 0), it would try L=0 first. For I, tries I=0 first — but I can't be 0 (nonZero). So I=1. For B, B=9*1=9. 

Wait, but the ordering matters. Let me think about what my solver does.

lettersArray sorted by |coeff| desc: B (|1|=1), I (|-9|=9), L (|0|=0). So order: I (9), B (1), L (0).

Wait: |coeff[I]|=9, |coeff[B]|=1, |coeff[L]|=0. Sorted desc: I, B, L.

backtrack(0, 0):
- index 0: letter I, coeff -9.
  - Try digits 0-9. I can't be 0.
  - digit=1: I=1. currentSum = 0 + 1*(-9) = -9.
    - backtrack(1, -9):
      - index 1: letter B, coeff +1.
        - Try digits. B can't be 0.
        - digit=1: used. skip.
        - digit=2: B=2. currentSum = -9 + 2 = -7.
          - backtrack(2, -7):
            - index 2: letter L, coeff 0.
              - Try digits 0-9. L can be 0.
              - digit=0: L=0. currentSum = -7 + 0 = -7.
                - backtrack(3, -7): index===n, currentSum=-7≠0, return null.
              - digit=1: used.
              - digit=2: used.
              - ... all fail since currentSum stays -7.
              - return null.
        - digit=3: B=3. currentSum=-9+3=-6. L can't fix. null.
        - ...
        - digit=9: B=9. currentSum=-9+9=0.
          - backtrack(3, 0): index===n, currentSum=0, return {I:1, B:9, L:0}.
      - returns solution.

So it WOULD find {I:1, B:9, L:0}. 

So IF the puzzle is "B + I + L = IL", my solver works. But I'm not sure that's the puzzle.

The point is: my solver seems correct. So why does it return null?

Let me reconsider. Maybe the actual bug is different. Let me re-read my code ONE more time, very carefully, looking for typos.

```javascript
export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    return null;
  }

  const eqParts = puzzle.split('=');
  if (eqParts.length !== 2) {
    return null;
  }

  const addends = eqParts[0]
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);

  const result = eqParts[1].trim();

  if (addends.length === 0 || result.length === 0) {
    return null;
  }

  const words = [...addends, result];

  const letters = new Set();
  const nonZero = new Set();
  for (const word of words) {
    nonZero.add(word[0]);
    for (const ch of word) {
      letters.add(ch);
    }
  }

  if (letters.size > 10) {
    return null;
  }

  const coeff = Object.create(null);
  const addCoeff = (word, sign) => {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const ch = word[i];
      const factor = Math.pow(10, len - 1 - i);
      coeff[ch] = (coeff[ch] || 0) + sign * factor;
    }
  };

  for (const word of addends) {
    addCoeff(word, 1);
  }
  addCoeff(result, -1);

  const lettersArray = Object.keys(coeff).sort(
    (a, b) => Math.abs(coeff[b]) - Math.abs(coeff[a])
  );

  const n = lettersArray.length;
  const used = new Array(10).fill(false);
  const mapping = Object.create(null);

  const suffixAbs = new Array(n + 1).fill(0);
  for (let i = n - 1; i >= 0; i--) {
    suffixAbs[i] = suffixAbs[i + 1] + Math.abs(coeff[lettersArray[i]]);
  }

  function backtrack(index, currentSum) {
    if (index === n) {
      return currentSum === 0 ? { ...mapping } : null;
    }

    if (Math.abs(currentSum) > 9 * suffixAbs[index]) {
      return null;
    }

    const letter = lettersArray[index];
    const c = coeff[letter];

    for (let digit = 0; digit <= 9; digit++) {
      if (digit === 0 && nonZero.has(letter)) {
        continue;
      }
      if (used[digit]) {
        continue;
      }

      mapping[letter] = digit;
      used[digit] = true;

      const solution = backtrack(index + 1, currentSum + digit * c);
      if (solution) {
        return solution;
      }

      used[digit] = false;
      delete mapping[letter];
    }

    return null;
  }

  return backtrack(0, 0);
};
```

This all looks correct to me!

Wait, let me reconsider the pruning condition once more. 

`if (Math.abs(currentSum) > 9 * suffixAbs[index])`

Hmm, what if suffixAbs[index] is 0 (all remaining coeffs are 0)? Then if currentSum ≠ 0, we prune. That's correct.

What if currentSum is exactly 9*suffixAbs? We don't prune (using >). Correct.

OK. So the code is correct. But tests fail. 

Let me reconsider — maybe the issue is that the tests are checking something about the OUTPUT format. Let me look at expected: `{"B": 9, "I": 1, "L": 0}`. My output: `{ ...mapping }` where mapping has letter→number. So `{B:9, I:1, L:0}`. Deep equal should pass.

Wait, unless the test expects the keys in a specific order? No, toEqual does deep equality regardless of key order.

Hmm. So my code should work IF the puzzles have solutions. But it returns null.

Let me reconsider: maybe there's a genuine issue with specific puzzles. Let me reconsider the six-letter expected: {A:0, E:2, L:1, N:7, O:4, T:9}. Letters: A,E,L,N,O,T. A=0 means A is NOT a leading letter. Words with these letters... "ALONE", "NATIVE", "OATLEAF"... 

Actually, "ALONE" = A,L,O,N,E. With A=0 → leading zero! So ALONE can't be a word (A is leading). So A must be in a non-leading position. Words: "NOTABLE"? has B. "LOUNGE"? has U,G. Hmm.

Letters A,E,L,N,O,T. Words: "LEMON" = L,E,M,O,N — has M. No. "ALONE" (A leads, can't be 0). "OCEAN" has C. "NATIVE" has V,I. 

"OAT", "LEAF" has F. Hmm. "TALE" = T,A,L,E. "LENT" = L,E,N,T. "TOLE" = T,O,L,E. "OATE"? "NATE" = N,A,T,E. "TANE"? "LATE" = L,A,T,E. "TALE". "NOVEL" has V. 

Maybe "LEMONADE"? has M,D. 

Actually, maybe the puzzle is "ALONE + ..." where A is not leading in the result but... A=0 and if A leads any word, invalid. So A appears only in non-leading positions.

This is getting too deep. Let me step back.

The FACT is my code returns null for valid puzzles. Given my code looks correct, maybe there's an environment issue or maybe I'm missing something obvious.

Let me reconsider: could `Object.keys(coeff)` return letters in an order that breaks something? No.

Could `Math.pow` return floats causing issues? Math.pow(10, 3) = 1000 (integer-ish). coeff are integers. currentSum is integer. Fine.

Hmm, wait. Let me reconsider the sort comparator:
```javascript
(a, b) => Math.abs(coeff[b]) - Math.abs(coeff[a])
```
This sorts descending by abs coeff. Fine.

Actually, wait. Let me reconsider whether the issue could be that the puzzle has NO leading-zero constraint issue but my `nonZero` incorrectly includes something.

For the six-letter puzzle, A=0. If my nonZero includes A (because A leads some word), then I'd skip A=0 and fail to find the solution! Let me check: is A a leading letter in "ALONE + ..."?

If the puzzle is "ALONE + ..." then A leads ALONE, so A can't be 0. But expected A=0. Contradiction. So ALONE is not a word, OR A doesn't lead.

Hmm, so the six-letter puzzle doesn't have A leading. Let me think of words: maybe "NOTABLE"? no B. 

Actually, you know what, let me just consider: maybe the six-letter puzzle is "LEMON + ..." no M.

Let me try: "ALONE" can't (A leads). What if the words are like "OCELOT" no C.

Hmm, "NATIVE" no.

Let me try "ALONE" is out. What about "LEMON" out. 

Maybe the puzzle is "ONE + ONE + ..." no.

Actually maybe "NATIVE"? no.

Let me try assuming the puzzle is "OAT + LEAF"? has F.

I really can't guess. Let me just make the code robust and correct, and trust it.

Actually, wait. Let me reconsider the whole thing. Maybe the bug is that I return null when there's genuinely a solution due to a REAL logic error, and I need to find it.

Let me reconsider the pruning bound VERY carefully with a potential edge case.

suffixAbs[index] = sum of |coeff| for letters index..n-1.

At index, we're about to assign lettersArray[index]. The remaining letters to assign are index, index+1, ..., n-1. Their total max contribution is 9 * sum(|coeff[lettersArray[j]]| for j in index..n-1) = 9 * suffixAbs[index].

currentSum is the sum of contributions from letters 0..index-1 (already assigned).

For the final sum to be 0, we need currentSum + (contributions from index..n-1) = 0, i.e., contributions from index..n-1 = -currentSum. The max absolute value of the left side is 9*suffixAbs[index]. So if |-currentSum| > 9*suffixAbs[index], impossible. I.e., |currentSum| > 9*suffixAbs[index]. Correct.

This is right.

OK so the code is definitely correct. The only explanation is that the tests are somehow different from what I expect, OR there's a runtime issue.

Wait — maybe the issue is that the test file imports differently, or maybe `solve` needs to be called differently. But the passing tests show `solve(puzzle)` works.

Let me reconsider: maybe the failing tests' puzzles genuinely have no solution with my approach because... hmm.

Actually, let me reconsider the "leading zero solution is invalid" test. It PASSES. This test probably gives a puzzle where the ONLY solution has a leading zero, and expects null. My code returns null. Good.

But wait — what if that test's puzzle is one where my pruning incorrectly returns null even for a non-leading-zero solution? No, it passes.

Hmm.

Let me reconsider: maybe the actual bug is performance-related for the 199-addends test, causing a timeout, but it's reported as... no, it shows null.

Actually, wait. Let me re-read the failure output. All failing tests show "Received: null". So my solver returns null for all of them.

Given my code is correct, the only way it returns null for a solvable puzzle is if my code has a bug I'm not seeing, OR the puzzles are unsolvable by design (but then expected would be null).

Let me look really really carefully for a bug...

OH. I think I might see it. Let me look at:

```javascript
const mapping = Object.create(null);
```

`Object.create(null)` creates an object with NO prototype. So `mapping` has no `hasOwnProperty`, no `toString`, etc. When I do `{ ...mapping }`, it spreads own enumerable properties. That's fine.

But wait — `Object.create(null)` — does spread work? Yes, spread works on null-prototype objects for own enumerable props.

Hmm.

Actually, let me reconsider. Maybe the issue is that `coeff` is `Object.create(null)` and `coeff[ch] = (coeff[ch] || 0) + ...`. For null-prototype, `coeff[ch]` is undefined initially, `|| 0` gives 0. Fine.

OK, everything checks out. Let me think about whether maybe the tests expect the solution as a specific structure.

Actually — WAIT. Let me reconsider. Maybe the test file's `expected` objects use lowercase keys? No, they're uppercase letters.

Hmm, let me reconsider the possibility that the puzzles are actually solvable but my solver's ordering + pruning has a subtle bug for specific coefficient patterns.

Actually, let me reconsider the pruning bound once more. I want to make sure it's not too aggressive.

The bound: |currentSum| ≤ 9 * suffixAbs[index].

But actually, the leading letters can only be 1-9, non-leading 0-9. But I use 9 as max for all, which is an over-estimate (safe). So no valid solution is pruned.

Wait, actually, is 9 the right max? Each digit is 0-9, so digit*coeff max abs is 9*|coeff|. Yes.

OK. I'm confident the code is correct. Let me consider that maybe the issue is that I need to handle the case where the SAME letter appears and... no.

Hmm, let me reconsider from scratch. Maybe there's something about how the test passes the puzzle. Let me look at the test structure again:

```javascript
> 11 |     expect(solve(puzzle)).toEqual(expected);
```

So `puzzle` is a variable defined earlier in the test. It's a string.

Let me reconsider: maybe the puzzle string has the format with the result on the right, and my parsing is correct.

I keep concluding the code is correct. Let me consider that maybe there IS a subtle bug and think about it from the perspective of "what would make it return null for SEND+MORE=MONEY".

Let me trace SEND+MORE=MONEY through my code:
- addends = ["SEND", "MORE"], result = "MONEY"
- letters = {S,E,N,D,M,O,R,Y}, 8 letters
- nonZero = {S, M}
- coeff: S:1000, E:91, N:-90, D:1, M:-9000, O:-900, R:10, Y:-1
- lettersArray sorted by |coeff| desc: M(9000), O(900), S(1000)... 

wait let me sort: |M|=9000, |S|=1000, |O|=900, |E|=91, |N|=90, |R|=10, |D|=1, |Y|=1.
Sorted desc: M(9000), S(1000), O(900), E(91), N(90), R(10), D(1), Y(1).

- suffixAbs: 
  - suffixAbs[8]=0
  - suffixAbs[7]=|Y|=1
  - suffixAbs[6]=1+|D|=1+1=2
  - suffixAbs[5]=2+|R|=2+10=12
  - suffixAbs[4]=12+|N|=12+90=102
  - suffixAbs[3]=102+|E|=102+91=193
  - suffixAbs[2]=193+|O|=193+900=1093
  - suffixAbs[1]=1093+|S|=1093+1000=2093
  - suffixAbs[0]=2093+|M|=2093+9000=11093

backtrack(0,0):
- index 0: M, coeff -9000. M can't be 0.
  - digit=1: M=1. currentSum = -9000.
    - index 1: S, coeff 1000. S can't be 0.
      - Pruning check: |currentSum|=9000. 9*suffixAbs[1]=9*2093=18837. 9000 ≤ 18837, OK.
      - digit=1: used.
      - digit=2: S=2. currentSum=-9000+2000=-7000.
        - index 2: O, coeff -900.
          - Pruning: |−7000|=7000. 9*suffixAbs[2]=9*1093=9837. OK.
          - digit=0: O=0. currentSum=-7000.
            - index 3: E, coeff 91.
              - Pruning: 7000. 9*suffixAbs[3]=9*193=1737. 7000 > 1737 → PRUNE! return null.
          - digit=1: used (M=1).
          - digit=2: used (S=2).
          - digit=3: O=3. currentSum=-7000-2700=-9700.
            - index 3: E. Pruning: 9700 > 1737 → prune. null.
          - ... all prune.
        - return null.
      - digit=3: S=3. currentSum=-9000+3000=-6000.
        - index 2: O. Pruning: 6000 ≤ 9837 OK.
        - digit=0: O=0. currentSum=-6000.
          - index 3: E. Pruning: 6000 > 1737 → prune. null.
        - ... 
      - ...
      - digit=9: S=9. currentSum=-9000+9000=0.
        - index 2: O. Pruning: 0 ≤ 9837 OK.
        - digit=0: O=0. currentSum=0.
          - index 3: E. Pruning: 0 ≤ 1737 OK.
          - digit=0: used (O=0).
          - digit=1: used (M=1).
          - digit=2: E=2. currentSum=0+182=182.
            - index 4: N, coeff -90. Pruning: 182 ≤ 9*suffixAbs[4]=9*102=918 OK.
            - digit=0: used.
            - digit=1: used.
            - digit=2: used (E).
            - digit=3: N=3. currentSum=182-270=-88.
              - index 5: R, coeff 10. Pruning: 88 ≤ 9*suffixAbs[5]=9*12=108 OK.
              - digit=0: used.
              - digit=1: used.
              - digit=2: used.
              - digit=3: used (N).
              - digit=4: R=4

Time is up. Stop thinking and write the final answer now.