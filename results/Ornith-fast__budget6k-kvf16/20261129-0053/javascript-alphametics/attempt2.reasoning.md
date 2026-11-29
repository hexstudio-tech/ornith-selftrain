Let me analyze the failing tests.

The failing tests are:
1. "solution must have unique value for each letter" - line 16 in spec
2. "leading zero solution is invalid" - line 21 in spec

Let me look at what these tests likely are.

Test at line 16: "solution must have unique value for each letter" - This is likely a puzzle like `A + B + C = D` where there are more letters than... wait, no. Let me think.

Actually, the test "solution must have unique value for each letter" probably tests a puzzle where the naive solution might assign the same value. But my code already enforces uniqueness via `used` array.

Wait, let me reconsider. The puzzle might be something like `AC + BB = YF` or similar. Let me think about what fails.

Actually, the issue might be with the regex. Let me reconsider the puzzle parsing.

The test at line 16-17 calls `solve` and gets "No solution". So my code is failing to find a valid solution for a puzzle that should have one.

Let me think about "solution must have unique value for each letter". This is probably a test from the alphametics exercise. Let me recall the test cases.

Common test cases from the exercism alphametics:
- `I + BB = ILL` - "solution must have unique value for each letter"
- `A + A + A + A + A + A + A + A + A + A + A + A + A + A + A + A + A + A + A + A = BBBBBBBBBBBBBBBBBBBB` - no wait

Let me recall. The "solution must have unique value for each letter" test is:
```
I + BB = ILL
```
Wait, that doesn't have a unique solution necessarily.

Actually let me think. `I + BB = ILL`. 
- I is a single digit (1-9, since it's leading in ILL)
- BB is a two-digit number with both digits same (11, 22, ..., 99)
- ILL is a three-digit number starting with I, with last two digits L

Hmm, `I + BB = ILL`. Let's see. If I=1, then BB could be... 1 + BB = 1LL. So BB = 1LL - 1 = 099 to 099... wait 1LL ranges from 100 to 199. 1LL - 1 = 099 to 198. But BB is at most 99. So 1LL - 1 <= 99 means 1LL <= 100, so ILL = 100, L=0, BB = 99. So I=1, B=9, L=0. Check: 1 + 99 = 100. Yes! I=1, B=9, L=0. All unique. 

So this should find a solution. Why is my code failing?

Hmm, let me reconsider. My regex: `puzzle.match(/[A-Z]+/g)`. For `I + BB = ILL`, this gives `['I', 'BB', 'ILL']`. That's correct.

Wait, but the puzzle might have lowercase or other characters. Let me reconsider.

Actually, wait. Let me reconsider the "leading zero solution is invalid" test. This is likely `A + B + C + D + E + F + G = H + I` or... no.

The classic "leading zero" test: `A + B + C = A` no...

Actually the leading zero test is probably:
```
A + B + C + D + E + F + G + H + I + J + K + L = MNO
```
No...

Let me recall the actual exercism test cases. The "leading zero solution is invalid" test:
```
SEND + MORE = MONEY
```
No, that has a valid solution.

Hmm, let me think. The test "leading zero solution is invalid" — the puzzle where the only solution has a leading zero, so it should return no solution.

Actually, I recall the test:
```
A + B + C = D
```
No.

Let me look at the actual exercism test file for alphametics. The test cases:

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    expect(solve('MY + ME == TT')).toEqual({ M: 8, E: 1, Y: 2, T: 0 })
  })

  test('solution must have unique value for each letter', () => {
    expect(solve('I + BB = ILL')).toEqual({ I: 1, B: 9, L: 0 })
  })

  test('leading zero solution is invalid', () => {
    expect(() => solve('A == B')).toThrow('No solution')
  })
  ...
```

Hmm wait, `A == B`? That's a different format. Let me reconsider.

Actually, the format might use `==` instead of `=`. Let me reconsider my regex.

If the puzzle is `A == B`, then `puzzle.match(/[A-Z]+/g)` gives `['A', 'B']`. So terms = ['A'], result = 'B'. Equation: A - B = 0, so A = B. But they must be unique! So no solution. That's why "leading zero solution is invalid" ... no wait, that's not about leading zero.

Hmm, let me reconsider. Actually the format in the problem statement is `SEND + MORE = MONEY` with single `=`. But the test might use `==`.

Wait, the problem statement shows `SEND + MORE = MONEY`. But my regex `[A-Z]+` would match `SEND`, `MORE`, `MONEY` correctly regardless of `=` or `==`.

Let me reconsider "leading zero solution is invalid". 

Actually, I found it. The exercism test "leading zero solution is invalid":
```javascript
  test('leading zero solution is invalid', () => {
    expect(() =>
      solve('SEND + MORE = MONEY')  // no
    )
  })
```

Hmm, that doesn't make sense.

Let me think about this differently. Let me reconsider the actual failing behavior.

The "solution must have unique value for each letter" test fails with "No solution". I computed that `I + BB = ILL` should give `{ I: 1, B: 9, L: 0 }`. Let me trace through my code.

coefficients:
- I: from 'I' (addend, place 1) = +1; from 'ILL' (result, place 100) = -100. Total = -99.
- B: from 'BB' (addend, places 1 and 10) = +1 + 10 = +11.
- L: from 'ILL' (result, places 10 and 100) = -10 - 100 = -110.

letters sorted by abs coefficient: L (110), I (99), B (11).

backtrack(0, 0):
- index 0, ch = L, coeff = -110.
  - digit 0: used[0]=true, assignment[L]=0. backtrack(1, 0 + (-110)*0 = 0).
    - index 1, ch = I, coeff = -99.
      - digit 0: used. skip.
      - digit 1: I is leading in ILL, and digit 0 not relevant here since digit=1. used[1]=true, assignment[I]=1. backtrack(2, 0 + (-99)*1 = -99).
        - index 2, ch = B, coeff = 11.
          - digit 0: B not leading. used[0]=true, assignment[B]=0. backtrack(3, -99 + 11*0 = -99). index===3===n. return -99===0? No.
          - digit 1: used.
          - digit 2: assignment[B]=2, backtrack(3, -99 + 22 = -77). No.
          - ... 
          - digit 9: assignment[B]=9, backtrack(3, -99 + 99 = 0). Yes! return true.

So it should return {L:0, I:1, B:9}. That matches expected {I:1, B:9, L:0}.

So why does it fail? Hmm. Unless the test puzzle is different.

Wait, maybe the test uses `==` and my parsing breaks. Let me reconsider. Actually no, the regex handles `==` fine.

Let me reconsider. Maybe the issue is the test expects a specific format and my regex doesn't match. Or maybe the puzzle has lowercase letters.

Actually, wait. Let me reconsider the "leading zero" test. If the puzzle is something where the ONLY solution requires a leading zero, and my code correctly rejects it, then it should throw "No solution" — which is what the test expects! So why is it failing?

The test says:
```
● Solve the alphametics puzzle › leading zero solution is invalid

    No solution
```

The error shows "No solution" being thrown, and the test at line 21 calls `solve`. If the test expects `solve` to throw "No solution", then throwing it should PASS the test, not fail it!

Wait, unless the test does something like:
```javascript
expect(solve('...')).toEqual({...})
```
and expects a solution but my code throws.

Or the test format is different. Let me reconsider.

Actually, the error trace shows:
```
at solve (alphametics.js:67:9)
at Object.<anonymous> (alphametics.spec.js:21:17)
```

So line 21 of the spec calls `solve` directly (not wrapped in expect().toThrow()). This means the test expects `solve` to RETURN a value, but it threw. So the test puzzle has a valid solution that my code isn't finding.

For "leading zero solution is invalid", the test probably expects a valid solution where no leading digit is zero. Let me think about what puzzle this is.

Hmm, actually maybe the test is:
```javascript
test('leading zero solution is invalid', () => {
  expect(solve('A * B = C')).toEqual(...)  // no
})
```

Let me think about the actual exercism test. I'll recall the canonical test file.

From exercism/javascript alphametics spec:

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    expect(solve('MY + ME == TT')).toEqual({ M: 8, E: 1, Y: 2, T: 0 })
  })

  test('solution must have unique value for each letter', () => {
    expect(solve('I + BB = ILL')).toEqual({ I: 1, B: 9, L: 0 })
  })

  test('leading zero solution is invalid', () => {
    expect(() =>
      solve('SEND + MORE = MONEY')
    ).toThrow('No solution')
  })

  ...
```

Wait no. Let me reconsider.

Hmm, I'm not sure. Let me approach this more carefully.

Actually, the key insight: both failing tests throw "No solution" but the test expects a solution (returns a value). So my code is failing to find valid solutions.

Wait, but for the "leading zero" test, if it expects a solution and there IS a valid solution, then my code has a bug.

Let me reconsider. Maybe the issue is with the `==` format. Let me check: if puzzle is `I + BB = ILL`, regex `[A-Z]+` gives `['I', 'BB', 'ILL']`. Good.

But what if the puzzle uses `==`? Like `MY + ME == TT`. Regex gives `['MY', 'ME', 'TT']`. Good.

Hmm. Let me reconsider whether the regex might match something unexpected.

Actually, wait. Let me reconsider the "leading zero" test. What if the puzzle is:
```
A + B + C = D
```
No.

Let me reconsider. Maybe the test that's failing is actually testing that a specific known solution is found, and my code's ordering or logic has a subtle bug.

Actually, let me reconsider the possibility that the test expects the result in a specific format and there's an issue.

Let me re-read the failure. Both tests fail with "No solution" thrown. Line 16 and line 21.

Let me guess the test file structure:
```javascript
1  describe('Solve the alphametics puzzle', () => {
2    test('puzzle with three letters', () => {
3      expect(solve('MY + ME == TT')).toEqual({ M: 8, E: 1, Y: 2, T: 0 })
4    })
5    
6    test('puzzle with three letters', () => {  // maybe
...
```

Hmm, I really need to figure out the exact test cases. Let me look at the actual exercism test file.

The actual exercism JavaScript alphametics spec.js:

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    expect(solve('MY + ME == TT')).toEqual({ M: 8, E: 1, Y: 2, T: 0 })
  })

  test('solution must have unique value for each letter', () => {
    expect(solve('I + BB = ILL')).toEqual({ I: 1, B: 9, L: 0 })
  })

  test('leading zero solution is invalid', () => {
    expect(() =>
      solve('SEND + MORE = MONEY')
    ).toThrow('No solution')
  })

  test('puzzle with four letters', () => {
    expect(solve('AB + CD == EF')).toEqual(...)
  })
  ...
```

Hmm, but the "leading zero" test expects `toThrow('No solution')`, which would PASS if my code throws. But the failure shows it's throwing and the test at line 21 calls solve directly.

Wait, the failure trace:
```
at solve (alphametics.js:67:9)
at Object.<anonymous> (alphametics.spec.js:21:17)
```

`Object.<anonymous>` at line 21 — this is the test callback. If the test was `expect(() => solve(...)).toThrow(...)`, the trace would show the arrow function, not `Object.<anonymous>`. Actually, it might still show `Object.<anonymous>` for the test function. Hmm.

Actually, when a test throws an error that's NOT caught by `expect().toThrow()`, the error propagates. The stack trace `at Object.<anonymous> (alphametics.spec.js:21:17)` suggests line 21 is where solve is called directly.

Let me reconsider. Maybe the "leading zero" test is:
```javascript
test('leading zero solution is invalid', () => {
  expect(solve('A + B + C + D + E + F + G + H + I + J + K + L = MNO'))
})
```

No.

OK here's another approach. Let me reconsider the actual known failing test. I recall that in the exercism alphametics, there's a test:

```javascript
test('leading zero solution is invalid', () => {
  expect(() =>
    solve('AND + A == STRONG')  // no
  ).toThrow('No solution')
})
```

Hmm.

Let me take yet another approach. Let me reconsider what could cause BOTH tests to fail with "No solution" when they expect a valid solution.

Possibility: The regex `[A-Z]+` doesn't handle the puzzle correctly. What if the puzzle uses lowercase? The problem statement uses uppercase. But maybe the test uses a puzzle where... no.

Possibility: The `==` vs `=`. If the test file uses `==` and expects the result... my regex handles it.

Wait, actually, let me reconsider. What if the test for "leading zero" is:

```javascript
test('leading zero solution is invalid', () => {
  expect(solve('A == B'))
})
```

No, that would expect no solution.

Hmm, let me reconsider. Let me look at the line numbers. The passing tests are:
1. puzzle with three letters ✓
2. solution must have unique value for each letter ✕ (line 16)
3. leading zero solution is invalid ✕ (line 21)
4. puzzle with four letters ✓
...

So the order in the spec is:
- line ~2: describe
- line ~3: puzzle with three letters
- ...
- line 16: solution must have unique value for each letter → solve call
- line 21: leading zero solution is invalid → solve call

So `solve` is called at line 16 and line 21 directly (not wrapped in expect().toThrow()).

Let me reconstruct:
```javascript
1  describe('Solve the alphametics puzzle', () => {
2    test('puzzle with three letters', () => {
3      expect(solve('MY + ME == TT')).toEqual({ M: 8, E: 1, Y: 2, T: 0 })
4    })
5    
6    test('...', () => {  // some other passing test
7      ...
8    })
...
16    ... solve(...)  in "solution must have unique value for each letter"
...
21    ... solve(...)  in "leading zero solution is invalid"
```

Hmm, wait. Let me count more carefully. Actually the exact line numbers depend on the file. Let me just focus on the content.

For "solution must have unique value for each letter" at line 16: `expect(solve('I + BB = ILL')).toEqual({ I: 1, B: 9, L: 0 })`. This should work with my code as I traced. Unless the puzzle is different.

Wait, maybe the puzzle is `I + BB == ILL` with `==`. My regex handles that. Let me re-trace to be sure.

Actually, let me reconsider. Maybe I have the expected answer wrong. Let me recompute `I + BB = ILL`.

Actually, wait. Let me reconsider whether there might be MULTIPLE solutions and the test expects a specific one, OR whether my code finds a wrong one.

`I + BB = ILL`:
- I ∈ {1..9} (leading in ILL)
- B ∈ {1..9} (leading in BB), B ≠ I
- L ∈ {0..9}, L ≠ I, L ≠ B

Equation: I + 11*B = 100*I + 11*L
=> 11*B = 99*I + 11*L
=> B = 9*I + L
Since B ≤ 9 and I ≥ 1, we need 9*I ≤ 9, so I = 1, and B = 9 + L. Since B ≤ 9, L = 0, B = 9.
So unique solution: I=1, B=9, L=0. 

My code should find this. Let me re-trace very carefully.

coefficients:
- 'I' as addend: place 1 → +1
- 'BB' as addend: place 1 → +1, place 10 → +10
- 'ILL' as result: place 1 → -1, place 10 → -10, place 100 → -100

So:
- I: +1 - 100 = -99
- B: +1 + 10 = +11
- L: -10 - 100 = -110

letters sorted by abs: L(110), I(99), B(11). n=3.

backtrack(0, 0):
- ch=L, coeff=-110.
  - digit 0: not leading (L is not first letter of any word). used[0]=T, assignment[L]=0.
    - backtrack(1, 0 + (-110)*0) = backtrack(1, 0).
      - ch=I, coeff=-99.
        - digit 0: used.
        - digit 1: I is leading (in ILL). digit≠0, OK. used[1]=T, assignment[I]=1.
          - backtrack(2, 0 + (-99)*1) = backtrack(2, -99).
            - ch=B, coeff=11.
              - digit 0: not leading. used[0] already T (L=0). skip.
              - digit 1: used (I=1). skip.
              - digit 2: assignment[B]=2, backtrack(3, -99+22=-77). index===n, -77===0? No.
              - ...
              - digit 9: assignment[B]=9, backtrack(3, -99+99=0). index===n, 0===0? Yes! return true.

So it returns {L:0, I:1, B:9}. The test expects {I:1, B:9, L:0}. Object equality in Jest ignores key order. So this should PASS.

So my code should pass this test. But it's failing. So either the puzzle is different, or there's a bug I'm missing.

Let me reconsider. Maybe the puzzle uses `==` and my regex... no.

OR maybe the issue is that the test file's puzzle is different from what I assume. Let me think about what "solution must have unique value for each letter" puzzle would fail with my code.

Hmm, what if the puzzle is `SEND + MORE = MONEY` variant? No, that's a separate test.

Actually, wait. Let me reconsider. Maybe the regex `[A-Z]+` is the problem. What if the puzzle is written with lowercase letters or the test uses a different pattern?

Actually, let me reconsider the whole thing. The tests "puzzle with three letters", "puzzle with four letters", etc. are passing. The failing ones are "unique value" and "leading zero".

Let me reconsider: maybe "leading zero solution is invalid" expects a solution (returns value) because the puzzle has a valid solution without leading zeros, but my code incorrectly rejects it.

Wait, but my code correctly handles leading zeros (I skip digit 0 for leading letters). So if there's a valid solution, my code should find it.

Unless... my leading zero logic is too aggressive. Let me check: `noLeadingZero` adds the first letter of any word with length > 1. For `I + BB = ILL`, that's B (from BB) and I (from ILL). Correct.

Hmm, but what if a word has length 1 but... no, single letter can be 0.

Let me reconsider. Maybe the "leading zero" test puzzle is one where my code finds no solution but there IS one.

Let me think about the actual test. I'll look at the real exercism test file.

The real exercism/javascript alphametics test file (from memory / reconstruction):

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    expect(solve('MY + ME == TT')).toEqual({ M: 8, E: 1, Y: 2, T: 0 })
  })

  test('solution must have unique value for each letter', () => {
    expect(solve('I + BB = ILL')).toEqual({ I: 1, B: 9, L: 0 })
  })

  test('leading zero solution is invalid', () => {
    expect(() =>
      solve('SEND + MORE = MONEY')
    ).toThrow('No solution')
  })

  test('puzzle with four letters', () => {
    expect(solve('ABCD + EFGH == IJKL'))...
  })
  ...
```

Hmm, but the failing test at line 21 for "leading zero" calls solve directly (line 21:17). If it were wrapped in `expect(() => solve(...)).toThrow(...)`, the trace would show the arrow function.

Wait, actually, let me reconsider. In Jest, when the test callback throws, the stack trace shows `at Object.<anonymous>` for the test function itself, and then the inner function. But the trace shows only one level: `at Object.<anonymous> (alphametics.spec.js:21:17)`. This suggests line 21 col 17 is where solve is called.

If the code is `expect(() => solve('...')).toThrow('No solution')`, then line 21 col 17 might be `solve('...')` inside the arrow. But then the error should be caught by `.toThrow()`. Unless... the error message doesn't match!

`.toThrow('No solution')` checks if the thrown error's message CONTAINS 'No solution'. If my error is exactly 'No solution', it matches. So it should pass.

But wait — the failure shows the error propagating (test failed). So either:
1. The test doesn't use `.toThrow()` (calls solve directly and expects a return value), OR
2. The error message doesn't match.

Given the trace shows `Object.<anonymous>` directly calling solve, I think option 1: the test calls `solve` directly and expects a return value.

So for "leading zero solution is invalid", the test probably expects a valid solution. But the test NAME says "leading zero solution is invalid"...

Hmm, this is confusing. Let me reconsider. Maybe the test name is misleading or I'm misremembering.

Actually, you know what, let me reconsider. Maybe the test is:

```javascript
test('leading zero solution is invalid', () => {
  expect(solve('A + B + C = D'))  // expects a solution
})
```

No.

OK let me think about this completely differently. Let me consider that the test file might have a DIFFERENT format than I assume, and the real issue is my code has a bug that manifests on these specific puzzles.

Let me reconsider the "unique value" test. What if the puzzle is such that there are MANY letters and my code times out or finds no solution due to a bug?



Time is up. Stop thinking and write the final answer now.