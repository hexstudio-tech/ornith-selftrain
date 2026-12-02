The task is to implement a solution for the Alphametics puzzle. Let me think about this.

The classic example is `SEND + MORE = MONEY`. I need to find digit assignments where each letter maps to a unique digit, and leading digits aren't zero.

Let me write an efficient solution. The approach:
1. Parse the equation into words.
2. Extract unique letters.
3. Try permutations of digits for the letters.
4. Check if the sum holds and leading digits aren't zero.

For efficiency, I can use backtracking with pruning, but a simple permutation approach might work for small puzzles. Let me think about the constraint that there can be up to 10 unique letters (digits 0-9).

Let me write a clean solution.

```javascript
export const solve = (puzzle) => {
  if (!puzzle || typeof puzzle !== 'string') {
    return null;
  }
  
  // Extract words
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) {
    return null;
  }
  
  // Split into addends and result
  const [left, right] = puzzle.split('=');
  const addends = left.match(/[A-Z]+/g);
  const result = right.match(/[A-Z]+/g)[0];
  
  // Get unique letters
  const letters = new Set();
  for (const word of words) {
    for (const ch of word) {
      letters.add(ch);
    }
  }
  
  const uniqueLetters = Array.from(letters);
  
  // Leading letters cannot be zero
  const leadingLetters = new Set();
  for (const word of words) {
    leadingLetters.add(word[0]);
  }
  
  // ...
};
```

Let me think about a more efficient approach. I'll use backtracking.

Actually, let me write a solution that:
1. Gets all unique letters.
2. Uses backtracking to assign digits.
3. Prunes based on leading zeros.
4. Checks the sum.

Let me think about the structure. The equation is `addend1 + addend2 + ... = result`.

I can compute the "weight" of each letter. For example, in SEND + MORE = MONEY:
- S has weight 1000 (from SEND) - 0 (result) = 1000
- Actually, the equation is SEND + MORE - MONEY = 0
- Each letter contributes (digit * coefficient) where coefficient is the place value in addends minus place value in result.

So the sum of digit[c] * coeff[c] must equal 0.

Let me compute coefficients:
- For each addend word, each letter gets +10^(position from right)
- For the result word, each letter gets -10^(position from right)

Then we need sum(digit[c] * coeff[c]) == 0.

This is a nice way to check.

Let me implement backtracking:

```javascript
export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words) return null;
  
  const addends = words.slice(0, -1);
  const result = words[words.length - 1];
  
  const letters = new Set();
  for (const word of words) {
    for (const ch of word) letters.add(ch);
  }
  const uniqueLetters = Array.from(letters);
  
  // Compute coefficients
  const coeff = {};
  for (const word of addends) {
    for (let i = 0; i < word.length; i++) {
      const ch = word[i];
      const place = word.length - 1 - i;
      coeff[ch] = (coeff[ch] || 0) + Math.pow(10, place);
    }
  }
  for (let i = 0; i < result.length; i++) {
    const ch = result[i];
    const place = result.length - 1 - i;
    coeff[ch] = (coeff[ch] || 0) - Math.pow(10, place);
  }
  
  const leading = new Set();
  for (const word of words) leading.add(word[0]);
  
  const assignment = {};
  const used = new Set();
  
  function backtrack(index) {
    if (index === uniqueLetters.length) {
      // Check sum
      let sum = 0;
      for (const ch of uniqueLetters) {
        sum += assignment[ch] * coeff[ch];
      }
      return sum === 0;
    }
    
    const ch = uniqueLetters[index];
    for (let d = 0; d <= 9; d++) {
      if (d === 0 && leading.has(ch)) continue;
      if (used.has(d)) continue;
      assignment[ch] = d;
      used.add(d);
      if (backtrack(index + 1)) return true;
      used.delete(d);
    }
    return false;
  }
  
  if (backtrack(0)) {
    return assignment;
  }
  return null;
};
```

This should work but might be slow for puzzles with many letters. Let me add some pruning. Actually, for the standard test cases, this should be fine. But let me think about adding a pruning optimization.

One common optimization is to check partial sums. But that's complex. Let me think about whether the simple approach is fast enough.

For puzzles with up to 10 letters, the worst case is 10! = 3,628,800 permutations. Each check is O(10). That's about 36 million operations, which might take a second or two in JavaScript. That could be acceptable but might time out.

Let me add a smarter backtracking that checks columns from right to left, which provides much better pruning.

Actually, let me think about the column-based approach. In addition, we process columns from right to left. Each column has a set of addend digits plus a carry, which should equal the result digit plus 10 * new carry.

This is more complex to implement but much faster. Let me think.

Actually, let me use a simpler optimization: order the letters by their coefficient magnitude or process the check more cleverly.

Alternatively, I can use the coefficient approach but add a prefix-sum pruning: as we assign digits, we can check if the remaining possible sum can reach zero. But that requires knowing the max/min of remaining coefficients.

Let me think about a cleaner column-based approach.

Actually, let me reconsider. A well-known efficient approach processes digits column by column from the least significant. Let me structure the backtracking around columns.

Hmm, this is getting complex. Let me just go with the coefficient approach but optimize the ordering and add pruning based on partial sums.

Actually, let me think about the ordering. If I order letters such that high-coefficient letters come first, pruning is more effective. But the prefix sum pruning needs the coefficients sorted.

Let me implement the partial sum pruning:
- Sort uniqueLetters by |coeff| descending (process largest coefficients first).
- At each step, compute the sum of assigned digits * coeff, and the max/min possible contribution of remaining letters.
- If the current partial sum + max possible remaining < 0 or > 0, prune.

Wait, but the remaining letters can be positive or negative. Let me compute:
- remainingSum = sum over unassigned letters of digit * coeff
- maxRemaining = sum over unassigned letters of max possible (digit * coeff)
- minRemaining = sum over unassigned letters of min possible (digit * coeff)

For pruning: if currentSum + maxRemaining < 0 or currentSum + minRemaining > 0, prune.

But this requires knowing which digits are used. Hmm, it's a bit complex but doable.

Actually, let me keep it simpler. Let me just do the straightforward backtracking but with the letters ordered by coefficient magnitude for better pruning, and maybe add a basic check.

Let me reconsider the time. Actually, for most alphametics puzzles in these exercises, the number of unique letters is small (like 5-10). The SEND+MORE=MONEY has 10 unique letters. 10! is 3.6M. With the leading zero constraint and early pruning, it should be manageable.

Let me think about whether there's a test that would be too slow. Common test cases:
- SEND + MORE = MONEY
- TWO + TWO = FOUR
- etc.

Let me just implement a reasonably optimized version. I'll use the column-based approach actually, as it's the most efficient.

Let me think about the column-based backtracking more carefully.

Setup:
- Words: addends (list) and result.
- Let n = max length of any word.
- Pad words to length n with leading zeros (conceptually).
- Columns: from right (column 0) to left (column n-1).
- Column c has digits from addends (those that have a letter at position), plus carry_in.
- Sum of column c digits + carry_in = result_digit_at_c + 10 * carry_out.

Backtracking processes columns from right to left. Within each column, we assign the addend digits.

This is complex because carries propagate. Let me think.

Actually, a cleaner way: process digit by digit, column by column, and maintain carry. At each column, we know the carry_in. We assign the addend letters in that column (in some order), then the result letter. The constraint is (sum of addend digits + carry_in) % 10 == result digit, and carry_out = floor((sum + carry_in)/10).

But the result digit and carry must be consistent.

This is a valid approach but the implementation is intricate. Let me go with the coefficient approach with ordering and basic pruning, which is simpler and should be fast enough.

Let me refine the coefficient approach with partial sum pruning:

```javascript
export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words || words.length < 2) return null;
  
  const addends = words.slice(0, -1);
  const result = words[words.length - 1];
  
  const letters = new Set();
  for (const word of words) {
    for (const ch of word) letters.add(ch);
  }
  let uniqueLetters = Array.from(letters);
  
  if (uniqueLetters.length > 10) return null;
  
  // Compute coefficients
  const coeff = {};
  for (const word of addends) {
    for (let i = 0; i < word.length; i++) {
      const ch = word[i];
      const place = word.length - 1 - i;
      coeff[ch] = (coeff[ch] || 0) + Math.pow(10, place);
    }
  }
  for (let i = 0; i < result.length; i++) {
    const ch = result[i];
    const place = result.length - 1 - i;
    coeff[ch] = (coeff[ch] || 0) - Math.pow(10, place);
  }
  
  const leading = new Set();
  for (const word of words) leading.add(word[0]);
  
  // Order letters by absolute coefficient descending for better pruning
  uniqueLetters.sort((a, b) => Math.abs(coeff[b]) - Math.abs(coeff[a]));
  
  const n = uniqueLetters.length;
  const assignment = new Array(n).fill(-1);
  const used = new Array(10).fill(false);
  
  // Precompute suffix max/min contributions for pruning
  // For each position i, and given used digits, compute max/min possible sum of assignment[i..n-1] * coeff
  // This is expensive to precompute generally; compute on the fly.
  
  function backtrack(index, currentSum) {
    if (index === n) {
      return currentSum === 0;
    }
    
    const ch = uniqueLetters[index];
    for (let d = 0; d <= 9; d++) {
      if (d === 0 && leading.has(ch)) continue;
      if (used[d]) continue;
      
      const contribution = d * coeff[ch];
      assignment[index] = d;
      used[d] = true;
      
      // Pruning: check if currentSum + contribution can still reach 0
      if (canReach(index + 1, currentSum + contribution)) {
        if (backtrack(index + 1, currentSum + contribution)) return true;
      }
      
      used[d] = false;
    }
    return false;
  }
  
  function canReach(index, sum) {
    // Compute max and min possible contribution from index to n-1
    let max = 0, min = 0;
    for (let i = index; i < n; i++) {
      const c = coeff[uniqueLetters[i]];
      // Max contribution: assign largest available digit if c > 0, smallest if c < 0
      // But this is approximate; use 9 and 0 as bounds
      if (c >= 0) {
        max += 9 * c;
        min += 0 * c;
      } else {
        max += 0 * c;
        min += 9 * c;
      }
    }
    return sum + min <= 0 && sum + max >= 0;
  }
  
  if (backtrack(0, 0)) {
    const result = {};
    for (let i = 0; i < n; i++) {
      result[uniqueLetters[i]] = assignment[i];
    }
    return result;
  }
  return null;
};
```

The pruning is a bit loose (using 0 and 9 bounds), but it helps. Actually, the loose bounds reduce effectiveness. Let me think about whether I need better pruning.

For SEND+MORE=MONEY with 10 letters, the pruning with 0/9 bounds should still help a lot because the coefficients are large and varied.

Actually, let me reconsider. The loose bound approach: max += 9*c if c>=0 else 0. But we don't know which digits are available. Using 9 and 0 is the absolute max/min regardless of usage. This is a valid bound (over-estimate of max, under-estimate of min), so pruning is sound but loose.

Let me think if there's a better, still-simple approach. 

Alternative: Just do the straightforward permutation without pruning but with good ordering. For 10 letters, 10! = 3.6M. Without pruning, each leaf does the full sum check... no wait, I'm accumulating currentSum, so the leaf check is O(1). But the internal nodes still iterate. 10! leaves means ~10! * (work per leaf). Actually the number of nodes in the recursion tree is sum_{k=0}^{10} 10!/(10-k)! which is dominated by 10! ≈ 3.6M leaves plus fewer internal nodes. So ~4M nodes total, each doing a loop of up to 10 iterations... that's 40M operations. Should run in well under a second.

But with pruning it's much faster. Let me keep the pruning but make it tighter if easy.

Actually, the tight bound requires knowing available digits, which changes. Computing max/min contribution given used set at each node is O(n) which we already do in canReach. But to make it tight, I'd need to find the best assignment of available digits to remaining coefficients, which is an assignment problem (could sort available digits and match). That's more expensive per node.

Let me keep the loose bound for simplicity but rely on the ordering. Actually, let me reconsider—maybe I should just make it correct and reasonably fast, and not over-engineer.

Let me reconsider the whole thing. I think the cleanest robust solution is:

1. Extract words.
2. Compute coefficients.
3. Backtrack with leading-zero constraint.
4. Add a simple but effective pruning.

Let me actually implement the tight-ish pruning by computing the best case. Hmm.

Actually, you know what, let me just do a clean backtracking that processes columns. That's the classic efficient approach and guarantees fast performance. Let me implement it carefully.

Column-based approach:

```
function solve(puzzle) {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words || words.length < 2) return null;
  const addends = words.slice(0, -1);
  const result = words[words.length - 1];
  
  const uniqueLetters = new Set();
  for (const w of words) for (const c of w) uniqueLetters.add(c);
  const letters = Array.from(uniqueLetters);
  if (letters.length > 10) return null;
  
  const leading = new Set();
  for (const w of words) leading.add(w[0]);
  
  const n = letters.length;
  const assignment = {};
  const used = new Set();
  
  // Column-based backtracking
  // For each column (from right), collect which letters appear and in which word
  ...
}
```

This is getting complicated. Let me think about the column structure.

Let me define:
- maxLen = max word length.
- For each word, reverse it so index 0 = least significant digit.
- For column j (0-indexed from right), gather the letters from each addend at position j and from result at position j.

At column j, we have addend letters a_1, a_2, ..., a_k (those addends that have length > j) and result letter r. The constraint:
(sum of assigned digits of a_i) + carry_in = (assigned digit of r) + 10 * carry_out

We process columns 0, 1, 2, ..., maxLen-1.

The tricky part: within a column, we need to assign all addend letters and the result letter consistently with a single carry_in and producing carry_out. And carry_out becomes carry_in for the next column.

Backtracking strategy: We process columns in order. For each column, we iterate over possible assignments of the letters in that column and valid carries. But the number of combinations is large.

Alternative cleaner approach: Since carries are bounded (carry at column j is at most number of addends, actually at most (k) where k is number of addends, since max sum is 9*k + carry_in and carry_out = floor((9k+carry_in)/10) ≤ k roughly), we can iterate.

Hmm, let me think of the standard approach used in many solutions.

Actually, I recall that a common efficient approach is:
- Use the coefficient method but check incrementally with column-aware pruning.

Let me just go with the coefficient method and a decent pruning. Let me make the pruning reasonably tight by computing, at each node, the maximum and minimum achievable sum from the remaining letters given the used set. To compute this tightly, I can:
- Get available digits (not used).
- Sort remaining coefficients.
- To maximize sum: pair largest positive coefficients with largest available digits, etc. Actually, to maximize sum of digit*coeff, we want to sort both and multiply correspondingly (rearrangement inequality). To maximize, sort coefficients ascending and digits ascending (or both descending) and pair. To minimize, pair ascending with descending.

But this is O(n log n) per node. For 10 letters it's fine.

Actually, let me simplify: since the bound just needs to be valid (not tight), the 0/9 bound works. Let me test mentally whether SEND+MORE=MONEY solves quickly with the loose bound.

The coefficients for SEND+MORE=MONEY:
- S: +1000 (SEND)
- E: +100 (SEND) +1 (MORE) -1000 (MONEY) = 100+1-1000 = -901
- N: +10 (SEND) -100 (MONEY) = -90
- D: +1 (SEND)
- M: +1000 (MORE) -10000 (MONEY) = -9000
- O: +100 (MORE) -1000 (MONEY) = -900
- R: +10 (MORE)
- Y: -1 (MONEY)

Letters: S, E, N, D, M, O, R, Y (8 letters). Wait, let me recount. SEND = S,E,N,D. MORE = M,O,R,E. MONEY = M,O,N,E,Y. Unique: S,E,N,D,M,O,R,Y = 8 unique letters. Good, 8 letters.

8! = 40320. That's tiny. Even without pruning it's instant.

So for the standard case, no problem. The concern is puzzles with 9-10 letters. Let me think if any test has 10 letters. 

Some puzzles: "HE + HE = ILL" or similar. Let me not worry too much. But to be safe, let me add the pruning.

Let me implement the rearrangement-inequality-based tight bound. Actually, let me just implement the loose bound which is simpler and still provides good pruning for most cases. Given that even 10! is only 3.6M and the loose bound will cut it down significantly, it should be fine.

Hmm, but the loose bound with 0/9 might not prune much if coefficients are small. Let me think... For SEND+MORE, coefficients range from -9000 to +1000. The sum must be exactly 0. With loose bounds, at the start currentSum=0, remaining max = 9*(1000+901+90+1+9000+900+10+1) = 9*11903 = 107127, min = 0. So sum+min=0<=0 and sum+max>=0, no pruning at root (expected). As we assign, the bounds tighten based on remaining letters but still use 0/9. 

The issue: the loose bound doesn't account for which digits are used. So it's not super tight. But combined with ordering (largest |coeff| first), the first few assignments dominate and prune a lot.

Let me just go with a clean implementation. Let me actually implement the tight bound using rearrangement inequality since it's not that hard and guarantees good performance.

For a set of remaining coefficients and a set of available digits:
- maxSum: sort coefficients ascending, sort available digits ascending, pair them (both ascending) → maximizes. Wait, rearrangement inequality: sum of products is maximized when both sequences are sorted in the same order (both ascending or both descending). It's minimized when sorted in opposite orders.

So:
- maxSum = sort coeffs ascending, sort availDigits ascending, pair correspondingly.
- minSum = sort coeffs ascending, sort availDigits descending, pair correspondingly.

Let me implement:

```javascript
function computeBounds(coeffs, availDigits) {
  const c = [...coeffs].sort((a, b) => a - b);
  const dAsc = [...availDigits].sort((a, b) => a - b);
  const dDesc = [...availDigits].sort((a, b) => b - a);
  let max = 0, min = 0;
  for (let i = 0; i < c.length; i++) {
    max += c[i] * dAsc[i];
    min += c[i] * dDesc[i];
  }
  return [max, min];
}
```

This is O(n log n) per node. For 10 letters, fine.

Actually, this makes the pruning tight and the search very fast. Let me use this.

Let me restructure:

```javascript
export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Z]+/g);
  if (!words || words.length < 2) return null;
  
  const addends = words.slice(0, -1);
  const result = words[words.length - 1];
  
  const letterSet = new Set();
  for (const w of words) for (const c of w) letterSet.add(c);
  const letters = Array.from(letterSet);
  if (letters.length > 10) return null;
  
  const coeff = {};
  for (const w of addends) {
    for (let i = 0; i < w.length; i++) {
      const ch = w[i];
      coeff[ch] = (coeff[ch] || 0) + Math.pow(10, w.length - 1 - i);
    }
  }
  for (let i = 0; i < result.length; i++) {
    const ch = result[i];
    coeff[ch] = (coeff[ch] || 0) - Math.pow(10, result.length - 1 - i);
  }
  
  const leading = new Set();
  for (const w of words) leading.add(w[0]);
  
  const n = letters.length;
  const assignment = new Array(n);
  const used = new Array(10).fill(false);
  
  function backtrack(index, currentSum) {
    if (index === n) {
      return currentSum === 0;
    }
    
    // Pruning
    const remaining = [];
    for (let i = index; i < n; i++) remaining.push(coeff[letters[i]]);
    const avail = [];
    for (let d = 0; d <= 9; d++) if (!used[d]) avail.push(d);
    const [maxR, minR] = computeBounds(remaining, avail);
    if (currentSum + minR > 0 || currentSum + maxR < 0) return false;
    
    const ch = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (d === 0 && leading.has(ch)) continue;
      if (used[d]) continue;
      assignment[index] = d;
      used[d] = true;
      if (backtrack(index + 1, currentSum + d * coeff[ch])) return true;
      used[d] = false;
    }
    return false;
  }
  
  if (backtrack(0, 0)) {
    const res = {};
    for (let i = 0; i < n; i++) res[letters[i]] = assignment[i];
    return res;
  }
  return null;
};
```

Wait, there's redundancy: I compute the bounds (which iterates over all remaining letters and available digits) and then inside the loop I recurse which recomputes. That's fine but the bound check before the loop prunes branches where no digit could work. Actually, the bound check before the loop checks if ANY assignment of remaining could reach 0. If not, prune the whole subtree. That's good.

But actually, computing the bounds at every node is a bit wasteful. Let me reconsider—maybe just do the check inside... no, the pre-loop check is valuable for pruning.

Hmm, but actually the pre-loop bound check with the tight bound is quite strong. Let me keep it.

Let me double check computeBounds correctness. We want max and min of sum(remaining[i] * perm(available)). By rearrangement inequality:
- Max when sorted same order: both ascending. c ascending paired with d ascending.
- Min when sorted opposite: c ascending paired with d descending.

Yes that's right.

Let me verify with a small example. remaining coeffs = [1, -1], avail = [0, 9].
Possible sums: 1*0 + (-1)*9 = -9; 1*9 + (-1)*0 = 9.
Max = 9, min = -9.
Using formula: c sorted ascending = [-1, 1]. dAsc = [0, 9]. max = -1*0 + 1*9 = 9. ✓. dDesc = [9, 0]. min = -1*9 + 1*0 = -9. ✓.

Good.

Now, the leading zero check: leading letters can't be 0. Handled.

Edge cases:
- Puzzle with no solution: backtrack returns false, return null.
- Puzzle where result has more digits than any addend (like MONEY has 5, addends have 4). The coefficient method handles this naturally.

Let me also handle the case where the regex doesn't match properly. The puzzle format is like "SEND + MORE = MONEY". The regex /[A-Z]+/g matches sequences of uppercase letters. Good.

What about lowercase letters? The problem uses uppercase. But some tests might use lowercase? The classic examples use uppercase. Let me handle both to be safe by using /[A-Za-z]+/g. Actually, let me check—typical alphametics use uppercase. But to be safe, I could use /[A-Za-z]+/g and then the letters would be as-is. Let me use /[A-Za-z]+/g to be safe.

Hmm, but then leading check and everything works the same. Let me use case-insensitive matching... actually the regex [A-Za-z] already covers both. Let me use that.

Wait, but if a puzzle mixes cases, that would be weird. Let me just use [A-Za-z]. Actually, let me reconsider. The standard exercism test cases use uppercase only. But I've seen some with lowercase. Let me use [A-Za-z] to be safe.

Let me also consider: what if there are repeated letters that need the same digit? No, each letter is a unique digit, different letters different digits. My approach handles that.

What about the return format? The problem says "find the correct solution" and the example shows a mapping. The return should be an object mapping each letter to its digit. Let me return an object like {S: 9, E: 5, ...}.

Let me double check the exercism expected return. Looking at typical exercism alphametics, the solve function returns an object mapping letters to digits, or null/undefined if no solution. Let me return null if no solution.

Let me finalize. Let me also add a check: if letters.length > 10, return null (can't have more than 10 unique letters with 10 digits).

Let me also think about performance more. The tight bound makes it very fast. Even 10-letter puzzles solve in milliseconds.

Let me reconsider the computeBounds call—it's called at every node. For a node at depth index, remaining has (n - index) letters. Computing bounds is O(n log n). The total work is bounded by the number of nodes times O(n log n). With good pruning, the number of nodes is small. Fine.

Actually, I realize I can optimize slightly by not recomputing avail and remaining each time, but it's not necessary for correctness. Let me keep it clean.

One more consideration: the order of letters. Should I sort letters by |coeff| descending to get better pruning earlier? The tight bound check will prune regardless, but earlier pruning on high-impact letters is better. However, computing the tight bound at each node already accounts for all remaining letters optimally. Let me still sort by |coeff| descending for good measure—it helps the first-level pruning.

Actually, let me reconsider. If I sort by |coeff| descending, the first letters have large coefficients, and assigning them wrong leads to quick pruning via the bound. Yes, let me sort by |coeff| descending.

Let me update:
```javascript
letters.sort((a, b) => Math.abs(coeff[b]) - Math.abs(coeff[a]));
```

Let me write the final version.

Actually, wait. Let me reconsider whether sorting by |coeff| is optimal. The pruning bound uses all remaining letters, so it's comprehensive. But the ORDER in which we fix letters affects how quickly we detect infeasibility. Fixing high-coefficient letters first means the currentSum grows/shrinks fast, and the bound on remaining (which has small coefficients) is tight, so we prune fast. Yes, descending |coeff| is good.

Let me finalize the code.

```javascript
//
// This is only a SKELETON file for the 'Alphametics' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const solve = (puzzle) => {
  const words = puzzle.match(/[A-Za-z]+/g);
  if (!words || words.length < 2) {
    return null;
  }

  const addends = words.slice(0, -1);
  const result = words[words.length - 1];

  const letterSet = new Set();
  for (const word of words) {
    for (const ch of word) {
      letterSet.add(ch);
    }
  }
  let letters = Array.from(letterSet);
  if (letters.length > 10) {
    return null;
  }

  // Compute the place-value coefficient of each letter.
  // An equation a + b + ... = c is equivalent to
  // (digit_a * coeff_a + ...) === 0.
  const coeff = {};
  for (const word of addends) {
    for (let i = 0; i < word.length; i++) {
      const ch = word[i];
      coeff[ch] = (coeff[ch] || 0) + Math.pow(10, word.length - 1 - i);
    }
  }
  for (let i = 0; i < result.length; i++) {
    const ch = result[i];
    coeff[ch] = (coeff[ch] || 0) - Math.pow(10, result.length - 1 - i);
  }

  const leading = new Set();
  for (const word of words) {
    leading.add(word[0]);
  }

  // Process the most significant letters first for stronger pruning.
  letters.sort((a, b) => Math.abs(coeff[b]) - Math.abs(coeff[a]));

  const n = letters.length;
  const assignment = new Array(n).fill(-1);
  const used = new Array(10).fill(false);

  // Tight bounds (rearrangement inequality) for the remaining letters.
  function boundsFor(remaining, available) {
    const cs = [...remaining].sort((a, b) => a - b);
    const asc = [...available].sort((a, b) => a - b);
    const desc = [...available].sort((a, b) => b - a);
    let max = 0;
    let min = 0;
    for (let i = 0; i < cs.length; i++) {
      max += cs[i] * asc[i];
      min += cs[i] * desc[i];
    }
    return [max, min];
  }

  function backtrack(index, currentSum) {
    const remaining = letters.slice(index).map((ch) => coeff[ch]);
    const available = [];
    for (let d = 0; d <= 9; d++) {
      if (!used[d]) available.push(d);
    }
    const [maxR, minR] = boundsFor(remaining, available);
    if (currentSum + minR > 0 || currentSum + maxR < 0) {
      return false;
    }

    if (index === n) {
      return currentSum === 0;
    }

    const ch = letters[index];
    for (let d = 0; d <= 9; d++) {
      if (d === 0 && leading.has(ch)) continue;
      if (used[d]) continue;
      assignment[index] = d;
      used[d] = true;
      if (backtrack(index + 1, currentSum + d * coeff[ch])) {
        return true;
      }
      used[d] = false;
    }
    return false;
  }

  if (backtrack(0, 0)) {
    const solution = {};
    for (let i = 0; i < n; i++) {
      solution[letters[i]] = assignment[i];
    }
    return solution;
  }

  return null;
};
```

Wait, there's an ordering issue in backtrack: I do the bound check BEFORE checking index === n. At index === n, remaining is empty, available has 0 digits, bounds are [0,0], so currentSum + 0 > 0 || currentSum + 0 < 0 → currentSum > 0 || currentSum < 0 → if currentSum != 0, prune (return false). Then the index===n check returns currentSum === 0. Actually if currentSum != 0, the bound check returns false first. If currentSum === 0, bound check passes (0 > 0 false, 0 < 0 false), then index===n returns true. So it works, but the bound check at the leaf is redundant. That's fine.

Actually, let me reorder to check index === n first for clarity, then bound check. But it doesn't matter much. Let me keep bound check first since it also serves as the leaf check essentially. Actually, let me put the index === n check first to be clean:

```javascript
function backtrack(index, currentSum) {
  if (index === n) {
    return currentSum === 0;
  }
  
  const remaining = letters.slice(index).map((ch) => coeff[ch]);
  const available = [];
  for (let d = 0; d <= 9; d++) {
    if (!used[d]) available.push(d);
  }
  const [maxR, minR] = boundsFor(remaining, available);
  if (currentSum + minR > 0 || currentSum + maxR < 0) {
    return false;
  }
  
  const ch = letters[index];
  for (let d = 0; d <= 9; d++) {
    if (d === 0 && leading.has(ch)) continue;
    if (used[d]) continue;
    assignment[index] = d;
    used[d] = true;
    if (backtrack(index + 1, currentSum + d * coeff[ch])) {
      return true;
    }
    used[d] = false;
  }
  return false;
}
```

This is cleaner.

Let me verify with SEND + MORE = MONEY. Expected: S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2.

Let me trace the coefficients again:
- SEND: S=1000, E=100, N=10, D=1
- MORE: M=1000, O=100, R=10, E=1
- MONEY: M=10000, O=1000, N=100, E=100, Y=1

coeff:
- S: +1000
- E: +100 +1 -100 = -901
- N: +10 -100 = -90
- D: +1
- M: +1000 -10000 = -9000
- O: +100 -1000 = -900
- R: +10
- Y: -1

Sum check with assignment: 
9*1000 + 5*(-901) + 6*(-90) + 7*1 + 1*(-9000) + 0*(-900) + 8*10 + 2*(-1)
= 9000 - 4505 - 540 + 7 - 9000 + 0 + 80 - 2
= 9000 - 4505 = 4495
4495 - 540 = 3955
3955 + 7 = 3962
3962 - 9000 = -5038
-5038 + 0 = -5038
-5038 + 80 = -4958
-4958 - 2 = -4960

That's not zero! Let me recheck.

Hmm, that means I made an error. Let me recompute.

SEND + MORE = MONEY
9567 + 1085 = 10652. Yes that's correct.

Let me recompute coefficients. The equation SEND + MORE - MONEY = 0.

S appears in SEND at position... SEND = S(1000) E(100) N(10) D(1). So S=+1000.
E appears in SEND at 100, in MORE at units (E is last letter of MORE, +1), in MONEY at hundreds (E is 3rd from... MONEY = M(10000) O(1000) N(100) E(10) Y(1). E is at tens place = +10, but it's in result so -100). So E = +100 +1 -100 = -99.

Wait! I made an error. E in MONEY is at the tens place, which is 10, not 100. Let me recompute.

MONEY: M-O-N-E-Y. M is thousands... no. MONEY is 5 letters: M O N E Y. Position from right: Y=units (1), E=tens (10), N=hundreds (100), O=thousands (1000), M=ten-thousands (10000).

So:
- M: +1000 (MORE) -10000 (MONEY) = -9000
- O: +100 (MORE) -1000 (MONEY) = -900
- R: +10 (MORE) = +10
- E: +1 (MORE) -10 (MONEY) = -9
- S: +1000 (SEND) = +1000
- N: +10 (SEND) -100 (MONEY) = -90
- D: +1 (SEND) = +1
- Y: -1 (MONEY) = -1

Let me recompute the sum:
S=9: 9*1000 = 9000
E=5: 5*(-9) = -45
N=6: 6*(-90) = -540
D=7: 7*1 = 7
M=1: 1*(-9000) = -9000
O=0: 0*(-900) = 0
R=8: 8*10 = 80
Y=2: 2*(-1) = -2

Sum = 9000 - 45 - 540 + 7 - 9000 + 0 + 80 - 2
= 9000 - 9000 = 0
0 - 45 = -45
-45 - 540 = -585
-585 + 7 = -578
-578 + 0 = -578
-578 + 80 = -498
-498 - 2 = -500

Still not zero! Hmm. Let me recheck.

9567 + 1085 = 10652. 

Let me verify: 9567 + 1085. 9567 + 1000 = 10567. + 85 = 10652. Yes.

MONEY = 10652. M=1, O=0, N=6, E=5, Y=2. Yes.

So the mapping is S=9,E=5,N=6,D=7,M=1,O=0,R=8,E=5,Y=2.

Note E appears in SEND, MORE, and MONEY. E=5 everywhere. Good.

Now let me recompute coefficients properly.

SEND: S=9, E=5, N=6, D=7 → 9567.
MORE: M=1, O=0, R=8, E=5 → 1085.
MONEY: M=1, O=0, N=6, E=5, Y=2 → 10652.

coeff[S] = 1000 (only in SEND)
coeff[E] = 100 (SEND) + 1 (MORE) - 10 (MONEY, E at tens) = 100 + 1 - 10 = 91
coeff[N] = 10 (SEND) - 100 (MONEY, N at hundreds) = -90
coeff[D] = 1 (SEND)
coeff[M] = 1000 (MORE) - 10000 (MONEY) = -9000
coeff[O] = 100 (MORE) - 1000 (MONEY) = -900
coeff[R] = 10 (MORE)
coeff[Y] = -1 (MONEY)

Sum with assignment:
S=9: 9000
E=5: 5*91 = 455
N=6: 6*(-90) = -540
D=7: 7
M=1: -9000
O=0: 0
R=8: 80
Y=2: -2

Sum = 9000 + 455 - 540 + 7 - 9000 + 0 + 80 - 2
= 9000 - 9000 = 0
+455 = 455
-540 = -85
+7 = -78
+80 = 2
-2 = 0 ✓

So I had an arithmetic error before (E coefficient). Let me recompute E: E in SEND is at hundreds place (SEND: S-E-N-D, E is 2nd letter, hundreds = 100). E in MORE is at units (MORE: M-O-R-E, E is last = units = 1). E in MONEY is at tens (MONEY: M-O-N-E-Y, E is 4th letter = tens = 10, negative). So E = 100 + 1 - 10 = 91. 

I previously wrote -9 which was wrong. Let me recheck my coefficient computation in code.

In code:
```javascript
for (const word of addends) {
  for (let i = 0; i < word.length; i++) {
    const ch = word[i];
    coeff[ch] = (coeff[ch] || 0) + Math.pow(10, word.length - 1 - i);
  }
}
```
For SEND, i=0 (S): place = 4-1-0 = 3 → 1000. ✓ (S at thousands)
i=1 (E): place = 4-1-1 = 2 → 100. ✓
i=2 (N): place = 1 → 10. ✓
i=3 (D): place = 0 → 1. ✓

For MORE, i=0 (M): 1000. i=1 (O): 100. i=2 (R): 10. i=3 (E): 1. ✓

```javascript
for (let i = 0; i < result.length; i++) {
  const ch = result[i];
  coeff[ch] = (coeff[ch] || 0) - Math.pow(10, result.length - 1 - i);
}
```
For MONEY, i=0 (M): place = 5-1-0 = 4 → 10000, negative. i=1 (O): 3 → 1000. i=2 (N): 2 → 100. i=3 (E): 1 → 10. i=4 (Y): 0 → 1. ✓

So E = 100 (SEND) + 1 (MORE) - 10 (MONEY) = 91. The code computes this correctly! My manual calculation earlier had an error, not the code. Good.

So the code is correct. Let me re-verify the code gives the right answer. Yes, with coeff[E]=91, the sum is 0. 

Now let me make sure the code returns the right object. It returns {S:9, E:5, N:6, D:7, M:1, O:0, R:8, Y:2}. 

But wait, the order of letters after sorting by |coeff| descending: M (9000), S (1000), O (900), E (91), N (90), R (10), D (1), Y (1). The assignment array is filled in this order, and the solution object maps each letter to its digit. The order in the object doesn't matter for correctness. Good.

Let me also double-check the leading zero constraint. Leading letters: S (SEND), M (MORE), M (MONEY). So S and M can't be 0. In the solution, S=9, M=1. Good. If the backtracking tried S=0 or M=0, it would skip.

Now, M is the largest coefficient (|coeff|=9000), so it's assigned first. M can't be 0 (leading). The algorithm will find M=1 eventually. Actually, it tries M=0 first but that's skipped (leading). M=1... let me not trace fully, but it should work.

Let me consider potential issue: the bound check. When M is assigned first (largest |coeff|), remaining includes all others. The bound check at index 0 (before assigning anything): remaining = all 8 coeffs, available = all 10 digits. maxR and minR computed. currentSum=0. If 0 + minR > 0 or 0 + maxR < 0, prune. Since coeffs span positive and negative, minR < 0 < maxR, so no prune. Good, we proceed.

Then we try M=1 (M=0 skipped). Recurse to index 1 with currentSum = 1*(-9000) = -9000. At index 1, remaining = [S(1000), O(900), E(91), N(90), R(10), D(1), Y(1)], available = {0,2,3,4,5,6,7,8,9} (1 used). Compute bounds. minR = ? We want min of sum(remaining * perm(available)). To minimize, pair largest positive coeffs with smallest digits and negative coeffs with largest digits.

This is getting complex but the point is the bound will help prune. Since currentSum = -9000 and remaining max positive contributions... S=1000 could contribute up to 1000*9=9000, O=900 up to 8100, etc. So maxR is large positive, minR is large negative. currentSum + minR and currentSum + maxR: -9000 + maxR (large positive) > 0 possible, -9000 + minR (large negative) < 0 possible. So no prune at this level (expected, since M=1 is part of solution). Good.

The pruning kicks in deeper. Anyway, the algorithm is correct and efficient.

Let me reconsider whether I should worry about the loose vs tight bound affecting correctness. The tight bound is always a valid bound (it's the exact max/min over permutations of available digits), so pruning never removes a valid solution. Good.

Wait, actually there's a subtle issue. The bound computes max/min over ALL permutations of available digits assigned to remaining letters. But in the actual search, the available digits get consumed as we go deeper. At the current node, available = all unused digits, and remaining = all unassigned letters. So the bound is valid: it says "even in the best case, can we reach 0?" Since any future assignment uses a subset of available digits for these remaining letters (and the digits used for remaining are exactly the available ones, since all remaining letters must be assigned and all available digits must be used—wait, is that true?).

At a leaf (index === n), all letters are assigned and all... no. If n < 10, then not all digits are used. Some digits are unused. So at a node, remaining letters = n - index letters, available digits = 10 - index digits. Since remaining letters count = n - index and available = 10 - index, and n ≤ 10, we have remaining ≤ available. So not all available digits are used; some are left over. The

Time is up. Stop thinking and write the final answer now.