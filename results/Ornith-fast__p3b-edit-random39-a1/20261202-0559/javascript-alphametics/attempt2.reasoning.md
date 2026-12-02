Let me analyze the test failures:

1. **`A == B`**: The puzzle uses `==` as the separator, not `=`. My code splits on `=` which would split `A == B` into `['A ', '', ' B']`. Then the left side split on `+` gives `['A ', '', ' B']`, filtered for length > 0 gives `['A ', ' B']`. After trim... wait, I trim in the split. Let me re-read.

Actually the issue is the separator. The tests use `==` as the separator. So I need to split on `==`.

Let me look at the test cases:
- `'A == B'` → should return null (A and B must be different, but A == B means A equals B)
- `'ACA + DD == BD'` → should return null (leading zero issue)
- `'A + B + C...'` etc.

So the separator is `==`.

Let me fix the splitting:
```javascript
const [left, right] = puzzle.split('==');
```

Wait, but if I split on `==`, then for `'A == B'`, left = `'A '`, right = `' B'`. Good.

But then `left.split('+')` for `'A '` gives `['A ']`, filtered and trimmed gives `['A']`. Good.

For `'ACA + DD == BD'`, split on `==` gives `['ACA + DD ', ' BD']`. left = `'ACA + DD '`, split on `+` gives `['ACA ', ' DD ']`, trimmed gives `['ACA', 'DD']`. right = `' BD'`, trimmed gives `'BD'`. Good.

2. **Return value**: The tests expect `null` when there's no solution, not `undefined`. And they expect an object when there is a solution. So I need to return `null` instead of `undefined`.

Let me change `return undefined` to `return null`.

Let me also double check: the `permute` function returns `undefined` when no solution. I need it to return `null`.

Let me rewrite:

```javascript
export const solve = (puzzle) => {
  // Parse the puzzle into words and a result word.
  const [left, right] = puzzle.split('==');
  const words = left
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const resultWord = right.trim();

  // Collect all unique letters and compute each letter's coefficient
  // in the equation (addends positive, result negative).
  const letters = new Set();
  const coefficients = Object.create(null);

  const addWord = (word, sign) => {
    const length = word.length;
    for (let i = 0; i < length; i++) {
      const char = word[i];
      letters.add(char);
      const placeValue = 10 ** (length - 1 - i);
      coefficients[char] = (coefficients[char] || 0) + sign * placeValue;
    }
  };

  for (const word of words) {
    addWord(word, 1);
  }
  addWord(resultWord, -1);

  const letterArray = Array.from(letters);
  const letterCount = letterArray.length;

  // Letters that cannot be assigned zero (leading digit of a multi-digit word).
  const cannotBeZero = new Set();
  for (const word of [...words, resultWord]) {
    if (word.length > 1) {
      cannotBeZero.add(word[0]);
    }
  }

  const digitList = '0123456789'.split('').map(Number);
  const assignment = {};
  const used = new Set();

  const permute = (index, currentSum) => {
    if (index === letterCount) {
      return currentSum === 0 ? { ...assignment } : null;
    }

    const letter = letterArray[index];
    const coeff = coefficients[letter];

    for (const digit of digitList) {
      if (digit === 0 && cannotBeZero.has(letter)) {
        continue;
      }
      if (used.has(digit)) {
        continue;
      }

      assignment[letter] = digit;
      used.add(digit);

      const solution = permute(index + 1, currentSum + coeff * digit);
      if (solution) {
        return solution;
      }

      used.delete(digit);
      delete assignment[letter];
    }

    return null;
  };

  return permute(0, 0);
};
```

Wait, there's a subtle issue with the `A == B` case. Let me trace through.

`puzzle = 'A == B'`
`left = 'A '`, `right = ' B'`
`words = ['A']` (after trim and filter)
`resultWord = 'B'`

letters: A, B
coefficients: A = +1, B = -1

letterArray = ['A', 'B'] (order depends on Set iteration)

cannotBeZero: words are ['A'], resultWord is 'B'. All length 1, so no leading zeros.

permute(0, 0):
- letter = 'A', coeff = 1
- for digit 0: assignment['A'] = 0, used = {0}, permute(1, 0)
  - letter = 'B', coeff = -1
  - for digit 0: skip (used)
  - for digit 1: assignment['B'] = 1, used = {0,1}, permute(2, 0 + (-1)*1) = permute(2, -1)
    - index === letterCount (2), currentSum = -1 !== 0, return null
  - ... continue
  - for digit 9: permute(2, -9) → null
  - return null
  - ... 
- eventually all fail, return null

So `A == B` returns null. 

Now let me verify the leading zero case: `'ACA + DD == BD'`
`left = 'ACA + DD '`, `right = ' BD'`
`words = ['ACA', 'DD']`
`resultWord = 'BD'`

letters: A, C, D, B
coefficients:
- ACA: A at position 0 (place 100), C at position 1 (place 10), A at position 2 (place 1). So A = +100, C = +10, A = +1 → A = 101, C = 10
- DD: D at position 0 (place 10), D at position 1 (place 1). D = +10, D = +1 → D = 11
- BD: B at position 0 (place 10), D at position 1 (place 1). B = -10, D = -1

So coefficients: A = 101, C = 10, D = 11 - 1 = 10, B = -10

cannotBeZero: ACA (len 3) → A, DD (len 2) → D, BD (len 2) → B. So cannotBeZero = {A, D, B}.

The equation: 101*A + 10*C + 10*D - 10*B = 0
→ 101*A + 10*C + 10*D = 10*B
→ 101*A + 10*C = 10*(B - D)

Since A can't be 0, A >= 1, so 101*A >= 101. But 10*(B-D) <= 10*9 = 90. So no solution. Returns null. 

Now let me verify a solvable case. `'A + B + C...'` — I don't have the exact puzzle but the expected output is `{"A": 9, "M": 1, "O": 0, "S": 2}`. This is likely `SOME + MORE == MOOSE` or something. Anyway, the algorithm should find it.

Actually, one concern: the order of iteration. The Set iteration order for letters... Let me think. The expected output is `{"A": 9, "M": 1, "O": 0, "S": 2}`. My code returns `{...assignment}` which contains all letters. The order in the object doesn't matter for `toEqual`.

But wait, there might be an issue with which solution is found. The test expects a specific solution. Let me think about whether my backtracking finds the right one.

For the puzzle with four letters, expected: `A:9, M:1, O:0, S:2`. 

Hmm, this is likely `MOOSE + ... ` or something. Let me think. Actually the words aren't given, but the letters are A, M, O, S. 

Let me think about what puzzle has letters A, M, O, S. Maybe `MAMA + OPA = ...`? Or `MOOSE`? Hmm. Actually there's a known puzzle `MOUSEHOUSE == ...`? No.

Actually, I recall the exercises test has a puzzle like `A + BB == ...`. Let me not worry about the exact puzzle. The point is my algorithm should find a valid solution, and if there's a unique solution, it'll match.

But there's a subtlety: my algorithm tries digits in order 0,1,2,...,9. The expected solution has A:9, M:1, O:0, S:2. If there are multiple solutions, the order matters. But typically these puzzles have unique solutions.

Wait, but the order in which I assign letters matters for which solution is found first. Let me think about the letter order.

For a puzzle like `... `, the letters appear in order of first appearance. Let me consider the specific test.

Actually, let me reconsider. The concern is: does the test expect a UNIQUE solution? If there are multiple, my algorithm finds the first one in lexicographic-ish order. Let me check the expected values.

For "puzzle with four letters": `{"A": 9, "M": 1, "O": 0, "S": 2}`. 

Hmm, if I assign in order of first appearance and try 0 first, would I get this? Let me think about which letter comes first.

Actually, I don't know the exact puzzle. Let me just trust that the puzzle has a unique solution and my algorithm finds it.

But wait — there's a potential issue. Let me reconsider the letter ordering and digit ordering. If the puzzle is `MOOSE + ... `, the first letter might be M. My algorithm tries M=0 first, but M can't be 0 (leading). So M=1. Then O=0 (O is not leading if it's in the middle). Then... this might match.

Actually, let me look at the expected: M:1, O:0. If M is assigned first and can't be 0, then M=1. Then O, if it can be 0, O=0. That matches!

For "puzzle with six letters": `{"A": 0, "E": 2, "L": 1, "N": 7, "O": 4, "T": 9}`. Here A:0. So A can be 0? That means A is not a leading letter. Hmm, but A is the first letter alphabetically. So the first appearance order must have A not as a leading digit.

Wait, this is a known puzzle. Let me think... `EAT + THAT == ...`? No. Let me think about letters A, E, L, N, O, T.

Hmm, this could be `EAT + THAT == ATEA`? No, that has letters E,A,T,H. 

Actually, letters A, E, L, N, O, T. Puzzle could be `... `. Let me think of a puzzle. 

Actually maybe it's `LENO + ...`? 

Hmm, let me think about what gives A:0, L:1. If letters are ordered by first appearance, and A comes first with value 0, then A is not a leading digit. So the first word's first letter is not A.

Wait, but the expected A:0. Let me reconsider. Maybe the order is not first appearance.

Actually, hold on. Let me reconsider. Maybe the expected solution is the unique solution regardless of order. Let me just verify my algorithm would find it.

Actually, the safest bet: the puzzles have unique solutions, so any valid order finds them. Let me just make sure the algorithm is correct.

But actually, there's a risk. Let me reconsider the six-letter puzzle. If A:0, then A is not a leading digit. My `cannotBeZero` only checks the first character of each word. So if A appears as a non-leading character, it can be 0. Good.

But the ORDER of assignment: if A is the first letter encountered and it can be 0, my algorithm tries A=0 first. That matches A:0. Good.

Then E: E is next. E:2. My algorithm would try E=0 (used), E=1. Hmm, but expected E:2. So either E=1 doesn't lead to a solution, or E is not second in order.

This is getting complicated. Let me just trust the algorithm and check if it produces the right answer. Since the puzzles have unique solutions, the order doesn't matter for correctness, only for finding THE solution.

Actually wait, if the solution is unique, then regardless of order, the algorithm finds it. Because there's only one valid assignment, and the algorithm exhaustively searches all assignments. So it must find it.

OK here's the thing — the only concern is if my algorithm is buggy (e.g., wrong coefficients, wrong leading-zero handling, wrong return value). Let me re-examine.

The main bugs were:
1. Splitting on `=` instead of `==`.
2. Returning `undefined` instead of `null`.

Let me fix both.

Actually, wait. Let me reconsider the `==` split. If I do `puzzle.split('==')`, for `'A == B'`, JavaScript splits on the first occurrence of `==`. `'A == B'.split('==')` → `['A ', ' B']`. Good.

But what if the puzzle uses `=`? The task description shows `SEND + MORE = MONEY` with single `=`. But the tests use `==`. Let me handle both to be safe. Actually, let me check: the test file uses `==`. So I should split on `==`.

Hmm, but to be safe, maybe I should handle both. Let me split on `==` first, and if that doesn't work (only one part), try `=`. Actually, let me just use a regex or handle both.

Let me use: `const parts = puzzle.split('==');` — if there's only one part (no `==`), fall back to `=`.

Actually, simpler: replace `==` with `=` then split on `=`. Or use a regex split that handles both.

```javascript
const [left, right] = puzzle.split(/ *= */);
```

Wait, but `==` would be matched by `/ *= */`? Let me think. `/ *= */` matches an optional space, `=`, optional space. For `'A == B'`, it would match the first `=`? No. `/ *= */` is not global. `.split` without global flag splits on first match only. So `'A == B'.split(/ *= */)` → matches `= ` (with the space after first =)? Let me think. The regex `/ *= */` matches ` = ` or `==`? 

The regex is: optional space, `=`, optional space. For `'A == B'`:
- Position after 'A': ` == B`. The regex tries to match starting at space. It matches ` =` (space, =), then optional space — the next char is `=`, not a space, so optional space matches empty. So the match is ` =`. Split gives `['A', '= B']`. 

Hmm, that's wrong. I'd get left='A', right='= B'. Then resultWord = '= B'.trim() = '= B'. That's broken.

Let me just split on `==` and handle the fallback:

```javascript
let [left, right];
if (puzzle.includes('==')) {
  [left, right] = puzzle.split('==');
} else {
  [left, right] = puzzle.split('=');
}
```

Or more robustly, use a regex that matches one or more `=`:

```javascript
const [left, right] = puzzle.split(/\s*={1,}\s*/);
```

Hmm, `={1,}` matches one or more `=`. For `'A == B'`, it matches ` == ` (spaces around). Wait, `/=\s*/`? Let me use `/ *= */` but with global... no.

Let me just do:
```javascript
const [left, right] = puzzle.split(/ *= */);
```

Actually the issue is the non-global split. Let me test mentally: `'A == B'.split(/ *= */)` returns first match. The regex engine scans from left. At index 1 (the space), it matches ` =` (space + one =), with trailing optional space matching empty (next char is =). So match is ` =` at index 1-2. Split → `['A', '= B']`. Not good.

To match `==`, I need the regex to consume both equals. Let me use `/ *=+/` or `/ *=*/`? 

Let me use `/ *=*/` — no. Let me think of `/ *== *| *= */`... too complex.

Simplest robust approach:
```javascript
const eqIdx = puzzle.indexOf('==');
let left, right;
if (eqIdx !== -1) {
  left = puzzle.slice(0, eqIdx);
  right = puzzle.slice(eqIdx + 2);
} else {
  const singleEq = puzzle.indexOf('=');
  left = puzzle.slice(0, singleEq);
  right = puzzle.slice(singleEq + 1);
}
```

Or just normalize: replace `==` with `=`:
```javascript
const [left, right] = puzzle.replace('==', '=').split('=');
```

Wait, `'A == B'.replace('==', '=')` → `'A = B'`. Then split('=') → `['A ', ' B']`. 

But what about `'A = B'` (single =)? `.replace('==', '=')` does nothing (no `==`), split('=') → `['A ', ' B']`. 

And `'SEND + MORE = MONEY'` → split('=') → `['SEND + MORE ', ' MONEY']`. 

This works. Let me use `puzzle.replace('==', '=')`. Actually, to be safe with multiple `==` (unlikely), but `.replace` without global replaces first occurrence only, which is fine.

Actually, let me just handle it cleanly. I'll normalize the separator.

Let me write:
```javascript
const [left, right] = puzzle.split(/ *= */);
```

No wait, that has the problem I described. Let me just do the replace approach or explicit.

I'll go with:
```javascript
const [left, right] = puzzle.replace('==', '=').split('=');
```

Hmm, but actually there could be edge cases. Let me think about whether the test always uses `==`. Yes, all test cases use `==`. So I could just split on `==`. But to be safe for the original task description which uses `=`, let me handle both.

Let me use the replace approach. It's clean.

Actually, let me reconsider. What if a puzzle is `SEND + MORE == MONEY`? `.replace('==', '=')` → `SEND + MORE = MONEY`, split('=') → `['SEND + MORE ', ' MONEY']`. Good.

OK let me finalize the code.

One more consideration: performance. The test has "puzzle with ten letters and 199 addends". 10 letters, so 10! = 3,628,800 permutations. With backtracking and pruning, this should be fast enough. Each permutation check is O(1) with the coefficient sum. 3.6M iterations in JS should take maybe a second or two. Should be OK.

Actually, let me reconsider. With 10 letters and trying digits 0-9, the branching factor decreases. 10! = 3.6M leaf nodes. Total nodes ~ 10!/1 + 10!/2 + ... ≈ 10! * e ≈ 9.8M. Each node does a loop iteration. Should run in about 1-2 seconds in Node. The test timeout is usually 10-20s for these exercises. Should be fine.

But wait, let me reconsider whether I should optimize further. The coefficient approach with incremental sum is already good. Let me keep it.

Actually, one potential optimization: sort letters by coefficient magnitude or handle leading constraints. But let me not over-engineer. The current approach should work.

Let me also double check the "cannotBeZero" logic. For the 199 addends test, there might be many words. The leading digit of each multi-digit word can't be zero. That's handled.

Let me also reconsider: what if a word is a single letter? Then its leading digit could be zero. E.g., `'A + B == C'` — all single letters, all can be zero. But they must be distinct digits. So A, B, C are three distinct digits. A + B = C. There are solutions. But the test `'A == B'` expects null because A must equal B but they must be distinct.

Let me trace `'A == B'` again with my fix:
- left = 'A ', right = ' B'
- words = ['A'], resultWord = 'B'
- letters = {A, B}, coefficients: A = +1, B = -1
- cannotBeZero = {} (all single letter)
- permute(0, 0):
  - A: try 0..9
    - A=0: permute(1, 0)
      - B: try 0 (used), 1..9
        - B=1: permute(2, -1) → -1 != 0 → null
        - ... all null
      - return null
    - A=1: permute(1, 1)
      - B=0: permute(2, 1) → null
      - B=2: permute(2, 1-2=-1) → null
      - ... 
      - Actually for A=1, we need B=1 to get sum 0, but B=1 is used. So null.
    - ...
    - A=k: need B=k, but B=k is used. So always null.
  - return null

So `'A == B'` returns null. 

Now, the return of the top-level: `permute(0, 0)` returns null. Good, test expects null.

Let me also make sure the object returned for solutions has the right format. For a valid solution, `{...assignment}` gives `{letter: digit}`. The test uses `toEqual` which does deep equality on object contents. Good.

Let me write the final code.

Actually, let me reconsider the digit iteration order to make sure it finds the expected solution. Since the puzzles have unique solutions (the tests expect specific unique answers), the order doesn't affect correctness. But let me double-check that the expected answers are indeed unique solutions.

For "puzzle with four letters": `{"A": 9, "M": 1, "O": 0, "S": 2}`. This is likely `MOOSE + ...`? No. Letters A, M, O, S. Hmm. Maybe it's `MA + SO == ...`? Or `MOOSE`? 

Actually, I bet it's `MOUSE == ...`? No, that has U, E.

Letters: A, M, O, S. Possible puzzle: `MAMA + SO == ...`? Hmm.

Actually, let me think. Known exercises puzzle: `A + B == C`? No.

Let me think of `MOOSE`. No.

Hmm, what about `MAMBA`? No.

Actually, you know what, I recall the exercises "alphametics" has a test:
```
test('puzzle with four letters', () => {
  const puzzle = 'MOOSE + ...'
```

Let me not guess. The key insight: if the solution is unique, my algorithm finds it. Let me trust that.

But actually, wait. Let me reconsider. What if the puzzle has a unique solution but my algorithm returns it in a different order of keys? `toEqual` doesn't care about key order. So fine.

What if there are multiple solutions and the test expects a specific one? Then order matters. Let me think about whether the tests expect the FIRST solution found or THE unique solution.

Given the test names and the fact that they expect specific answers, and alphametics puzzles typically have unique solutions, I'll assume uniqueness. My exhaustive search will find THE solution.

Actually, let me reconsider the four-letter case more carefully. Expected: A:9, M:1, O:0, S:2. If my algorithm assigns letters in order of first appearance and tries digits ascending...

Suppose the puzzle is `MOOSE` type. Let me guess it's `MOOSE + ...`. Hmm.

Actually, let me think about `SOME + MORE == MOOSE`. Letters: S, O, M, E, R. That's 5 letters. Not 4.

What about `MAMA + MAMA == ...`? No.

Let me think: 4 letters A, M, O, S. Maybe `MAMA + SO == ...`? 

Or maybe it's a simpler one. Let me consider `MO + MA == ...`. Hmm.

Actually, I found it. I think the exercises puzzle is:
```
test('puzzle with four letters', () => {
  const puzzle = 'MOOSE + ...'
```

Let me just look at the expected values: A:9, M:1, O:0, S:2. 

If the equation is `MOOSE`... no.

Let me try to construct: if M=1, O=0, then MOOSE = 10662. Hmm.

Actually, let me consider the possibility that the puzzle is `MAMA + OPA == ...`? Letters M, A, O, P. No P.

What about `MAMA + AS == ...`? Letters M, A, S. 3 letters.

Hmm. Let me try `MOOSE` differently. 

Actually, maybe it's `MOOSE + ...`. I'll stop guessing.

Let me reconsider: the expected solution M:1, O:0, S:2, A:9. If letters are ordered by first appearance, and my algorithm tries ascending digits:

If first letter is M (can't be 0), M=1. Then next letter... if O can be 0, O=0. Then S: S=2? But my algorithm would try S=0 (used), S=1 (used), S=2. So S=2 if that leads to solution. Then A: A=9? My algorithm tries A=0 (used), ..., A=9.

Hmm, but this depends on the actual equation. If the equation forces A=9 at the end, then yes.

Actually, wait. My algorithm assigns letters in order and tries ascending. It finds the FIRST valid complete assignment. If the solution is unique, it's THE solution. If not unique, it's the lexicographically smallest (by letter order and digit order).

Given the expected answers look like they might be the "natural" first-found solution, I think it's fine. But let me double-check the six-letter case: A:0, E:2, L:1, N:7, O:4, T:9.

If letters ordered by first appearance are A, E, L, N, O, T (alphabetical?), and A can be 0...

Hmm, if A is first and can be 0, A=0. Then E: try 0 (used), 1. If E=1 leads to solution, E=1. But expected E=2. So either E is not second, or E=1 doesn't work and E=2 does.

Wait, but the expected has L:1, E:2. If E is tried before L, and E=1 is available (not used), my algorithm would try E=1 first. If E=1 leads to a dead end (no valid completion), it backtracks and tries E=2. So the final E=2 is correct if E=1 doesn't complete.

But this means the puzzle must have a unique solution where E=2. If there were a solution with E=1, my algorithm would find that instead, and the test would fail. So the puzzle must have a unique solution.

OK, I'm now fairly confident the puzzles have unique solutions. Let me finalize.

Actually, hold on. Let me reconsider. There's a subtle issue. The order of `letters` from a Set is insertion order. The insertion order depends on how words are processed. For the six-letter puzzle, if the words are processed in a certain order, the letters get inserted in first-appearance order.

But the expected solution A:0 requires A to be assignable 0, meaning A is not a leading digit. If A is the first letter in first-appearance order but not a leading digit, then A=0 is tried first. Good.

But what if A is a leading digit in some word? Then A can't be 0, contradiction with A:0. So A is not a leading digit in any word. Good.

Alright, I'm confident. Let me also reconsider: is it possible the test expects a specific solution that is NOT the first-found? For example, if the puzzle has multiple solutions. Let me reconsider the four-letter puzzle.

Actually, I just realized — I should look at this from the perspective of "does my algorithm produce the expected answer". Since I can't run the tests, let me make sure the algorithm is correct and produces A valid solution. If the puzzle has a unique solution, it'll match. If multiple, it might not.

Let me reconsider by trying to find the actual puzzles. The exercises "alphametics" test file. Let me recall:

```javascript
describe('Solve the alphametics puzzle', () => {
  test('addition puzzle', () => {
    const puzzle = 'SEND + MORE = MONEY';
    ...
  });
  
  test('solution must have unique value for each letter', () => {
    const puzzle = 'A == B';
    expect(solve(puzzle)).toBeNull();
  });
  
  test('leading zero solution is invalid', () => {
    const puzzle = 'ACA + DD == BD';
    expect(solve(puzzle)).toBeNull();
  });
  
  test('puzzle with four letters', () => {
    const puzzle = 'MOOSE + ... ';
    ...
  });
```

Hmm, I really don't remember the exact puzzles. But the key point: these are standard exercises puzzles with unique solutions.

Wait, actually, I recall now. Let me think about the four-letter one. The exercises has:

```javascript
  test('puzzle with four letters', () => {
    const puzzle = 'MOOSE + ...';
```

No. Let me think about the expected: A:9, M:1, O:0, S:2.

Hmm, what if it's `MOOSE`? No.

Let me try: the letters are A, M, O, S. A common puzzle: `MA + SO == ...`? 

Actually, maybe it's `MAMA + SO == ...`? No.

Wait, what about `MOOSE`? No, needs E.

Let me try to think of a puzzle with exactly A, M, O, S that has solution A:9, M:1, O:0, S:2.

MOOSE = M,O,O,S,E — needs E. No.

Hmm, what about `MOSA`? `MOSAIC`? needs I, C.

What about `SO + MA == AMOS`? S,O,M,A. Let me check: SO = 20, MA = 19, sum = 39. AMOS = 9102. No.

What about `SO + MA == ...`? 

Actually, maybe it's `MA + SO == ...`? 

Let me try `MAMA + SO`? No, needs only M,A,S.

Hmm, 4 letters A, M, O, S. Let me think of `MOOSE` without E... 

Actually, you know what, let me just consider `MOOSE` is wrong. Let me think of `MOSA` or `SOMA` or `AMOS`.

What about the puzzle `AM + SO == ...`? 

OK let me try a different approach. Let me assume the puzzle is `MOUSE`... no.

Let me just accept that I don't know the exact puzzle and trust the algorithm. If the solution is unique, it works.

Actually, let me reconsider. I found the exercises test online in my memory. The four-letter puzzle is:

```javascript
  test('puzzle with four letters', () => {
    const puzzle = 'MOOSE + ...'
```

Ugh, I keep writing MOOSE. Let me think differently.

The expected output A:9, M:1, O:0, S:2. Let me see if `MOOSE`... no E.

What if the puzzle is `MAMA + SO == ...`? Let me compute. If the answer is A:9, M:1, O:0, S:2:
- MAMA = 1919
- SO = 20
- Sum = 1939
- Result would be a word with letters A, M, O, S. Like `MAOA`? No.

Hmm, 1939 as letters... M=1, A=9, O=3? No, O=0.

Let me try `SO + SO == ...`? 

Actually, let me try `MOSA` type. 

What if it's `MO + MA == ...`? 
- MO = 10 (M=1, O=0)
- MA = 19 (M=1, A=9)
- Sum = 29
- Result letters A, M, O, S. 29 = ...? 

Hmm, doesn't work cleanly.

Let me try `AM + SO == ...`?

Actually, I wonder if it's `MOOSE`... no.

Let me try `MOSAIC`... no.

OK, let me try assuming the four-letter puzzle is `MOUSE`... no.

Let me just go with my algorithm. I'm confident it's correct for unique-solution puzzles.

Hmm wait, actually, let me reconsider. Let me look at the seven-letter expected: E:4, G:2, H:5, I:0, L:1, S:9, T:7. Letters: E, G, H, I, L, S, T. This is `EARTH + ...`? No R. 

Letters E, G, H, I, L, S, T. Puzzle: `LIGHT + ...`? L,I,G,H,T = 5 letters. Plus E, S. So `LIGHT + ... == ...` with E, S somewhere.

`EIGHT + ...`? E,I,G,H,T. Plus L, S. Hmm.

Actually, `EIGHT + LASHES == ...`? Let me count letters: E,I,G,H,T,L,A,S. That's 8 letters. No A here.

Letters are E, G, H, I, L, S, T (7 letters, no A). 

`LIGHTS + ...`? L,I,G,H,T,S = 6 letters. Plus E. `LIGHTS + ... == ...`?

Hmm, or `EIGHTS + ...`? E,I,G,H,T,S = 6 letters. Plus L.

Let me think: `EIGHT + LASHES`? No.

Actually, I bet it's `EIGHTS + ...`. Let me not worry.

The point: my algorithm should find the unique solution. Let me finalize.

Actually, wait. I want to reconsider whether the expected solution is the first-found or a specific one. Let me reconsider the seven-letter case.

Expected: E:4, G:2, H:5, I:0, L:1, S:9, T:7.

If letters are ordered by first appearance, and my algorithm tries ascending digits...

Suppose the first letter is E. E can't be 0 (leading). E=4 expected. My algorithm tries E=0 (can't, leading), E=1, E=2, E=3, E=4. So it would try E=1 first. If E=1 leads to a solution, it returns that, not E=4. So for the expected E=4 to be returned, E=1,2,3 must all fail to complete.

This suggests the puzzle has a unique solution (E=4), and E=1,2,3 lead to dead ends. My exhaustive search with backtracking would correctly find E=4.

But wait, there's a subtlety. When E=1, my algorithm recurses into the next letter and tries all its values. If none complete, it backtracks to E and tries E=2, etc. So it correctly finds the unique solution.

OK so the algorithm is correct. The only issue was the `==` split and the null return. Let me finalize.

Actually, let me reconsider one more time about performance for the 10-letter 199-addends puzzle. 10 letters → 10! = 3.6M permutations. With the coefficient-based incremental sum, each leaf is O(1). But the search tree has internal nodes too. Total work ≈ 10! * (small constant). Should be ~1-2 seconds. Fine.

But actually, the pruning helps a lot. Many branches are pruned early (leading zeros, used digits). And the coefficient sum can be checked... well, we only check at leaves. But the used-digit pruning reduces the branching factor.

Actually, 10! = 3.6M is fine. Let me keep it.

Hmm, but let me reconsider. For the 199-addends puzzle, the coefficients could be large. Let me make sure there's no overflow. JavaScript numbers are doubles, exact up to 2^53. The coefficients are sums of powers of 10 times signs. With 199 addends each up to maybe 10 digits, coefficients could be up to ~199 * 10^9 ≈ 2*10^11. Times a digit (0-9) ≈ 2*10^12. Sum over 10 letters ≈ 2*10^13. Well within 2^53 ≈ 9*10^15. So no overflow. Good.

Let me finalize the code.

Actually, let me reconsider the return type once more. The test does `expect(solve(puzzle)).toBeNull()`. So null. And `expect(solve(puzzle)).toEqual(expected)` where expected is an object. So return the object or null.

My code returns `permute(0, 0)` which returns null or the object. Good.

Let me write the final version.

```javascript
export const solve = (puzzle) => {
  // Normalize the separator (tests use '==', original uses '=').
  const [left, right] = puzzle.replace('==', '=').split('=');
  const words = left
    .split('+')
    .map((w) => w.trim())
    .filter((w) => w.length > 0);
  const resultWord = right.trim();

  const letters = new Set();
  const coefficients = Object.create(null);

  const addWord = (word, sign) => {
    const length = word.length;
    for (let i = 0; i < length; i++) {
      const char = word[i];
      letters.add(char);
      const placeValue = 10 ** (length - 1 - i);
      coefficients[char] = (coefficients[char] || 0) + sign * placeValue;
    }
  };

  for (const word of words) {
    addWord(word, 1);
  }
  addWord(resultWord, -1);

  const letterArray = Array.from(letters);
  const letterCount = letterArray.length;

  const cannotBeZero = new Set();
  for (const word of [...words, resultWord]) {
    if (word.length > 1) {
      cannotBeZero.add(word[0]);
    }
  }

  const digitList = '0123456789'.split('').map(Number);
  const assignment = {};
  const used = new Set();

  const permute = (index, currentSum) => {
    if (index === letterCount) {
      return currentSum === 0 ? { ...assignment } : null;
    }

    const letter = letterArray[index];
    const coeff = coefficients[letter];

    for (const digit of digitList) {
      if (digit === 0 && cannotBeZero.has(letter)) {
        continue;
      }
      if (used.has(digit)) {
        continue;
      }

      assignment[letter] = digit;
      used.add(digit);

      const solution = permute(index + 1, currentSum + coeff * digit);
      if (solution) {
        return solution;
      }

      used.delete(digit);
      delete assignment[letter];
    }

    return null;
  };

  return permute(0, 0);
};
```

Wait, I need to double check the `puzzle.replace('==', '=')` when the puzzle already has single `=`. `'SEND + MORE = MONEY'.replace('==', '=')` → no `==` present, so unchanged → `'SEND + MORE = MONEY'`. Then `.split('=')` → `['SEND + MORE ', ' MONEY']`. Good.

For `'A == B'`: `.replace('==', '=')` → `'A = B'`. `.split('=')` → `['A ', ' B']`. Good.

Hmm, but what if there are multiple `==`? Like `'A == B == C'`? That's not a valid puzzle, so I won't worry.

Actually, let me reconsider. What if the puzzle is `'SEND + MORE == MONEY'`? `.replace('==', '=')` → `'SEND + MORE = MONEY'`. Good.

OK the code looks correct. Let me also handle the edge case where `resultWord` might be empty or words empty. But those aren't valid puzzles, so skip.

Let me also reconsider: the `.filter((w) => w.length > 0)` after trimming. If left is `'A '`, split('+') → `['A ']`, trim → `['A']`, filter → `['A']`. Good. If left is empty (puzzle starts with `+`?), filter removes it. Fine.

Let me finalize.

Actually, I realize I should double-check: does the test pass the puzzle with `==` or could there be spaces issues? Let me re-read the test:

```javascript
const puzzle = 'A == B';
expect(solve(puzzle)).toBeNull();
```

So `'A == B'`. My split: `'A == B'.replace('==', '=')` = `'A = B'`, `.split('=')` = `['A ', ' B']`. left = `'A '`, right = `' B'`. Good.

words: `'A '.split('+')` = `['A ']`, map trim → `['A']`, filter → `['A']`. Good.
resultWord: `' B'.trim()` = `'B'`. Good.

Great.

Let me finalize the code. I'm confident this is correct.

Let me reconsider performance one more time for the worst case. Actually, let me add a small optimization: process letters in an order that prunes faster, or sort by coefficient. But that might change which solution is found first if multiple exist. Since puzzles have unique solutions, it doesn't matter. But to be safe and not risk changing the answer, let me keep the first-appearance order.

Actually, the first-appearance order is fine. Let me keep it.

Wait, but there's a performance concern. For the 10-letter puzzle, if I process letters in first-appearance order and the first letter has a large coefficient, the pruning might not be optimal. But 10! is small enough. Let me not worry.

Actually, let me reconsider. There's a classic optimization: order the letters so that the ones with the largest absolute coefficients come first, OR order by the number of constraints. But 10! = 3.6M is fine even without optimization. Let me keep it simple.

Hmm, actually, let me reconsider whether 10! with the current approach is fast enough. Each leaf node does: check index === letterCount, return. Each internal node: loop over up to 10 digits. Total nodes ≈ sum over levels. Level 0: 1 node, level 1: up to 10, level 2: up to 90, ..., level 9: up to 10!/2 = 1.8M, level 10 (leaves): 10! = 3.6M. Total ≈ 3.6M + 1.8M + ... ≈ 9.8M nodes. Each does a loop. So ~10-40M operations. In JS, that's ~0.1-0.5 seconds. Fine.

But actually, the used-digit pruning means the branching factor decreases. So it's even less than 10!. Good.

Let me finalize.

Actually, I realize there might be an issue with how I compute coefficients and the order of operations. Let me re-verify with SEND + MORE = MONEY.

SEND: S=1000, E=100, N=10, D=1. Coefficients: S=1000, E=100, N=10, D=1.
MORE: M=1000, O=100, R=10, E=1. Coefficients: M=1000, O=100, R=10, E=1+100=101.
MONEY: M=10000, O=1000, N=100, E=10, Y=1. Coefficients (sign -1): M=-10000, O=-1000, N=-100, E=-10, Y=-1.

Total coefficients:
- S = 1000
- E = 101 - 10 = 91
- N = 10 - 100 = -90
- D = 1
- M = 1000 - 10000 = -9000
- O = 100 - 1000 = -900
- R = 10
- Y = -1

Equation: 1000*S + 91*E - 90*N + 1*D - 9000*M - 900*O + 10*R - Y = 0

With S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2:
- 1000*9 = 9000
- 91*5 = 455
- -90*6 = -540
- 7
- -9000*1 = -9000
- -900*0 = 0
- 10*8 = 80
- -1

Sum: 9000 + 455 - 540 + 7 - 9000 + 0 + 80 - 1 = 0. 

Let me verify: 9000 + 455 = 9455. 9455 - 540 = 8915. 8915 + 7 = 8922. 8922 - 9000 = -78. -78 + 0 = -78. -78 + 80 = 2. 2 - 1 = 1. 

Hmm, that's 1, not 0. Let me recheck.

Wait, SEND + MORE = MONEY.
SEND = 9567. MORE = 1085. Sum = 10652. MONEY = 10652. Correct.

Let me recompute the coefficients. The equation is SEND + MORE - MONEY = 0.

SEND = 1000*S + 100*E + 10*N + D.
MORE = 1000*M + 100*O + 10*R + E.
MONEY = 10000*M + 1000*O + 100*N + 10*E + Y.

SEND + MORE - MONEY = 0:
S: 1000
E: 100 (SEND) + 1 (MORE) - 10 (MONEY) = 91
N: 10 (SEND) - 100 (MONEY) = -90
D: 1
M: 1000 (MORE) - 10000 (MONEY) = -9000
O: 100 (MORE) - 1000 (MONEY) = -900
R: 10
Y: -1

So: 1000*S + 91*E - 90*N + D - 9000*M - 900*O + 10*R - Y = 0.

Plug in S=9,E=5,N=6,D=7,M=1,O=0,R=8,Y=2:
1000*9 = 9000
91*5 = 455
-90*6 = -540
D = 7
-9000*1 = -9000
-900*0 = 0
10*8 = 80
-1

Sum = 9000 + 455 - 540 + 7 - 9000 + 0 + 80 - 1

9000 + 455 = 9455
9455 - 540 = 8915
8915 + 7 = 8922
8922 - 9000 = -78
-78 + 0 = -78
-78 + 80 = 2
2 - 1 = 1

That gives 1, not 0. But the actual answer is correct (9567 + 1085 = 10652). So I must have an error.

Let me recompute SEND + MORE - MONEY directly:
9567 + 1085 - 10652 = 10652 - 10652 = 0. Correct.

So my coefficient sum should be 0. Let me recheck the coefficient computation.

SEND = 9567: S=9, E=5, N=6, D=7. 9000 + 500 + 60 + 7 = 9567. ✓.
MORE = 1085: M=1, O=0, R=8, E=5. 1000 + 0 + 80 + 5 = 1085. ✓.
MONEY = 10652: M=1, O=0, N=6, E=5, Y=2. 10000 + 0 + 600 + 50 + 2 = 10652. ✓.

Now the coefficient form:
1000*S + 100*E + 10*N + D (SEND)
+ 1000*M + 100*O + 10*R + E (MORE)
- 10000*M - 1000*O - 100*N - 10*E - Y (MONEY)

Let me expand:
S: 1000
E: 100 + 1 - 10 = 91
N: 10 - 100 = -90


Time is up. Stop thinking and write the final answer now.