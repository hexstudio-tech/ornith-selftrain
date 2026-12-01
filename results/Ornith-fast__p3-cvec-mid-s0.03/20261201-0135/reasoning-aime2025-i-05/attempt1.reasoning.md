We need to find eight-digit integers using digits 1-8 exactly once that are divisible by 22.

Divisible by 22 means divisible by 2 and by 11.

Divisibility by 2: last digit is even.

Divisibility by 11: alternating sum of digits is divisible by 11.

Let me set up. Digits are positions 1-8 (left to right). The alternating sum for divisibility by 11: sum of digits in odd positions minus sum of digits in even positions.

Actually the rule: For a number with digits $d_1 d_2 \ldots d_8$, the alternating sum $d_1 - d_2 + d_3 - d_4 + d_5 - d_6 + d_7 - d_8$ must be divisible by 11.

The total sum is $1+2+\cdots+8 = 36$.

Let $A$ = sum of digits in odd positions (positions 1,3,5,7), $B$ = sum of digits in even positions (positions 2,4,6,8).

$A + B = 36$.
$A - B \equiv 0 \pmod{11}$.

So $A - B = 11k$ and $A+B = 36$. Then $2A = 36 + 11k$, so $A = 18 + 11k/2$. For $A$ integer, $k$ even. Let $k = 2m$: $A = 18 + 11m$.

$A$ is sum of 4 distinct digits from 1-8. Min sum = 1+2+3+4 = 10, max = 5+6+7+8 = 26.

$A = 18 + 11m$. For $m=0$: $A=18$. $m=1$: $A=29$ (too big). $m=-1$: $A=7$ (too small). So $A = 18$, $B = 18$.

So we need to split digits into two groups of 4, each summing to 18, one in odd positions, one in even positions.

Now also divisibility by 2: last digit (position 8) is even.

Let me find all ways to choose the 4 digits for odd positions summing to 18.

We need subsets of size 4 from {1,...,8} summing to 18.

Let me enumerate. Total sum 36, so we need subsets summing to 18 (the complement also sums to 18).

Subsets of size 4 summing to 18:

Let me list systematically. We want $\{a<b<c<d\}$ with $a+b+c+d=18$.

Start with a=1:
- 1,2,...: need b+c+d=17 with b,c,d from {3..8}, b<c<d.
  - 1,2,3: c+d=14 from {4..8}: (6,8),(5,9 no). (6,8). So {1,2,3,6,8}? wait that's 5 digits. Let me redo.

Actually subset of 4 digits. Let me just find all 4-subsets summing to 18.

I'll enumerate by smallest element.

a=1:
Remaining 3 digits from {2,...,8} summing to 17.
Triples summing to 17 from {2..8}:
- 2,3,12 no (max 8). Let me do properly.
Triples (b<c<d) from {2..8} sum 17:
  - 2,7,8 = 17 ✓
  - 3,6,8 = 17 ✓
  - 4,5,8 = 17 ✓
  - 4,6,7 = 17 ✓
  - 5,6,... 5+6=11, need d=6, no (d>6). 5,6,? need 6, but must be >6, 5+6+7=18 no.
  - 3,5,9 no.
  - 2,6,9 no.
  - 2,5,10 no.
  - 3,4,10 no.
  - 4,4,9 no.
  - Let me be careful: b from 2 up.
  b=2: c+d=15, c<d, c from 3..7 (since d<=8, c>=7). c=7,d=8. (2,7,8). c=6,d=9 no. So only (2,7,8).
  b=3: c+d=14, c<d, c from 4..6. c=6,d=8; c=5,d=9 no; c=4,d=10 no. So (3,6,8).
  b=4: c+d=13, c<d, c from 5..7. c=5,d=8; c=6,d=7. So (4,5,8),(4,6,7).
  b=5: c+d=12, c<d, c from 6..6 (c>=6, c<6 impossible since d>c and d<=8 means c>=4). c=6,d=6 no. Actually c+d=12, c<d, c>=6: c=6,d=6 invalid. So none. Wait c could be... c=5? no b=5 so c>5. c=6,d=6 invalid. So none.
  
So a=1 subsets:
{1,2,7,8}, {1,3,6,8}, {1,4,5,8}, {1,4,6,7}.

a=2:
Remaining 3 from {3..8} sum 16.
Triples (b<c<d) from {3..8} sum 16:
  b=3: c+d=13, c from 4..6. c=5,d=8; c=6,d=7. So (3,5,8),(3,6,7).
  b=4: c+d=12, c from 5..6. c=5,d=7; c=6,d=6 invalid. So (4,5,7).
  b=5: c+d=11, c from 6..? c=6,d=5 no. c>d. c=6,d=5 invalid. Actually c+d=11 with c<d, c>=6: c=6,d=5 no. None. Hmm c must be >5. c=6,d=5 invalid. So none.
  
a=2 subsets:
{2,3,5,8}, {2,3,6,7}, {2,4,5,7}.

a=3:
Remaining 3 from {4..8} sum 15.
Triples (b<c<d) from {4..8} sum 15:
  b=4: c+d=11, c from 5..6. c=5,d=6. So (4,5,6).
  b=5: c+d=10, c from 6..? c=6,d=4 no. c=6,d=4 invalid. None.
  
a=3 subset:
{3,4,5,6}.

a=4:
Remaining 3 from {5..8} sum 14.
Triples from {5..8} sum 14:
  b=5: c+d=9, c from 6..? c=6,d=3 no. Wait c<d, c>=6, c+d=9: c=6,d=3 invalid. Hmm. Actually min c=5 (but b=5 means c>5). c=6,d=3 invalid. None? Let me check: 5+6+? =14 → ? =3, no. So none.

Actually wait, we should double check we didn't miss. Let me recount all subsets summing to 18:

1. {1,2,7,8} sum = 18 ✓
2. {1,3,6,8} sum = 18 ✓
3. {1,4,5,8} sum = 18 ✓
4. {1,4,6,7} sum = 18 ✓
5. {2,3,5,8} sum = 18 ✓
6. {2,3,6,7} sum = 18 ✓
7. {2,4,5,7} sum = 18 ✓
8. {3,4,5,6} sum = 18 ✓

That's 8 subsets. Each subset's complement is also summing to 18. Let's verify complements:
1. {1,2,7,8} complement {3,4,5,6} = subset 8. ✓
2. {1,3,6,8} complement {2,4,5,7} = subset 7. ✓
3. {1,4,5,8} complement {2,3,6,7} = subset 6. ✓
4. {1,4,6,7} complement {2,3,5,8} = subset 5. ✓

Good, 4 complementary pairs.

Now, for each way to assign odd positions (set A) and even positions (set B), with A+B being a partition into two 18-sums. There are 8 choices for A (the odd-position set), and B is determined.

But we need the constraint that the last digit (position 8, an even position) is even.

So we need to count arrangements where:
- Odd positions (1,3,5,7) get a permutation of set A (4 digits).
- Even positions (2,4,6,8) get a permutation of set B (4 digits).
- Position 8 (last) is even.

For a given partition (A odd, B even), number of valid arrangements = (number of permutations of A in odd positions) × (number of permutations of B in even positions with last digit even).

Number of permutations of A = 4! = 24.

For B, we need position 8 to be an even digit. B has 4 digits, some even. Let $e$ = number of even digits in B. Then number of permutations of B with last digit even = $e \times 3!$ (choose even for position 8, arrange rest). Wait: position 8 gets one of the $e$ even digits, remaining 3 positions get remaining 3 digits in 3! ways. So $e \cdot 6$.

Total for partition = $24 \times e \times 6 = 144 e$.

Now we sum over all partitions (A odd, B even). But note: we consider ordered assignment where A is odd positions. Each partition gives a specific A and B.

Actually we have 8 choices for A (odd set). For each, B is the complement. Compute $e$ = number of even digits in B.

Even digits overall: 2,4,6,8 (four even digits). Odd digits: 1,3,5,7.

Let me compute for each of the 8 subsets as A:

1. A = {1,2,7,8}, B = {3,4,5,6}. Even in B: 4,6 → e=2.
2. A = {1,3,6,8}, B = {2,4,5,7}. Even in B: 2,4 → e=2.
3. A = {1,4,5,8}, B = {2,3,6,7}. Even in B: 2,6 → e=2.
4. A = {1,4,6,7}, B = {2,3,5,8}. Even in B: 2,8 → e=2.
5. A = {2,3,5,8}, B = {1,4,6,7}. Even in B: 4,6 → e=2.
6. A = {2,3,6,7}, B = {1,4,5,8}. Even in B: 4,8 → e=2.
7. A = {2,4,5,7}, B = {1,3,6,8}. Even in B: 6,8 → e=2.
8. A = {3,4,5,6}, B = {1,2,7,8}. Even in B: 2,8 → e=2.

Interesting, every partition has e=2. Let me double check each.

Actually, let me reconsider. The even digits are 2,4,6,8. In each partition, how many even digits are in B?

Partition pairs:
- Pair 1: {1,2,7,8} & {3,4,5,6}. Even in {3,4,5,6}: 4,6 → 2. Even in {1,2,7,8}: 2,8 → 2.
- Pair 2: {1,3,6,8} & {2,4,5,7}. {1,3,6,8} evens: 6,8 → 2. {2,4,5,7} evens: 2,4 → 2.
- Pair 3: {1,4,5,8} & {2,3,6,7}. {1,4,5,8} evens: 4,8 → 2. {2,3,6,7} evens: 2,6 → 2.
- Pair 4: {1,4,6,7} & {2,3,5,8}. {1,4,6,7} evens: 4,6 → 2. {2,3,5,8} evens: 2,8 → 2.

So each partition has both parts with exactly 2 even digits. Good, e=2 for all.

So each of the 8 assignments contributes $144 \times 2 = 288$.

Total $N = 8 \times 288 = 2304$.

Wait, let me double check the count formula. For each assignment of A to odd positions and B to even positions:
- Odd positions: 4! = 24 arrangements.
- Even positions: position 8 must be even. B has e=2 even digits. Number of arrangements of B = (choices for position 8) × (arrange remaining 3 in positions 2,4,6) = 2 × 3! = 2 × 6 = 12.

Total per assignment = 24 × 12 = 288.

Number of assignments = 8.

$N = 8 \times 288 = 2304$.

Difference from 2025: $2304 - 2025 = 279$.

Let me double-check the count of subsets and reasoning.

Actually, let me reconsider. We need to make sure that we're counting correctly. Each valid integer corresponds to a unique choice of (A, arrangement of A, arrangement of B). Since A determines B, and we have 8 choices for A.

But wait — is there any double counting? Each integer has a specific set of digits in odd positions (that's A) and even positions (that's B). So it's counted exactly once. Good.

Let me re-verify the 8 subsets sum to 18.

1. 1+2+7+8 = 18 ✓
2. 1+3+6+8 = 18 ✓
3. 1+4+5+8 = 18 ✓
4. 1+4+6+7 = 18 ✓
5. 2+3+5+8 = 18 ✓
6. 2+3+6+7 = 18 ✓
7. 2+4+5+7 = 18 ✓
8. 3+4+5+6 = 18 ✓

Great.

So $N = 2304$.

Difference: $2304 - 2025 = 279$.

Hmm wait, let me reconsider whether the divisibility by 11 alternating sum is $A - B$ or $B - A$. It doesn't matter since we need it divisible by 11, and $A-B = 0$ works. Since $A+B=36$ and $A-B \equiv 0 \pmod {11}$, we found $A=B=18$. Good.

Let me also double check with a small sanity check on divisibility by 11. For a number, the alternating sum starting from the rightmost digit (units) with + sign. Positions from right: position 1 (units) +, position 2 -, etc.

For an 8-digit number $d_1 d_2 \ldots d_8$ where $d_8$ is units:
Alternating sum = $d_8 - d_7 + d_6 - d_5 + d_4 - d_3 + d_2 - d_1$.

This equals (sum of even-from-right positions) - (sum of odd-from-right positions).

Positions from right: $d_8$ is position 1 (units, +), $d_7$ position 2 (-), ..., $d_1$ position 8 (-).

So + positions: $d_8, d_6, d_4, d_2$ (even positions from left). - positions: $d_7, d_5, d_3, d_1$ (odd positions from left).

So alternating sum = B - A where B = even positions from left sum, A = odd positions from left sum. We need B - A ≡ 0. Same condition, A = B = 18.

Good.

So the answer is $2304 - 2025 = 279$.

Actually, let me reconsider the problem. It says "Find the difference between N and 2025." So $|N - 2025|$ or $N - 2025$. $2304 - 2025 = 279$.

Let me just re-verify the arithmetic: $8 \times 288 = 2304$. $2304 - 2025 = 279$.

The answer is 279.

Let me double-check by re-examining the count more carefully, maybe with a slightly different approach to confirm.

Alternative: We want 8-digit permutations of 1-8 such that:
1. Last digit even.
2. Alternating sum divisible by 11, i.e., odd-position sum = even-position sum = 18.

We determined there are 8 ways to split into (odd set, even set). For each, the last digit must be even and from the even set.

Total = sum over 8 partitions of [4! × (evens in even set) × 3!].

Each partition: 24 × 2 × 6 = 288. 8 partitions: 2304.

Great, N = 2304.

Actually, let me reconsider whether all 8 partitions are distinct valid assignments. Yes.

So the final answer is 279.

Wait, I want to reconsider whether the problem intends the "difference" as absolute value or signed. Since 2304 > 2025, difference is 279 either way (if absolute). The answer is between 0 and 999, so 279.

Let me reconsider to be thorough about the count of 4-subsets summing to 18. I found 8. Let me re-verify by another method.

Number of 4-subsets of {1,...,8} summing to 18. By symmetry (complement), subsets summing to 18 correspond to subsets summing to 18 (since 36-18=18). So it's symmetric.

Let me just recount all 4-subsets summing to 18 by brute enumeration logic.

All 4-subsets sum to 18:

I'll list with smallest two elements.

{1,2,7,8}: 18
{1,3,6,8}: 18
{1,4,5,8}: 18
{1,4,6,7}: 18
{1,5,...}: 1+5=6, need two more from {6,7,8} summing 12: {6,7}? no wait need 4th. 1+5+c+d=18 → c+d=12, c,d from {6,7,8}: (6,? ) 6+6 no, (6,7)=13 no, (6,8)=14, (7,8)=15. None sum to 12 with distinct >5. Actually c+d=12 from {6,7,8}: 6+? need 6, no. So none. Wait, but I should include 1,5 with third and fourth. Let me just check {1,5,6,?}: 1+5+6=12, need 6, duplicate. {1,5,7,?}: 13, need 5 dup. So no 1,5 subsets. Hmm, so no subset with 1,2 as smallest beyond those, and 1,3, etc.

Let me re-examine: For smallest=1, second element:
- second=2: third+fourth = 15 from {3..8}: (7,8). → {1,2,7,8}.
- second=3: third+fourth=14 from {4..8}: (6,8). {1,3,6,8}. (5,9) no. (4,10) no. So one.
- second=4: third+fourth=13 from {5..8}: (5,8),(6,7). → {1,4,5,8},{1,4,6,7}.
- second=5: third+fourth=12 from {6..8}: (6,?) need 6, no; none. (can't, 6+6). Actually from {6,7,8} two distinct summing 12: none (6+7=13). So none.
- second=6: third+fourth=11 from {7,8}: 7+8=15≠11. none.

So smallest=1: {1,2,7,8},{1,3,6,8},{1,4,5,8},{1,4,6,7}. 4 subsets.

Smallest=2:
- second=3: third+fourth=13 from {4..8}: (5,8),(6,7). → {2,3,5,8},{2,3,6,7}.
- second=4: third+fourth=12 from {5..8}: (5,7),(6,?) 6+6 no. (5,7)=12 ✓, (4,8) no (4 used). Actually from {5,6,7,8} two distinct summing 12: (5,7),(4,8)no,(6,6)no. So (5,7). → {2,4,5,7}.
- second=5: third+fourth=11 from {6,7,8}: (6,?) 6+5 no. (6,?) need 5. none. Actually 6+7=13, no. none.

Smallest=2: {2,3,5,8},{2,3,6,7},{2,4,5,7}. 3 subsets.

Smallest=3:
- second=4: third+fourth=11 from {5..8}: (5,6). → {3,4,5,6}. (3,8)no. from {5,6,7,8} summing 11: (5,6). ✓.
- second=5: third+fourth=10 from {6,7,8}: (6,?) 6+4 no. none. (6+7=13). none.

Smallest=3: {3,4,5,6}. 1 subset.

Smallest=4:
- second=5: third+fourth=9 from {6,7,8}: none (6+7=13). Actually need two from {6,7,8} summing 9: none.

Total: 4+3+1 = 8 subsets. Confirmed.

So N = 2304, answer 279.

Hmm, let me reconsider whether we've correctly handled the "last digit even" constraint and that it's independent.

For each of the 8 partitions (A odd positions, B even positions):
- Arrange A in positions 1,3,5,7: 4! ways.
- Arrange B in positions 2,4,6,8 with position 8 even: B has 2 even digits (2,4,6,8 split as 2 in each part). Choose the even digit for position 8: 2 ways. Arrange remaining 3 digits in positions 2,4,6: 3! = 6 ways.
- Total per partition: 24 × 2 × 6 = 288.

8 partitions: 2304.

Final answer: 2304 - 2025 = 279.