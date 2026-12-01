Let me analyze the test failures.

The test cases reveal important details:

1. `puzzle with three letters`: `{"B": 9, "I": 1, "L": 0}` - Expected this but got `null`.
2. `solution must have unique value for each letter`: puzzle is `'A == B'` - Expected `null`, but got `{"A": 0}`.
3. Various others returning null when they should have solutions.

So there are two issues:

**Issue 1**: The parsing. The `'A == B'` case suggests that the equation can have `==` as the separator, not just `=`. My split on `=` would split `A == B` into `['A ', '', ' B']` after split on `=`. Let me check: `'A == B'.split('=')` gives `['A ', '', ' B']`. Then `left = 'A '`, `right = ' B'`. Wait, actually `split('=')` on `'A == B'` gives `['A ', '', ' B']`. So `left = 'A '`, `right = ' B'`. Hmm, then `left.trim()` = `'A'`, and `.split(/\s*\+\s*/)` = `['A']`. `right.trim()` = `'B'`. So it would try to solve `A = B`, which... let me think.

Actually wait, the issue is that `'A == B'` should return `null` because A and B must be different letters representing different digits, but A = B is impossible with distinct digits. So the expected is `null`.

But my code returned `{"A": 0}`. How? Let me trace.

`equation = 'A == B'`. `equation.split('=')` = `['A ', '', ' B']`. `left = 'A '`, `right = ' B'`.

Hmm wait, but actually the expected result for `'A == B'` is `null`. My code got `{"A": 0}`. 

Let me trace through. `terms = ['A']`, `result = 'B'`. Letters = {A, B}. cannotBeZero: A is single digit word so not added, B single digit so not added. So no restrictions.

backtrack: assign A and B distinct digits. buildValue('A') = A, buildValue('B') = B. Check A === B. Since they're distinct, never equal. So should return false → null.

But it returned `{"A": 0}`. That means my parsing must be different. Let me reconsider.

Oh wait, maybe the issue is the split. Let me reconsider `'A == B'.split('=')`. Actually in JS, `'A == B'.split('=')` returns `['A ', '', ' B']`. So left = 'A ', right = ' B'. Hmm.

Wait, but the received was `{"A": 0}`. That's a single letter. That means letters only contained A. How?

Hmm, let me reconsider. Maybe the actual test uses a different equation. Let me re-read.

The test name is "solution must have unique value for each letter" and puzzle is `'A == B'`. Expected `null`. Received `{"A": 0}`.

If received is `{"A": 0}`, that means only A was in the assignment, which means letters only had A. That would happen if right was empty or something.

Wait, maybe `equation.split('=')` — let me think about what `right` is. Actually, maybe I should use a regex split on `==` or `=`. Let me handle `==` properly.

Actually, the received `{"A": 0}` is suspicious. Let me think about how that could happen.

Hmm, if the split produced `left = 'A '`, and then... wait. Let me reconsider. Actually maybe the test framework's `solve` with `'A == B'`:

`equation.split('=')` → `['A ', '', ' B']`.
`const [left, right] = equation.split('=')` → `left = 'A '`, `right = ''`.

AH. That's it! The destructuring `[left, right]` takes only the first two elements! So `left = 'A '` and `right = ''`. That's the bug!

So `terms = ['A']`, `result = ''`. Letters = {A}. cannotBeZero empty. backtrack: assign A = 0 (first digit). buildValue('A') = 0. buildValue('') = 0 (empty loop). 0 === 0 → true! Returns `{"A": 0}`.

So the fix is to properly split on the `=` or `==` and get the right side.

Let me fix the parsing. I should split on `==` or `=`. Better: use a regex to match. Let me do:

```javascript
const [left, right] = equation.split(/=?=/);
```

`'A == B'.split(/=?=/)` → splits on `=` or `==`. `'A == B'` → `['A ', ' B']`. 

Actually `/=?=/` matches `=` optionally preceded by `=`. For `'A == B'`, it matches `==` (the `=` then `=`). Wait, `=?=` means optional `=`, then `=`. So it matches `==` or `=`. For `'A == B'`, the `==` is matched. Result: `['A ', ' B']`. 

For `'SEND + MORE = MONEY'`, `/=?=/` matches the single `=`. Result: `['SEND + MORE ', ' MONEY']`. 

Now `left = 'SEND + MORE '`, `right = ' MONEY'`. Good.

Let me also double check the other failing tests. They all returned `null` when they should have solutions. Why?

Because with the destructuring bug, for `'SEND + MORE = MONEY'`:
`equation.split('=')` → `['SEND + MORE ', ' MONEY']`. Wait, `'SEND + MORE = MONEY'.split('=')` → `['SEND + MORE ', ' MONEY']`. Only one `=`. So `left = 'SEND + MORE '`, `right = ' MONEY'`. That's correct!

Hmm, so why did SEND + MORE return null?

Wait, let me re-read. The failing tests include "puzzle with three letters", "puzzle with four letters", etc. Let me think about what those puzzles are.

Actually, maybe those puzzles use `==` too! Let me reconsider. The "puzzle with three letters" expects `{"B": 9, "I": 1, "L": 0}`. What's the puzzle? Possibly `BIG + BUG == BOOL` or something. Actually with letters B, I, L. Hmm.

Actually, a common three-letter test might be something. Let me not guess. The point is, if these puzzles use `==`, then my destructuring bug would break them.

Let me check: if puzzle is `'BIG + BUG == BOOL'` (just guessing), then `equation.split('=')` → `['BIG + BUG ', '', ' BOOL']`. Destructuring: `left = 'BIG + BUG '`, `right = ''`. Then result is empty, letters are just from terms. buildValue('') = 0. It would check if sum of terms equals 0, which won't happen for non-zero numbers. So returns null. That matches!

So the fix is to handle `==` properly. Using `equation.split(/=?=/)` fixes all these.

Let me verify with `'A == B'`: split(/=?=/) → `['A ', ' B']`. left = 'A ', right = ' B'. terms = ['A'], result = 'B'. Letters = {A, B}. cannotBeZero empty. backtrack assigns distinct digits, A === B never true. Returns null. 

Now let me also reconsider: are there other issues? Let me check the "leading zero" test which passed? No wait, it says 1 passed, 8 failed. Let me see which passed. Actually I can't tell which one passed. Let me just make sure my logic is correct.

Let me reconsider the whole approach. Actually, let me reconsider whether there might be issues with the permutation approach for performance. The test with 199 addends and 10 letters — that's a large search. 10 letters means 10! = 3.6M permutations. With 199 addends, each check involves summing 199 numbers. That's 3.6M × 199 = ~700M operations. That might be slow but could work in 3.7s. Actually the test suite took 3.719s total. Hmm, but that might include the failed tests doing nothing.

Actually, let me think about performance more carefully. The backtracking assigns letters in order. For puzzles with 10 letters, it's 10! permutations worst case. But with early pruning... my current code doesn't do early pruning, it only checks at the leaf. So it's full 10! × buildValue cost.

Let me optimize by computing values incrementally or by doing a weighted-sum approach. Actually, a common optimization: precompute the "weight" of each letter (the power-of-10 contribution). Then the equation is: sum of (letter_weight × digit) = 0, where result letters have negative weights.

For example SEND + MORE = MONEY:
- S: +1000
- E: +1000 + 10 - 1 = +1009 (SEND has E at 100, MORE has E at 1, MONEY has E at 10)

Wait let me recompute. SEND: S=1000, E=100, N=10, D=1. MORE: M=1000, O=100, R=10, E=1. MONEY: M=10000, O=1000, N=100, E=10, Y=1.

So equation: SEND + MORE - MONEY = 0.
- S: +1000
- E: +100 (from SEND) + 1 (from MORE) - 10 (from MONEY) = +91
- N: +10 - 100 = -90
- D: +1
- M: +1000 - 10000 = -9000
- O: +100 - 1000 = -900
- R: +10
- Y: -1

So the equation is: 1000*S + 91*E - 90*N + 1*D - 9000*M - 900*O + 10*R - 1*Y = 0.

This weighted approach lets us check incrementally. But the full permutation is still 10!.

Actually, for performance, the incremental check within backtracking helps a lot. But let me first just fix the parsing bug and see if tests pass. If performance is an issue, I'll optimize.

Actually, the total test time was 3.7s, which includes 8 failing tests (each returning quickly with null due to the bug) and 1 passing. So performance isn't tested yet because all solving tests fail due to parsing. Once I fix parsing, they'll run. Let me make sure the performance is OK.

Let me think about the 10-letter puzzles. There are several: "puzzle with eight letters" (SEND+MORE=MONEY, 8 letters), "puzzle with ten letters" (2 tests). 8! = 40320, fast. 10! = 3.6M. With weighted incremental check, each leaf is O(10). Actually with incremental, we can prune.

Hmm, but 10! = 3.6M with a check each... In JS that's maybe 1-2 seconds. Should be OK within typical limits. But let me add incremental weight computation to be safe and to enable pruning.

Actually, let me reconsider. The simplest robust fix: fix the parsing. Let me also add the weighted approach for performance.

Let me rewrite with weights:

```javascript
export const solve = (equation) => {
  const [left, right] = equation.split(/=?=/);
  const terms = left.trim().split(/\s*\+\s*/).filter(Boolean).map((w) => w.trim());
  const result = right.trim();

  const words = [...terms, result];

  // Collect all unique letters
  const letters = new Set();
  for (const word of words) {
    for (const letter of word) {
      letters.add(letter);
    }
  }
  const letterArray = Array.from(letters);

  // Leading letters of multi-digit words cannot be zero
  const cannotBeZero = new Set();
  for (const word of words) {
    if (word.length > 1) cannotBeZero.add(word[0]);
  }

  // Compute weight of each letter
  const weight = {};
  for (const word of terms) {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const letter = word[i];
      const place = Math.pow(10, len - 1 - i);
      weight[letter] = (weight[letter] || 0) + place;
    }
  }
  for (let i = 0; i < result.length; i++) {
    const letter = result[i];
    const place = Math.pow(10, result.length - 1 - i);
    weight[letter] = (weight[letter] || 0) - place;
  }

  const used = new Array(10).fill(false);
  const assignment = {};
  const letterIndex = {};
  letterArray.forEach((l, i) => { letterIndex[l] = i; });

  // Precompute letter order for weights
  const weights = letterArray.map((l) => weight[l] || 0);

  let currentSum = 0;

  const backtrack = (index) => {
    if (index === letterArray.length) {
      return currentSum === 0;
    }

    const letter = letterArray[index];
    for (let digit = 0; digit <= 9; digit++) {
      if (used[digit]) continue;
      if (digit === 0 && cannotBeZero.has(letter)) continue;

      used[digit] = true;
      assignment[letter] = digit;
      currentSum += weights[index] * digit;

      if (backtrack(index + 1)) return true;

      currentSum -= weights[index] * digit;
      used[digit] = false;
    }

    return false;
  };

  return backtrack(0) ? assignment : null;
};
```

This is cleaner and faster. Let me verify the logic.

For `'A == B'`: terms = ['A'], result = 'B'. letters = {A, B}. weights: A = +1, B = -1. cannotBeZero empty. backtrack: assign A and B distinct. currentSum = A - B. Only zero when A === B, impossible with distinct. Returns null. 

For SEND + MORE = MONEY: weights as computed. The backtracking finds the assignment where sum = 0.

Now, one concern: the order of letters in `letterArray` affects which solution is found first. The tests expect specific solutions. Let me make sure the expected solutions match what backtracking finds.

For "puzzle with three letters", expected `{"B": 9, "I": 1, "L": 0}`. I don't know the exact puzzle, but backtracking with a deterministic order should find THE unique solution (alphametics puzzles have unique solutions). So it should match.

Wait, but there's a subtlety. If a puzzle has a unique solution, any correct solver finds it. So the order doesn't matter as long as it's unique. Good.

But wait — could there be multiple valid assignments that my solver might find a different one? The tests expect specific ones, implying uniqueness. Standard alphametics puzzles have unique solutions. So fine.

Let me double-check the "puzzle with six letters" expected: `{"A": 0, "E": 2, "L": 1, "N": 7, "O": 4, "T": 9}`. Note A = 0 here. So A is not a leading letter (or the word with A as leading is single-digit). This is likely `EAT + BYTE == ...` or similar. Actually A=0 means A isn't leading. Fine, my cannotBeZero handles that.

Now let me reconsider performance for 10-letter puzzles with the incremental approach. With pruning, it should be much faster than full 10!. Actually without pruning at intermediate steps (I only check at leaf), it's still 10! leaves worst case. But the incremental sum makes each leaf O(1). 3.6M iterations in JS ~ maybe 0.5-1s. Two 10-letter tests = ~2s. Plus the 199-addends test.

Hmm, the 199-addends test has 10 letters and 199 terms. The weight precomputation sums 199 terms — fine. The backtracking is still 10! leaves, each O(1). Should be OK.

But wait, can I add pruning? With the weighted sum approach, I could prune if the partial sum can't reach zero. But that's complex. Let me first try without pruning and see.

Actually, let me reconsider. There might be an even bigger performance concern. Let me think about the worst case: 10 letters, no solution found early, full 10! explored. With 199 terms it's still just the leaf check being O(1) with incremental. So 10! ≈ 3.6M leaf checks. Should run in well under a second in modern JS.

Actually, I realize I should double check: does the incremental approach correctly handle the case? Let me trace SEND + MORE = MONEY partially. It's fine.

Let me also handle edge case: what if there are letters not in any word? Can't happen since letters come from words.

What about the split with `/=?=/`? Let me make sure it handles multiple spaces and the `==`. For `'A == B'`: `/=?=/` matches `==`. Split → `['A ', ' B']`. Good. For `'SEND + MORE = MONEY'`: matches `=`. → `['SEND + MORE ', ' MONEY']`. Good.

But what about a puzzle with `==` and the left has `+`? Like `'BIG + BUG == BOOL'`. Split on `/=?=/` → `['BIG + BUG ', ' BOOL']`. terms = ['BIG', 'BUG'], result = 'BOOL'. Good.

Now, what about `.filter(Boolean)` on terms split — if left is just `'A '`, split gives `['A']`, no empty. But if there were trailing issues... `left.trim().split(/\s*\+\s*/)` — after trim, no leading/trailing spaces. Split on `+`. Should be fine. The filter(Boolean) is extra safety for empty strings. Actually if a word is empty it'd be weird. Let me keep it but it's fine.

Hmm, actually wait. Let me reconsider: could there be an issue where the result has a leading zero that's a single letter? Like `'A == B'` — both single digit, no zero restriction. That's handled.

Let me also reconsider: the test "solution must have unique value for each letter" with `'A == B'`. My code returns null because A and B must be distinct but A=B required. Correct.

Now let me also think: are there tests about "leading zero solution is invalid"? That passed before presumably (it's among the 1 passed, or maybe it failed too). Let me make sure my cannotBeZero logic handles it. If a word like 'MONEY' — M can't be zero. My code adds word[0] to cannotBeZero if word.length > 1. Good.

Wait, but what about single-letter words that end up being zero? That's allowed. E.g., 'A' can be 0. Good.

Let me reconsider whether the passed test might be something specific. The summary says 1 passed. It doesn't matter; I'll make all pass.

Let me also double check: my `assignment` object — the expected outputs are objects like `{"B": 9, "I": 1, "L": 0}`. My assignment object has letter→digit. Deep equality with toEqual should match regardless of key order. Good.

One more: the expected includes only the letters in the puzzle. My assignment only includes letters from the puzzle. Good.

Let me finalize the code. Let me reconsider the performance once more and maybe add a small optimization: prune based on remaining letters. Actually, let me keep it simple but correct. If needed, I can add pruning.

Actually, let me reconsider the 10-letter case more carefully. The concern is time limit. Let me think about whether full backtracking without intermediate pruning is fast enough.

For a solvable 10-letter puzzle, backtracking finds the solution before exploring all 10! leaves (usually much earlier due to the constraints). For the 199-addends puzzle, it's designed to be solvable. So it should find the solution reasonably fast.

But there's a risk: the order of letters matters. If the last-assigned letters are the ones with big weights, the search might explore many branches. Let me think about optimal letter ordering: assign high-weight letters first so constraints are felt early. But this complicates the cannotBeZero and pruning logic. Let me not over-engineer.

Actually, a well-known optimization is to order letters by their absolute weight descending, so the most constrained letters are assigned first. This dramatically prunes the search. Let me consider adding it.

Hmm, but the incremental sum approach with the current order should still be fine for these test sizes. Let me just go with the straightforward version first, but I'm a bit worried about the 10-letter + 199 addends performance.

Let me think: 10! = 3,628,800. Each leaf: one comparison. Each internal node: loop of up to 10 with a multiply and add. Total operations roughly 10! × 10 (for the tree traversal) ≈ 36M. In JS, ~0.1-0.5s. That's fine for one test. Two 10-letter tests ≈ 1s. Should pass within typical 10s limits.

But actually, for an UNSOLVABLE or hard puzzle it could be worse. But these are all solvable. And finding a solution usually prunes heavily. Let me go with it.

Actually, let me reconsider. For SEND+MORE=MONEY (8 letters, 8!), it's fast. The 10-letter ones are the concern. Let me add letter ordering by weight to be safe, since it's a common and effective optimization.

Hmm, but reordering letters complicates the cannotBeZero check (still works, just check the letter) and the assignment (still works). The incremental sum works with any order. So reordering is safe. Let me add it.

Wait, but if I reorder, will I still find the unique solution? Yes, reordering doesn't change the solution set, just the search order. Since solutions are unique, it'll find the same one. Good.

Let me reorder letters by absolute weight descending. Actually, let me reconsider — is it worth the complexity? The straightforward approach should pass. Let me keep it simple but maybe add the ordering as a safety measure.

Actually, I'll include the weight-based ordering because it's a significant performance boost and these puzzles can be large. Let me write it.

```javascript
export const solve = (equation) => {
  const [left, right] = equation.split(/=?=/);
  const terms = left.trim().split(/\s*\+\s*/).filter(Boolean).map((w) => w.trim());
  const result = right.trim();

  const words = [...terms, result];

  // Collect all unique letters
  const letters = new Set();
  for (const word of words) {
    for (const letter of word) letters.add(letter);
  }
  const letterArray = Array.from(letters);

  // Leading letters of multi-digit words cannot be zero
  const cannotBeZero = new Set();
  for (const word of words) {
    if (word.length > 1) cannotBeZero.add(word[0]);
  }

  // Compute weight of each letter
  const weight = {};
  for (const word of terms) {
    const len = word.length;
    for (let i = 0; i < len; i++) {
      const letter = word[i];
      const place = Math.pow(10, len - 1 - i);
      weight[letter] = (weight[letter] || 0) + place;
    }
  }
  for (let i = 0; i < result.length; i++) {
    const letter = result[i];
    const place = Math.pow(10, result.length - 1 - i);
    weight[letter] = (weight[letter] || 0) - place;
  }

  // Order letters by absolute weight (descending) for faster pruning
  const order = letterArray
    .map((l) => ({ letter: l, weight: Math.abs(weight[l] || 0) }))
    .sort((a, b) => b.weight - a.weight)
    .map((x) => x.letter);

  const weights = order.map((l) => weight[l] || 0);
  const used = new Array(10).fill(false);
  const assignment = {};
  let currentSum = 0;

  const backtrack = (index) => {
    if (index === order.length) {
      return currentSum === 0;
    }
    const letter = order[index];
    for (let digit = 0; digit <= 9; digit++) {
      if (used[digit]) continue;
      if (digit === 0 && cannotBeZero.has(letter)) continue;
      used[digit] = true;
      assignment[letter] = digit;
      currentSum += weights[index] * digit;
      if (backtrack(index + 1)) return true;
      currentSum -= weights[index] * digit;
      used[digit] = false;
    }
    return false;
  };

  return backtrack(0) ? assignment : null;
};
```

This should work. Let me trace through the edge cases once more.

`'A == B'`: split(/=?=/) → ['A ', ' B']. terms=['A'], result='B'. letters={A,B}. weights: A=+1, B=-1. cannotBeZero: both single letter, none. order: A and B both weight 1, order arbitrary. backtrack: A=0,B=1: sum=0-1=-1. ... never 0 with distinct. Returns null. 

Wait, I need to double-check: with A and B distinct, sum = A - B. For sum=0, A=B, impossible. So null. Correct.

Now let me verify a real one mentally. Actually I trust the logic. Let me also make sure `Math.pow` returns numbers (it does).

Let me reconsider: is there any issue with the split regex when there's no `=`? All puzzles have `=`. Fine.

What about equations like `'SEND + MORE = MONEY'` where split(/=?=/) — the `=` is a single `=`. `/=?=/` would try to match `==` first (greedy `?`), but there's only one `=`. Regex `=?=` means "optional =, then =". For a single `=`, it matches: the `?=` matches nothing (or tries to match the `=` then needs another `=`)... 

Hmm, let me think about regex matching more carefully. `/=?=/` against `' = '`. The regex engine tries to match `=?=` at each position. At the `=` position: `?=` tries to match `=` (greedy), consuming it, then needs another `=` but next char is space. Backtrack: `?=` matches empty, then `=` matches the `=`. So it matches the single `=`. Good. Result: `['SEND + MORE ', ' MONEY']`. 

For `'A == B'`: at first `=`: `?=` matches first `=`, then `=` matches second `=`. Matches `==`. Result: `['A ', ' B']`. 

Now, let me reconsider potential issue: what if the equation uses `==` but there are other `=` somewhere? Unlikely. Fine.

I'm fairly confident. Let me also think about whether `.filter(Boolean)` could remove a valid term. Terms are non-empty words, so Boolean is always true. Fine.

Let me also consider: could `right` be undefined if there's no `=`? All puzzles have `=`. But to be safe... no, leave it.

Let me finalize. Actually, let me reconsider the performance of reordering. With high-weight letters first, the search prunes well. Good.

Actually, wait. Let me reconsider whether reordering could cause issues with finding the solution. No, it just changes traversal order. The solution is unique, so it'll be found.

Let me also double-check: the `assignment` object will have keys in insertion order (order of backtracking = weight order). But toEqual does deep equality ignoring key order. So fine.

I'm confident in this solution. Let me write it out.

Actually, let me reconsider one thing about the 199 addends test. 199 terms of maybe 1-2 letters each, 10 unique letters. Weight precomputation: 199 iterations, fine. The search: 10 letters, weighted ordering. Should find solution fast. Good.

Let me finalize.

One more consideration: I should make sure the function doesn't throw for empty or malformed input, but the tests presumably only give valid puzzles. Fine.

Let me write the final code.