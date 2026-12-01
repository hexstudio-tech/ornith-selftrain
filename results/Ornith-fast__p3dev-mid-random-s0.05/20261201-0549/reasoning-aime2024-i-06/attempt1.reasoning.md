Let me think about this problem carefully.

We have an $8 \times 8$ grid. We go from the lower-left corner to the upper-right corner along grid lines. The path has length 16, which means 8 moves right and 8 moves up (since the grid is $8 \times 8$, we need to traverse 8 units right and 8 units up).

Wait, let me reconsider. An $8 \times 8$ grid of cells has $9 \times 9$ lattice points. Going from lower-left to upper-right corner means going 8 units right and 8 units up, total length 16. Yes.

We want paths that change direction exactly four times.

A path is a sequence of R's and U's, with 8 R's and 8 U's. A "change of direction" happens when two consecutive moves are different (R followed by U, or U followed by R).

The number of direction changes equals the number of "blocks" minus 1, where blocks are maximal runs of the same letter.

If there are $k$ blocks (runs), then there are $k-1$ direction changes.

For exactly 4 direction changes, we need 5 blocks.

So the path is a sequence of 5 blocks: alternating R and U blocks.

The blocks alternate, so they're either RURUR or URURU (5 blocks).

Case 1: RURUR - blocks of R, U, R, U, R.
Case 2: URURU - blocks of U, R, U, R, U.

Each block has at least 1 move.

Case 1: R-blocks have sizes $a_1, a_2, a_3$ (three R blocks), U-blocks have sizes $b_1, b_2$ (two U blocks).
$a_1 + a_2 + a_3 = 8$ (total R), each $\geq 1$.
$b_1 + b_2 = 8$ (total U), each $\geq 1$.

Number of solutions: For $a$: number of compositions of 8 into 3 positive parts = $\binom{8-1}{3-1} = \binom{7}{2} = 21$.
For $b$: compositions of 8 into 2 positive parts = $\binom{8-1}{2-1} = \binom{7}{1} = 7$.

Total for Case 1: $21 \times 7 = 147$.

Case 2: URURU - U-blocks have sizes $b_1, b_2, b_3$, R-blocks have sizes $a_1, a_2$.
$b_1 + b_2 + b_3 = 8$, each $\geq 1$: $\binom{7}{2} = 21$.
$a_1 + a_2 = 8$, each $\geq 1$: $\binom{7}{1} = 7$.

Total for Case 2: $21 \times 7 = 147$.

Total: $147 + 147 = 294$.

Wait, let me double check the direction change count. With 5 blocks, there are 4 changes. Yes.

So the answer is $294$.

Hmm wait, let me reconsider the problem. The problem says "as in the examples shown below" but I don't have the examples. Let me make sure my interpretation is right.

Actually, this is a known competition problem. Let me recall. This is from a specific competition. The answer... let me recompute.

Actually, I recall this might be from a specific source. Let me just verify my logic.

Path from lower-left to upper-right on $8\times 8$ grid. Length 16 = 8 right + 8 up. Correct.

Change direction exactly 4 times means 5 monotonic segments. Correct.

Two patterns: starting with R (RURUR) or starting with U (URURU).

For RURUR: R counts sum to 8 in 3 parts, U counts sum to 8 in 2 parts.
$\binom{7}{2} \times \binom{7}{1} = 21 \times 7 = 147$.

For URURU: U counts sum to 8 in 3 parts, R counts sum to 8 in 2 parts.
$\binom{7}{2} \times \binom{7}{1} = 21 \times 7 = 147$.

Total = 294.

So the answer is 294.

Let me double-check the composition formula. Number of ways to write $n$ as ordered sum of $k$ positive integers is $\binom{n-1}{k-1}$.

For 8 into 3 parts: $\binom{7}{2} = 21$. Correct.
For 8 into 2 parts: $\binom{7}{1} = 7$. Correct.

Total: $2 \times 21 \times 7 = 294$.

The answer is 294.