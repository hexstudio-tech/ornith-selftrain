We need to count 8-digit numbers using digits 1-8 exactly once that are divisible by 22.

Divisibility by 22 means divisible by both 2 and 11.

Divisibility by 2: last digit must be even. The even digits among 1-8 are 2, 4, 6, 8.

Divisibility by 11: The alternating sum of digits must be divisible by 11.

Let the digits be $d_1 d_2 d_3 d_4 d_5 d_6 d_7 d_8$ from left to right.

The alternating sum for divisibility by 11: $\sum (-1)^{i} d_i$. Convention: $(d_1 - d_2 + d_3 - d_4 + d_5 - d_6 + d_7 - d_8)$ or the reverse. Let's define the alternating sum as (sum of odd-position digits) - (sum of even-position digits).

Sum of all digits = 1+2+...+8 = 36.

Let $S_o$ = sum of digits in odd positions (positions 1,3,5,7), $S_e$ = sum of digits in even positions (positions 2,4,6,8).

$S_o + S_e = 36$.
$S_o - S_e \equiv 0 \pmod{11}$.

So $2 S_o \equiv 36 \pmod{11}$. $36 = 33 + 3$, so $36 \equiv 3 \pmod{11}$. $2 S_o \equiv 3 \pmod{11}$. Multiply by inverse of 2 mod 11 which is 6: $S_o \equiv 18 \equiv 7 \pmod{11}$.

$S_o$ is a sum of 4 distinct digits from 1-8. Minimum $S_o = 1+2+3+4 = 10$, maximum $= 5+6+7+8 = 26$. So $S_o \in \{10, ..., 26\}$. Values $\equiv 7 \pmod{11}$: 18 (since 7 is too small, 18 is in range, 29 too big). So $S_o = 18$.

Wait, also $S_o = 7$? No, min is 10. $S_o = 18$. What about $S_o = 18$ only? $7, 18, 29$. Only 18 in range [10,26].

So $S_o = 18$, $S_e = 18$.

Now we need to count sets of 4 digits (for odd positions) summing to 18, then arrange them, and the remaining 4 digits go to even positions with the last digit even.

Actually let's think again. We need to choose which 4 digits go in odd positions (positions 1,3,5,7) such that they sum to 18. The other 4 go in even positions (positions 2,4,6,8).

But also the last digit $d_8$ (even position) must be even.

Let me first find all 4-element subsets of {1,...,8} summing to 18.

Subsets of size 4 from {1,2,3,4,5,6,7,8} summing to 18.

Total sum is 36, so complement also sums to 18. So subsets come in complementary pairs.

Let me enumerate. We want 4 distinct numbers from 1-8 summing to 18.

Let me list systematically. Let the smallest be $a < b < c < d$.

Start with 1:
- 1,2,?,? remaining two sum to 15, from {3,4,5,6,7,8}, pairs summing to 15: (7,8). So {1,2,7,8}.
  - (6,9) no. So just (7,8).
  Wait also need to check all pairs from remaining after 1,2: numbers 3-8. Pairs summing to 15: (7,8), (6,9)no. So {1,2,7,8}.
- 1,3,?,? remaining two sum to 14, from {4,5,6,7,8}: pairs summing to 14: (6,8). So {1,3,6,8}.
  - (7,7) no. (5,9)no. So {1,3,6,8}.
- 1,4,?,? remaining two sum to 13, from {5,6,7,8}: pairs summing to 13: (5,8),(6,7). So {1,4,5,8},{1,4,6,7}.
- 1,5,?,? remaining two sum to 12, from {6,7,8}: pairs summing to 12: (6,6)no, wait from {6,7,8} pairs: (6,6)no. Actually we need two distinct numbers > 5. From {6,7,8}: (6,6) no, need sum 12: 6+6 no. Hmm, 6+7=13, no. Wait remaining sum is 18-1-5=12, from {6,7,8}. Pairs: (6,6) not allowed. Let me recompute: pairs from {6,7,8} summing to 12: none (6+7=13, 6+8=14, 7+8=15). So none.
  Actually wait, I need numbers greater than 5 (since 5 is used and increasing). {6,7,8}. No pair sums to 12. So none.
- 1,6,... remaining sum 11 from {7,8}: 7+8=15 no. Actually from numbers >6: {7,8}, sum 15 ≠ 11. None.

So with smallest 1: {1,2,7,8}, {1,3,6,8}, {1,4,5,8}, {1,4,6,7}. That's 4 subsets.

Smallest 2:
- 2,3,?,? remaining sum 13 from {4,5,6,7,8}: pairs summing to 13: (5,8),(6,7). So {2,3,5,8},{2,3,6,7}.
- 2,4,?,? remaining sum 12 from {5,6,7,8}: pairs: (5,7). So {2,4,5,7}. (4,8) no 4 used. (6,6)no. Actually pairs from {5,6,7,8} summing to 12: (5,7). So {2,4,5,7}.
- 2,5,?,? remaining sum 11 from {6,7,8}: (6,5)no, from {6,7,8} pairs summing to 11: none (6+7=13). Actually wait we need numbers >5: {6,7,8}. 6+7=13, no. Hmm, sum needed 11. None.
  Wait, that's wrong. Let me recompute. 2,5, remaining two sum to 18-2-5=11, from {6,7,8}. Pairs: (6,7)=13, no. None.

Hmm wait, I think I mislabeled. Let me redo. After choosing 2,5, remaining numbers must be > 5 (to maintain increasing order and distinctness): {6,7,8}. We need two of them summing to 11. 6+7=13, 6+8=14, 7+8=15. None sum to 11. So none.

So with smallest 2: {2,3,5,8}, {2,3,6,7}, {2,4,5,7}. That's 3 subsets.

Smallest 3:
- 3,4,?,? remaining sum 11 from {5,6,7,8}: pairs summing to 11: (5,6). So {3,4,5,6}.
  - (4,7) no 4 used. So {3,4,5,6}.
- 3,5,?,? remaining sum 10 from {6,7,8}: pairs summing to 10: none (6+7=13). Wait {6,7,8}, need two summing to 10: 6+7=13... none. Hmm, actually 6+... no. None.

Wait, that doesn't seem right. Let me reconsider. After 3,5, remaining >5: {6,7,8}, need sum 10. No pairs. So none.

So with smallest 3: {3,4,5,6}. That's 1 subset.

Smallest 4:
- 4,5,6,7 sum = 22 > 18. Too big. So none.

Wait, we should double check. Smallest 4 means min is 4, so all four ≥4: {4,5,6,7}=22, {4,5,6,8}=23, etc. All > 18. So none.

Total subsets summing to 18: 4 + 3 + 1 = 8 subsets.

Let me verify by listing:
1. {1,2,7,8}
2. {1,3,6,8}
3. {1,4,5,8}
4. {1,4,6,7}
5. {2,3,5,8}
6. {2,3,6,7}
7. {2,4,5,7}
8. {3,4,5,6}

That's 8 subsets. And complements:
1. complement {3,4,5,6} = subset 8. ✓
2. complement {2,4,5,7} = subset 7. ✓
3. complement {2,3,6,7} = subset 6. ✓
4. complement {2,3,5,8} = subset 5. ✓

Good, 4 complementary pairs, 8 subsets total. Makes sense.

Now, for each such subset $A$ (odd positions), the complement $A^c$ (even positions). The number of arrangements:
- Odd positions: 4! ways to arrange the 4 digits.
- Even positions: 4! ways, BUT with the constraint that $d_8$ (last digit) is even.

Wait, but the constraint is on the last digit being even. The last digit is in an even position (position 8). So among the 4 digits in even positions, the last one must be even.

So for each partition into odd-set $A$ and even-set $B = A^c$:
- Number of ways to arrange odd positions: $4! = 24$.
- Number of ways to arrange even positions with last digit even: We need to count arrangements of $B$ in positions 2,4,6,8 such that position 8 is even.

Number of even digits in $B$: let's call it $k$. The last digit must be one of these $k$ even digits. Then the remaining 3 positions get the other 3 digits: $3!$ ways. So number of valid even-position arrangements = $k \times 3! = 6k$.

Wait, but we also need the whole number to be divisible by 2, which just requires last digit even. Yes.

So total $N = \sum_{\text{partitions}} 24 \times 6 k$ where $k$ = number of even digits in the even-set.

But wait, we need to be careful. Each partition (A as odd, B as even) is a specific assignment. Since $S_o = S_e = 18$ is forced, and we're choosing which set is odd positions. Actually each 4-subset $A$ summing to 18 can be the odd-position set, with $B = A^c$ the even-position set. Since both $A$ and $A^c$ sum to 18, each partition into two sets gives two choices (which is odd, which is even). But we're summing over all 8 subsets as potential odd-sets. Let me just sum over all 8 subsets $A$ (as odd position sets), with $B = A^c$ as even position set.

Actually, let me reconsider. The number $N$ counts all valid numbers. Each valid number corresponds to a unique assignment of digits to positions. The odd-position digits form a set $A$ summing to 18, even-position digits form $B = A^c$. So summing over all 8 possible $A$'s (each being an odd-position set) and counting arrangements gives the total.

For each $A$ (odd set), $B = A^c$ (even set). Number of valid numbers = $4! \times (\text{valid even arrangements})$.

Valid even arrangements = (number of even digits in $B$) × 3!.

Let me compute for each subset $A$, the even count in $B = A^c$.

Even digits are 2,4,6,8. Odd digits are 1,3,5,7.

Let me tabulate each subset $A$, its complement $B$, and number of even digits in $B$.

1. $A = \{1,2,7,8\}$, $B = \{3,4,5,6\}$. Even digits in $B$: 4,6 → $k=2$.
2. $A = \{1,3,6,8\}$, $B = \{2,4,5,7\}$. Even in $B$: 2,4 → $k=2$.
3. $A = \{1,4,5,8\}$, $B = \{2,3,6,7\}$. Even in $B$: 2,6 → $k=2$.
4. $A = \{1,4,6,7\}$, $B = \{2,3,5,8\}$. Even in $B$: 2,8 → $k=2$.
5. $A = \{2,3,5,8\}$, $B = \{1,4,6,7\}$. Even in $B$: 4,6 → $k=2$.
6. $A = \{2,3,6,7\}$, $B = \{1,4,5,8\}$. Even in $B$: 4,8 → $k=2$.
7. $A = \{2,4,5,7\}$, $B = \{1,3,6,8\}$. Even in $B$: 6,8 → $k=2$.
8. $A = \{3,4,5,6\}$, $B = \{1,2,7,8\}$. Even in $B$: 2,8 → $k=2$.

Interesting, all have $k=2$. Let me double check.

Actually, note that the even digits {2,4,6,8} are split between $A$ and $B$. Let $a$ = number of even digits in $A$, then $B$ has $4 - a$ even digits. So $k = 4 - a$.

For the count to be symmetric... Let me just compute each.

1. $A = \{1,2,7,8\}$: even digits 2,8, so $a=2$, $k = 4-2 = 2$. ✓
2. $A = \{1,3,6,8\}$: even 6,8, $a=2$, $k=2$. ✓
3. $A = \{1,4,5,8\}$: even 4,8, $a=2$, $k=2$. ✓
4. $A = \{1,4,6,7\}$: even 4,6, $a=2$, $k=2$. ✓
5. $A = \{2,3,5,8\}$: even 2,8, $a=2$, $k=2$. ✓
6. $A = \{2,3,6,7\}$: even 2,6, $a=2$, $k=2$. ✓
7. $A = \{2,4,5,7\}$: even 2,4, $a=2$, $k=2$. ✓
8. $A = \{3,4,5,6\}$: even 4,6, $a=2$, $k=2$. ✓

So all subsets have exactly 2 even digits. Interesting. That's because... hmm, is that a coincidence? Let me think. Actually it's because each subset sums to 18. Let me verify: is it always the case that a 4-subset of {1..8} summing to 18 has exactly 2 even digits? 

Hmm, not necessarily in general, but let's check. The even digits are 2,4,6,8 (sum 20), odd digits 1,3,5,7 (sum 16). If a 4-subset has $a$ even digits and $4-a$ odd digits. 

Actually let's just verify all 8 have $a=2$. From the list, yes all have $a = 2$. Let me double-check subset {1,2,7,8}: evens 2,8 → 2 evens. {3,4,5,6}: evens 4,6 → 2 evens. Yes.

Hmm, but is it guaranteed? Let me think about whether a 4-subset summing to 18 could have a different number of evens.

If $a=0$: all odd, {1,3,5,7} sum = 16 ≠ 18. So no.
If $a=1$: 1 even + 3 odd. Max: 8+5+7+3=23, min 2+1+3+5=11. Could be 18? E.g., {8,1,3,5}=17, {8,1,3,7}=19... Let's see if any sums to 18. Even + three odds = 18. Evens: 2,4,6,8. 
  - 2: need 3 odds summing to 16: {1,3,5,7} choose 3 summing to 16: (3,5,7)=15, (1,5,7)=13, (1,3,7)=11, (1,3,5)=9. None =16.
  - 4: need odds summing to 14: (1,5,7)=13, (3,5,7)=15, (1,3,7)=11, (1,3,5)=9. None=14.
  - 6: need odds summing to 12: (1,3,7)=11, (1,5,7)=13, (3,5,7)=15, (1,3,5)=9. None=12.
  - 8: need odds summing to 10: (1,3,5)=9, (1,3,7)=11, (1,5,7)=13, (3,5,7)=15. None=10.
  So $a=1$ impossible.
If $a=3$: 3 evens + 1 odd. Evens choose 3: {2,4,6}=12,{2,4,8}=14,{2,6,8}=16,{4,6,8}=18. Plus 1 odd (1,3,5,7):
  - {2,4,6}=12 + odd: need odd=6, but 6 is even. Odds are 1,3,5,7. 12+1=13,12+3=15,12+5=17,12+7=19. None=18.
  - {2,4,8}=14 + odd: 14+1=15,14+3=17,14+5=19,14+7=21. None=18.
  - {2,6,8}=16 + odd: 16+1=17,16+3=19. None=18.
  - {4,6,8}=18 + odd: min 18+1=19 >18. None.
  So $a=3$ impossible.
If $a=4$: {2,4,6,8}=20 ≠18.

So indeed only $a=2$ works. Good, all subsets have exactly 2 evens and 2 odds. So $k = 4 - a = 2$ for the complement always.

Great, so for each of the 8 subsets $A$ (as odd set), $k=2$, valid even arrangements = $6 \times 2 = 12$. And odd arrangements = 24.

So each subset contributes $24 \times 12 = 288$ numbers.

Total $N = 8 \times 288 = 2304$.

Wait, let me double-check the counting. For a fixed partition (A odd, B even):
- Arrange A in positions 1,3,5,7: 4! = 24 ways.
- Arrange B in positions 2,4,6,8 with last position (8) even: choose which even digit goes in position 8 (2 choices), then arrange remaining 3 digits in positions 2,4,6: 3! = 6 ways. Total 2×6 = 12.

So $24 \times 12 = 288$ per partition.

There are 8 choices for $A$ (which 4-subset is the odd-position set). So $N = 8 \times 288 = 2304$.

Hmm wait, but I should double check whether each number is counted exactly once. A number is determined by its digit assignment. The odd-position set is determined by the number. So yes, each number corresponds to exactly one $(A, \text{arrangements})$. And we sum over all 8 possible $A$. Good.

Actually wait, I need to reconsider. When I fix $A$ as the odd set and sum over 8 subsets, am I double counting? Each number has a specific odd-position set, which is one of the 8 subsets. So summing over 8 subsets counts each number once. Good.

So $N = 2304$.

Let me double-check: $2304 = 8 \times 288$. $288 = 24 \times 12$. Yes.

Difference between $N$ and 2025: $2304 - 2025 = 279$.

Let me re-verify the divisibility by 11 condition and the alternating sum.

Number $d_1 d_2 \dots d_8$. Divisible by 11 iff $(d_1 - d_2 + d_3 - d_4 + d_5 - d_6 + d_7 - d_8) \equiv 0 \pmod{11}$.

This equals $(d_1 + d_3 + d_5 + d_7) - (d_2 + d_4 + d_6 + d_8) = S_o - S_e$.

We need $S_o - S_e \equiv 0 \pmod {11}$, and $S_o + S_e = 36$.

$S_o - S_e \in \{-26, ..., 26\}$ roughly. Actually $S_o$ ranges 10-26. $S_o - S_e = 2 S_o - 36$. For this to be divisible by 11: $2S_o - 36 \equiv 0$, $2 S_o \equiv 36 \equiv 3 \pmod{11}$. $S_o \equiv 3 \times 6 = 18 \equiv 7 \pmod{11}$. So $S_o \in \{7, 18, 29\}$, and in range [10,26] only 18. So $S_o = 18$, $S_e = 18$. Correct.

So $N = 2304$, difference = $2304 - 2025 = 279$.

Hmm wait, let me reconsider whether the last digit being even is the only condition for divisibility by 2. Yes, divisible by 2 iff last digit even. And divisible by 11 iff alternating sum divisible by 11. Since gcd(2,11)=1, divisible by 22 iff both. Correct.

Let me recompute the number of subsets summing to 18. I found 8. Let me re-verify by another approach.

Number of 4-subsets of {1,...,8} summing to 18. Since complement also sums to 18, and total is 36, they pair up. Let me just recount.

Actually, let me recount more carefully.

4-subsets summing to 18:

I'll enumerate by the four elements a<b<c<d.

a=1:
  b=2: c+d=15, c<d, c>2: (7,8). → {1,2,7,8}
  b=3: c+d=14, c>3: (6,8). → {1,3,6,8}. Also (7,7) no.
  b=4: c+d=13, c>4: (5,8),(6,7). → {1,4,5,8},{1,4,6,7}
  b=5: c+d=12, c>5: (from 6,7,8) (6,6)no, so pairs (c,d) with c>5: (6,?) 6+6 no; need c+d=12, c≥6,d>c: (6,6)invalid. Actually c=6,d=6 invalid. No valid. Wait c>5 so c≥6. c=6,d=6 invalid. So none. Hmm, but what about c=5? No, b=5 so c>5.
  Actually wait, for b=5, we need c>5 and d>c, c+d=12. c=6→d=6 invalid. c can't be larger. So none.
  b=6: c+d=11, c>6: c=7,d=4 no (d>c). None.
  So a=1: {1,2,7,8},{1,3,6,8},{1,4,5,8},{1,4,6,7}. 4 subsets.

a=2:
  b=3: c+d=13, c>3: (5,8),(6,7). → {2,3,5,8},{2,3,6,7}
  b=4: c+d=12, c>4: (5,7). → {2,4,5,7}. (c=6,d=6 no). Also (4,8) no (4=b). So just {2,4,5,7}.
  Wait, c>4: c=5,d=7 (sum 12)✓; c=6,d=6 invalid; c=5,d=7. What about (c,d)=(5,7) only. Also need to check (4,8): 4 is b. So {2,4,5,7}.
  b=5: c+d=11, c>5: (from 6,7,8) c=6,d=5 no. c=6,d=5 invalid (d must be >c and =5). Actually c+d=11, c≥6: c=6,d=5 invalid (d<c). No. So none.
  Hmm wait, c=6,d=5? No, d>c. c=6→d=5<6 invalid. So none.
  So a=2: {2,3,5,8},{2,3,6,7},{2,4,5,7}. 3 subsets.

a=3:
  b=4: c+d=11, c>4: (5,6). → {3,4,5,6}. (c=5,d=6). Also (4,7)no. So {3,4,5,6}.
  b=5: c+d=10, c>5: (from 6,7,8) c=6,d=4 no. c=6,d=4 invalid. Hmm c+d=10, c≥6: c=6,d=4 invalid (d<c). None.
  Actually wait, c>5, c≥6, c+d=10: c=6,d=4 invalid. So none.
  So a=3: {3,4,5,6}. 1 subset.

a=4:
  b=5: c+d=9, c>5: c=6,d=3 invalid. c≥6: c=6,d=3 invalid. Actually c+d=9 with c≥6: c=6,d=3 no. None.
  So a=4: none. (Minimum sum 4+5+6+7=22>18.)

Total: 4+3+1 = 8. ✓

Great, 8 subsets confirmed.

So $N = 8 \times 24 \times 12 = 2304$.

Difference: $2304 - 2025 = 279$.

Actually, let me reconsider the problem. "eight-digit positive integers that use each of the digits 1,2,...,8 exactly once." Yes, these are permutations of 1-8. Total 8! = 40320. Good.

Divisible by 22. We found N = 2304.

Let me sanity check with a rough estimate. Probability divisible by 22 ≈ 1/22. 40320/22 ≈ 1833. Our count 2304 is a bit higher. Hmm. Let me reconsider.

Actually the divisibility by 2 and 11 are not independent here. Let me reconsider.

Divisible by 2: last digit even, probability 4/8 = 1/2.
Divisible by 11: probability... For random permutation, alternating sum mod 11. Roughly 1/11. But there might be correlation.

Actually let me just trust the direct count.

Hmm, but let me reconsider. Let me recompute more carefully.

Total permutations divisible by 11: We need $S_o = 18$. Number of ways to choose odd-position set = 8 (subsets summing to 18). Then arrange: $4! \times 4! = 576$ per subset. Total divisible by 11 = $8 \times 576 = 4608$. Check: $40320 / 11 = 3665.45$. Hmm, 4608 is higher than 3665. That's a bit off from 1/11.

Let me reconsider. Actually the distribution of alternating sum mod 11 isn't perfectly uniform. Let me just verify 4608 is right.

Hmm, actually let me reconsider. The number of permutations divisible by 11 should be counted. $S_o = 18$ is the only option. 8 subsets for odd positions. For each, $4!$ arrangements of odd positions and $4!$ of even positions = 576. Total $8 \times 576 = 4608$.

Is 4608 reasonable? $40320/11 = 3665.5$. So it's a bit higher. The reason is that the alternating sum has a specific distribution. Let me not worry; the direct count is what matters.

Now among these 4608, how many have last digit even? Last digit is position 8, in even positions. We need $d_8$ even.

Total divisible by 22 = divisible by 11 AND last digit even.

For each partition (A odd, B even), number of arrangements with $d_8$ even:
- Odd positions: 4! = 24.
- Even positions with $d_8$ even: $k \times 3!$ where $k$ = number of even digits in B. We found $k=2$ for all. So $2 \times 6 = 12$.
- Total per partition: $24 \times 12 = 288$.
- Total: $8 \times 288 = 2304$.

Alternatively, among all 4608 divisible by 11, the fraction with $d_8$ even: For a random arrangement (given partition), $d_8$ is equally likely to be any of the 4 digits in B, and 2 of them are even. So fraction 1/2. $4608 \times 1/2 = 2304$. ✓ Consistent.

So $N = 2304$.

Difference $2304 - 2025 = 279$.

Wait, I want to double check that the last digit being even is independent-ish. Actually since exactly 2 of the 4 even-position digits are even (as we showed B always has 2 evens), the fraction with $d_8$ even is exactly 2/4 = 1/2. So $N = 4608/2 = 2304$. 

So the answer is $2304 - 2025 = 279$.

Let me just double-check $2304 - 2025 = 279$. $2304 - 2025 = 279$. Yes.

The answer is 279, which is between 0 and 999. 

Actually, let me reconsider the problem statement: "Find the difference between N and 2025." So $|N - 2025|$ or $N - 2025$? Since N=2304 > 2025, difference is 279 either way.

ANSWER: 279.

Hmm, let me reconsider whether I've correctly identified the divisibility by 11 condition and reconsider potential edge cases.

Actually, let me reconsider. Is it possible that $S_o - S_e$ could be 0? $S_o = S_e = 18$ gives $S_o - S_e = 0$, which is divisible by 11. Yes that's what we have. Could $S_o - S_e = 11$ or $-11$? $S_o - S_e = 11$ means $2S_o = 47$, not integer. $S_o - S_e = -11$: $2S_o = 25$, no. $S_o - S_e = 22$: $2S_o = 58$, $S_o = 29 > 26$, no. $S_o - S_e = -22$: $S_o = 7 < 10$, no. So only $S_o - S_e = 0$, i.e., $S_o = 18$. Confirmed.

Great, so $N = 2304$ and the answer is 279.

Let me reconsider once more the count of subsets. Actually, I realize I should double-check by listing all 8 subsets and their complements to make sure I have the right count and that each is valid.

Subsets (odd positions) summing to 18:
1. {1,2,7,8} - sum 18 ✓
2. {1,3,6,8} - sum 18 ✓
3. {1,4,5,8} - sum 18 ✓
4. {1,4,6,7} - sum 18 ✓
5. {2,3,5,8} - sum 18 ✓
6. {2,3,6,7} - sum 18 ✓
7. {2,4,5,7} - sum 18 ✓
8. {3,4,5,6} - sum 18 ✓

All valid. 8 subsets.

For each, the even-position set is the complement, and we need the last digit (position 8) to be even. Each complement has exactly 2 even digits.

So $N = 8 \times 4! \times (2 \times 3!) = 8 \times 24 \times 12 = 2304$.

Final answer: $2304 - 2025 = 279$.