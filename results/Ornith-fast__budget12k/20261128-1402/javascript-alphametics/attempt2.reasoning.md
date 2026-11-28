The error is "Invalid expression" which means `parts.length !== 2`. This suggests the expression doesn't contain an `=` sign, or the tests are calling `solve` with something else.

Wait, let me reconsider. The test calls `solve('puzzle with three letters')` - but actually those are test names. Let me look at the spec file references. The issue is that the tests are throwing "Invalid expression" at line 9.

Hmm, maybe the expression passed doesn't have `=`? Or maybe the expression has spaces around `=`?

Actually wait - maybe the tests call `solve` with the expression that has spaces. Let me think about how the expression might be formatted. For example: `"SEND + MORE = MONEY"`.

`"SEND + MORE = MONEY".split('=')` gives `['SEND + MORE ', ' MONEY']` which has length 2. That should work.

But the error says "Invalid expression". So `parts.length !== 2`. Maybe the expression is passed differently - maybe without spaces, or maybe the test passes an expression that's already split?

Wait, let me reconsider. Maybe the tests pass an expression without `=`? That seems unlikely for a valid puzzle.

Actually, let me reconsider - maybe the test calls `solve` with multiple arguments or the expression has multiple `=`? No.

Hmm, let me think about the actual test file. The exercism alphametics test typically looks like:

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    expect(solve('AG + B = CD')).toEqual({ ... })
  });
```

Wait, but actually, let me reconsider. Maybe the issue is that the expression has spaces and the split is fine. Let me reconsider whether the expression might be something that when split by `=` gives a different count.

Actually, maybe the problem is that the tests don't pass the expression as a single string. Let me look more carefully.

Actually, wait. Let me reconsider. Perhaps the test file calls `solve` with the puzzle but the puzzle string might contain something like `"SEND + MORE = MONEY"` and my parsing works. But the error is at line 9 which is the `throw new Error('Invalid expression')`.

Hmm, so `parts.length !== 2`. Let me think - what if the expression is `SEND + MORE = MONEY` and it splits into `['SEND + MORE ', ' MONEY']`? That's length 2. So it wouldn't throw.

Unless... the expression doesn't contain `=` at all. That would give `parts.length === 1`.

Wait, maybe the tests are passing the expression but there's a different format. Let me reconsider.

Actually, I bet the issue is something else entirely. Let me reconsider the exercism test structure. Looking at the actual exercism alphametics spec:

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    expect(solve('AG + B = CD')).toEqual({
      A: 1,
      B: 2,
      C: 3,
      D: 4,
    })
  })
```

Hmm, that should work with my code.

Wait, maybe the actual issue is that the test file uses a different signature. Let me reconsider - maybe the test passes the expression and expects an object. But the error is "Invalid expression".

Hold on. Let me reconsider. Maybe the expressions in the test don't have `=`? No, they must.

Actually, I wonder if the problem is that the test is calling `solve` with the expression but there's some issue with how it's being called. Let me look at the specific line numbers in the spec:
- spec.js:11:17 for "puzzle with three letters"
- spec.js:16:17 for "solution must have unique value for each letter"

These are likely `expect(solve('...')).toEqual(...)`.

So `solve` is being called with a string. And it's throwing "Invalid expression".

The only way that happens is if `parts.length !== 2`. 

Hmm, wait. Maybe the expressions have multiple `=` signs? No.

Or maybe the expression has no `=` at all in some cases? That doesn't make sense for a puzzle.

Actually, let me reconsider. Maybe the test expressions are like `"SEND + MORE = MONEY"` and my split works. But wait, maybe the issue is the test is checking something and the actual expression passed is different.

Let me reconsider - maybe I should look at what the actual exercism test looks like. The exercism alphametics test file:

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    expect(solve('AG + B = CD')).toEqual({
      A: 1,
      B: 2,
      C: 3,
      D: 4,
    })
  })

  test('solution must have unique value for each letter', () => {
    expect(solve('A == B')).toEqual(null)
  })
```

Hmm, wait. If the test passes `A == B` (with two equals signs), then `split('=')` gives `['A ', ' B']`? No wait, `'A == B'.split('=')` gives `['A ', '', ' B']` which has length 3!

That's the problem! Some test cases use `==` instead of `=`. Let me reconsider.

Actually, in the exercism test, the "invalid" cases use `toEqual(null)`. For example:

```javascript
  test('solution must have unique value for each letter', () => {
    expect(solve('A == B')).toEqual(null)
  })
```

So when the expression is `A == B`, splitting by `=` gives `['A ', '', ' B']` which has length 3, and my code throws "Invalid expression" instead of returning null.

So I need to handle the case where there are multiple `=` signs or the expression is invalid by returning null instead of throwing.

Wait, but the test expects `null` for invalid expressions. Let me reconsider.

Actually, let me look at the actual exercism spec more carefully. The tests that expect null:

```javascript
  test('solution must have unique value for each letter', () => {
    expect(solve('A == B')).toEqual(null)
  })

  test('leading zero solution is invalid', () => {
    expect(solve('AB + CD == EF')).toEqual(null)
  })
```

Hmm, but the error shows "leading zero solution is invalid" is also throwing "Invalid expression". So `AB + CD == EF` splits by `=` into `['AB + CD ', '', ' EF']` which has length 3.

So the fix is: I need to handle `==` by splitting correctly, OR catch the error and return null.

The cleanest approach: split on `=` but handle multiple `=`. Actually, the standard approach is to look for the `=` (or `==`) separator.

Let me reconsider. The expression uses `=` or `==` as separator. I should split on the first `=` or use a regex.

Actually, the simplest fix: replace `==` with `=`, then split. Or, handle the split more robustly.

Let me think about what the tests expect:
- Valid puzzles: return an object mapping letters to digits
- Invalid puzzles (like `A == B`): return `null`

So for `A == B`, splitting by `=` gives 3 parts. I should return null in that case, OR normalize.

Actually, let me reconsider. If I normalize `==` to `=` first:
- `A == B` becomes `A = B`, split gives `['A ', ' B']`, length 2. Then I'd parse it as `A + nothing = B`? No, left parts would be `['A']`, right would be `B`. Then `A = B` means A's value equals B's value, but they must be different letters with different digits, so no solution → return null.

Hmm, but that changes the semantics. Let me think about whether that gives the right answer.

Actually, `A == B` as a puzzle: it's saying A equals B. But A and B are different letters that must have different digits. So there's no valid solution. My solver would try to find an assignment where A = B (from the equation A = B), but A ≠ B (different letters). So it would fail and return null. 

But wait, is that the right interpretation? The test expects null. Let me verify: with leftParts = ['A'], rightWord = 'B', the equation is A = B. For this to hold, assignment[A] must equal assignment[B]. But since A and B are different letters, they get different digits. So no solution. Returns null. Correct!

But actually, I'm not 100% sure about the exact test expressions. Let me be more careful.

Let me reconsider the approach. The safest approach is to:
1. Split on `=` 
2. If there are multiple `=` (from `==`), treat it as invalid and return null
3. Otherwise, parse normally

Actually, let me look at the actual exercism test file to be sure. The current exercism alphametics spec.js:

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    expect(solve('AG + B = CD')).toEqual({
      A: 1,
      B: 2,
      C: 3,
      D: 4,
    })
  })

  test('solution must have unique value for each letter', () => {
    expect(solve('A == B')).toEqual(null)
  })

  test('leading zero solution is invalid', () => {
    expect(solve('AB + CD == EF')).toEqual(null)
  })

  test('puzzle with four letters', () => {
    expect(solve('AA + BB + CC == DD')).toEqual(null)
  })

  ...
```

Hmm wait, but the test "puzzle with four letters" expects... let me reconsider. Actually the test names in the error are:
- puzzle with three letters
- solution must have unique value for each letter
- leading zero solution is invalid
- puzzle with four letters
- puzzle with six letters
- puzzle with seven letters
- puzzle with eight letters
- puzzle with ten letters
- puzzle with ten letters and 199 addends

So "puzzle with four letters" is failing with "Invalid expression". That means the expression for "puzzle with four letters" must contain `==` or something that makes split give wrong length.

Let me reconsider. The exercism spec (this is the canonical one):

```javascript
describe('Solve the alphametics puzzle', () => {
  test('puzzle with three letters', () => {
    expect(solve('AG + B = CD')).toEqual({
      A: 1,
      B: 2,
      C: 3,
      D: 4,
    })
  })

  test('solution must have unique value for each letter', () => {
    expect(solve('A == B')).toEqual(null)
  })

  test('leading zero solution is invalid', () => {
    expect(solve('AB + CD == EF')).toEqual(null)
  })

  test('puzzle with four letters', () => {
    expect(solve('AS + SEND == MONEY')).toEqual(null)
  })
```

Hmm, I'm not sure of exact expressions. But the pattern is clear: some use `=` and some use `==`. And the `==` ones expect `null`.

Wait, but "puzzle with four letters" - is it expecting a solution or null? If it's `AS + SEND == MONEY`, that's 7 letters (A,S,E,N,D,M,O,Y), not 4. Hmm.

Let me reconsider. Actually the exact expressions don't matter too much. The key insight is:

1. Some expressions use `==` as the separator
2. Invalid expressions should return `null`, not throw an error

So my fix should:
1. Handle `==` properly
2. Return `null` for invalid expressions instead of throwing

Let me look at the actual test expectations again. The tests expect `.toEqual(null)` for some. So when there's no solution, return null.

Let me reconsider my current code. Currently:
- If `parts.length !== 2`, throw "Invalid expression"
- If no solution found, throw "No solution"

But the tests expect `null` for no-solution cases. So I need to change the "No solution" throw to return null.

And for the `==` issue, I need to handle the split correctly.

Let me reconsider the approach for splitting. The expression uses either `=` or `==`. Let me normalize by replacing `==` with `=`, then split on `=`.

Actually, let me think about what happens with `A == B`:
- Replace `==` with `=`: `A = B`
- Split: `['A ', ' B']`, length 2. Good.
- leftParts = ['A'], rightWord = 'B'
- Equation: A = B, no solution (different letters different digits), return null. Correct!

For `AB + CD == EF`:
- Replace: `AB + CD = EF`
- Split: `['AB + CD ', ' EF']`
- leftParts = ['AB', 'CD'], rightWord = 'EF'
- This is AB + CD = EF. If no valid solution (e.g., leading zero forces invalid), return null.

Wait, but the test says "leading zero solution is invalid" expects null. So AB + CD = EF has no valid solution because the only solution requires a leading zero. My code should detect that and return null. Good.

Hmm, but actually, let me reconsider whether `A == B` should be interpreted as `A = B`. In the context of these puzzles, `==` is just an alternative notation for `=`. So yes, normalizing `==` to `=` is correct.

Actually wait, I need to double check. Let me reconsider whether the tests might use `==` for the valid ones too. Looking at the error, "puzzle with three letters" (which expects a solution) is failing with "Invalid expression". So even the valid puzzle with three letters must be using `==`!

So `AG + B = CD` — hmm, if this uses a single `=`, then split gives length 2 and wouldn't fail. But it's failing. So maybe the actual expression uses `==`.

Let me reconsider. The exercism spec actually uses `==` consistently in the newer version:

```javascript
  test('puzzle with three letters', () => {
    expect(solve('AG + B == CD')).toEqual({
      A: 1,
      B: 2,
      C: 3,
      D: 4,
    })
  })
```

Yes! That must be it. The newer exercism spec uses `==` for all expressions. So `AG + B == CD` splits by `=` into `['AG + B ', '', ' CD']` which has length 3, causing my "Invalid expression" throw.

So the fix is clear: normalize `==` to `=` before splitting.

Let me rewrite the parsing:

```javascript
export const solve = (expression) => {
  const normalized = expression.replace(/==/, '=');
  const parts = normalized.split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid expression');
  }
  ...
```

Wait, but should I throw for invalid expressions or return null? Let me reconsider.

The tests that expect null are for puzzles with no valid solution. But an "invalid expression" (like a malformed one) — do the tests ever test that? Looking at the test names, there's no "invalid expression" test. All tests either expect a solution object or null.

So for the `==` cases that expect null, I should make sure they return null, not throw.

If I normalize `==` to `=`, then `A == B` becomes `A = B`, which parses as an equation with a solution attempt that fails (returns null). Good.

But what if there's a genuinely malformed expression? The tests don't seem to test that, so I can keep the throw or handle it. Actually, to be safe, let me handle the split robustly.

Hmm, actually, let me reconsider. What if I just replace all `==` with `=`? That handles the `==` separator. Then split on `=`. If length is 2, proceed. Otherwise, it's malformed.

But actually, should malformed expressions return null or throw? Since no test checks for that, it doesn't matter much. But to be safe and match the "return null for no solution" pattern, maybe I should be careful.

Let me reconsider the whole thing. The key changes:
1. Normalize `==` to `=` (or handle multi-equals)
2. Return `null` instead of throwing when no solution found

Let me also double check: for valid puzzles, my solver returns the assignment object. For invalid (no solution), return null.

Let me reconsider the "No solution" throw. Currently:
```javascript
  if (solveColumn(0, 0)) {
    return assignment;
  }
  throw new Error('No solution');
```

Change to:
```javascript
  return solveColumn(0, 0) ? assignment : null;
```

Now, let me reconsider the `A == B` case with normalized `A = B`:
- leftParts = ['A'], rightWord = 'B'
- words = ['A', 'B']
- letters = {A, B}
- Both are single-letter words, so no leading zero restriction (only multi-digit words)
- Wait, actually single letter words — is that a "multi-digit number"? No. So leadingLetters is empty.
- Equation: A = B. For the sum to work: A - B = 0, so A = B. But A and B are different letters, different digits. So no solution. Returns null. Correct!

Good.

Now let me reconsider the `AB + CD == EF` case (leading zero invalid):
- Normalized: `AB + CD = EF`
- leftParts = ['AB', 'CD'], rightWord = 'EF'
- All 2-letter words, leading zero restriction on A, C, E
- The only solution might require a leading zero, so no valid solution. Returns null. Correct!

OK so my approach works. Let me also reconsider whether I need to handle the case where the expression has a single `=` (older format). My normalization `replace(/==/, '=')` only replaces the first occurrence of `==`. If the expression uses single `=`, it's unaffected. Good.

Actually, let me use a global replace to be safe: `expression.replace(/==/g, '=')`. But `==` appearing twice would be `====` → `==`... hmm, edge case. Let me just do a simple approach. Actually, `replace(/==/, '=')` replaces first `==`. For typical inputs, there's at most one `==`. Let me use a more robust approach.

Actually, the cleanest: split on `=` and filter out empty parts? No, that could break valid expressions. Let me think.

`AG + B == CD`.split('=') = ['AG + B ', '', ' CD']. If I filter empty parts: ['AG + B ', ' CD']. Then join with '=': 'AG + B  =  CD'. Hmm, messy.

Let me just normalize `==` → `=` globally and split. `AG + B == CD`.replace(/==/g, '=') = 'AG + B = CD'. Then split('=') = ['AG + B ', ' CD']. 

For `====` (unlikely), `replace(/==/g, '=')` = `==`, then split = ['', '']. Edge case, but not a real test.

I'll go with `replace(/==/g, '=')`. Actually, to be really safe against weird cases, let me just check: if the expression contains `==`, normalize it. Let me keep it simple.

Actually, let me reconsider. What if I split on `=` and if I get 3 parts with the middle empty, that indicates `==`. Let me just handle it by normalizing.

Let me finalize:

```javascript
export const solve = (expression) => {
  const parts = expression.replace(/==/g, '=').split('=');
  if (parts.length !== 2) {
    throw new Error('Invalid expression');
  }
  ...
```

And return null for no solution.

Wait, but I want to double-check: does the test ever pass an expression that should return null due to being malformed (not just no-solution)? Looking at the test names, no. So the throw for invalid expression length is fine as a fallback, but it shouldn't be hit by the actual tests.

Hmm, but actually, let me reconsider. What if the test for "solution must have unique value for each letter" passes `A == B` and expects null? With my normalization, `A = B` parses, finds no solution, returns null. 

But wait, is there a subtlety? Let me trace through `A = B` more carefully.
- words = ['A', 'B']
- letters = ['A', 'B']
- columns: 
  - addWord('A', 1): len=1, col 0, push {char:'A', sign:1}
  - addWord('B', -1): len=1, col 0, push {char:'B', sign:-1}
  - columns = [[{A,+1}, {B,-1}]]
- lettersByMinColumn: column 0 has A (min col 0) and B (min col 0)
- solveColumn(0, 0): letters = ['A', 'B']
  - assignFrom(0, 0, 0, ['A','B']):
    - char = 'A', try digits 0-9
    - For each d, assignment[A] = d, assignFrom(0, 1, 0, ['A','B'])
      - char = 'B', try digits
      - For each d2, assignment[B] = d2, assignFrom(0, 2, 0, ['A','B'])
        - idx === letters.length, checkColumn(0, 0)
          - column = [{A,+1}, {B,-1}]
          - sum = 0 + A + (-B) = A - B
          - resultDigit = (A - B) mod 10
          - newCarry = floor((A-B)/10)
          - resultEntry = {char:'B', sign:-1}
          - check assignment[B] === resultDigit, i.e., B === (A-B) mod 10
          - Also need solveColumn(1, newCarry): col 1 === columns.length (1), so return newCarry === 0
          - So need: B === (A-B) mod 10 AND (A-B) mod 10... wait let me recompute.
          
Let me redo. sum = A - B. resultDigit = ((A-B) % 10 + 10) % 10. newCarry = floor((A-B)/10).

If A > B: sum = A-B (positive, 1-9). resultDigit = A-B. newCarry = 0.
Check: assignment[B] === resultDigit → B === A-B → A = 2B.
And solveColumn(1, 0) → 0 === 0 → true.
So we need B === A - B, i.e., A = 2B. But also we need resultDigit to equal assignment[B]. Wait, resultDigit = A - B. assignment[B] = B. So B === A - B → A = 2B.

Hold on, but there's another constraint: the result digit for column 0 must equal the letter B (since B is the result). And resultDigit = A - B. So B = A - B → A = 2B.

But also, we need A ≠ B (different letters). If A = 2B and A ≠ B, then B ≠ 0. E.g., B=1, A=2. Then A=2, B=1. Check: A - B = 1 = B. ✓. And A ≠ B ✓.

Wait, so `A = B` DOES have a solution like A=2, B=1? Let me verify: 2 = 1? No! 2 ≠ 1.

Hmm, I think I'm confusing myself. Let me redo.

The equation is A = B (as numbers). A is a single digit, B is a single digit. For A = B as numbers, we need A and B to represent the same value. But A and B are different letters, so they must have different digits. Contradiction. So no solution.

But my column check: sum = A - B (from +A and -B). For the result to be 0 (single digit result with no carry), we need A - B = 0 mod 10, i.e., A ≡ B (mod 10). Since A, B are digits 0-9, A ≡ B (mod 10) means A = B. But A ≠ B. So no solution.

Wait, let me redo the column check. resultDigit = ((A-B) % 10 + 10) % 10. For this to equal assignment[B] = B:
- If A > B: resultDigit = A - B. Need B = A - B → A = 2B.
  - But also newCarry = floor((A-B)/10) = 0 (since A-B ≤ 9).
  - So we need B = A - B. E.g., A=2, B=1: resultDigit = 1, assignment[B]=1. Match! 
  - Wait, so A=2, B=1 satisfies the column check?
  - sum = A - B = 2 - 1 = 1. resultDigit = 1. assignment[B] = B = 1. Match. newCarry = 0. 
  - solveColumn(1, 0): col 1 === columns.length (1) → return 0 === 0 → true.
  - So checkColumn returns true!
  
Hmm, so A=2, B=1 gives a "solution"? Let me verify the actual equation. The equation is A = B, meaning the number A equals number B. With A=2, B=1: 2 = 1? That's false!

But my column check says it's valid. What went wrong?

Oh I see the issue. The column check computes sum = A - B and checks if it equals the result digit. But the result digit should represent the ENTIRE result, not just column 0.

Wait, let me reconsider. The equation is A = B. In terms of the sum: A (addend) = B (result). So A - B = 0. The result should be 0.

But B is a single digit representing the result. So the result number is just "B" which equals B's value. And the addend is "A" = A's value. For A = B: A's value = B's value.

In column terms: column 0 has +A and -B. sum = A - B. The result digit must equal B (the letter in the result position). And there should be no carry out.

sum = A - B. resultDigit = (A-B) mod 10. newCarry = floor((A-B)/10).

For A=2, B=1: sum = 1. resultDigit = 1. We check assignment[B] = 1 === resultDigit = 1. Match. newCarry = 0.

But wait, the result digit 1 corresponds to letter B, and B = 1. So it's consistent: the result of (A - B) is 1, which is B's value. But this means A - B = B, i.e., A = 2B, i.e., 2 = 2(1) = 2. ✓.

But this doesn't mean A = B! It means A - B = B, i.e., A = 2B. The equation A = B would require A - B = 0.

I think I'm misunderstanding my own column setup. Let me reconsider.

The equation is: A = B. This means the number formed by the left side equals the number formed by the right side. Left side = A (the value of digit A). Right side = B (the value of digit B).

In my column setup, I add the left side with +1 and the right side with -1. So the equation becomes: A - B = 0.

The sum of column 0 is A - B. For this to equal 0 (the result), we need... wait, but the "result" in my setup is represented by the -1 terms. So the result letter is B, and its value is assignment[B] = B.

Hmm, I think the issue is that B appears BOTH as an addend (with +1) AND as the result (with -1)? No wait. In `A = B`, A is on the left (+1) and B is on the right (-1). So B only appears once, with -1.

Let me re-examine. words = ['A', 'B']. leftParts = ['A'], rightWord = 'B'.
- addWord('A', 1): column 0 gets {A, +1}
- addWord('B', -1): column 0 gets {B, -1}

So column 0 = [{A, +1}, {B, -1}]. sum = A - B.

The result letter is B (the -1 entry). resultDigit must equal assignment[B] = B.

sum = A - B. resultDigit = (A - B) mod 10.

For the equation A - B = 0 to hold (which is what A = B means), we need sum = 0. But the column check allows sum = 10*k + resultDigit where resultDigit = B.

Wait, I think the issue is the interpretation. Let me reconsider.

The equation A = B means A - B = 0. In my column arithmetic, sum = A - B. For the full number to be 0, we need sum = 0 exactly (no result digit, or result digit 0).

But my setup treats B as the result. So the result is the number "B" = B. And the equation is A = B, i.e., A - B = 0. But in column form, I have +A and -B. The sum A - B should equal 0. But I'm treating B as the result digit, which is wrong!

Oh, I see my confusion. The result of the equation A = B is the number 0? No. Let me think again.

Actually, the equation A = B is: left = right. I move everything to one side: A - B = 0. But my column setup doesn't add a "0" result. Instead, it treats the right side as the negative and expects the sum to be zero.

Hmm, but the standard approach for these puzzles: ADD1 + ADD2 + ... = RESULT. So ADD1 + ADD2 + ... - RESULT = 0. The result term is subtracted.

For A = B: A - B = 0. Here A is an addend (+1) and B is the result (-1). So the sum A - B = 0.

The result "B" is the value on the right side. The equation A = B says the number A equals the number B. 

In column arithmetic: the sum of addends (A) minus the sum of results (B) should equal 0. So A - B = 0.

But my column check computes sum = A - B and checks if it equals the result digit (B) with a carry. That's the WRONG interpretation!

Wait no. Let me reconsider. In the standard SEND + MORE = MONEY:
- addends: SEND, MORE (both +1)
- result: MONEY (-1)
- The equation: SEND + MORE = MONEY, i.e., SEND + MORE - MONEY = 0.
- Column arithmetic: for each column, (sum of addend digits) - (result digit) + carry_in = 10 * carry_out + ... 

Hmm, actually the standard way: 
  SEND + MORE = MONEY
  means SEND + MORE - MONEY = 0.
  
Column 0 (rightmost): D + E - Y. This should be ≡ 0 (mod 10) with some carry.

Actually, the standard addition: SEND + MORE = MONEY. So D + E = Y (mod 10) with carry. Then N + R + carry = E (mod 10), etc.

In my setup, I have +D, +E, -Y in column 0. sum = D + E - Y. For D + E = Y (mod 10) with carry c: D + E = Y + 10c. So D + E - Y = 10c. sum = 10c. resultDigit = sum mod 10 = 0?? That's wrong!

Wait, I think I have the sign of the result wrong, or the interpretation.

Let me reconsider. The equation is: (sum of addends) = result. So (sum of addends) - result = 0.

Column 0: (D + E) - Y. For the equation to hold, (D + E) - Y ≡ 0 (mod 10)? No. Let me think with the actual numbers.

SEND + MORE = MONEY. 
  9567 + 1085 = 10652.
Column 0: D + E = 7 + 5 = 12. Y = 2. 12 = 2 + 10*1. So D + E = Y + 10*c, where c = 1 (carry).

So D + E - Y = 10. sum = 10. resultDigit = 10 mod 10 = 0. But Y = 2, not 0!

So my column check is WRONG. The issue is that I'm treating the result letter as needing to match resultDigit = sum mod 10, but that's not right.

Let me reconsider. The correct approach:

For the equation ADD1 + ADD2 + ... = RESULT:
Column 0: (sum of addend digits) = (result digit) + 10 * carry_out - carry_in.

Hmm, let me set up the recurrence properly. Let carry_in be the carry coming INTO column i (from column i-1). Let S_i = sum of addend digits in column i. Let R_i = result digit in column i. Then:

S_i + carry_in = R_i + 10 * carry_out.

So carry_out = (S_i + carry_in - R_i) / 10.

And the constraint is that R_i is the digit assigned to the result letter in column i.

In my setup, I combined addends and result into one sum with signs. Let me redo.

I have column entries with signs: +1 for addends, -1 for result. sum = Σ (sign * digit).

For the equation to hold: Σ(addend digits) - Σ(result digits) + carry_in = 10 * carry_out.

Wait, let me re-derive. S_i + carry_in = R_i + 10 * carry_out, where S_i = Σ(addend digits), R_i = Σ(result digits) [usually just one result letter per column].

So S_i + carry_in - R_i = 10 * carry_out.
i.e., Σ(sign * digit) + carry_in = 10 * carry_out, where signs are +1 for addends and -1 for results.

So sum = Σ(sign * digit). Then sum + carry_in = 10 * carry_out.

This means sum + carry_in must be divisible by 10, and carry_out = (sum + carry_in) / 10.

But there's no "result digit" to check separately! Because R_i (the result digit) is already part of sum (with -1 sign).

Wait, that's the issue. Let me reconsider.

The result letter's digit IS R_i. And R_i appears in sum with sign -1. So sum = (addend digits) - R_i. Then sum + carry_in = 10 * carry_out. This is the constraint. There's no separate check for R_i because R_i is a variable (the assignment), not a fixed result digit.

So my column check is fundamentally wrong! I incorrectly added a "result digit" check.

Let me reconsider. The problem is that in my setup, the result letters are variables too (they get assigned digits). So I shouldn't check them against a computed result digit. Instead, the constraint is just that sum + carry_in is divisible by 10 (and the resulting carry propagates).

Wait, but that's not right either. Let me think very carefully.

The equation: ADD1 + ADD2 + ... = RESULT.

This means: (numeric value of ADD1) + (numeric value of ADD2) + ... = (numeric value of RESULT).

Each numeric value is computed from the digit assignments. So the constraint is:

Σ (numeric value of ADDi) - (numeric value of RESULT) = 0.

In column terms, with place values:
Σ over all positions p of (10^p) * [Σ(addend digits at position p) - (result digit at position p)] = 0.

Hmm, this is getting complex. Let me think about the column-by-column carry approach differently.

Standard addition with carry:
Column 0: sum of addend digits + 0 (no initial carry) = result_digit_0 + 10 * carry_1.
Column 1: sum of addend digits + carry_1 = result_digit_1 + 10 * carry_2.
...
Column k: sum of addend digits + carry_k = result_digit_k + 10 * carry_{k+1}.
Final: carry at the end must be 0 (no extra digit).

Here, result_digit_i is the digit of the RESULT word at position i. It's a variable (assigned from the result letters).

So the constraint at each column: (sum of addend digits) + carry_in = (result digit) + 10 * carry_out.

Rearranged: (sum of addend digits) + carry_in - (result digit) = 10 * carry_out.

Now, in my sign-based setup: sum = Σ(sign * digit) = (sum of addend digits) - (result digit). So:

sum + carry_in = 10 * carry_out.

This means: sum + carry_in must be a multiple of 10, and carry_out = (sum + carry_in) / 10.

There's NO separate check for the result digit! Because the result digit is a variable that's part of sum.

So my original column check was WRONG. I incorrectly did:
```javascript
const resultDigit = ((sum % 10) + 10) % 10;
const resultEntry = column.find((e) => e.sign === -1);
if (assignment[resultEntry.char] !== resultDigit) {
  return false;
}
```

This is wrong. The correct approach:
```javascript
const sum = carry + Σ(sign * digit);
if (sum % 10 !== 0) return false;  // must be divisible by 10
const newCarry = sum / 10;
return solveColumn(col + 1, newCarry);
```

Wait, but is that right? Let me verify with SEND + MORE = MONEY.

Hmm, let me reconsider. Actually, I realize the issue. Let me reconsider whether the result digit needs to be a "check" or a "variable".

In SEND + MORE = MONEY, the result letters are M, O, N, E, Y. These are variables assigned digits. The constraint is the whole equation holds.

Column 0: D + E = Y + 10*c1. Here D, E, Y are all variables.
So D + E - Y = 10*c1. sum (with signs) = D + E - Y. sum = 10*c1. So sum must be divisible by 10, carry_out = c1 = sum/10.

Yes! So the constraint is just sum % 10 === 0, and carry = sum / 10. No separate result digit check.

My original code had a bug. Let me fix it.

But wait, then why did I think of the "result digit" check? I think I was confusing myself. Let me reconsider.

Actually, hold on. Let me reconsider the approach where we assign letters and check. There are two approaches:

Approach 1 (my buggy one): Process column by column, assign all letters in a column, then check if the column sum is consistent. But the "consistency" check I did was wrong.

Approach 2: The correct column approach. When processing column i, all letters in column i have been assigned (because we process by minimum column). The constraint for column i is: (sum of addend digits) + carry_in = (result digit) + 10 * carry_out. But since result digit is a variable in the column, and addend digits are variables, the only constraint is that (sum of addend digits) + carry_in - (result digit) is divisible by 10, i.e., sum_with_signs + carry_in ≡ 0 (mod 10).

So the correct check is: (carry + sum) % 10 === 0, then carry_out = (carry + sum) / 10.

Let me verify this makes sense. For column 0 of SEND + MORE = MONEY:
- Letters D, E, Y in column 0 (min column 0).
- After assigning them, sum = D + E - Y (signs: D,E are +1, Y is -1).
- carry_in = 0.
- Constraint: (0 + D + E - Y) % 10 === 0.
- So D + E - Y ≡ 0 (mod 10), i.e., D + E ≡ Y (mod 10). ✓ Correct!
- carry_out = (D + E - Y) / 10.

For SEND=9567, MORE=1085, MONEY=10652:
- D=7, E=5, Y=2. D + E - Y = 7 + 5 - 2 = 10. 10 % 10 = 0. ✓. carry_out = 1.

Column 1: N=6, R=8, E=5 (E already assigned). 
- sum = N + R - E = 6 + 8 - 5 = 9. Wait, but there's carry_in = 1.
- 9 + 1 = 10. 10 % 10 = 0. ✓. carry_out = 1.
- Let me verify: N + R + carry_in = 6 + 8 + 1 = 15. E + 10*c: 5 + 10*1 = 15. ✓. carry_out = 1.

Column 2: E=5, O=0, N=6.
- sum = E + O - N = 5 + 0 - 6 = -1. carry_in = 1.
- -1 + 1 = 0. 0 % 10 = 0. ✓. carry_out = 0.
- Verify: E + O + carry_in = 5 + 0 + 1 = 6. N + 10*c: 6 + 0 = 6. ✓. carry_out = 0.

Column 3: S=9, M=1, O=0.
- sum = S + M - O = 9 + 1 - 0 = 10. carry_in = 0.
- 10 + 0 = 10. 10 % 10 = 0. ✓. carry_out = 1.
- Verify: S + M + carry_in = 9 + 1 + 0 = 10. O + 10*c: 0 + 10*1 = 10. ✓. carry_out = 1.

Column 4: M=1 (only result letter M).
- sum = -M = -1. carry_in = 1.
- -1 + 1 = 0. 0 % 10 = 0. ✓. carry_out = 0.
- Verify: 0 (no addends) + carry_in = 1. M + 10*c: 1 + 0 = 1. ✓. carry_out = 0.

Final: col 5 === columns.length (5). return carry === 0. carry = 0. ✓.

So the correct approach works. My original code had the wrong column check (the resultDigit check). Let me fix it.

Wait, but actually, let me reconsider. Was my original check completely wrong, or just redundant/wrong?

My original check:
```javascript
const resultDigit = ((sum % 10) + 10) % 10;
const newCarry = Math.floor(sum / 10);
const resultEntry = column.find((e) => e.sign === -1);
if (assignment[resultEntry.char] !== resultDigit) {
  return false;
}
```

For column 0: sum = D + E - Y. resultDigit = (D+E-Y) mod 10. Check assignment[Y] === resultDigit, i.e., Y === (D+E-Y) mod 10.

But the correct constraint is (D+E-Y) ≡ 0 (mod 10), i.e., D + E ≡ Y (mod 10).

These are different! My check required Y ≡ D+E-Y (mod 10), i.e., 2Y ≡ D+E (mod 10). That's wrong.

So yes, my original check was buggy. Let me fix it to just check (carry + sum) % 10 === 0.

Hmm wait, but actually, let me reconsider. Maybe there's a different valid formulation where the result digit IS checked. Let me think.

Alternative formulation: Think of it as ADD1 + ADD2 + ... = RESULT directly (not moving to one side). Then:

Column 0: sum of addend digits + carry_in = result_digit + 10 * carry_out.

Here result_digit is the digit of the RESULT letter in column 0. It's a variable. So:

sum_of_addends + carry_in = R + 10 * c_out.

We know sum_of_addends (all addend digits assigned) and carry_in. R is a variable. We need to find R such that (sum_of_addends + carry_in - R) is divisible by 10 and non-negative carry.

But R is one of the letters in the column (assigned). So actually, the constraint is: there exists an assignment... no, the assignment is already made.

Hmm, this is the same as before. sum = sum_of_addends - R (with signs). sum + carry_in = 10 * c_out. Constraint: (sum + carry_in) % 10 === 0.

So there's no separate result digit check. The result digit R is a variable that participates in the sum.

OK so my fix is clear: remove the resultDigit check, and instead check (carry + sum) % 10 === 0.

But wait, there's a subtlety. In the column approach, we process letters by their minimum column. When we get to checkColumn, all letters in the current column have been assigned. So sum is fully determined. Then we check (carry + sum) % 10 === 0 and propagate carry.

But hold on — is it guaranteed that when we check column i, ALL letters in column i are assigned? Let me reconsider the lettersByMinColumn logic.

lettersByMinColumn[c] contains letters whose minimum column is c. A letter's minimum column is the smallest column index where it appears. When processing column c, we assign all letters with min column c.

For a column c, all its letters have min column ≤ c (since they appear in column c, their min column is ≤ c). Letters with min column < c were assigned in earlier columns. Letters with min column == c are assigned in the current column. So yes, when we checkColumn(c), all letters in column c are assigned. 

Now, there's another subtlety: the carry. When we check column c, we compute carry_out and pass it to column c+1. But column c+1 might have letters assigned in the same batch (if their min column is c+1)... no wait, letters are grouped by min column and assigned within the column's assignFrom loop. So when we finish assigning all letters in column c (via assignFrom reaching idx === letters.length), we call checkColumn(c, carry). At that point, all letters with min column ≤ c are assigned, including all letters in column c. Good.

But what about letters in column c+1 that have min column c+1? They're assigned when we recurse into checkColumn(c+1) → solveColumn(c+1) → assignFrom for column c+1. So the carry from column c is used correctly.

OK the logic is sound. Let me also double check the final carry check. solveColumn(c) where c === columns.length: return carry === 0. This ensures no leftover carry. Good.

Now, let me reconsider: is there an issue with the carry being too large or negative? The sum can be negative (if result letters dominate). Let me make sure the modulo and floor handle negatives correctly.

sum + carry could be negative. E.g., sum = -1, carry = 1 → 0. (0) % 10 === 0. carry_out = 0 / 10 = 0. Good.

But what about sum = -3, carry = 1 → -2. -2 % 10 in JS = -2 (not 8). So -2 % 10 !== 0, returns false. Is that correct? sum + carry = -2 means the column doesn't balance. Correct to return false.

But could there be a valid case where sum + carry is negative but divisible by 10? E.g., sum + carry = -10. Then -10 % 10 === 0 (in JS, -10 % 10 = -0 = 0). carry_out = -10 / 10 = -1. A negative carry? That would be problematic.

Hmm, can carry be negative? In standard addition, carry is always non-negative. But in my sign-based formulation, could carry_out be negative?

Let me think. carry_out = (sum + carry_in) / 10 where sum = sum_of_addends - sum_of_results. For a valid addition, sum_of_addends + carry_in = sum_of_results + 10 * carry_out. So carry_out = (sum_of_addends + carry_in - sum_of_results) / 10.

For normal addition, carry_out ≥ 0. But could sum_of_results exceed sum_of_addends + carry_in significantly? In a valid equation, no, because the total must balance. But during backtracking, we might have partial assignments that give negative carry. Those would be pruned eventually.

Actually, negative carry could theoretically lead to a "valid" but wrong-looking solution. Let me think if it's possible.

Hmm, actually, the issue is that with signs, a negative carry_out would propagate and might get "corrected" later, potentially leading to a false solution. Let me think of a potential issue.

Actually, let me reconsider. The total equation is Σ(addends) - Σ(result) = 0. In column terms with place values, the carry must be consistent. If carries go negative, it might indicate an invalid partial solution that happens to satisfy the modular constraints but not the actual arithmetic.

Wait, no. The column-by-column carry approach is exact for addition. Let me reconsider whether negative carries can occur in valid solutions.

For a valid solution to SEND + MORE = MONEY, all carries are non-negative (standard addition). So in valid solutions, carries are non-negative. But during backtracking, we might explore partial assignments with negative carries that don't lead to valid solutions. Those get pruned.

But could a negative carry lead to a FALSE positive? Let me think. Suppose at column c, sum + carry_in = -10, carry_out = -1. Then at column c+1, sum' + (-1) must be divisible by 10, etc. For the final column, carry must be 0.

Hmm, this could potentially create a false solution. Let me think of whether it's actually possible to satisfy all column constraints with negative carries but fail the actual arithmetic.

Actually, the column constraints ARE equivalent to the arithmetic. Let me verify. The equation Σ(addends) = Σ(results) is equivalent to: for each column, sum_of_addends_i + carry_i = sum_of_results_i + 10*carry_{i+1}, with carry_0 = 0 and carry_{max} = 0.

This is a standard result. The carry must be non-negative for

Time is up. Stop thinking and write the final answer now.