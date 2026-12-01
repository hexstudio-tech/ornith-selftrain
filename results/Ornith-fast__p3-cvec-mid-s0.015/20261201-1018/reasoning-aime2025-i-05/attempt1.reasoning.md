We need to find eight-digit permutations of digits 1-8 that are divisible by 22.

Divisible by 22 means divisible by 2 and by 11.

Divisible by 2: last digit is even (2, 4, 6, or 8).

Divisible by 11: alternating sum of digits is divisible by 11.

Let the number have digits $d_1 d_2 d_3 d_4 d_5 d_6 d_7 d_8$ from left to right.

The alternating sum for divisibility by 11: For an 8-digit number, the divisibility rule is $(d_8 + d_6 + d_4 + d_2) - (d_7 + d_5 + d_3 + d_1)$ divisible by 11.

Wait, let me be careful. The standard rule: sum of digits in odd positions minus sum of digits in even positions (from right) is divisible by 11.

Let me define positions from the right. Position 1 (units), position 2 (tens), etc.

Alternating sum = (sum of digits in odd positions from right) - (sum of digits in even positions from right).

The total sum of digits 1-8 is 36.

Let $E$ = sum of digits in even positions (from right), $O$ = sum of digits in odd positions (from right). Then $E + O = 36$ and $O - E \equiv 0 \pmod{11}$.

So $O - E = 11k$. Since $O + E = 36$, we have $O = (36 + 11k)/2$, $E = (36 - 11k)/2$.

For these to be integers, $11k$ must be even, so $k$ even. $k = 0$: $O = 18, E = 18$. $k = 2$: $O = 29, E = 7$. $k = -2$: $O = 7, E = 29$. $k = 4$: $O = 40$ too big (max is 8+7+6+5=26). So possible: $(O,E) = (18,18), (29,7), (7,29)$.

Now the last digit is $d_8$ which is position 8 from left = position 1 from right (odd position). So last digit is in an odd position.

Even digits are 2, 4, 6, 8.

We need the last digit even.

Let me think of it as: we choose which 4 digits go in odd positions (from right) and which 4 go in even positions.

Odd positions from right: positions 1, 3, 5, 7 (these are the units, hundreds, ten-thousands, hundred-thousands... let me recount).

Actually positions from right: position 1 = units ($d_8$), position 2 = tens ($d_7$), position 3 = hundreds ($d_6$), position 4 = thousands ($d_5$), position 5 = ten thousands ($d_4$), position 6 = hundred thousands ($d_3$), position 7 = millions ($d_2$), position 8 = ten millions ($d_1$).

Odd positions from right: 1, 3, 5, 7 → $d_8, d_6, d_4, d_2$.
Even positions from right: 2, 4, 6, 8 → $d_7, d_5, d_3, d_1$.

$O$ = sum of digits at positions 1,3,5,7 = $d_8 + d_6 + d_4 + d_2$.
$E$ = sum of digits at positions 2,4,6,8 = $d_7 + d_5 + d_3 + d_1$.

$O - E$ must be divisible by 11.

Last digit $d_8$ is in odd position.

Case 1: $O = E = 18$.
Case 2: $O = 29, E = 7$.
Case 3: $O = 7, E = 29$.

For each case, we need to count the number of ways to:
1. Partition the 8 digits into two groups of 4 (odd positions group and even positions group) with the right sums.
2. The last digit $d_8$ (in odd positions) is even.
3. Arrange the digits within odd positions (4! ways) and within even positions (4! ways).

But the constraint on last digit being even complicates things. Let me handle it.

Actually, let's think of it as: choose the set $S$ of 4 digits for odd positions (sum = O), and the complement for even positions. Then arrange them. The last digit must be even.

Number of arrangements: We need to arrange 4 digits in the 4 odd positions and 4 digits in the 4 even positions. The last digit $d_8$ is one of the odd-position digits.

Total arrangements without the even-last-digit constraint: $4! \times 4! = 576$ for each partition.

With the constraint that $d_8$ is even: Among the 4 odd-position digits, count how many are even, say $m$. Then the number of valid arrangements = (choices for $d_8$ among even odd-position digits) × (arrangements of remaining 3 odd positions) × (arrangements of even positions) = $m \times 3! \times 4! = m \times 6 \times 24 = 144m$.

So for each valid partition (set $S$ for odd positions), the count is $144 m$ where $m$ = number of even digits in $S$.

Let me enumerate.

Even digits: {2, 4, 6, 8}. Odd digits: {1, 3, 5, 7}.

Case 1: $O = 18$ (odd positions sum to 18), $E = 18$.

We need to choose 4 digits from {1,...,8} summing to 18 for odd positions.

Let me count the number of 4-subsets summing to 18, and for each, the number of even digits.

Actually, let me just enumerate all 4-subsets of {1,2,3,4,5,6,7,8} with sum 18.

Let me think systematically. The 4-subsets summing to 18.

Total sum is 36, so a subset summing to 18 has complement also summing to 18. So they come in complementary pairs.

Let me enumerate subsets with sum 18. I'll list them.

Digits 1-8. Choose 4 distinct summing to 18.

Let me just go through. I'll denote subsets.

Start with largest element considerations.

Subsets containing 8:
- 8 + three others summing to 10 from {1,2,3,4,5,6,7}.
  - Three distinct from 1-7 summing to 10:
    - 1+2+7=10 → {1,2,7}
    - 1+3+6=10 → {1,3,6}
    - 1+4+5=10 → {1,4,5}
    - 2+3+5=10 → {2,3,5}
    - 2+4+... 2+4+4 no.
    - Wait let me be systematic. Three distinct from {1,...,7} summing to 10.
    - min with 1: 1 + a + b = 10, a+b=9, a<b, a,b in {2..7}: (2,7),(3,6),(4,5) → {1,2,7},{1,3,6},{1,4,5}
    - with 2 (no 1): 2 + a + b = 10, a+b=8, a<b, a,b in {3..7}: (3,5) → {2,3,5}. (a=4,b=4 no).
    - with 3 (no 1,2): 3 + a + b = 10, a+b=7, a<b, a,b in {4..7}: (4,3) no wait a>3 so a in {4..}, a+b=7: (4,3) invalid since b must be >a. Actually need a,b > 3? No, we've fixed 3 as the smallest, so a,b > 3. a+b = 7 with a,b >3 and a<b: a=4,b=3 invalid. Hmm, a must be ≥4, b≥5, a+b≥9 >7. So none.
    
    So subsets containing 8: {8,1,2,7}, {8,1,3,6}, {8,1,4,5}, {8,2,3,5}.

Subsets containing 7 but not 8:
- 7 + three others summing to 11 from {1,2,3,4,5,6}.
  - Three distinct from 1-6 summing to 11:
    - with 1: 1+a+b=11, a+b=10, a,b in {2..6}: (4,6) → {1,4,6}. (a=5,b=5 no). (2,8) no. (3,7) no. So {1,4,6}.
      Wait also (a,b): a+b=10, 2≤a<b≤6: (4,6). That's it? 2+8 no, 3+7 no, 4+6 yes, 5+5 no. So {1,4,6}.
    - with 2 (no 1): 2+a+b=11, a+b=9, a,b in {3..6}: (3,6),(4,5) → {2,3,6},{2,4,5}.
    - with 3 (no 1,2): 3+a+b=11, a+b=8, a,b in {4..6}: (4,... a+b=8, a≥4: (4,4) no. None? a=4,b=4 invalid. So none. Wait a,b > 3, a<b, a+b=8: a=4,b=4 no. So none.
    Hmm wait, I should double check: a,b in {4,5,6}, distinct, sum 8: minimum is 4+5=9 >8. So none.
  
  So subsets containing 7 not 8: {7,1,4,6}, {7,2,3,6}, {7,2,4,5}.

Subsets containing 6 but not 7, 8:
- 6 + three others summing to 12 from {1,2,3,4,5}.
  - Three distinct from 1-5 summing to 12: max is 3+4+5=12 → {3,4,5}. Any others? 2+5+5 no. So only {3,4,5}.
  So subset: {6,3,4,5}.

Let me verify: is that the only one? 1+a+b=12, a+b=11, a,b in {2,3,4,5}: (5,6) no, max 4+5=9. Hmm a,b ≤5, a+b=11: (5,6) no. Actually a,b in {2,3,4,5}, a<b, a+b=11: (5,6) invalid. None with 1.
With 2: 2+a+b=12, a+b=10, a,b in {3,4,5}: (5,5) no, (4,6) no. None. Actually a,b in {3,4,5}, a+b=10: (5,5) no. Hmm, wait we need distinct and a,b from {3,4,5}: possible pairs (3,4)=7,(3,5)=8,(4,5)=9. None =10. So none.
With 3: 3+a+b=12, a+b=9, a,b in {4,5}: (4,5)=9 → {3,4,5}. Yes.

So {6,3,4,5} is the only subset containing 6 but not 7,8.

Let me total: subsets summing to 18:
{1,2,7,8}, {1,3,6,8}, {1,4,5,8}, {2,3,5,8}, {1,4,6,7}, {2,3,6,7}, {2,4,5,7}, {3,4,5,6}.

That's 8 subsets. Let me verify they come in complementary pairs:
{1,2,7,8} ↔ {3,4,5,6}. ✓ (sum 18 each)
{1,3,6,8} ↔ {2,4,5,7}. ✓
{1,4,5,8} ↔ {2,3,6,7}. ✓
{1,4,6,7} ↔ {2,3,5,8}. ✓

Great, 4 complementary pairs, 8 subsets. Good.

Now for Case 1, each subset is a candidate for odd positions (sum 18). For each, count even digits $m$, and contribution $144m$.

Let me compute $m$ (number of even digits) for each subset:
{1,2,7,8}: evens {2,8} → m=2.
{1,3,6,8}: evens {6,8} → m=2.
{1,4,5,8}: evens {4,8} → m=2.
{2,3,5,8}: evens {2,8} → m=2.
{1,4,6,7}: evens {4,6} → m=2.
{2,3,6,7}: evens {2,6} → m=2.
{2,4,5,7}: evens {2,4} → m=2.
{3,4,5,6}: evens {4,6} → m=2.

Interesting, all have m=2. Let me double check each:
{1,2,7,8}: 2,8 even. m=2. ✓
{1,3,6,8}: 6,8 even. m=2. ✓
{1,4,5,8}: 4,8 even. m=2. ✓
{2,3,5,8}: 2,8 even. m=2. ✓
{1,4,6,7}: 4,6 even. m=2. ✓
{2,3,6,7}: 2,6 even. m=2. ✓
{2,4,5,7}: 2,4 even. m=2. ✓
{3,4,5,6}: 4,6 even. m=2. ✓

So each contributes $144 \times 2 = 288$.

Total for Case 1: $8 \times 288 = 2304$.

Hmm wait, but I need to reconsider. Actually, wait. Let me reconsider whether all these are valid. In Case 1, both odd and even position sums are 18. The last digit is in odd positions and must be even. We've counted $m$ choices for last digit. Good.

But wait, I should double-check the arrangement count. For a given partition (odd set $S$, even set $T$), we arrange 4 digits in odd positions (positions 1,3,5,7 from right) and 4 in even positions. The last digit $d_8$ is at position 1 (rightmost), which is an odd position. So $d_8 \in S$ and must be even.

Number of ways: choose $d_8$ from the $m$ even digits in $S$: $m$ ways. Then arrange remaining 3 digits of $S$ in positions 3,5,7: $3! = 6$ ways. Then arrange 4 digits of $T$ in positions 2,4,6,8: $4! = 24$ ways. Total $m \times 6 \times 24 = 144 m$. ✓

So Case 1 total = 2304.

Case 2: $O = 29, E = 7$.

Odd positions sum to 29, even positions sum to 7.

Even positions have 4 digits summing to 7. Minimum sum of 4 distinct digits from 1-8 is 1+2+3+4 = 10 > 7. So impossible! No subsets.

Case 3: $O = 7, E = 29$.

Odd positions sum to 7: 4 distinct digits summing to 7. Min is 10 > 7. Impossible.

So only Case 1 contributes.

Therefore $N = 2304$.

Wait, let me double check. Hmm, but that seems like a lot. Let me reconsider.

Actually wait, I need to reconsider the divisibility by 11 condition. Let me re-examine.

$O - E \equiv 0 \pmod{11}$ where $O + E = 36$.

Possible values of $O - E$: multiples of 11. $O - E = 0, \pm 11, \pm 22, ...$. Since $O, E \le 26$ (max sum of 4 digits) and $\ge 10$ (min sum of 4 digits)... wait, actually $O$ and $E$ are sums of 4 digits each.

Min sum of 4 distinct digits from {1,...,8}: 1+2+3+4 = 10.
Max sum: 5+6+7+8 = 26.

So $10 \le O, E \le 26$. Then $O - E$ ranges from $10 - 26 = -16$ to $26 - 10 = 16$. So $O - E \in \{-11, 0, 11\}$.

$O - E = 0$: $O = E = 18$. ✓
$O - E = 11$: $O = 23.5$, not integer. Wait, $O + E = 36$, $O - E = 11$ → $2O = 47$, $O = 23.5$. Not integer! So impossible.
$O - E = -11$: $O = 12.5$. Not integer.

Hmm interesting. So actually only $O - E = 0$ works because 36 is even and 11 is odd, so $O - E$ must be even. The only multiple of 11 that's even in range is 0.

So indeed only Case 1. Good, my earlier analysis with $k$ even was right.

So $N = 2304$.

Wait, let me reconsider. $O - E$ must be even (since $O + E = 36$ even, $O - E$ has same parity as $O+E$... actually $O - E \equiv O + E \pmod 2$ since $-E \equiv E \pmod 2$. So $O - E \equiv 36 \equiv 0 \pmod 2$. So $O - E$ even. Multiples of 11 that are even: 0, ±22, ... In range [-16,16], only 0.

Great, so only Case 1.

$N = 2304$.

Difference from 2025: $2304 - 2025 = 279$.

Hmm wait, let me double-check the count of subsets and the arrangement more carefully.

Actually, let me reconsider. Let me re-examine whether the answer should be $N = 2304$.

Actually, let me recount the subsets summing to 18 more carefully, and verify the m values.

4-subsets of {1,2,3,4,5,6,7,8} summing to 18:

I'll enumerate by the largest element.

Largest = 8:
Need 3 more from {1..7} summing to 10.
3-subsets of {1..7} summing to 10:
- {1,2,7}
- {1,3,6}
- {1,4,5}
- {2,3,5}
Check: 1+2+7=10 ✓, 1+3+6=10 ✓, 1+4+5=10 ✓, 2+3+5=10 ✓. Any others? {2,4,4} no. {3,3,4} no. Let me check all: 3-subsets summing to 10 from 1-7.
Smallest element 1: 1 + (2 numbers summing to 9 from 2-7): (2,7),(3,6),(4,5) → {1,2,7},{1,3,6},{1,4,5}.
Smallest 2: 2 + (2 numbers summing to 8 from 3-7): (3,5) → {2,3,5}. (a,b) with a≥3, a+b=8: (3,5). (4,4) no.
Smallest 3: 3 + (2 numbers summing to 7 from 4-7): need a≥4, a+b=7: (4,3) no since b>a≥4 means b>4, a=4→b=3 no. So none.
So 4 subsets with largest 8.

Largest = 7 (no 8):
Need 3 more from {1..6} summing to 11.
3-subsets of {1..6} summing to 11:
Smallest 1: 1 + (sum 10 from 2-6): (4,6) → {1,4,6}. (2,8)no,(3,7)no,(5,5)no. So {1,4,6}.
Smallest 2: 2 + (sum 9 from 3-6): (3,6),(4,5) → {2,3,6},{2,4,5}.
Smallest 3: 3 + (sum 8 from 4-6): (4,4)no. a≥4,a+b=8: none (4+4). Actually (4,... ) need b>a, a=4,b=4 no. So none.
So 3 subsets with largest 7 (no 8): {1,4,6,7},{2,3,6,7},{2,4,5,7}.

Largest = 6 (no 7,8):
Need 3 more from {1..5} summing to 12.
3-subsets of {1..5} summing to 12: max is 3+4+5=12. So {3,4,5}. Only one.
Check: smallest 1: 1+(sum 11 from 2-5): (5,6)no, (4,7)no... max 4+5=9<11. None. Smallest 2: 2+(sum 10 from 3-5): (5,5)no, (4,6)no. a+b=10, a≥3: (5,5)no. None. Smallest 3: 3+(sum 9 from 4-5): (4,5) → {3,4,5}. 
So 1 subset: {3,4,5,6}.

Total: 4 + 3 + 1 = 8 subsets. ✓ Matches.

Now m (even digits count):
{8,1,2,7}: evens 8,2 → 2
{8,1,3,6}: evens 8,6 → 2
{8,1,4,5}: evens 8,4 → 2
{8,2,3,5}: evens 8,2 → 2
{7,1,4,6}: evens 4,6 → 2
{7,2,3,6}: evens 2,6 → 2
{7,2,4,5}: evens 2,4 → 2
{6,3,4,5}: evens 4,6 → 2

All m=2. Total subsets each contribute 288. $8 \times 288 = 2304$.

So $N = 2304$.

Hmm, let me reconsider. Actually, I want to double-check by considering the complementary structure. Since each subset $S$ (odd positions) has complement $T$ (even positions), and both sum to 18. The number of even digits in $S$ plus even digits in $T$ = 4 (total even digits). If $S$ has $m$ evens, $T$ has $4-m$ evens.

Since $O = 18$ is even, and $O = $ (sum of 4 digits) ... the parity: sum of 4 digits is even iff number of odd digits is even. Number of odd digits in $S$ = 4 - m. For sum to be even (18), 4 - m even, so m even. So m ∈ {0, 2, 4}.

We found all m=2. Let me verify none have m=0 or m=4.
m=4 would mean all 4 digits even: {2,4,6,8}, sum = 20 ≠ 18. So no subset with m=4 sums to 18.
m=0 would mean all 4 digits odd: {1,3,5,7}, sum = 16 ≠ 18. So no subset with m=0.
Hence all subsets summing to 18 have exactly m=2 evens. ✓

Great. So $N = 2304$.

$2304 - 2025 = 279$.

Actually wait, I should double check the problem. "Find the difference between $N$ and $2025$." So $|N - 2025|$ or $N - 2025$? $2304 - 2025 = 279$. It's positive, between 0 and 999. Good.

Let me just double-check the arrangement count once more with a concrete small reasoning.

For a partition: odd positions get set $S$ (4 digits including exactly 2 even, 2 odd), even positions get set $T$ (4 digits, 2 even 2 odd).

We place digits:
- Position 1 (units, $d_8$): must be even. Choose from 2 even digits in $S$: 2 ways.
- Positions 3,5,7 (from right): remaining 3 digits of $S$ arranged: 3! = 6 ways.
- Positions 2,4,6,8 (from right): 4 digits of $T$ arranged: 4! = 24 ways.

Total per partition: 2 × 6 × 24 = 288. ✓

8 partitions: 2304.

So $N = 2304$, and the answer is $2304 - 2025 = 279$.

Hold on, I want to reconsider whether "partitions" here correctly counts distinct numbers. Each partition (which 4 digits go to odd positions) is distinct, and different partitions give different numbers (since the set of odd-position digits differs). Within a partition, different arrangements give different numbers. And we're not double counting. Good.

Actually, let me reconsider: is it possible that the same number is counted in two different partitions? No, because a number determines its odd-position digit set uniquely. So no double counting.

$N = 2304$.

Answer: $2304 - 2025 = 279$.

Wait, I realize I should double-check the divisibility rule direction and the parity argument once more, and also reconsider if maybe I mislabeled which positions are odd/even, but it shouldn't matter for the count since we just need last digit even (which is position 1, an odd position, and we required even there).

Actually, let me reconsider: the last digit is $d_8$ (rightmost). In terms of positions from the right, it's position 1 (odd). So it's in the "odd positions from right" group, which has sum $O$. We need $d_8$ even. In Case 1, $O = 18$, and we need the last digit (in odd group) to be even, which we handled by requiring $d_8$ to be one of the even digits in $S$.

Everything checks out.

$N = 2304$, answer $279$.

Hmm, let me reconsider whether there might be additional cases I'm missing for divisibility by 11. We need $O - E \equiv 0 \pmod{11}$. We established $O - E \in \{-16,...,16\}$ and must be even, so only 0. Confirmed.

So the final answer is 279.

Actually, let me reconsider the problem statement: "eight-digit positive integers that use each of the digits 1-8 exactly once." Yes, permutations. Divisible by 22.

$N = 2304$.

$2304 - 2025 = 279$.

Let me reconsider to be thorough about the count of permutations.

Total permutations divisible by 11 and 2.

Divisible by 11: $O = E = 18$. Number of ways to choose odd-position set and arrange: For each of the 8 subsets, arrange 4 in odd positions and 4 in even: $8 \times 4! \times 4! = 8 \times 576 = 4608$. This is total divisible by 11 (without even last digit constraint).

Among these, those with even last digit: we computed 2304. Let me sanity check the fraction. Last digit is uniformly... hmm, not exactly uniform but let's see. Total divisible by 11 = 4608. With even last digit = 2304. Ratio 0.5. 

Is that reasonable? The last digit is one of the odd-position digits. In each partition, odd positions have 2 even and 2 odd digits. So probability last digit is even = 2/4 = 1/2. So half of them. 4608 / 2 = 2304. ✓ Consistent.

Great.

$N = 2304$. Answer: $279$.