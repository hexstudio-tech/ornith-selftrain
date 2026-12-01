We need to find the number of 8-digit integers using digits 1-8 exactly once that are divisible by 22.

Divisibility by 22 means divisible by both 2 and 11.

Divisibility by 2: last digit must be even (2, 4, 6, 8).

Divisibility by 11: The alternating sum of digits must be divisible by 11.

Let the digits be $d_1 d_2 d_3 d_4 d_5 d_6 d_7 d_8$.

Alternating sum: $d_1 - d_2 + d_3 - d_4 + d_5 - d_6 + d_7 - d_8$.

This must be divisible by 11.

Let $O = d_1 + d_3 + d_5 + d_7$ (odd positions) and $E = d_2 + d_4 + d_6 + d_8$ (even positions).

Then $O - E$ must be divisible by 11.

We know $O + E = 1 + 2 + ... + 8 = 36$.

So $O - E \equiv 0 \pmod{11}$ and $O + E = 36$.

$2O = 36 + (O - E)$. Since $O - E$ divisible by 11, let $O - E = 11k$.

$O = (36 + 11k)/2$. For $O$ integer, $36 + 11k$ must be even, so $11k$ even, so $k$ even.

Possible values of $O$: The range of $O$ (sum of 4 distinct digits from 1-8). Min sum = 1+2+3+4 = 10. Max sum = 5+6+7+8 = 26.

So $10 \le O \le 26$.

$O = (36 + 11k)/2$.

$k = 0$: $O = 18$. $O - E = 0$.
$k = 2$: $O = (36 + 22)/2 = 29$. Too big (>26).
$k = -2$: $O = (36 - 22)/2 = 7$. Too small (<10).

So only $O = 18$, $O - E = 0$, meaning $O = E = 18$.

So we need the odd-position digits to sum to 18 and even-position digits to sum to 18.

Also, the last digit $d_8$ must be even.

Let me think. We need to partition {1,...,8} into two sets $A$ (odd positions, positions 1,3,5,7) and $B$ (even positions, positions 2,4,6,8), each summing to 18.

Then within each set, arrange in the positions. The number of arrangements is (arrangements of $A$ in odd positions) × (arrangements of $B$ in even positions), but with the constraint that $d_8$ (last position, which is in even positions, set $B$) is even.

First, let's find all ways to split {1,...,8} into two sets of 4 each summing to 18.

Total sum 36, each half 18.

Let me enumerate 4-element subsets of {1,...,8} summing to 18.

Subsets of size 4 from {1,2,3,4,5,6,7,8} summing to 18:

Let me list systematically. The complement also sums to 18, so they come in pairs.

Let me find all 4-subsets summing to 18.

We need $a<b<c<d$, $a+b+c+d = 18$.

Start with smallest $a=1$:
- $a=1$: need $b+c+d = 17$ with $1<b<c<d\le 8$.
  - $b=2$: $c+d=15$, $2<c<d\le8$. Pairs: (3,12)no, (4,11)no, (5,10)no, (6,9)no, (7,8)yes. So (1,2,7,8).
  - $b=3$: $c+d=14$, $3<c<d\le8$: (4,10)no,(5,9)no,(6,8)yes,(7,7)no. So (1,3,6,8).
  - $b=4$: $c+d=13$, $4<c<d\le8$: (5,8)yes,(6,7)yes. So (1,4,5,8),(1,4,6,7).
  - $b=5$: $c+d=12$, $5<c<d\le8$: (6,6)no... (5,7)? no c>5. (6,6) no. Actually c>5: (6,6) no. Hmm $c+d=12$ with $c>5$: c=6,d=6 no. So none. Wait what about c=5? no c>b=5. So none.

Wait let me redo $b=5$: need $c+d=12$, $c>5$. c=6→d=6 invalid. So none.

Hmm, but wait, we might miss. Let me continue.

- $a=2$: need $b+c+d=16$, $2<b<c<d\le8$.
  - $b=3$: $c+d=13$, $3<c<d\le8$: (4,9)no,(5,8)yes,(6,7)yes. So (2,3,5,8),(2,3,6,7).
  - $b=4$: $c+d=12$, $4<c<d\le8$: (5,7)yes,(6,6)no. So (2,4,5,7). Also (4,... ) hmm c=5,d=7. What about (c,d)=(5,7). Also need c>4. (5,7) yes. (6,6) no. So just (2,4,5,7). Wait also (c,d) could be... c=4? no. OK.
  
  Wait, I should double check: $c+d=12$ with $4<c<d$. c=5,d=7 ✓. c=6,d=6 ✗. So (2,4,5,7).
  - $b=5$: $c+d=11$, $5<c<d\le8$: c=6,d=5? no. c+d=11, c>5: c=6,d=5 invalid. Hmm c=5? no. Actually c>5 means c≥6, then d=11-6=5 <c. No. So none. Wait, c=6,d=5 no. So none.

  Hmm wait, that doesn't seem right. Let me recompute. $a=2,b=5$: $c+d=11$, need $c>5$, $d>c$. c=6→d=5 (invalid since d>c needed and d>8? no). Actually d=11-6=5 < 6. Invalid. So none.

- $a=3$: need $b+c+d=15$, $3<b<c<d\le8$.
  - $b=4$: $c+d=11$, $4<c<d\le8$: (5,6)yes. So (3,4,5,6). Also (c,d): c=5,d=6. c=6,d=5 no. So (3,4,5,6).
  - $b=5$: $c+d=10$, $5<c<d\le8$: c=6,d=4 no. Hmm c>5: c=6,d=4 invalid. So none. Wait c+d=10, c>5, c=6→d=4 <c. No.

  Hmm, so (3,4,5,6).

  Wait, let me also check b=4 more: c+d=11, c>4. c=5,d=6 ✓. c=6,d=5 ✗. So (3,4,5,6).

- $a=4$: need $b+c+d=14$, $4<b<c<d\le8$.
  - $b=5$: $c+d=9$, $5<c<d\le8$: none since c>5 means c≥6, d=9-6=3<6. No.

So the complete list of 4-subsets summing to 18:
1. (1,2,7,8)
2. (1,3,6,8)
3. (1,4,5,8)
4. (1,4,6,7)
5. (2,3,5,8)
6. (2,3,6,7)
7. (2,4,5,7)
8. (3,4,5,6)

Let me verify each sums to 18:
1. 1+2+7+8=18 ✓
2. 1+3+6+8=18 ✓
3. 1+4+5+8=18 ✓
4. 1+4+6+7=18 ✓
5. 2+3+5+8=18 ✓
6. 2+3+6+7=18 ✓
7. 2+4+5+7=18 ✓
8. 3+4+5+6=18 ✓

Good, 8 subsets. Each pairs with its complement (also summing to 18):
1. (1,2,7,8) ↔ complement (3,4,5,6) = #8
2. (1,3,6,8) ↔ complement (2,4,5,7) = #7
3. (1,4,5,8) ↔ complement (2,3,6,7) = #6
4. (1,4,6,7) ↔ complement (2,3,5,8) = #5

So there are 4 complementary pairs. Each pair gives a partition of {1..8} into two 18-sum sets.

Now, for each partition {A, B}, we assign one set to odd positions and the other to even positions. But we need the last digit $d_8$ (an even position) to be even.

Actually, let's think carefully. We have 8 subsets. For each subset $A$ assigned to odd positions and its complement $B$ assigned to even positions, we count arrangements where $d_8 \in B$ is even.

Actually, since we consider all partitions, let me just count directly.

For a given partition into set $A$ (odd positions) and set $B$ (even positions):
- Number of ways to arrange $A$ in positions 1,3,5,7: $4! = 24$.
- Number of ways to arrange $B$ in positions 2,4,6,8 with $d_8$ even: We need to count arrangements of $B$ where the last position is an even number.

Let me count for each subset $B$ (the even-position set) the number of arrangements with $d_8$ even.

If $B$ has $m$ even numbers, then number of valid arrangements = $m \times 3! = 6m$ (choose even number for $d_8$, arrange remaining 3 in positions 2,4,6).

Wait, but we also need $A$ (odd positions) to be arranged freely: $4! = 24$.

So for each ordered assignment (A to odd, B to even), the count is $24 \times 6 \times (\text{number of even digits in } B)$.

Hmm wait, let me reconsider. Actually, let me just iterate over all 8 subsets as the "even-position set" $B$ (with complement $A$ as odd-position set). For each, compute $24 \times 6 \times (\text{even count in } B)$.

But careful: each partition is counted twice (once with A as B-set, once with B as B-set), which is fine because they correspond to different assignments.

Actually, let me reconsider. The total count $N$ = sum over all ways to partition into (odd-set, even-set) of [arrangements with $d_8$ even].

Let me define: choose which 4-subset goes to even positions (call it $B$), the rest goes to odd positions. For each such choice, count arrangements.

Number of 4-subsets summing to 18: 8. For each, $B$ is the even-position set.

For subset $B$, arrangements = (arrange complement in odd positions) × (arrange $B$ in even positions with last even).

= $24 \times (\text{number of ways to arrange } B \text{ with } d_8 \text{ even})$.

Number of ways to arrange $B$ with $d_8$ even = (number of even elements in $B$) × 3!.

So total for this $B$: $24 \times 6 \times e(B) = 144 \, e(B)$, where $e(B)$ = number of even digits in $B$.

Now let me compute $e(B)$ for each of the 8 subsets:

1. (1,2,7,8): evens are 2,8 → e=2
2. (1,3,6,8): evens are 6,8 → e=2
3. (1,4,5,8): evens are 4,8 → e=2
4. (1,4,6,7): evens are 4,6 → e=2
5. (2,3,5,8): evens are 2,8 → e=2
6. (2,3,6,7): evens are 2,6 → e=2
7. (2,4,5,7): evens are 2,4 → e=2
8. (3,4,5,6): evens are 4,6 → e=2

Interesting, each has exactly 2 even digits. That makes sense: total evens are 2,4,6,8 (4 evens). Each partition splits 8 numbers into two sets of 4. Hmm, but why would each have exactly 2 evens?

Actually it's not automatic. Let me check: the evens {2,4,6,8} sum to 20. The odds {1,3,5,7} sum to 16. For a subset to sum to 18...

Hmm, let me verify. Take subset (1,2,7,8): sum 18, has evens 2,8 (2 evens), odds 1,7 (2 odds).

Actually let me just check all are balanced. From the list, each subset has exactly 2 evens and 2 odds. Let me double check #4 (1,4,6,7): odds 1,7; evens 4,6. Yes 2 and 2.

Hmm, is it always 2 and 2? Let's see. If a 4-subset has $j$ evens and $4-j$ odds summing to 18. The evens available {2,4,6,8}, odds {1,3,5,7}.

If $j=4$: max even sum = 2+4+6+8=20 ≠ 18. Actually could be 2+4+6+8=20, or other combos but all 4 evens is only one subset summing to 20. Not 18. So $j \ne 4$.

If $j=0$: all odds sum to 16 ≠ 18. Not possible.

$j=3$: 3 evens + 1 odd. Even triples: {2,4,6}=12, {2,4,8}=14, {2,6,8}=16, {4,6,8}=18. Add one odd to get 18:
- {2,4,6}=12, need odd=6, but 6 is even. Odd must be from {1,3,5,7}: 12+odd=18→odd=6 invalid.
- {2,4,8}=14, need odd=4, invalid (even).
- {2,6,8}=16, need odd=2, invalid.
- {4,6,8}=18, need odd=0, invalid.
So $j=3$ impossible.

$j=1$: 1 even + 3 odds. Odds triples sum: {1,3,5}=9, {1,3,7}=11, {1,5,7}=13, {3,5,7}=15. Add one even to get 18:
- {1,3,5}=9, even=9 invalid.
- {1,3,7}=11, even=7 invalid.
- {1,5,7}=13, even=5 invalid.
- {3,5,7}=15, even=3 invalid.
So $j=1$ impossible.

Thus $j=2$ always. Great, so each valid partition has 2 evens and 2 odds in each part.

Therefore $e(B) = 2$ for all 8 subsets.

So $N = \sum_{B} 144 \times 2 = 8 \times 288 = 2304$.

Wait, let me recompute. For each of 8 subsets as even-set $B$: arrangements = $24 \times 6 \times 2 = 288$. Total $N = 8 \times 288 = 2304$.

Hmm wait, but I should double-check the counting to avoid double counting or errors.

Let me reconsider. We're counting 8-digit numbers. A number is determined by assigning digits to positions 1-8.

Constraints:
- Odd positions {1,3,5,7} get a set $A$ of digits summing to 18.
- Even positions {2,4,6,8} get set $B$ = complement, summing to 18.
- $d_8$ even.

For each partition $\{A, B\}$ (unordered), we can assign either set to odd positions. So there are 2 ordered assignments per partition. There are 4 partitions. So 8 ordered assignments. For each, $A$ = odd set, $B$ = even set.

Number of numbers for each ordered assignment = (arrange $A$ in 4 odd positions) × (arrange $B$ in 4 even positions with last even).

= $4! \times (2 \times 3!) = 24 \times 12 = 288$.

Total $N = 8 \times 288 = 2304$.

Let me double-check the even arrangement count: $B$ has 2 evens. Choose which even goes to position 8: 2 ways. Arrange remaining 3 digits in positions 2,4,6: $3! = 6$ ways. So $2 \times 6 = 12$. Yes.

$24 \times 12 = 288$. Times 8 = 2304.

So $N = 2304$.

Difference between $N$ and 2025: $2304 - 2025 = 279$.

Wait, let me reconsider whether the problem wants $|N - 2025|$ or $N - 2025$. "Find the difference between $N$ and 2025." The answer is between 0 and 999, so $279$.

Let me double check $N = 2304$.

Actually, let me recount more carefully by considering the structure.

We need alternating sum divisible by 11, which forces $O = E = 18$.

The number of valid permutations:

Method: Choose the set of digits for odd positions (must sum to 18). There are 8 such sets (computed above). For each choice:
- Arrange the 4 odd-position digits in positions 1,3,5,7: $4! = 24$ ways.
- The even-position digits are the complement (also sum to 18). Arrange them in positions 2,4,6,8 with the constraint that position 8 is even.

The complement set has 2 even digits (as shown). Position 8 must be even: 2 choices, then arrange remaining 3 in positions 2,4,6: $3! = 6$. So $12$ ways.

Total per choice: $24 \times 12 = 288$.

Total: $8 \times 288 = 2304$.

So $N = 2304$.

$2304 - 2025 = 279$.

Actually, let me just double-check by re-examining the divisibility by 11 requirement and the alternating sum.

Alternating sum $= d_1 - d_2 + d_3 - d_4 + d_5 - d_6 + d_7 - d_8$.

Group: $(d_1 + d_3 + d_5 + d_7) - (d_2 + d_4 + d_6 + d_8) = O - E$.

We need $O - E \equiv 0 \pmod{11}$. $O + E = 36$.

$O - E$ can range: $O \in [10, 26]$, so $O - E = 2O - 36 \in [2\cdot10-36, 2\cdot26-36] = [-16, 16]$.

Multiples of 11 in [-16,16]: -11, 0, 11.

$O - E = 0$: $O = 18$.
$O - E = 11$: $2O = 47$, not integer.
$O - E = -11$: $2O = 25$, not integer.

So only $O = E = 18$. Confirmed.

Great, so $N = 2304$, difference $= 279$.

Hold on, let me reconsider whether I've correctly identified all 4-subsets. Let me re-enumerate to be safe.

4-subsets of {1,...,8} summing to 18. I'll be systematic.

Let me use generating approach or just careful enumeration.

Subsets with 8 included:
Need 3 more digits from {1..7} summing to 10.
3-subsets of {1..7} summing to 10:
- {1,2,7}=10 → {1,2,7,8}
- {1,3,6}=10 → {1,3,6,8}
- {1,4,5}=10 → {1,4,5,8}
- {2,3,5}=10 → {2,3,5,8}
- {2,... }: {2,3,5} done. {1,2,7},{1,3,6},{1,4,5},{2,3,5}. Any others?
  - {3,...}: 3+?+?=10 → two digits sum 7 from {4,5,6,7} with distinct and >3: {4,... } 3+4+3 no. Actually need 3-subset containing something. Let me just list all 3-subsets of {1..7} sum 10:
    - 1+2+7=10
    - 1+3+6=10
    - 1+4+5=10
    - 2+3+5=10
    - 2+4+? : 2+4+4 no. 2+? ... 2+3+5 done.
    - 3+?+? : 3+? sum 7 from {4,5,6,7} distinct >3: no (min 4+5=9>7).
  So 4 subsets with 8.

Subsets with 7 but not 8:
Need 3 more from {1..6} summing to 11.
3-subsets of {1..6} sum 11:
- {1,4,6}=11 → {1,4,6,7}
- {2,3,6}=11 → {2,3,6,7}
- {2,4,5}=11 → {2,4,5,7}
- {1,...}: 1+?+?=11 → two sum 10 from {2..6}: {4,6}=10 → {1,4,6} done. {5,5} no. So {1,4,6}.
- {2,...}: 2+?+?=11 → two sum 9 from {3,4,5,6}: {3,6}=9→{2,3,6} done; {4,5}=9→{2,4,5} done.
- {3,...}: 3+?+?=11 → two sum 8 from {4,5,6}: {4,... } 4+4 no. {3,5}? no need >3. Actually from {4,5,6} two distinct summing 8: none (4+5=9). So none.
So 3 subsets with 7 (not 8): {1,4,6,7}, {2,3,6,7}, {2,4,5,7}.

Subsets with 6 but not 7,8:
Need 3 more from {1..5} summing to 12.
3-subsets of {1..5} sum 12:
- {3,4,5}=12 → {3,4,5,6}
- {1,5,...}: 1+?+?=12 → two sum 11 from {2,3,4,5}: max 4+5=9 <11. None.
- {2,5,...}: 2+?+?=12 → two sum 10 from {3,4,5}: 4+6 no, {5,5} no. Actually from {3,4,5}: 3+5=8, 4+5=9. None sum 10.
- {3,4,5}=12 done. Others: {2,4,6}? no 6 excluded. 
So just {3,4,5,6}.

Total: 4 + 3 + 1 = 8 subsets. Matches my earlier list.

Great.

So the answer is $2304 - 2025 = 279$.

Actually wait, I want to reconsider the problem statement: "Find the difference between $N$ and $2025$." Given answer between 0 and 999, it's $|2304 - 2025| = 279$.

Let me just double-check the arithmetic $2304 - 2025$. $2304 - 2025 = 279$. Yes.

So ANSWER: 279.

But let me reconsider whether $N$ is indeed 2304 by an independent check.

Alternative: Total permutations with $O = E = 18$ and $d_8$ even.

Total permutations with $O = E = 18$ (ignoring last-digit constraint): We choose odd set (8 ways), arrange ($24$), arrange even set ($24$). Total $8 \times 24 \times 24 = 4608$.

Among these, how many have $d_8$ even? By symmetry, $d_8$ is equally likely to be any of the 4 even-position digits. The even-position set has 2 evens and 2 odds. So fraction with $d_8$ even = 2/4 = 1/2. So $4608 / 2 = 2304$. 

Great, consistent.

So $N = 2304$, and the answer is $279$.

Hmm, let me reconsider the symmetry argument. Among all arrangements of a fixed partition (odd set in odd positions, even set in even positions), the last position $d_8$ takes each of the 4 elements of the even set equally often (each appears in position 8 in $3! = 6$ arrangements out of 24). The even set has 2 even and 2 odd. So arrangements with $d_8$ even = $2 \times 6 = 12$ out of 24. Fraction 1/2. Total $4608 \times 1/2 = 2304$. Confirmed.

Therefore, the answer is 279.